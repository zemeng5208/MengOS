//! 公共群聊在窗口打开时增量读取；每个窗口最多有一个事件请求在路上。

use super::{
    append_bubble, append_error, is_current, render_messages, scroll_to_bottom, select_chat, App,
};
use crate::{client, display};
use featherbot::paths::Paths;
use featherbot::protocol::SendGroupResult;
pub(super) use featherbot::protocol::GROUP_CONVERSATION_ID as ID;
use gtk::{gio, glib, prelude::*};
use std::rc::Rc;
use std::time::Duration;

#[derive(Default)]
pub(super) struct State {
    cursor: Option<String>,
    generation: u64,
    polling: bool,
    pub(super) active: bool,
    pub(super) submitting: bool,
}

pub(super) struct Widgets {
    pub(super) button: gtk::Button,
    mentions: gtk::Popover,
    names: gtk::Box,
}

impl Widgets {
    pub(super) fn new(button: gtk::Button, input: &gtk::TextView) -> Self {
        let names = gtk::Box::new(gtk::Orientation::Vertical, 2);
        let scrolled = gtk::ScrolledWindow::new();
        scrolled.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
        scrolled.set_propagate_natural_height(true);
        scrolled.set_max_content_height(200);
        scrolled.set_child(Some(&names));
        let mentions = gtk::Popover::new();
        mentions.set_autohide(false);
        mentions.set_position(gtk::PositionType::Top);
        mentions.set_child(Some(&scrolled));
        mentions.set_parent(input);
        let popup = mentions.clone();
        input.connect_unrealize(move |_| popup.unparent());
        Self {
            button,
            mentions,
            names,
        }
    }
}

pub(super) fn connect(app: &Rc<App>) {
    let select = app.clone();
    app.group
        .button
        .connect_clicked(move |_| select_chat(&select, ID));
    let app_for_cursor = app.clone();
    app.input
        .buffer()
        .connect_cursor_position_notify(move |_| update_mentions(&app_for_cursor));
    let weak = Rc::downgrade(app);
    glib::timeout_add_local(Duration::from_secs(1), move || {
        let Some(app) = weak.upgrade() else {
            return glib::ControlFlow::Break;
        };
        if !app.window.is_visible() {
            return glib::ControlFlow::Break;
        }
        if is_current(&app, ID) {
            poll(&app);
        } else {
            super::poll_private(&app);
        }
        glib::ControlFlow::Continue
    });
}

pub(super) fn reload(app: &Rc<App>) {
    let mut state = app.state.borrow_mut();
    state.group.cursor = None;
    state.group.generation += 1;
    state.group.active = false;
    drop(state);
    app.chat_model.set_text("输入 @ 可选择回复的 Bot");
    app.refresh_composer();
    poll(app);
}

fn poll(app: &Rc<App>) {
    let (generation, cursor) = {
        let mut state = app.state.borrow_mut();
        if state.current.as_deref() != Some(ID) || state.group.polling {
            return;
        }
        state.group.polling = true;
        (state.group.generation, state.group.cursor.clone())
    };
    let app = app.clone();
    glib::spawn_future_local(async move {
        let result = gio::spawn_blocking(move || {
            client::group_events(&Paths::from_env(), cursor.as_deref())
        })
        .await;
        app.state.borrow_mut().group.polling = false;
        if !is_current(&app, ID) {
            return;
        }
        if app.state.borrow().group.generation != generation {
            poll(&app);
            return;
        }
        let page = match result {
            Ok(Ok(page)) => page,
            Ok(Err(error)) => {
                app.chat_model
                    .set_text(&display::error_text(&error.kind, &error.message));
                return;
            }
            Err(_) => {
                app.chat_model.set_text("读取群聊记录的后台任务已中断");
                return;
            }
        };
        app.chat_model.set_text("输入 @ 可选择回复的 Bot");
        if page.reset {
            render_messages(&app, &[]);
            app.state.borrow_mut().group.cursor = None;
        }
        if let Some(last) = page.events.last() {
            app.state.borrow_mut().group.cursor = Some(last.id.clone());
            for event in &page.events {
                append_bubble(&app, &event.message, Some(&event.speaker));
            }
            scroll_to_bottom(&app);
        }
        app.state.borrow_mut().group.active = page.active_turn.is_some();
        app.refresh_composer();
    });
}

pub(super) fn sent(app: &Rc<App>, text: String, result: client::Result<SendGroupResult>) {
    let mut state = app.state.borrow_mut();
    state.group.submitting = false;
    state.group.generation += 1;
    match result {
        Ok(turn) => {
            state.group.active = !turn.recipients.is_empty();
            drop(state);
            if turn.recipients.is_empty() {
                app.flash("消息已发到群聊，本轮没有可回复的 Bot");
            }
        }
        Err(error) => {
            let here = state.current.as_deref() == Some(ID);
            if !here {
                state.drafts.insert(ID.to_string(), text.clone());
            }
            drop(state);
            if here {
                app.input.buffer().set_text(&text);
                append_error(app, &display::error_text(&error.kind, &error.message));
                scroll_to_bottom(app);
            } else {
                app.flash(&error.message);
            }
            if error.kind == "disabled" {
                app.set_gateway_enabled(false);
            }
        }
    }
    app.refresh_composer();
    poll(app);
}

/// 返回光标左侧最后一个 @ 和已输入的名字前缀。新行结束本次补全。
fn mention_prefix(before: &str) -> Option<&str> {
    let (_, prefix) = before.rsplit_once('@')?;
    (!prefix.contains(['\n', '\r'])).then_some(prefix)
}

pub(super) fn update_mentions(app: &Rc<App>) {
    let popup = &app.group.mentions;
    if !is_current(app, ID) || !app.input.is_sensitive() {
        popup.popdown();
        return;
    }
    let buffer = app.input.buffer();
    let cursor = buffer.iter_at_offset(buffer.cursor_position());
    let before = buffer.text(&buffer.start_iter(), &cursor, false);
    let Some(prefix) = mention_prefix(&before) else {
        popup.popdown();
        return;
    };
    let names: Vec<_> = app
        .state
        .borrow()
        .bots
        .iter()
        .filter(|bot| bot.enabled && bot.name.starts_with(prefix))
        .map(|bot| bot.name.clone())
        .collect();
    if names.is_empty() {
        popup.popdown();
        return;
    }
    while let Some(button) = app.group.names.first_child() {
        app.group.names.remove(&button);
    }
    for name in names {
        let button = gtk::Button::with_label(&format!("@{name}"));
        button.set_focusable(false);
        let select = app.clone();
        button.connect_clicked(move |_| complete_mention(&select, &name));
        app.group.names.append(&button);
    }
    if popup.parent().is_none() {
        popup.set_parent(&app.input);
    }
    let rect = app.input.iter_location(&cursor);
    let (x, y) = app
        .input
        .buffer_to_window_coords(gtk::TextWindowType::Widget, rect.x(), rect.y());
    popup.set_pointing_to(Some(&gtk::gdk::Rectangle::new(
        x,
        y,
        rect.width().max(1),
        rect.height(),
    )));
    popup.popup();
}

fn complete_mention(app: &Rc<App>, name: &str) {
    let buffer = app.input.buffer();
    let mut end = buffer.iter_at_offset(buffer.cursor_position());
    let before = buffer.text(&buffer.start_iter(), &end, false);
    let Some(prefix) = mention_prefix(&before) else {
        return;
    };
    let mut start = end;
    start.backward_chars(prefix.chars().count() as i32 + 1);
    buffer.delete(&mut start, &mut end);
    buffer.insert(&mut start, &format!("@{name} "));
    buffer.place_cursor(&start);
    app.group.mentions.popdown();
    app.input.grab_focus();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mention_prefix_follows_the_character_cursor_and_last_at() {
        assert_eq!(mention_prefix("你好 @小"), Some("小"));
        assert_eq!(mention_prefix("@甲 和 @"), Some(""));
        assert_eq!(mention_prefix("没有提及"), None);
        assert_eq!(mention_prefix("@甲\n新行"), None);
    }
}
