//! 终端助手与独立的 FeatherBot 窗口共用 botd 的私聊记录。
mod model;

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::Path;
use std::process::Command;
use std::rc::Rc;
use std::time::Duration;

use featherbot::{
    client,
    paths::Paths,
    storage::{Store, StoredMessage},
};
use gtk::{gdk, gio, glib, prelude::*};

use super::{set_page_cwd, PageView};
use model::Availability;

pub const ID: &str = "assistant";
pub const TITLE: &str = "终端助手";
pub const ICON: &str = "dialog-information-symbolic";

struct Snapshot {
    bots: Vec<(String, String)>,
    selected: Option<String>,
    messages: Vec<StoredMessage>,
    availability: Availability,
}

impl Snapshot {
    fn read(wanted: Option<&str>) -> Result<Self, client::ClientError> {
        let paths = Paths::from_env();
        let gateway = client::status(&paths)?;
        let bots: Vec<_> = client::list_bots(&paths)?
            .into_iter()
            .filter(|bot| bot.enabled)
            .map(|bot| (bot.id, bot.name))
            .collect();
        let selected = bots
            .iter()
            .find(|(id, _)| Some(id.as_str()) == wanted)
            .or_else(|| bots.first())
            .map(|(id, _)| id.clone());
        let messages = match &selected {
            Some(id) => client::messages(&paths, &Store::conversation_id(id))?,
            None => Vec::new(),
        };
        let availability = Availability::online(gateway.enabled, selected.is_some());
        Ok(Self {
            bots,
            selected,
            messages,
            availability,
        })
    }
}

struct Assistant {
    root: gtk::Box,
    dropdown: gtk::DropDown,
    status: gtk::Label,
    start: gtk::Button,
    settings: gtk::Button,
    service_result: gtk::Label,
    history: gtk::Box,
    scroll: gtk::ScrolledWindow,
    input: gtk::TextView,
    send: gtk::Button,
    include_dir: gtk::CheckButton,
    feedback: gtk::Label,
    pid: Cell<Option<i32>>,
    bots: RefCell<Vec<(String, String)>>,
    selected: RefCell<Option<String>>,
    drafts: RefCell<HashMap<String, String>>,
    messages: RefCell<Option<Vec<StoredMessage>>>,
    availability: RefCell<Availability>,
    updating: Cell<bool>,
    reading: Cell<bool>,
    sending: Cell<bool>,
}

fn label(text: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.set_xalign(0.0);
    label.set_wrap(true);
    label.set_wrap_mode(gtk::pango::WrapMode::WordChar);
    label
}

pub fn build() -> PageView {
    let root = gtk::Box::new(gtk::Orientation::Vertical, 6);
    root.set_margin_top(8);
    root.set_margin_bottom(6);
    root.set_margin_start(8);
    root.set_margin_end(8);
    let title = label(TITLE);
    title.add_css_class("heading");
    root.append(&title);
    let cwd_label = label("");
    cwd_label.set_wrap(false);
    cwd_label.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
    cwd_label.add_css_class("dim-label");
    root.append(&cwd_label);

    let bar = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    let dropdown = gtk::DropDown::from_strings(&[]);
    dropdown.set_hexpand(true);
    dropdown.update_property(&[gtk::accessible::Property::Label("选择 Bot")]);
    let open = gtk::Button::with_label("在 FeatherBot 中打开");
    bar.append(&dropdown);
    bar.append(&open);
    root.append(&bar);

    let status = label(Availability::Loading.label());
    let start = gtk::Button::with_label("启动服务");
    let settings = gtk::Button::with_label("打开设置");
    root.append(&status);
    for button in [&start, &settings] {
        button.set_halign(gtk::Align::Start);
        button.set_visible(false);
        root.append(button);
    }
    let service_result = label("");
    service_result.set_visible(false);
    root.append(&service_result);
    let history = gtk::Box::new(gtk::Orientation::Vertical, 8);
    let scroll = gtk::ScrolledWindow::builder()
        .vexpand(true)
        .child(&history)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .build();
    root.append(&scroll);

    let input = gtk::TextView::new();
    input.set_wrap_mode(gtk::WrapMode::WordChar);
    input.update_property(&[gtk::accessible::Property::Label("助手消息")]);
    let editor = gtk::ScrolledWindow::builder()
        .min_content_height(58)
        .child(&input)
        .build();
    editor.add_css_class("frame");
    root.append(&editor);
    let actions = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    let include_dir = gtk::CheckButton::with_label("附带当前目录路径");
    include_dir.set_hexpand(true);
    include_dir.set_halign(gtk::Align::Start);
    let send = gtk::Button::with_label("发送");
    send.set_sensitive(false);
    send.add_css_class("suggested-action");
    actions.append(&include_dir);
    actions.append(&send);
    root.append(&actions);
    let feedback = label("");
    feedback.set_visible(false);
    root.append(&feedback);
    let privacy = label("只发送你输入的文字。终端内容不会被自动发送。");
    privacy.add_css_class("caption");
    root.append(&privacy);

    let page = Rc::new(Assistant {
        root: root.clone(),
        dropdown,
        status,
        start,
        settings,
        service_result,
        history,
        scroll,
        input,
        send,
        include_dir,
        feedback,
        pid: Cell::new(None),
        bots: RefCell::default(),
        selected: RefCell::default(),
        drafts: RefCell::default(),
        messages: RefCell::default(),
        availability: RefCell::new(Availability::Loading),
        updating: Cell::new(false),
        reading: Cell::new(false),
        sending: Cell::new(false),
    });
    page.connect(open);
    PageView {
        root,
        cwd_label,
        on_dir_changed: Rc::new(|_| {}),
        on_pid_changed: Rc::new(move |pid| page.pid.set(pid)),
    }
}

pub fn set_current_dir(view: &PageView, dir: Option<&Path>) {
    set_page_cwd(view, dir);
}

impl Assistant {
    fn connect(self: &Rc<Self>, open: gtk::Button) {
        let weak = Rc::downgrade(self);
        open.connect_clicked(glib::clone!(
            #[weak(rename_to = page)]
            self,
            move |_| page.open_bot(false)
        ));
        self.settings.connect_clicked(glib::clone!(
            #[weak(rename_to = page)]
            self,
            move |_| page.open_bot(true)
        ));
        self.start.connect_clicked(glib::clone!(
            #[weak(rename_to = page)]
            self,
            move |_| page.start_service()
        ));
        self.send.connect_clicked(glib::clone!(
            #[weak(rename_to = page)]
            self,
            move |_| page.submit()
        ));
        self.dropdown.connect_selected_notify(glib::clone!(
            #[weak(rename_to = page)]
            self,
            move |dropdown| {
                if page.updating.get() {
                    return;
                }
                let id = page
                    .bots
                    .borrow()
                    .get(dropdown.selected() as usize)
                    .map(|(id, _)| id.clone());
                page.select(id);
                page.poll();
            }
        ));
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        keys.connect_key_pressed(glib::clone!(
            #[weak(rename_to = page)]
            self,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_, key, _, modifiers| {
                if key == gdk::Key::Escape {
                    let _ = gtk::prelude::WidgetExt::activate_action(
                        &page.input,
                        "win.focus-terminal",
                        None,
                    );
                } else if matches!(key, gdk::Key::Return | gdk::Key::KP_Enter)
                    && modifiers.contains(gdk::ModifierType::CONTROL_MASK)
                {
                    page.submit();
                } else {
                    return glib::Propagation::Proceed;
                }
                glib::Propagation::Stop
            }
        ));
        self.input.add_controller(keys);
        self.root.connect_map(glib::clone!(
            #[weak(rename_to = page)]
            self,
            move |_| {
                page.poll();
                page.input.grab_focus();
            }
        ));
        glib::timeout_add_local(Duration::from_secs(1), move || {
            let Some(page) = weak.upgrade() else {
                return glib::ControlFlow::Break;
            };
            if page.root.is_mapped() {
                page.poll();
            }
            glib::ControlFlow::Continue
        });
    }

    fn poll(self: &Rc<Self>) {
        if self.reading.replace(true) {
            return;
        }
        let wanted = self.selected.borrow().clone();
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let requested = wanted.clone();
            let snapshot = gio::spawn_blocking(move || Snapshot::read(requested.as_deref())).await;
            let Some(page) = weak.upgrade() else {
                return;
            };
            page.reading.set(false);
            if wanted != *page.selected.borrow() {
                page.poll();
                return;
            }
            match snapshot {
                Ok(Ok(snapshot)) => page.apply(snapshot),
                Ok(Err(error)) => page.show_state(Availability::failed(error)),
                Err(_) => page.show_state(Availability::Error("读取私聊的后台任务中断".into())),
            }
        });
    }

    fn apply(&self, snapshot: Snapshot) {
        if *self.bots.borrow() != snapshot.bots {
            self.updating.set(true);
            let names: Vec<_> = snapshot
                .bots
                .iter()
                .map(|(_, name)| name.as_str())
                .collect();
            self.dropdown.set_model(Some(&gtk::StringList::new(&names)));
            let index = snapshot
                .bots
                .iter()
                .position(|(id, _)| Some(id) == snapshot.selected.as_ref());
            self.dropdown
                .set_selected(index.map_or(gtk::INVALID_LIST_POSITION, |i| i as u32));
            self.bots.replace(snapshot.bots);
            self.updating.set(false);
        }
        self.select(snapshot.selected);
        self.show_state(snapshot.availability);
        if self.messages.borrow().as_ref() != Some(&snapshot.messages) {
            self.render(&snapshot.messages);
            self.messages.replace(Some(snapshot.messages));
        }
    }

    fn select(&self, id: Option<String>) {
        if *self.selected.borrow() == id {
            return;
        }
        if let Some(old) = self.selected.replace(id.clone()) {
            let draft = self.text();
            if !draft.is_empty() {
                self.drafts.borrow_mut().insert(old, draft);
            }
        }
        let draft = id
            .and_then(|id| self.drafts.borrow_mut().remove(&id))
            .unwrap_or_default();
        self.input.buffer().set_text(&draft);
        self.messages.take();
        self.render(&[]);
        self.feedback("");
    }

    fn text(&self) -> String {
        let buffer = self.input.buffer();
        buffer
            .text(&buffer.start_iter(), &buffer.end_iter(), false)
            .into()
    }

    fn show_state(&self, availability: Availability) {
        self.status.set_text(availability.label());
        self.status.set_visible(availability != Availability::Ready);
        self.start
            .set_visible(availability == Availability::Offline);
        self.settings
            .set_visible(availability == Availability::Disabled);
        self.send
            .set_sensitive(availability == Availability::Ready && !self.sending.get());
        self.availability.replace(availability);
    }

    fn feedback(&self, message: &str) {
        self.feedback.set_text(message);
        self.feedback.set_visible(!message.is_empty());
    }

    fn render(&self, messages: &[StoredMessage]) {
        while let Some(child) = self.history.first_child() {
            self.history.remove(&child);
        }
        let bot = self
            .bots
            .borrow()
            .get(self.dropdown.selected() as usize)
            .map(|(_, name)| name.clone())
            .unwrap_or_default();
        if messages.is_empty() && !bot.is_empty() {
            self.history
                .append(&label(&format!("还没有和「{bot}」聊过。")));
        }
        for message in messages {
            let speaker = label(if message.role == "user" { "我" } else { &bot });
            speaker.add_css_class("heading");
            let body = label(&message.content);
            body.set_selectable(true);
            let entry = gtk::Box::new(gtk::Orientation::Vertical, 2);
            entry.append(&speaker);
            entry.append(&body);
            self.history.append(&entry);
        }
        let adj = self.scroll.vadjustment();
        glib::idle_add_local_once(move || adj.set_value(adj.upper() - adj.page_size()));
    }

    fn submit(self: &Rc<Self>) {
        self.input.grab_focus();
        if !self.send.is_sensitive() {
            return;
        }
        let Some(id) = self.selected.borrow().clone() else {
            return;
        };
        let attach = self.include_dir.is_active();
        let cwd = if attach {
            self.pid.get().and_then(crate::read_proc_cwd)
        } else {
            None
        };
        let text = match model::compose(&self.text(), attach, cwd.as_deref()) {
            Ok(text) => text,
            Err(error) => {
                self.feedback(error);
                return;
            }
        };
        self.sending.set(true);
        self.send.set_sensitive(false);
        self.dropdown.set_sensitive(false);
        self.input.set_editable(false);
        self.feedback("正在等待模型回复…");
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let recipient = id.clone();
            let result = gio::spawn_blocking(move || {
                client::send_message(&Paths::from_env(), &recipient, &text)
            })
            .await;
            let Some(page) = weak.upgrade() else {
                return;
            };
            page.sending.set(false);
            page.dropdown.set_sensitive(true);
            page.input.set_editable(true);
            page.send
                .set_sensitive(*page.availability.borrow() == Availability::Ready);
            if page.selected.borrow().as_ref() == Some(&id) {
                match result {
                    Ok(Ok(_)) => {
                        page.input.buffer().set_text("");
                        page.feedback("");
                    }
                    Ok(Err(error)) => page.feedback(&error.message),
                    Err(_) => page.feedback("发送消息的后台任务中断"),
                }
            }
            page.poll();
        });
    }

    fn open_bot(&self, settings: bool) {
        let mut args = vec!["featherbot-gui".to_owned()];
        if settings {
            args.push("--settings".into());
        } else if let Some(id) = self.selected.borrow().as_ref() {
            args.extend(["--bot".into(), id.clone()]);
        }
        let args: Vec<&std::ffi::OsStr> = args.iter().map(AsRef::as_ref).collect();
        if let Err(error) = gio::Subprocess::newv(&args, gio::SubprocessFlags::NONE) {
            self.feedback(&format!("无法打开 FeatherBot：{error}"));
        }
    }

    fn start_service(self: &Rc<Self>) {
        self.start.set_sensitive(false);
        self.service_result.set_text("正在启动 FeatherBot 服务…");
        self.service_result.set_visible(true);
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let result = gio::spawn_blocking(|| {
                Command::new("systemctl")
                    .args(["--user", "start", "feather-botd"])
                    .output()
            })
            .await;
            let Some(page) = weak.upgrade() else {
                return;
            };
            page.start.set_sensitive(true);
            let message = match result {
                Ok(Ok(out)) => {
                    let action = if out.status.success() {
                        "服务已启动"
                    } else {
                        "启动服务失败"
                    };
                    format!(
                        "{action}（systemctl {}）\n{}{}",
                        out.status,
                        String::from_utf8_lossy(&out.stdout),
                        String::from_utf8_lossy(&out.stderr)
                    )
                }
                Ok(Err(error)) => format!("启动服务失败：{error}"),
                Err(_) => "启动服务的后台任务中断".into(),
            };
            page.service_result.set_text(message.trim());
            page.poll();
        });
    }
}
