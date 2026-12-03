"""用本机 Ollama 的两个已安装模型复验 FeatherBot。用法见 docs/ACCEPTANCE.md。"""

import argparse
import json
import os
import socket
import subprocess
import tempfile
import time
from pathlib import Path
from urllib.request import urlopen


def rpc(sock_path, method, **params):
    with socket.socket(socket.AF_UNIX) as client:
        client.settimeout(10)
        client.connect(str(sock_path))
        request = {"v": 1, "id": "acceptance", "method": method, "params": params}
        client.sendall(json.dumps(request).encode() + b"\n")
        with client.makefile("rb") as stream:
            response = json.loads(stream.readline())
    if not response["ok"]:
        raise RuntimeError(f"{method} 返回错误：{response['error']['message']}")
    return response["result"]


def check_usage(summary, replies, cli_text):
    assert all(r["prompt_tokens"] > 0 and r["completion_tokens"] > 0 for r in replies), replies
    prompts = sum(r["prompt_tokens"] for r in replies)
    completions = sum(r["completion_tokens"] for r in replies)
    assert (summary["total_calls"], summary["total_failures"], summary["total_prompt_tokens"],
            summary["total_completion_tokens"]) == (len(replies), 0, prompts, completions), summary
    assert f"合计：{len(replies)} 次调用（失败 0 次），输入 {prompts} tokens，输出 {completions} tokens" in cli_text
    print(cli_text, flush=True)


def exercise(bin_dir, primary, secondary, env, sock_path):
    def cli(*args, answer=None):
        return subprocess.run([bin_dir / "featherbot", *args], env=env, check=True, text=True,
                              input=answer, stdout=subprocess.PIPE, timeout=300).stdout.strip()

    def call(method, **params):
        return rpc(sock_path, method, **params)

    initial = call("status")
    assert not initial["enabled"] and not initial["key_set"]
    assistant, = call("list_bots")["bots"]
    assert "featherbot key set" in cli("config", "preset", "deepseek")
    preset_output = cli("config", "preset", "ollama")
    assert "featherbot key set" not in preset_output, preset_output
    cli("config", "model", primary)
    enable_output = cli("enable", answer="y\n")
    print(enable_output, flush=True)
    assert "featherbot key set" not in enable_output, enable_output
    status = call("status")
    assert status["enabled"] and status["preset"] == "ollama" and not status["key_set"]
    questions = ["用一句话介绍 Debian。", "我上一句问了什么？"]
    answers = []
    for question in questions:
        answer = cli("chat", question, "--bot", assistant["name"])
        print(f"{question}\n{answer}", flush=True)
        answers.append(answer)
    conversation_id = "private-" + assistant["id"]
    history = call("get_messages", conversation_id=conversation_id)["messages"]
    assert [m["role"] for m in history] == ["user", "assistant", "user", "assistant"]
    assert [m["content"] for m in history[::2]] == questions
    replies = history[1::2]
    assert all(m["content"].strip() and m["content"] in output and m["model"] == primary
               for m, output in zip(replies, answers))
    remembered = "debian" in replies[1]["content"].casefold()
    check_usage(call("get_usage_summary"), replies, cli("usage"))

    translator = call("create_bot", name="翻译官", persona="把用户的话翻译成英文，只输出译文。",
                      model_override=secondary)["bot"]
    expected = [assistant["name"], translator["name"]]
    print(cli("group", "大家好，请用一句话问好。"), flush=True)
    page = call("get_group_events")["events"]
    assert [e["role"] for e in page] == ["user", "assistant", "assistant"], page
    assert [e["speaker"] for e in page[1:]] == expected
    assert [e["model"] for e in page[1:]] == [primary, secondary]
    print(cli("group", "@翻译官 我喜欢 Linux。"), flush=True)
    later = call("get_group_events", after_id=page[-1]["id"])["events"]
    assert [e["role"] for e in later] == ["user", "assistant"], later
    assert (later[1]["speaker"], later[1]["model"]) == (translator["name"], secondary)
    assert all(e["content"].strip() for e in [*page[1:], later[1]])
    assert call("get_messages", conversation_id=conversation_id)["messages"] == history
    check_usage(call("get_usage_summary"), [*replies, *page[1:], later[1]], cli("usage"))
    if not remembered:
        raise RuntimeError("第二轮真实回复没有提到 Debian，请复核模型输出与任务卡 T18 A7。")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("bin_dir", type=Path, help="包含 featherbot 和 feather-botd 的目录")
    parser.add_argument("primary", help="ollama list 中助手的完整模型名")
    parser.add_argument("secondary", help="翻译官使用的另一个完整模型名")
    args = parser.parse_args()
    with urlopen("http://127.0.0.1:11434/api/version", timeout=5) as response:
        print("Ollama", json.load(response)["version"], flush=True)
    with urlopen("http://127.0.0.1:11434/api/tags", timeout=5) as response:
        installed = {m["name"]: m for m in json.load(response)["models"]}
    names = [args.primary, args.secondary]
    if names[0] == names[1] or any(name not in installed for name in names):
        parser.error("请从 ollama list 中选择两个不同的已安装模型。")
    for name in names:
        print(name, installed[name]["digest"], flush=True)

    scratch = Path(__file__).resolve().parents[1] / "tmp"
    scratch.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=scratch, prefix="ollama-test-") as test_dir:
        root = Path(test_dir)
        sock_path = root / "bot.sock"
        env = {**os.environ, "MENGOS_FEATHERBOT_CONFIG_DIR": str(root / "config"),
               "MENGOS_FEATHERBOT_DATA_DIR": str(root / "data"), "MENGOS_FEATHERBOT_SOCKET": str(sock_path)}
        bin_dir = args.bin_dir.resolve()
        with subprocess.Popen([bin_dir / "feather-botd"], env=env) as daemon:
            try:
                deadline = time.monotonic() + 10
                while not sock_path.is_socket():
                    if daemon.poll() is not None or time.monotonic() >= deadline:
                        raise RuntimeError("测试用 feather-botd 未启动")
                    time.sleep(0.05)
                exercise(bin_dir, args.primary, args.secondary, env, sock_path)
            finally:
                if daemon.poll() is None:
                    daemon.terminate()
                    try:
                        daemon.wait(timeout=5)
                    except subprocess.TimeoutExpired:
                        daemon.kill()


if __name__ == "__main__":
    main()
