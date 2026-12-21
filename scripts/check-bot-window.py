"""T19 A6：在同一 FeatherBot 窗口定位输入框，并核对发送前后的可见状态。"""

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


def check_window(window, window_id, disabled):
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
    expected_labels = {"助手", "你好", "这是来自测试服务的回复", "共享 GUI 工作区"}
    if not controls_ready or not expected_labels <= labels:
        return False
    if disabled:
        has_error = any(label.startswith("网关未启用：模型网关未启用") for label in labels)
        return {"模型网关未启用", "停用后验证"} <= labels and has_error
    if "模型网关未启用" in labels:
        return False
    # 发送中 GTK 曾禁用输入框；用窗口内的实际位置把焦点还给它。
    box = editor.get_extents(Atspi.CoordType.WINDOW)
    x, y = box.x + box.width // 2, box.y + box.height // 2
    subprocess.run(
        ["xdotool", "mousemove", "--window", window_id, str(x), str(y), "click", "1"],
        check=True,
    )
    # 用 GTK 的可编辑文本接口填入第二条消息，确认文字就绪再让 CI 按 Ctrl+Enter。
    editor.set_text_contents("停用后验证")
    return Atspi.Text.get_text(editor, 0, -1) == "停用后验证"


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
                if check_window(window, window_id, stage == "disabled"):
                    print(f"OK：FeatherBot {stage} 窗口状态符合预期")
                    return
        time.sleep(0.2)
    raise SystemExit(f"FeatherBot {stage} 窗口的消息、提示条或输入控件未达到预期")


if __name__ == "__main__":
    main()
