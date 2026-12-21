"""FeatherBot CI 的回环模型服务和公共群聊测试用 Bot。"""

import argparse
import json
import socket
import time
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path


def serve(options):
    replies = {
        "test-model": ("test-model", "这是来自测试服务的回复"),
        "fake-a": ("fake-a-served", "我是A"),
        "fake-b": ("fake-b-served", "我是B"),
    }

    class Handler(BaseHTTPRequestHandler):
        def do_POST(self):
            body = self.rfile.read(int(self.headers["Content-Length"]))
            if options.requests:
                with options.requests.open("ab") as log:
                    log.write(body + b"\n")
            model = json.loads(body)["model"]
            if model not in replies:
                self.send_error(400, "Unknown test model")
                return
            if model == "test-model":
                time.sleep(options.private_delay)
            if model == "fake-b" and options.second_reply_gate:
                # 等 GUI 先看到 A，再让 B 回答，用来发现“整轮完成才显示”的回归。
                deadline = time.monotonic() + 20
                while not options.second_reply_gate.exists():
                    if time.monotonic() >= deadline:
                        self.send_error(504, "GUI never observed the first reply")
                        return
                    time.sleep(0.1)
            served_model, reply = replies[model]
            out = json.dumps({
                "model": served_model,
                "choices": [{"message": {"role": "assistant", "content": reply}}],
                "usage": {"prompt_tokens": 7, "completion_tokens": 3},
            }).encode()
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(out)))
            self.end_headers()
            self.wfile.write(out)

    HTTPServer(("127.0.0.1", 8799), Handler).serve_forever()


def setup_group(socket_path):
    def request(method, **params):
        with socket.socket(socket.AF_UNIX) as client:
            client.settimeout(5)
            client.connect(socket_path)
            payload = {"v": 1, "id": "ci", "method": method, "params": params}
            client.sendall(json.dumps(payload).encode() + b"\n")
            with client.makefile("rb") as stream:
                response = json.loads(stream.readline())
        if not response["ok"]:
            raise RuntimeError(f"{method}: {response['error']}")
        return response["result"]

    assistant, = request("list_bots")["bots"]
    request("update_bot", id=assistant["id"], enabled=False)
    for name, model in (("A机器人", "fake-a"), ("B机器人", "fake-b")):
        request("create_bot", name=name, persona=f"你是{name}。", model_override=model)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    server = commands.add_parser("serve")
    server.add_argument("--private-delay", type=float, default=0)
    server.add_argument("--second-reply-gate", type=Path)
    server.add_argument("--requests", type=Path)
    commands.add_parser("setup-group").add_argument("socket")
    options = parser.parse_args()
    if options.command == "serve":
        serve(options)
    else:
        setup_group(options.socket)
