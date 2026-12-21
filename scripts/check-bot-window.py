"""通过同一 FeatherBot 窗口发送消息，核对私聊和公共群聊的可见状态。"""

import subprocess
import sys
import time

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi, GLib


def children(node):
    for i in range(node.get_child_count()):
        child = node.get_child_at_index(i)
        if child is not None:
            yield child


def descendants(node):
    for child in children(node):
        yield child
        yield from descendants(child)


def click(widget, window_id):
    box = widget.get_extents(Atspi.CoordType.WINDOW)
    x, y = box.x + box.width // 2, box.y + box.height // 2
    subprocess.run(
        ["xdotool", "mousemove", "--window", window_id, str(x), str(y), "click", "1"],
        check=True,
    )


def fill(editor, window_id, text):
    click(editor, window_id)
    editor.set_text_contents(text)
    return Atspi.Text.get_text(editor, 0, -1) == text


def check_window(window, window_id, stage):
    widgets = [
        node for node in descendants(window)
        if node.get_state_set().contains(Atspi.StateType.SHOWING)
    ]
    labels = {w.get_name() for w in widgets if w.get_role() == Atspi.Role.LABEL}
    editor = next(
        (w for w in widgets if w.get_state_set().contains(Atspi.StateType.MULTI_LINE)),
        None,
    )
    send = next(
        (w for w in widgets if w.get_role() == Atspi.Role.PUSH_BUTTON and w.get_name() == "发送"),
        None,
    )
    controls_ready = all(
        w is not None and w.get_state_set().contains(Atspi.StateType.SENSITIVE)
        for w in (editor, send)
    )
    if stage in ("group-first", "group-complete"):
        if not {"大家好", "A机器人", "我是A"} <= labels:
            return False
        if not any("fake-a-served" in label for label in labels):
            return False
        if stage == "group-first":
            return "我是B" not in labels
        return {"B机器人", "我是B"} <= labels and any(
            "fake-b-served" in label for label in labels
        )
    if not controls_ready:
        return False
    if stage == "open-group":
        button = next(
            (w for w in widgets if w.get_role() == Atspi.Role.PUSH_BUTTON and w.get_name() == "公共群聊"),
            None,
        )
        if button is None:
            return False
        click(button, window_id)
        return True
    if stage == "group-input":
        if "公共群聊" not in labels or "模型网关未启用" in labels:
            return False
        return fill(editor, window_id, "大家好")
    if not {"助手", "你好", "这是来自测试服务的回复", "共享 GUI 工作区"} <= labels:
        return False
    if stage == "disabled":
        has_error = any(label.startswith("网关未启用：模型网关未启用") for label in labels)
        return {"模型网关未启用", "停用后验证"} <= labels and has_error
    if "模型网关未启用" in labels:
        return False
    return fill(editor, window_id, "停用后验证")


def main():
    stage, pid, window_id = sys.argv[1:]
    deadline = time.monotonic() + 10
    context = GLib.MainContext.default()
    desktop = Atspi.get_desktop(0)
    while time.monotonic() < deadline:
        while context.pending():
            context.iteration(False)
        for app in children(desktop):
            if app.get_process_id() != int(pid):
                continue
            for window in children(app):
                if check_window(window, window_id, stage):
                    print(f"OK：FeatherBot {stage} 窗口状态符合预期")
                    return
        time.sleep(0.2)
    raise SystemExit(f"FeatherBot {stage} 窗口的消息、提示条或输入控件未达到预期")


if __name__ == "__main__":
    main()
