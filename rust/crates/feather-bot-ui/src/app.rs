//! FeatherBot 主窗口：左栏会话列表、中间私聊或公共群聊、右栏「共享 GUI 工作区」占位。
//!
//! 规则（任务书 T19）：
//! - 只通过 socket 和 `feather-botd` 通信；**所有** socket 请求都在后台线程里跑，
//!   结果用 `async-channel` 送回 GTK 主线程，主线程上不做任何阻塞 IO；
//! - 颜色只写在 `assets/featherbot.css` 里；
//! - 右栏是明确的「尚未实现」，不放任何假画面。

mod group;

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::mpsc;

use gtk::gio;
use gtk::glib;
use gtk::prelude::*;

use feather_gateway::PRESETS;
use featherbot::paths::Paths;
use featherbot::protocol::{ConfigResult, SendGroupResult, SendResult, StatusResult};
use featherbot::storage::{Bot, StoredMessage};

use crate::client;
use crate::display;

/// 界面样式（颜色只在这一个文件里定义）。
const CSS: &str = include_str!("../assets/featherbot.css");

/// 启动窗口。
pub fn run() {
    let application = gtk::Application::new(
        Some("com.mengos.FeatherBot"),
        gio::ApplicationFlags::HANDLES_COMMAND_LINE,
    );
    application.add_main_option(
        "settings",
        0.into(),
        glib::OptionFlags::NONE,
        glib::OptionArg::None,
        "打开模型网关设置",
        None,
    );
    application.add_main_option(
        "bot",
        0.into(),
        glib::OptionFlags::NONE,
        glib::OptionArg::String,
        "打开指定 Bot 的私聊",
        Some("ID"),
    );
    application.connect_startup(|_| install_css());
    application.connect_activate(|app| {
        if let Some(window) = app.active_window() {
            window.present();
        } else {
            build_window(app);
        }
    });
    application.connect_command_line(|app, command| {
        app.activate();
        let window = app
            .windows()
            .into_iter()
            .find_map(|w| w.downcast::<gtk::ApplicationWindow>().ok());
        if let Some(window) = window {
            let options = command.options_dict();
            if options.contains("settings") {
                let _ = gtk::prelude::WidgetExt::activate_action(&window, "win.settings", None);
            } else if let Ok(Some(id)) = options.lookup::<String>("bot") {
                let _ = gtk::prelude::WidgetExt::activate_action(
                    &window,
                    "win.open-bot",
                    Some(&id.to_variant()),
                );
            }
        }
        glib::ExitCode::SUCCESS
    });
    application.run();
}

/// 把 CSS 装到默认显示器上。
fn install_css() {
    let provider = gtk::CssProvider::new();
    provider.load_from_string(CSS);
    if let Some(display) = gtk::gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}

/// 交给后台线程去做的活。
enum Job {
    /// 状态 + Bot 列表
    Refresh,
    /// 只要状态（保存配置、设置 Key 之后刷新提示条用）
    Status,
    OpenSettings,
    PollMessages {
        bot_id: String,
    },
    /// 读某个 Bot 的私聊记录
    LoadMessages {
        bot_id: String,
    },
    /// 给某个 Bot 发消息
    Send {
        bot_id: String,
        text: String,
    },
    SendGroup {
        text: String,
    },
    /// 清空所选会话（Bot ID 或公共群聊 ID）。
    Clear {
        chat_id: String,
    },
    ClearAll,
    /// 新建（`id` 为 `None`）或修改 Bot
    Save {
        id: Option<String>,
        name: String,
        persona: String,
        model: Option<String>,
    },
    Copy {
        id: String,
    },
    Delete {
        id: String,
    },
    Toggle {
        id: String,
        enabled: bool,
    },
    /// 改网关配置
    SaveConfig {
        preset: String,
        base_url: String,
        model: String,
        timeout_secs: u64,
    },
    SetKey {
        key: String,
    },
    SetEnabled {
        enabled: bool,
    },
}

/// 后台线程送回主线程的结果。
enum Update {
    Status(StatusResult),
    ShowSettings,
    Polled {
        bot_id: String,
        messages: Option<Vec<StoredMessage>>,
    },
    Bots(Vec<Bot>),
    Messages {
        bot_id: String,
        messages: Vec<StoredMessage>,
    },
    Sent {
        bot_id: String,
        result: SendResult,
    },
    /// 发消息失败：`messages` 是 botd 里真实的记录（失败前用户消息已经被存下了）
    SendFailed {
        bot_id: String,
        messages: Option<Vec<StoredMessage>>,
        kind: String,
        message: String,
    },
    GroupSent {
        text: String,
        result: client::Result<SendGroupResult>,
    },
    Cleared {
        chat_id: String,
        removed: usize,
    },
    ClearedAll {
        conversations: usize,
    },
    BotSaved {
        name: String,
        created: bool,
    },
    BotDeleted {
        name: String,
    },
    ConfigSaved(ConfigResult),
    KeySaved {
        key_len: usize,
    },
    Failed {
        kind: String,
        message: String,
    },
}

/// 界面上的数据（不含控件）。
#[derive(Default)]
struct State {
    bots: Vec<Bot>,
    current: Option<String>,
    status: Option<StatusResult>,
    sending: bool,
    polling_private: bool,
    private_history: Vec<StoredMessage>,
    requested_bot: Option<String>,
    group: group::State,
    drafts: HashMap<String, String>,
}

/// 整个窗口。
struct App {
    window: gtk::ApplicationWindow,
    group: group::Widgets,
    banner: gtk::Box,
    notice: gtk::Label,
    bot_list: gtk::Box,
    chat_title: gtk::Label,
    chat_model: gtk::Label,
    chat_box: gtk::Box,
    chat_scrolled: gtk::ScrolledWindow,
    input: gtk::TextView,
    send_button: gtk::Button,
    waiting: gtk::Label,
    right_panel: gtk::Box,
    clear_action: gio::SimpleAction,
    jobs: mpsc::Sender<Job>,
    state: RefCell<State>,
}

impl App {
    fn send(&self, job: Job) {
        // 后台线程已经退出时（正常退出流程）忽略即可，不 panic
        let _ = self.jobs.send(job);
    }

    fn current_bot(&self) -> Option<Bot> {
        let state = self.state.borrow();
        let id = state.current.as_deref()?;
        state.bots.iter().find(|bot| bot.id == id).cloned()
    }

    fn set_gateway_enabled(&self, enabled: bool) {
        self.banner.set_visible(!enabled);
        if let Some(status) = self.state.borrow_mut().status.as_mut() {
            status.enabled = enabled;
        }
    }

    fn set_sending(&self, sending: bool) {
        self.state.borrow_mut().sending = sending;
        self.refresh_composer();
    }

    fn refresh_composer(&self) {
        let state = self.state.borrow();
        let group = state.current.as_deref() == Some(group::ID);
        let busy = if group {
            state.group.submitting || state.group.active
        } else {
            state.sending
        };
        let ready = state.current.is_some() && !busy;
        self.input.set_sensitive(ready);
        self.send_button.set_sensitive(ready);
        self.waiting.set_visible(busy);
        self.waiting.set_text(if group {
            "正在等待群聊回复…"
        } else {
            display::WAITING
        });
        self.clear_action.set_enabled(state.current.is_some());
    }

    /// 顶部临时提示（3 秒后自己消失）。
    fn flash(&self, text: &str) {
        self.notice.set_text(text);
        self.notice.set_visible(true);
        let notice = self.notice.clone();
        let _ = glib::timeout_add_local_once(std::time::Duration::from_secs(3), move || {
            notice.set_visible(false);
        });
    }
}

/// 空白占位，用来把两边的东西顶开。
fn spacer() -> gtk::Box {
    let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    spacer
}

/// 小标题。
fn section_title(text: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.set_xalign(0.0);
    label.add_css_class("section-title");
    label
}

/// 读一个 `TextBuffer` 的全部文字。
fn buffer_text(buffer: &gtk::TextBuffer) -> String {
    buffer
        .text(&buffer.start_iter(), &buffer.end_iter(), false)
        .to_string()
}

/// 造一个带字符串参数的窗口动作（参数是 Bot 的 ID）。
fn string_action<F>(name: &str, handler: F) -> gio::SimpleAction
where
    F: Fn(&str) + 'static,
{
    let action = gio::SimpleAction::new(name, Some(glib::VariantTy::STRING));
    action.connect_activate(move |_, parameter| {
        let id = parameter.and_then(|value| value.str());
        if let Some(id) = id {
            handler(id);
        }
    });
    action
}

/// 菜单项：`label` 显示的文字，`action` 形如 `win.edit-bot`，`target` 是字符串参数。
fn menu_item(label: &str, action: &str, target: &str) -> gio::MenuItem {
    let item = gio::MenuItem::new(Some(label), Some(action));
    item.set_attribute_value("target", Some(&target.to_variant()));
    item
}

/// 建窗口并把数据接上。
fn build_window(application: &gtk::Application) {
    let (jobs, updates) = spawn_worker(Paths::from_env());

    let window = gtk::ApplicationWindow::new(application);
    window.set_title(Some(&format!("FeatherBot {}", crate::VERSION)));
    window.set_default_size(1100, 700);
    window.add_css_class("featherbot");

    let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
    window.set_child(Some(&root));

    // ---- 顶部：临时提示 + 网关提示条 ----
    let notice = gtk::Label::new(None);
    notice.add_css_class("notice");
    notice.set_visible(false);
    notice.set_xalign(0.0);
    root.append(&notice);

    let banner = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    banner.add_css_class("banner-warning");
    banner.set_visible(false);
    let banner_text = gtk::Label::new(Some(display::BANNER_TEXT));
    banner_text.set_xalign(0.0);
    let banner_button = gtk::Button::with_label("设置");
    banner_button.add_css_class("banner-button");
    banner_button.set_action_name(Some("win.settings"));
    banner.append(&banner_text);
    banner.append(&spacer());
    banner.append(&banner_button);
    root.append(&banner);

    // ---- 三栏 ----
    let columns = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    columns.set_vexpand(true);
    root.append(&columns);

    // 左栏
    let left = gtk::Box::new(gtk::Orientation::Vertical, 8);
    left.add_css_class("column-left");
    left.set_width_request(260);
    left.set_margin_top(12);
    left.set_margin_bottom(12);
    left.set_margin_start(12);
    left.set_margin_end(12);
    left.append(&section_title("Bot"));
    let bot_list = gtk::Box::new(gtk::Orientation::Vertical, 4);
    left.append(&bot_list);

    let group_row = gtk::Button::with_label(display::GROUP_CHAT_LABEL);
    group_row.add_css_class("bot-row");
    left.append(&group_row);
    left.append(&spacer());

    let new_bot_button = gtk::Button::with_label("+ 新建 Bot");
    new_bot_button.add_css_class("primary-button");
    new_bot_button.set_action_name(Some("win.new-bot"));
    left.append(&new_bot_button);
    columns.append(&left);

    // 中间
    let middle = gtk::Box::new(gtk::Orientation::Vertical, 0);
    middle.set_hexpand(true);
    columns.append(&middle);

    let header = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    header.add_css_class("chat-header");
    let chat_title = gtk::Label::new(Some("（没有 Bot）"));
    chat_title.add_css_class("chat-title");
    chat_title.set_xalign(0.0);
    let chat_model = gtk::Label::new(None);
    chat_model.add_css_class("meta");
    chat_model.set_xalign(0.0);
    chat_model.set_ellipsize(gtk::pango::EllipsizeMode::End);
    header.append(&chat_title);
    header.append(&chat_model);
    header.append(&spacer());

    let right_toggle = gtk::ToggleButton::with_label("右栏");
    right_toggle.set_active(true);
    right_toggle.add_css_class("flat-button");
    right_toggle.set_tooltip_text(Some("显示 / 隐藏右栏"));
    header.append(&right_toggle);

    let chat_menu = gio::Menu::new();
    chat_menu.append(Some("清空本对话"), Some("win.clear-chat"));
    chat_menu.append(Some("清空全部历史…"), Some("win.clear-all"));
    let chat_menu_button = gtk::MenuButton::new();
    chat_menu_button.set_icon_name("view-more-symbolic");
    chat_menu_button.set_menu_model(Some(&chat_menu));
    chat_menu_button.add_css_class("flat-button");
    chat_menu_button.set_tooltip_text(Some("对话菜单"));
    chat_menu_button.update_property(&[gtk::accessible::Property::Label("对话菜单")]);
    header.append(&chat_menu_button);
    middle.append(&header);

    let chat_scrolled = gtk::ScrolledWindow::new();
    chat_scrolled.set_vexpand(true);
    chat_scrolled.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    let chat_outer = gtk::Box::new(gtk::Orientation::Vertical, 0);
    chat_outer.set_margin_top(12);
    chat_outer.set_margin_bottom(12);
    chat_outer.set_margin_start(16);
    chat_outer.set_margin_end(16);
    let chat_box = gtk::Box::new(gtk::Orientation::Vertical, 10);
    chat_outer.append(&chat_box);
    chat_scrolled.set_child(Some(&chat_outer));
    middle.append(&chat_scrolled);

    // 输入区
    let composer = gtk::Box::new(gtk::Orientation::Vertical, 6);
    composer.add_css_class("composer");
    composer.set_margin_top(8);
    composer.set_margin_bottom(12);
    composer.set_margin_start(16);
    composer.set_margin_end(16);
    let input_scrolled = gtk::ScrolledWindow::new();
    input_scrolled.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    input_scrolled.set_size_request(-1, 84);
    input_scrolled.add_css_class("composer-input");
    let input = gtk::TextView::new();
    input.set_wrap_mode(gtk::WrapMode::WordChar);
    input.set_top_margin(6);
    input.set_bottom_margin(6);
    input.set_left_margin(8);
    input.set_right_margin(8);
    input_scrolled.set_child(Some(&input));
    composer.append(&input_scrolled);

    let composer_bottom = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let waiting = gtk::Label::new(None);
    waiting.add_css_class("meta");
    waiting.set_xalign(0.0);
    waiting.set_visible(false);
    let send_button = gtk::Button::with_label("发送");
    send_button.add_css_class("primary-button");
    composer_bottom.append(&waiting);
    composer_bottom.append(&spacer());
    composer_bottom.append(&send_button);
    composer.append(&composer_bottom);
    middle.append(&composer);

    // 右栏（可隐藏）
    let right_panel = gtk::Box::new(gtk::Orientation::Vertical, 8);
    right_panel.add_css_class("column-right");
    right_panel.set_width_request(300);
    right_panel.set_margin_top(12);
    right_panel.set_margin_bottom(12);
    right_panel.set_margin_start(12);
    right_panel.set_margin_end(12);
    right_panel.append(&section_title(display::RIGHT_PANEL_TITLE));
    let right_body = gtk::Label::new(Some(display::RIGHT_PANEL_BODY));
    right_body.set_wrap(true);
    right_body.set_xalign(0.0);
    right_body.set_yalign(0.0);
    right_body.add_css_class("panel-body");
    right_panel.append(&right_body);
    right_panel.append(&spacer());
    columns.append(&right_panel);

    let clear_action = gio::SimpleAction::new("clear-chat", None);
    window.add_action(&clear_action);

    let app = Rc::new(App {
        window: window.clone(),
        group: group::Widgets::new(group_row, &input),
        banner: banner.clone(),
        notice,
        bot_list,
        chat_title,
        chat_model,
        chat_box,
        chat_scrolled,
        input: input.clone(),
        send_button: send_button.clone(),
        waiting,
        right_panel: right_panel.clone(),
        clear_action,
        jobs,
        state: RefCell::new(State::default()),
    });

    wire_actions(&app);
    wire_widgets(&app, &right_toggle);
    group::connect(&app);
    start_update_loop(app.clone(), updates);

    window.present();
    // 窗口映射之后再抢一次焦点，保证开窗就能直接打字（CI 里也靠这个粘「你好」）
    let input = app.input.clone();
    let _ = glib::idle_add_local_once(move || {
        input.grab_focus();
    });
    app.send(Job::Refresh);
}

/// 把窗口动作接上（菜单项、按钮都指向这些动作）。
fn wire_actions(app: &Rc<App>) {
    let new_bot = gio::SimpleAction::new("new-bot", None);
    {
        let app = app.clone();
        new_bot.connect_activate(move |_, _| open_bot_dialog(&app, None));
    }
    app.window.add_action(&new_bot);

    let settings = gio::SimpleAction::new("settings", None);
    {
        let app = app.clone();
        settings.connect_activate(move |_, _| app.send(Job::OpenSettings));
    }
    app.window.add_action(&settings);

    let open_bot = string_action("open-bot", {
        let app = app.clone();
        move |id| {
            app.state.borrow_mut().requested_bot = Some(id.to_owned());
            app.send(Job::Refresh);
        }
    });
    app.window.add_action(&open_bot);
    let edit = string_action("edit-bot", {
        let app = app.clone();
        move |id| {
            let bot = app
                .state
                .borrow()
                .bots
                .iter()
                .find(|bot| bot.id == id)
                .cloned();
            open_bot_dialog(&app, bot);
        }
    });
    app.window.add_action(&edit);

    let copy = string_action("copy-bot", {
        let app = app.clone();
        move |id| app.send(Job::Copy { id: id.to_string() })
    });
    app.window.add_action(&copy);

    let toggle = string_action("toggle-bot", {
        let app = app.clone();
        move |id| {
            let bot = app
                .state
                .borrow()
                .bots
                .iter()
                .find(|bot| bot.id == id)
                .cloned();
            if let Some(bot) = bot {
                app.send(Job::Toggle {
                    id: id.to_string(),
                    enabled: !bot.enabled,
                });
            }
        }
    });
    app.window.add_action(&toggle);

    let delete = string_action("delete-bot", {
        let app = app.clone();
        move |id| {
            let bot = app
                .state
                .borrow()
                .bots
                .iter()
                .find(|bot| bot.id == id)
                .cloned();
            let Some(bot) = bot else {
                return;
            };
            let app_for_ok = app.clone();
            let bot_id = bot.id.clone();
            confirm(
                &app.window,
                "删除 Bot",
                &format!(
                    "确定删除「{}」吗？\n这个 Bot 自己的私聊记录也会一起删掉。",
                    bot.name
                ),
                "删除",
                move || app_for_ok.send(Job::Delete { id: bot_id.clone() }),
            );
        }
    });
    app.window.add_action(&delete);

    let clear = app.clear_action.clone();
    let app_for_clear = app.clone();
    clear.connect_activate(move |_, _| {
        let Some(chat_id) = app_for_clear.state.borrow().current.clone() else {
            return;
        };
        let title = app_for_clear.chat_title.text();
        let app_for_ok = app_for_clear.clone();
        confirm(
            &app_for_clear.window,
            "清空本对话",
            &format!("确定清空「{title}」的聊天记录吗？清空后不能恢复。"),
            "清空",
            move || {
                app_for_ok.send(Job::Clear {
                    chat_id: chat_id.clone(),
                })
            },
        );
    });

    let clear_all = gio::SimpleAction::new("clear-all", None);
    let app_for_clear = app.clone();
    clear_all.connect_activate(move |_, _| {
        let app_for_ok = app_for_clear.clone();
        confirm(
            &app_for_clear.window,
            "清空全部历史",
            "将永久删除所有 Bot 的私聊、公共群聊和模型用量记录。Bot、网关配置和已保存的 Key 会保留。",
            "清空全部历史",
            move || app_for_ok.send(Job::ClearAll),
        );
    });
    app.window.add_action(&clear_all);
}

/// 把控件事件接上。
fn wire_widgets(app: &Rc<App>, right_toggle: &gtk::ToggleButton) {
    // 发送按钮
    let app_for_send = app.clone();
    app.send_button
        .connect_clicked(move |_| send_current(&app_for_send));

    // Ctrl+Enter 发送（Capture 阶段先拿到，避免被 TextView 自己的按键处理吃掉）
    let key_controller = gtk::EventControllerKey::new();
    key_controller.set_propagation_phase(gtk::PropagationPhase::Capture);
    let app_for_key = app.clone();
    key_controller.connect_key_pressed(move |_, keyval, _, state| {
        let is_enter = keyval == gtk::gdk::Key::Return || keyval == gtk::gdk::Key::KP_Enter;
        if is_enter && state.contains(gtk::gdk::ModifierType::CONTROL_MASK) {
            send_current(&app_for_key);
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    app.input.add_controller(key_controller);

    // 右栏显示 / 隐藏
    let right_panel = app.right_panel.clone();
    right_toggle.connect_toggled(move |button| {
        right_panel.set_visible(button.is_active());
    });

    // 输入框一启动就拿到焦点：可以直接打字（CI 里也靠这个）
    app.input.grab_focus();
}

/// 发当前输入框里的消息。
fn send_current(app: &Rc<App>) {
    if !app.send_button.is_sensitive() {
        return;
    }
    let Some(chat_id) = app.state.borrow().current.clone() else {
        app.flash("先选一个会话");
        return;
    };
    let text = buffer_text(&app.input.buffer()).trim().to_string();
    if text.is_empty() {
        app.flash("消息不能是空的");
        return;
    }
    app.input.buffer().set_text("");
    if chat_id == group::ID {
        app.state.borrow_mut().group.submitting = true;
        app.refresh_composer();
        app.send(Job::SendGroup { text });
    } else {
        app.set_sending(true);
        app.send(Job::Send {
            bot_id: chat_id,
            text,
        });
    }
}

/// 同一窗口只有一个历史读取在排队。用户发送、清空和读取按同一后台队列顺序执行。
fn poll_private(app: &Rc<App>) {
    let mut state = app.state.borrow_mut();
    if state.polling_private || state.sending {
        return;
    }
    if let Some(id) = state.current.clone().filter(|id| id != group::ID) {
        state.polling_private = true;
        app.send(Job::PollMessages { bot_id: id });
    }
}

/// 后台线程：一条一条地执行 `Job`，结果通过 `async-channel` 送回主线程。
fn spawn_worker(paths: Paths) -> (mpsc::Sender<Job>, async_channel::Receiver<Update>) {
    let (job_sender, job_receiver) = mpsc::channel::<Job>();
    let (update_sender, update_receiver) = async_channel::unbounded::<Update>();
    std::thread::spawn(move || {
        while let Ok(job) = job_receiver.recv() {
            for update in execute(&paths, job) {
                if update_sender.send_blocking(update).is_err() {
                    return;
                }
            }
        }
    });
    (job_sender, update_receiver)
}

/// 读状态；读不到就变成一条错误。
fn status_update(paths: &Paths) -> Update {
    match client::status(paths) {
        Ok(status) => Update::Status(status),
        Err(error) => Update::Failed {
            kind: error.kind,
            message: error.message,
        },
    }
}

/// 重新读 Bot 列表。
fn bots_update(paths: &Paths) -> Update {
    match client::list_bots(paths) {
        Ok(bots) => Update::Bots(bots),
        Err(error) => Update::Failed {
            kind: error.kind,
            message: error.message,
        },
    }
}

/// 在后台线程里执行一条请求（返回要送回主线程的结果）。
fn execute(paths: &Paths, job: Job) -> Vec<Update> {
    match job {
        Job::OpenSettings => vec![status_update(paths), Update::ShowSettings],
        Job::PollMessages { bot_id } => {
            let messages = client::messages(paths, &display::conversation_id_for(&bot_id)).ok();
            vec![Update::Polled { bot_id, messages }]
        }
        Job::Status => vec![status_update(paths)],
        Job::Refresh => vec![status_update(paths), bots_update(paths)],
        Job::LoadMessages { bot_id } => {
            let conversation_id = display::conversation_id_for(&bot_id);
            match client::messages(paths, &conversation_id) {
                Ok(messages) => vec![Update::Messages { bot_id, messages }],
                Err(error) => vec![Update::Failed {
                    kind: error.kind,
                    message: error.message,
                }],
            }
        }
        Job::Send { bot_id, text } => match client::send_message(paths, &bot_id, &text) {
            Ok(result) => vec![Update::Sent { bot_id, result }],
            Err(error) => {
                // 失败前 botd 已经把用户这条消息存下来了（除非是参数 / Bot 状态错误），
                // 所以重新读一遍真实记录，界面上不编造任何消息
                let before_storage = matches!(
                    error.kind.as_str(),
                    "bad_params" | "not_found" | "bot_disabled"
                );
                let messages = if before_storage {
                    None
                } else {
                    let conversation_id = display::conversation_id_for(&bot_id);
                    client::messages(paths, &conversation_id).ok()
                };
                vec![Update::SendFailed {
                    bot_id,
                    messages,
                    kind: error.kind,
                    message: error.message,
                }]
            }
        },
        Job::SendGroup { text } => {
            let result = client::send_group(paths, &text);
            vec![Update::GroupSent { text, result }]
        }
        Job::Clear { chat_id } => {
            let conversation_id = if chat_id == group::ID {
                chat_id.clone()
            } else {
                display::conversation_id_for(&chat_id)
            };
            match client::clear_conversation(paths, &conversation_id) {
                Ok(removed) => vec![Update::Cleared { chat_id, removed }],
                Err(error) => vec![Update::Failed {
                    kind: error.kind,
                    message: error.message,
                }],
            }
        }
        Job::ClearAll => match client::clear_all(paths) {
            Ok(report) => vec![Update::ClearedAll {
                conversations: report.conversations,
            }],
            Err(error) => vec![Update::Failed {
                kind: error.kind,
                message: error.message,
            }],
        },
        Job::Save {
            id,
            name,
            persona,
            model,
        } => {
            let model_ref = model.as_deref();
            let result = match &id {
                // 编辑时留空 = 清掉单独指定的模型，回到网关默认模型（协议里空字符串表示恢复默认）
                Some(id) => client::update_bot(
                    paths,
                    id,
                    &name,
                    &persona,
                    Some(model_ref.unwrap_or("")),
                    None,
                ),
                None => client::create_bot(paths, &name, &persona, model_ref),
            };
            let mut updates = Vec::new();
            match result {
                Ok(bot) => {
                    updates.push(Update::BotSaved {
                        name: bot.name,
                        created: id.is_none(),
                    });
                    updates.push(bots_update(paths));
                }
                Err(error) => updates.push(Update::Failed {
                    kind: error.kind,
                    message: error.message,
                }),
            }
            updates
        }
        Job::Copy { id } => {
            // 复制时先按「原名字 副本」命名，用户可以再改名
            let name = client::list_bots(paths)
                .ok()
                .and_then(|bots| bots.into_iter().find(|bot| bot.id == id))
                .map(|bot| format!("{} 副本", bot.name))
                .unwrap_or_else(|| "副本".to_string());
            let mut updates = Vec::new();
            match client::copy_bot(paths, &id, &name) {
                Ok(bot) => {
                    updates.push(Update::BotSaved {
                        name: bot.name,
                        created: true,
                    });
                    updates.push(bots_update(paths));
                }
                Err(error) => updates.push(Update::Failed {
                    kind: error.kind,
                    message: error.message,
                }),
            }
            updates
        }
        Job::Delete { id } => {
            let mut updates = Vec::new();
            match client::delete_bot(paths, &id) {
                Ok(bot) => {
                    updates.push(Update::BotDeleted { name: bot.name });
                    updates.push(bots_update(paths));
                }
                Err(error) => updates.push(Update::Failed {
                    kind: error.kind,
                    message: error.message,
                }),
            }
            updates
        }
        Job::Toggle { id, enabled } => {
            let existing = client::list_bots(paths)
                .ok()
                .and_then(|bots| bots.into_iter().find(|bot| bot.id == id));
            let result = match existing {
                Some(bot) => client::update_bot(
                    paths,
                    &bot.id,
                    &bot.name,
                    &bot.persona,
                    bot.model_override.as_deref(),
                    Some(enabled),
                ),
                None => Err(featherbot::client::ClientError {
                    kind: "not_found".to_string(),
                    message: format!("找不到 ID 为 {id} 的 Bot"),
                }),
            };
            let mut updates = Vec::new();
            match result {
                Ok(_) => updates.push(bots_update(paths)),
                Err(error) => updates.push(Update::Failed {
                    kind: error.kind,
                    message: error.message,
                }),
            }
            updates
        }
        Job::SaveConfig {
            preset,
            base_url,
            model,
            timeout_secs,
        } => match client::set_config(
            paths,
            serde_json::json!({
                "preset": preset,
                "base_url": base_url,
                "model": model,
                "timeout_secs": timeout_secs,
            }),
        ) {
            Ok(config) => vec![Update::ConfigSaved(config)],
            Err(error) => vec![Update::Failed {
                kind: error.kind,
                message: error.message,
            }],
        },
        Job::SetKey { key } => match client::set_key(paths, &key) {
            Ok(result) => vec![Update::KeySaved {
                key_len: result.key_len,
            }],
            Err(error) => vec![Update::Failed {
                kind: error.kind,
                message: error.message,
            }],
        },
        Job::SetEnabled { enabled } => match client::set_enabled(paths, enabled) {
            Ok(config) => vec![Update::ConfigSaved(config)],
            Err(error) => vec![Update::Failed {
                kind: error.kind,
                message: error.message,
            }],
        },
    }
}

/// 主线程上的收结果循环。
fn start_update_loop(app: Rc<App>, updates: async_channel::Receiver<Update>) {
    glib::spawn_future_local(async move {
        while let Ok(update) = updates.recv().await {
            apply(&app, update);
        }
    });
}

/// 把一条结果应用到界面上。
fn apply(app: &Rc<App>, update: Update) {
    match update {
        Update::ShowSettings => open_settings_dialog(app),
        Update::Polled { bot_id, messages } => {
            app.state.borrow_mut().polling_private = false;
            if let Some(messages) = messages.filter(|history| {
                is_current(app, &bot_id) && *history != app.state.borrow().private_history
            }) {
                render_messages(app, &messages);
            }
        }
        Update::Status(status) => {
            app.banner.set_visible(!status.enabled);
            app.state.borrow_mut().status = Some(status);
        }
        Update::Bots(bots) => {
            {
                let mut state = app.state.borrow_mut();
                state.bots = bots;
                // 当前选中的 Bot 被删掉了就换成第一个
                let still_there = state
                    .current
                    .as_deref()
                    .map(|id| state.bots.iter().any(|bot| bot.id == id))
                    .unwrap_or(false);
                if !still_there && state.current.as_deref() != Some(group::ID) {
                    state.current = state.bots.first().map(|bot| bot.id.clone());
                }
            }
            let requested = app.state.borrow_mut().requested_bot.take();
            if let Some(id) =
                requested.filter(|id| app.state.borrow().bots.iter().any(|bot| &bot.id == id))
            {
                select_chat(app, &id);
            }
            render_bots(app);
            let current = app.state.borrow().current.clone();
            render_header(app);
            if let Some(chat_id) = current {
                if chat_id == group::ID {
                    group::update_mentions(app);
                } else {
                    app.send(Job::LoadMessages { bot_id: chat_id });
                }
            } else {
                render_messages(app, &[]);
            }
        }
        Update::Messages { bot_id, messages } => {
            if is_current(app, &bot_id) {
                render_messages(app, &messages);
            }
        }
        Update::Sent { bot_id, result } => {
            app.set_sending(false);
            app.set_gateway_enabled(true);
            if is_current(app, &bot_id) {
                append_message(app, &result.user);
                append_message(app, &result.reply);
                app.state
                    .borrow_mut()
                    .private_history
                    .extend([result.user, result.reply]);
                scroll_to_bottom(app);
            }
        }
        Update::SendFailed {
            bot_id,
            messages,
            kind,
            message,
        } => {
            app.set_sending(false);
            // CLI 可能在开窗后停用了网关。botd 的拒绝同时更新提示条和设置里的开关。
            if kind == "disabled" {
                app.set_gateway_enabled(false);
            }
            if is_current(app, &bot_id) {
                if let Some(messages) = messages {
                    render_messages(app, &messages);
                }
                append_error(app, &display::error_text(&kind, &message));
                scroll_to_bottom(app);
            }
        }
        Update::GroupSent { text, result } => group::sent(app, text, result),
        Update::Cleared { chat_id, removed } => {
            if is_current(app, &chat_id) {
                render_messages(app, &[]);
                if chat_id == group::ID {
                    group::reload(app);
                }
            }
            app.flash(&format!("已清空 {removed} 条消息"));
        }
        Update::ClearedAll { conversations } => {
            render_messages(app, &[]);
            if is_current(app, group::ID) {
                group::reload(app);
            }
            app.flash(&format!("已清空 {conversations} 个对话及全部用量记录"));
        }
        Update::BotSaved { name, created } => {
            let text = if created {
                format!("已新建「{name}」")
            } else {
                format!("已保存「{name}」")
            };
            app.flash(&text);
        }
        Update::BotDeleted { name } => {
            app.flash(&format!("已删除「{name}」"));
        }
        Update::ConfigSaved(config) => {
            app.set_gateway_enabled(config.enabled);
            // 配置改完顺手刷新一遍状态（Key 有没有设置、当前模型可能都变了）
            app.send(Job::Status);
            let text = if config.enabled {
                "已启用模型网关"
            } else {
                "已停用模型网关"
            };
            app.flash(text);
        }
        Update::KeySaved { key_len } => {
            app.send(Job::Status);
            app.flash(&format!("已保存 Key（长度 {key_len}）"));
        }
        Update::Failed { kind, message } => {
            app.set_sending(false);
            let text = display::error_text(&kind, &message);
            if app.current_bot().is_some() {
                append_error(app, &text);
                scroll_to_bottom(app);
            } else {
                app.flash(&text);
            }
        }
    }
}

/// 这条结果是不是当前选中的那个 Bot 的。
fn is_current(app: &Rc<App>, bot_id: &str) -> bool {
    let current = app.state.borrow().current.clone();
    current.as_deref() == Some(bot_id)
}

/// 重画左栏的 Bot 列表。
fn render_bots(app: &Rc<App>) {
    while let Some(child) = app.bot_list.first_child() {
        child.unparent();
    }
    let (current, bots) = {
        let state = app.state.borrow();
        (state.current.clone(), state.bots.clone())
    };

    if bots.is_empty() {
        let empty = gtk::Label::new(Some("还没有 Bot，点下面的「+ 新建 Bot」"));
        empty.set_wrap(true);
        empty.set_xalign(0.0);
        empty.add_css_class("meta");
        app.bot_list.append(&empty);
        return;
    }

    for bot in bots {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        row.add_css_class("bot-row");
        if current.as_deref() == Some(bot.id.as_str()) {
            row.add_css_class("bot-row-active");
        }

        let dot = gtk::Label::new(Some("●"));
        dot.add_css_class(if bot.enabled { "dot-on" } else { "dot-off" });
        row.append(&dot);

        let name = gtk::Button::with_label(&bot.name);
        name.add_css_class("bot-name");
        name.set_hexpand(true);
        name.set_halign(gtk::Align::Start);
        let app_for_select = app.clone();
        let bot_id = bot.id.clone();
        name.connect_clicked(move |_| select_chat(&app_for_select, &bot_id));
        row.append(&name);

        let menu = gio::Menu::new();
        menu.append_item(&menu_item("编辑", "win.edit-bot", &bot.id));
        menu.append_item(&menu_item("复制", "win.copy-bot", &bot.id));
        menu.append_item(&menu_item(
            if bot.enabled { "停用" } else { "启用" },
            "win.toggle-bot",
            &bot.id,
        ));
        menu.append_item(&menu_item("删除", "win.delete-bot", &bot.id));
        let menu_button = gtk::MenuButton::new();
        menu_button.set_icon_name("view-more-symbolic");
        menu_button.set_menu_model(Some(&menu));
        menu_button.add_css_class("flat-button");
        menu_button.set_tooltip_text(Some("编辑 / 复制 / 停用 / 删除"));
        row.append(&menu_button);

        app.bot_list.append(&row);
    }
}

/// 切换会话，并让每个会话保留自己的未发送草稿。
fn select_chat(app: &Rc<App>, chat_id: &str) {
    {
        let mut state = app.state.borrow_mut();
        if state.current.as_deref() == Some(chat_id) {
            return;
        }
        if let Some(previous) = state.current.replace(chat_id.to_string()) {
            let draft = buffer_text(&app.input.buffer());
            if draft.is_empty() {
                state.drafts.remove(&previous);
            } else {
                state.drafts.insert(previous, draft);
            }
        }
    }
    let draft = app
        .state
        .borrow_mut()
        .drafts
        .remove(chat_id)
        .unwrap_or_default();
    app.input.buffer().set_text(&draft);
    render_bots(app);
    render_header(app);
    render_messages(app, &[]);
    if chat_id == group::ID {
        app.send(Job::Refresh);
        group::reload(app);
    } else {
        app.send(Job::LoadMessages {
            bot_id: chat_id.to_string(),
        });
    }
    app.input.grab_focus();
}

/// 重画中间顶部的标题与模型。
fn render_header(app: &Rc<App>) {
    if is_current(app, group::ID) {
        app.group.button.add_css_class("bot-row-active");
        app.chat_title.set_text(display::GROUP_CHAT_LABEL);
    } else {
        app.group.button.remove_css_class("bot-row-active");
        match app.current_bot() {
            Some(bot) => {
                app.chat_title.set_text(&bot.name);
                let model = display::model_text(bot.model_override.as_deref());
                app.chat_model.set_text(&format!("模型：{model}"));
            }
            None => {
                app.chat_title.set_text("（没有 Bot）");
                app.chat_model.set_text("");
            }
        }
    }
    app.refresh_composer();
}

/// 用一批消息重画消息列表。
fn render_messages(app: &Rc<App>, messages: &[StoredMessage]) {
    if !is_current(app, group::ID) {
        app.state.borrow_mut().private_history = messages.to_vec();
    }
    while let Some(child) = app.chat_box.first_child() {
        child.unparent();
    }
    if messages.is_empty() {
        let text = if is_current(app, group::ID) {
            "群聊暂无消息".to_string()
        } else {
            app.current_bot()
                .map(|bot| display::empty_chat_hint(&bot.name))
                .unwrap_or_default()
        };
        let hint = gtk::Label::new(Some(&text));
        hint.set_wrap(true);
        hint.set_xalign(0.0);
        hint.add_css_class("meta");
        hint.add_css_class("empty-hint");
        app.chat_box.append(&hint);
        return;
    }
    for message in messages {
        append_message(app, message);
    }
    scroll_to_bottom(app);
}

/// 有消息进来时，把「还没有聊过」那句空状态提示去掉。
fn clear_empty_hint(app: &Rc<App>) {
    let mut child = app.chat_box.first_child();
    while let Some(widget) = child {
        child = widget.next_sibling();
        if widget.has_css_class("empty-hint") {
            widget.unparent();
        }
    }
}

/// 往消息列表末尾加一条消息。
fn append_message(app: &Rc<App>, message: &StoredMessage) {
    append_bubble(app, message, None);
}

fn append_bubble(app: &Rc<App>, message: &StoredMessage, speaker: Option<&str>) {
    clear_empty_hint(app);
    let now = featherbot::text::now_epoch();
    let offset = featherbot::text::local_offset_minutes();
    let row = display::message_row(message, now, offset);

    let outer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    outer.set_halign(if row.align_end {
        gtk::Align::End
    } else {
        gtk::Align::Start
    });

    let bubble = gtk::Box::new(gtk::Orientation::Vertical, 2);
    bubble.add_css_class("msg-bubble");
    bubble.add_css_class(match row.kind.as_str() {
        "user" => "msg-user",
        "bot" => "msg-bot",
        _ => "msg-error",
    });

    if let Some(speaker) = speaker {
        let name = section_title(speaker);
        bubble.append(&name);
    }

    let body = gtk::Label::new(Some(&row.content));
    body.set_wrap(true);
    body.set_xalign(0.0);
    body.set_selectable(true);
    body.set_max_width_chars(52);
    bubble.append(&body);

    if !row.meta.is_empty() {
        let meta = gtk::Label::new(Some(&row.meta));
        meta.set_xalign(0.0);
        meta.add_css_class("meta");
        bubble.append(&meta);
    }

    outer.append(&bubble);
    app.chat_box.append(&outer);
}

/// 往消息列表末尾加一条红色错误提示。
fn append_error(app: &Rc<App>, text: &str) {
    let message = StoredMessage {
        role: "error".to_string(),
        content: text.to_string(),
        at: featherbot::text::now_epoch(),
        prompt_tokens: None,
        completion_tokens: None,
        latency_ms: None,
        model: None,
    };
    append_message(app, &message);
}

/// 滚到最底下（等布局算完再滚）。
fn scroll_to_bottom(app: &Rc<App>) {
    let scrolled = app.chat_scrolled.clone();
    let _ = glib::idle_add_local_once(move || {
        let adjustment = scrolled.vadjustment();
        adjustment.set_value(adjustment.upper());
    });
}

/// 一个简单的确认窗口（GTK 4.10 之后 `MessageDialog` 已废弃，这里用普通 `Window`）。
fn confirm<F>(parent: &gtk::ApplicationWindow, title: &str, body: &str, ok_label: &str, on_ok: F)
where
    F: Fn() + 'static,
{
    let dialog = gtk::Window::new();
    dialog.set_transient_for(Some(parent));
    dialog.set_modal(true);
    dialog.set_title(Some(title));
    dialog.set_default_size(420, 170);

    let root = gtk::Box::new(gtk::Orientation::Vertical, 12);
    root.set_margin_top(16);
    root.set_margin_bottom(16);
    root.set_margin_start(16);
    root.set_margin_end(16);
    let label = gtk::Label::new(Some(body));
    label.set_wrap(true);
    label.set_xalign(0.0);
    root.append(&label);

    let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    buttons.set_halign(gtk::Align::End);
    let cancel = gtk::Button::with_label("取消");
    let ok = gtk::Button::with_label(ok_label);
    ok.add_css_class("destructive-action");
    buttons.append(&cancel);
    buttons.append(&ok);
    root.append(&buttons);
    dialog.set_child(Some(&root));
    dialog.set_default_widget(Some(&cancel));
    cancel.grab_focus();

    let dialog_for_cancel = dialog.clone();
    cancel.connect_clicked(move |_| dialog_for_cancel.close());
    let dialog_for_ok = dialog.clone();
    ok.connect_clicked(move |_| {
        dialog_for_ok.close();
        on_ok();
    });

    dialog.present();
}

/// 新建 / 编辑 Bot 的窗口。
fn open_bot_dialog(app: &Rc<App>, bot: Option<Bot>) {
    let editing = bot.is_some();
    let dialog = gtk::Window::new();
    dialog.set_transient_for(Some(&app.window));
    dialog.set_modal(true);
    dialog.set_title(Some(if editing { "编辑 Bot" } else { "新建 Bot" }));
    dialog.set_default_size(460, 420);

    let root = gtk::Box::new(gtk::Orientation::Vertical, 8);
    root.set_margin_top(16);
    root.set_margin_bottom(16);
    root.set_margin_start(16);
    root.set_margin_end(16);

    root.append(&section_title("名字"));
    let name_entry = gtk::Entry::new();
    name_entry.set_placeholder_text(Some("例如：翻译官"));
    if let Some(bot) = &bot {
        name_entry.set_text(&bot.name);
    }
    root.append(&name_entry);

    root.append(&section_title("persona（系统提示词，可留空）"));
    let persona_view = gtk::TextView::new();
    persona_view.set_wrap_mode(gtk::WrapMode::WordChar);
    persona_view.set_top_margin(4);
    persona_view.set_left_margin(6);
    let persona_scrolled = gtk::ScrolledWindow::new();
    persona_scrolled.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    persona_scrolled.set_size_request(-1, 110);
    persona_scrolled.add_css_class("composer-input");
    persona_scrolled.set_child(Some(&persona_view));
    if let Some(bot) = &bot {
        persona_view.buffer().set_text(&bot.persona);
    }
    root.append(&persona_scrolled);

    root.append(&section_title("模型"));
    let model_entry = gtk::Entry::new();
    model_entry.set_placeholder_text(Some("留空 = 使用网关默认模型"));
    if let Some(model) = bot
        .as_ref()
        .and_then(|bot| bot.model_override.as_deref())
        .filter(|model| !model.trim().is_empty())
    {
        model_entry.set_text(model);
    }
    root.append(&model_entry);

    let error_label = gtk::Label::new(None);
    error_label.add_css_class("error-text");
    error_label.set_xalign(0.0);
    root.append(&error_label);

    let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    buttons.set_halign(gtk::Align::End);
    let cancel = gtk::Button::with_label("取消");
    let save = gtk::Button::with_label("保存");
    save.add_css_class("primary-button");
    buttons.append(&cancel);
    buttons.append(&save);
    root.append(&buttons);
    dialog.set_child(Some(&root));

    let dialog_for_cancel = dialog.clone();
    cancel.connect_clicked(move |_| dialog_for_cancel.close());

    let app_for_save = app.clone();
    let dialog_for_save = dialog.clone();
    let name_entry_for_save = name_entry.clone();
    let id = bot.as_ref().map(|bot| bot.id.clone());
    save.connect_clicked(move |_| {
        let name = name_entry_for_save.text().to_string().trim().to_string();
        if name.is_empty() {
            error_label.set_text("名字不能为空");
            return;
        }
        let persona = buffer_text(&persona_view.buffer());
        let model_text = model_entry.text().to_string();
        let model = if model_text.trim().is_empty() {
            None
        } else {
            Some(model_text.trim().to_string())
        };
        app_for_save.send(Job::Save {
            id: id.clone(),
            name,
            persona,
            model,
        });
        dialog_for_save.close();
    });

    dialog.present();
    name_entry.grab_focus();
}

/// 网关设置窗口：预设、地址、模型、超时、Key 状态、设置 Key、启用。
fn open_settings_dialog(app: &Rc<App>) {
    let status = app.state.borrow().status.clone();

    let dialog = gtk::Window::new();
    dialog.set_transient_for(Some(&app.window));
    dialog.set_modal(true);
    dialog.set_title(Some("模型网关设置"));
    dialog.set_default_size(520, 560);

    let root = gtk::Box::new(gtk::Orientation::Vertical, 8);
    root.set_margin_top(16);
    root.set_margin_bottom(16);
    root.set_margin_start(16);
    root.set_margin_end(16);

    root.append(&section_title("预设"));
    let labels: Vec<&str> = PRESETS.iter().map(|preset| preset.label()).collect();
    let preset_dropdown = gtk::DropDown::from_strings(&labels);
    if let Some(status) = &status {
        if let Some(index) = PRESETS
            .iter()
            .position(|preset| preset.id() == status.preset)
        {
            preset_dropdown.set_selected(index as u32);
        }
    }
    root.append(&preset_dropdown);

    root.append(&section_title("接口地址（base_url）"));
    let base_url_entry = gtk::Entry::new();
    base_url_entry.set_placeholder_text(Some("https://api.deepseek.com/v1"));
    if let Some(status) = &status {
        base_url_entry.set_text(&status.base_url);
    }
    root.append(&base_url_entry);

    root.append(&section_title("模型"));
    let model_entry = gtk::Entry::new();
    model_entry.set_placeholder_text(Some("例如：deepseek-chat"));
    if let Some(status) = &status {
        model_entry.set_text(&status.model);
    }
    root.append(&model_entry);

    root.append(&section_title("超时（秒）"));
    let timeout_spin = gtk::SpinButton::with_range(5.0, 600.0, 5.0);
    timeout_spin.set_value(
        status
            .as_ref()
            .map(|status| status.timeout_secs as f64)
            .unwrap_or(60.0),
    );
    root.append(&timeout_spin);

    let key_text = match &status {
        Some(status) if status.key_set => format!("已设置（长度 {}）", status.key_len),
        _ => "未设置".to_string(),
    };
    let key_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let key_label = gtk::Label::new(Some(&format!("API Key：{key_text}")));
    key_label.set_xalign(0.0);
    let key_button = gtk::Button::with_label("设置 Key");
    key_row.append(&key_label);
    key_row.append(&spacer());
    key_row.append(&key_button);
    root.append(&key_row);

    root.append(&section_title("启用"));
    let enabled = status
        .as_ref()
        .map(|status| status.enabled)
        .unwrap_or(false);
    let enable_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let enabled_label = gtk::Label::new(Some(if enabled {
        "当前：已启用"
    } else {
        "当前：未启用"
    }));
    enabled_label.set_xalign(0.0);
    let enable_button = gtk::Button::with_label(if enabled { "停用" } else { "启用" });
    enable_button.add_css_class("primary-button");
    enable_row.append(&enabled_label);
    enable_row.append(&spacer());
    enable_row.append(&enable_button);
    root.append(&enable_row);

    root.append(&spacer());

    let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    buttons.set_halign(gtk::Align::End);
    let cancel = gtk::Button::with_label("关闭");
    let save = gtk::Button::with_label("保存");
    save.add_css_class("primary-button");
    buttons.append(&cancel);
    buttons.append(&save);
    root.append(&buttons);
    dialog.set_child(Some(&root));

    // 换预设时把地址和模型换成该预设的默认值（用户仍然可以改）
    let base_url_for_preset = base_url_entry.clone();
    let model_for_preset = model_entry.clone();
    preset_dropdown.connect_selected_notify(move |dropdown| {
        if let Some(preset) = PRESETS.get(dropdown.selected() as usize) {
            base_url_for_preset.set_text(preset.default_base_url());
            model_for_preset.set_text(preset.default_model());
        }
    });

    // 设置 Key：单独一个小窗口，隐藏输入
    let app_for_key = app.clone();
    let dialog_for_key = dialog.clone();
    let key_label_for_save = key_label.clone();
    key_button.connect_clicked(move |_| {
        open_key_dialog(&app_for_key, &dialog_for_key, &key_label_for_save);
    });

    // 启用 / 停用（启用前必须确认，写明消息会发到哪台机器）
    let app_for_enable = app.clone();
    let dialog_for_enable = dialog.clone();
    let host = status
        .as_ref()
        .map(|status| status.host.clone())
        .unwrap_or_else(|| "模型服务".to_string());
    let turning_on = !enabled;
    enable_button.connect_clicked(move |_| {
        if turning_on {
            let app_for_ok = app_for_enable.clone();
            let dialog_for_ok = dialog_for_enable.clone();
            let host = host.clone();
            confirm(
                &app_for_enable.window,
                "启用模型网关",
                &format!("启用后，你输入的消息会发送到 {host}。确定启用吗？"),
                "启用",
                move || {
                    app_for_ok.send(Job::SetEnabled { enabled: true });
                    dialog_for_ok.close();
                },
            );
        } else {
            app_for_enable.send(Job::SetEnabled { enabled: false });
            dialog_for_enable.close();
        }
    });

    let dialog_for_cancel = dialog.clone();
    cancel.connect_clicked(move |_| dialog_for_cancel.close());

    let app_for_save = app.clone();
    let dialog_for_save = dialog.clone();
    save.connect_clicked(move |_| {
        let preset = PRESETS
            .get(preset_dropdown.selected() as usize)
            .map(|preset| preset.id().to_string())
            .unwrap_or_else(|| "custom".to_string());
        let base_url = base_url_entry.text().to_string();
        let model = model_entry.text().to_string();
        let timeout_secs = timeout_spin.value().max(1.0) as u64;
        app_for_save.send(Job::SaveConfig {
            preset,
            base_url,
            model,
            timeout_secs,
        });
        dialog_for_save.close();
    });

    dialog.present();
}

/// 设置 Key 的小窗口：隐藏输入，只把 Key 发给 botd，界面不保存原文。
fn open_key_dialog(app: &Rc<App>, parent: &gtk::Window, key_label: &gtk::Label) {
    let dialog = gtk::Window::new();
    dialog.set_transient_for(Some(parent));
    dialog.set_modal(true);
    dialog.set_title(Some("设置 API Key"));
    dialog.set_default_size(460, 210);

    let root = gtk::Box::new(gtk::Orientation::Vertical, 10);
    root.set_margin_top(16);
    root.set_margin_bottom(16);
    root.set_margin_start(16);
    root.set_margin_end(16);
    let hint = gtk::Label::new(Some(
        "Key 只会交给 feather-botd，保存在 ~/.config/mengos/featherbot/secrets.toml（权限 0600），界面不保留原文。",
    ));
    hint.set_wrap(true);
    hint.set_xalign(0.0);
    hint.add_css_class("meta");
    root.append(&hint);

    let entry = gtk::PasswordEntry::new();
    entry.set_placeholder_text(Some("粘贴或输入 API Key"));
    root.append(&entry);

    let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    buttons.set_halign(gtk::Align::End);
    let cancel = gtk::Button::with_label("取消");
    let save = gtk::Button::with_label("保存");
    save.add_css_class("primary-button");
    buttons.append(&cancel);
    buttons.append(&save);
    root.append(&buttons);
    dialog.set_child(Some(&root));

    let dialog_for_cancel = dialog.clone();
    cancel.connect_clicked(move |_| dialog_for_cancel.close());

    let app_for_save = app.clone();
    let dialog_for_save = dialog.clone();
    let key_label_for_save = key_label.clone();
    let entry_for_save = entry.clone();
    save.connect_clicked(move |_| {
        let key = entry_for_save.text().to_string().trim().to_string();
        if key.is_empty() {
            return;
        }
        app_for_save.send(Job::SetKey { key: key.clone() });
        key_label_for_save.set_text(&format!("API Key：已保存（长度 {}）", key.len()));
        dialog_for_save.close();
    });

    dialog.present();
    entry.grab_focus();
}
