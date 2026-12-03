"""在独立目录和回环模型上验证 T21 两个 GTK 窗口的实际显示、焦点和请求正文。"""

import json
import os
import subprocess
import sys
import tempfile
import time
from contextlib import ExitStack
from pathlib import Path

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi, GLib

from gui_smoke import children, click, descendants, fill


def wait(description, probe):
    deadline = time.monotonic() + 20
    context = GLib.MainContext.default()
    while time.monotonic() < deadline:
        while context.pending():
            context.iteration(False)
        try:
            value = probe()
            if value:
                return value
        except GLib.Error:
            # GTK 有时正把上一页从可访问性树里移走。
            pass
        time.sleep(0.15)
    raise RuntimeError(f"等待超时：{description}")


class Window:
    def __init__(self, process, title):
        self.pid = process.pid
        self.id = subprocess.check_output([
            "timeout", "20", "xdotool", "search", "--sync", "--onlyvisible", "--name", title
        ], text=True).splitlines()[0]

    def activate(self):
        subprocess.run(["xdotool", "windowactivate", "--sync", self.id], check=True)

    def widgets(self):
        for app in children(Atspi.get_desktop(0)):
            if app.get_process_id() == self.pid:
                for window in children(app):
                    for widget in descendants(window):
                        if widget.get_state_set().contains(Atspi.StateType.SHOWING):
                            yield widget

    def widget(self, name, roles):
        return wait(name, lambda: next((w for w in self.widgets()
            if w.get_name() == name and w.get_role() in roles), None))

    def button(self, name):
        return self.widget(name, (Atspi.Role.PUSH_BUTTON, Atspi.Role.TOGGLE_BUTTON,
                                  Atspi.Role.CHECK_BOX))

    def labels(self, *expected):
        def present():
            visible = [w.get_name() for w in self.widgets() if w.get_role() == Atspi.Role.LABEL]
            return all(any(" ".join(text.split()) in " ".join(name.split()) for name in visible)
                       for text in expected)
        wait(" / ".join(expected), present)

    def editor(self):
        return wait("多行消息输入框", lambda: next((w for w in self.widgets()
            if w.get_state_set().contains(Atspi.StateType.MULTI_LINE)
            and w.get_state_set().contains(Atspi.StateType.EDITABLE)), None))

    def select(self, name):
        self.activate()
        click(self.button(name), self.id)

    def send(self, text):
        self.activate()
        assert fill(self.editor(), self.id, text)
        key("ctrl+Return")

    def screenshot(self, destination):
        self.activate()
        subprocess.run(["import", "-window", self.id, str(destination)], check=True)


def key(chord):
    subprocess.run(["xdotool", "key", "--clearmodifiers", chord], check=True)


def stop(process):
    if process.poll() is None:
        process.terminate()
        try:
            process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait()


def smoke(bin_dir, output, temp, processes):
    # 新账号的交互式 zsh 向导会拦截 cd；给测试终端一个普通的交互提示符。
    (temp / ".zshrc").write_text("PROMPT='%~ %# '\n")
    # 等待后台数据时仍轮询真实控件；页面切换关闭淡入，避免点到正在退出的页。
    gtk_config = temp / "config/gtk-4.0"
    gtk_config.mkdir(parents=True)
    (gtk_config / "settings.ini").write_text("[Settings]\ngtk-enable-animations=false\n")
    env = dict(os.environ, HOME=str(temp), ZDOTDIR=str(temp), XDG_CONFIG_HOME=str(temp / "config"),
               XDG_DATA_HOME=str(temp / "data"), XDG_CACHE_HOME=str(temp / "cache"),
               MENGOS_FEATHERBOT_CONFIG_DIR=str(temp / "config/bot"),
               MENGOS_FEATHERBOT_DATA_DIR=str(temp / "data/bot"),
               MENGOS_FEATHERBOT_SOCKET=str(temp / "socket/bot.sock"),
               PATH=str(bin_dir) + os.pathsep + os.environ["PATH"])

    def launch(*args):
        process = subprocess.Popen(args, env=env)
        processes.callback(stop, process)
        return process

    def cli(*args, answer=None):
        return subprocess.run([bin_dir / "featherbot", *args], env=env, text=True,
                              input=answer, capture_output=True, check=True).stdout

    launch("openbox")
    requests = temp / "requests.jsonl"
    launch(sys.executable, Path(__file__).with_name("featherbot-smoke.py"), "serve",
           "--requests", requests)
    term = Window(launch(bin_dir / "feather-terminal"), "^FeatherTerminal ")
    term.select("终端助手")
    term.labels("FeatherBot 服务未运行")
    term.button("启动服务")

    daemon = launch(bin_dir / "feather-botd")
    wait("botd socket", lambda: Path(env["MENGOS_FEATHERBOT_SOCKET"]).is_socket())
    term.labels("模型网关未启用")
    bot_process = launch(bin_dir / "featherbot-gui")
    bot = Window(bot_process, "^FeatherBot ")
    term.select("打开设置")
    dialog = subprocess.check_output(["timeout", "15", "xdotool", "search", "--sync",
                                      "--onlyvisible", "--name", "^模型网关设置$"], text=True).splitlines()[0]
    subprocess.run(["xdotool", "windowactivate", "--sync", dialog], check=True)
    key("alt+F4")
    cli("config", "preset", "custom")
    cli("config", "base-url", "http://127.0.0.1:8799/v1")
    cli("config", "model", "test-model")
    cli("key", "set", answer="sk-test-FAKE-0000\n")
    cli("enable", answer="y\n")

    term.select("在 FeatherBot 中打开")
    bot.labels("还没有和", "助手")
    term.activate()
    wait("发送已可用", lambda: term.button("发送").get_state_set().contains(Atspi.StateType.SENSITIVE))
    attach = term.button("附带当前目录路径")
    assert not attach.get_state_set().contains(Atspi.StateType.CHECKED)
    term.send("你好")
    reply = "这是来自测试服务的回复"
    term.labels("你好", reply, "助手", "只发送你输入的文字。终端内容不会被自动发送。")
    bot.labels("你好", reply)
    term.screenshot(output / "shot-assistant.png")

    # 完成发送后直接打字，Esc 后的 cd 只能由当前 VTE 中的 shell 执行。
    subprocess.run(["xdotool", "type", "draft"], check=True)
    wait("发送后的焦点仍在输入框", lambda: Atspi.Text.get_text(term.editor(), 0, -1) == "draft")
    key("Escape")
    subprocess.run(["xdotool", "type", "cd /etc && echo PRIVATE_TERMINAL_MARKER"], check=True)
    key("Return")
    term.labels("当前目录：/etc")

    term.select("个人资料")
    term.labels("总调用次数 1（失败 0）", "输入 token 7 · 输出 token 3", "供应商未返回 token：0 次",
                "最常用 Bot 助手", "最常用模型 test-model")
    term.screenshot(output / "shot-profile-ai.png")
    usage = cli("usage")
    assert "合计：1 次调用（失败 0 次），输入 7 tokens，输出 3 tokens" in usage, usage

    term.select("终端助手")
    attach = term.button("附带当前目录路径")
    click(attach, term.id)
    wait("目录选项勾选", lambda: attach.get_state_set().contains(Atspi.StateType.CHECKED))
    term.send("这个目录是做什么的？")
    prefixed = "（当前目录：/etc）\n这个目录是做什么的？"
    wait("含目录的第二条请求", lambda: len(requests.read_text().splitlines()) >= 2)
    second = json.loads(requests.read_text().splitlines()[1])["messages"][-1]["content"]
    assert second == prefixed, repr(second)
    bot.labels(prefixed)
    bot.send("从 FeatherBot 发回终端")
    term.labels("从 FeatherBot 发回终端")
    wait("第三次调用已完成", lambda: "合计：3 次调用" in cli("usage"))
    wait("终端已收到三次回复", lambda: sum(w.get_role() == Atspi.Role.LABEL and w.get_name() == reply
                                       for w in term.widgets()) == 3)
    payloads = [json.loads(line) for line in requests.read_text().splitlines()]
    assert [p["messages"][-1]["content"] for p in payloads] == [
        "你好", prefixed, "从 FeatherBot 发回终端"]
    assert "PRIVATE_TERMINAL_MARKER" not in requests.read_text()

    cli("group", "@助手 待清理的群聊")
    history = (cli("history"), cli("group-history"), cli("usage"))
    assert "从 FeatherBot 发回终端" in history[0] and "待清理的群聊" in history[1]
    assert "合计：4 次调用" in history[2]
    keep = [temp / "data/bot/bots.json", temp / "config/bot/config.toml",
            temp / "config/bot/secrets.toml"]
    retained = [path.read_bytes() for path in keep]

    def open_clear_all():
        bot.select("对话菜单")
        bot.widget("对话菜单", (Atspi.Role.MENU,))
        # GTK 的弹出菜单打开时聚焦第一项「清空本对话」。
        key("Down")
        key("Return")
        dialog = Window(bot_process, "^清空全部历史$")
        dialog.activate()
        dialog.labels("永久删除所有 Bot 的私聊、公共群聊和模型用量记录")
        return dialog

    dialog = open_clear_all()
    wait("默认焦点在取消", lambda: dialog.button("取消").get_state_set().contains(Atspi.StateType.FOCUSED))
    dialog.screenshot(output / "shot-clear-all.png")
    key("Return")
    wait("已取消确认框", lambda: subprocess.run(
        ["xdotool", "search", "--onlyvisible", "--name", "^清空全部历史$"], capture_output=True
    ).returncode == 1)
    assert history == (cli("history"), cli("group-history"), cli("usage"))
    bot.select("公共群聊")
    bot.labels("待清理的群聊")
    open_clear_all().select("清空全部历史")
    bot.labels("群聊暂无消息")
    term.labels("还没有和「助手」聊过")
    assert cli("history").strip() == cli("group-history").strip() == "暂无对话记录"
    assert cli("usage").strip() == "还没有调用记录。"
    assert retained == [path.read_bytes() for path in keep]
    term.select("个人资料")
    term.labels("总调用次数 0（失败 0）", "输入 token 0 · 输出 token 0")
    print("清空全部历史：默认取消保留记录，确认后两窗历史和用量归零，Bot、配置和 Key 保留", flush=True)

    term.select("密码库")
    term.labels("尚未实现（第四批：FeatherVault，基于 KeePassXC）")
    stop(daemon)
    term.select("终端助手")
    term.labels("FeatherBot 服务未运行")
    term.select("个人资料")
    term.labels("未关联（FeatherBot 服务未运行）")
    print("T21 双窗私聊、用量、焦点、目录选择与离线状态均已核对", flush=True)


if __name__ == "__main__":
    binaries, output_dir = (Path(arg).resolve() for arg in sys.argv[1:])
    with tempfile.TemporaryDirectory(prefix="mengos-assistant-") as folder, ExitStack() as stack:
        smoke(binaries, output_dir, Path(folder), stack)
