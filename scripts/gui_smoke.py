"""GTK 冒烟共用的 AT-SPI 控件遍历和 X11 输入。"""

import subprocess

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi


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
    x = box.x + (min(10, box.width // 2) if widget.get_role() == Atspi.Role.CHECK_BOX else box.width // 2)
    y = box.y + box.height // 2
    subprocess.run(
        ["xdotool", "mousemove", "--window", window_id, str(x), str(y), "click", "1"],
        check=True,
    )


def fill(editor, window_id, text):
    click(editor, window_id)
    editor.set_text_contents(text)
    return Atspi.Text.get_text(editor, 0, -1) == text
