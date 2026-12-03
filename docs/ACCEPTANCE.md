# MengOS 集中验收 · T3–T21

本单以 2026-12-02 的主线 `d51b800` 为起点。最近一次程序变更为 `a1719d2`，两者之间只改了文档。T1、T2 已有用户验收记录。本次集中回填从 T3 开始。[进度表](STATUS.md) · [任务卡全文](TASKBOOK.md)

## 真实 Ollama 模型验收

2026-12-03 在 Debian 13 amd64 云端测试账号中，用 dev.75 构建的两个 `0.0.1+75` 包连接本机 Ollama 0.6.8。推理由 CPU 执行，使用注册表中的 Qwen2.5 权重，整个测试账号未设置 Key。[dev.75 双包](https://github.com/zemeng5208/MengOS/actions/runs/47124370017/artifacts/15732481116) · [Ollama 发布版本](https://github.com/ollama/ollama/releases/tag/v0.6.8)

- dev.75 切换并启用 Ollama 时提示设置 Key，实际无 Key 也收到了模型回复。修复后根据预设的 Key 要求和账号当前状态显示提示。
- 群聊中，第二个 Bot 将本轮第一个 Bot 的发言收到为末尾的 `assistant` 消息。Qwen2.5 模板将其作为待续写的回答。固定模型、种子和输入文字直接对照时，旧角色得到空串，改用 `user` 表示其他成员的输入后，模型给出了新的英文回复。修复保留每条发言的署名、顺序和最近 20 条上限。
- 修复的开发构建上，`qwen2.5:1.5b` 和 `qwen2.5:0.5b` 完成两次私聊、两次广播回复、一次指定回复。5 次模型调用的用量为输入 268、输出 58 token，与 CLI 一致。1.5B 模型在「我上一句问了什么？」这次没有答出 Debian，T18 A7 的语义结果按模型单列。

用包含修复的包复验时，先在本机启动 Ollama，准备两个不同的模型，再在仓库根目录运行下面的命令。脚本从 `ollama list` 对应的本机服务核对两个模型标签与摘要，自行创建一次性 FeatherBot 账号。结束后清理测试账号，原账号的配置和记录保留。生成文字、token 数及耗时会随模型与采样变化。[复验脚本](../scripts/check-ollama-models.py)

```sh
ollama list
python3 scripts/check-ollama-models.py /usr/bin qwen2.5:3b qwen2.5:0.5b
```

## 已有证据

| 范围 | 核验结果 | 可复核的证据 |
|---|---|---|
| Rust 工作区 | `a1719d2` 上 129 项测试通过，涵盖终端、网关、后台服务和 GUI 展示逻辑。Clippy、格式、GUI 与 CLI 冒烟、deb 发布通过。 | [Rust #74](https://github.com/zemeng5208/MengOS/actions/runs/46882964160) |
| 已发布的 FeatherBot | 在 Debian 13 amd64 解包 `featherbot_0.0.1+74_amd64.deb`，SHA256 为 `f9e0e35310b0e9296edb1741717a8524a306a0c6b9efe33535d6fa788c175e99`。以独立目录启动包内 CLI 和 daemon，11 项检查通过。回环服务记录到停用和缺 Key 时均为零请求。两轮上下文正确，缺 usage 时提示「供应商未返回」，429 错误中测试 Key 已脱敏。5 次尝试含 3 次失败，输入 11、输出 4 tokens。单独清空私聊后用量保留。 | [版本化 deb](https://github.com/zemeng5208/MengOS/releases/download/dev-latest/featherbot_0.0.1%2B74_amd64.deb) · [同类 CI 场景](https://github.com/zemeng5208/MengOS/actions/runs/46882964160/job/143466576817) |
| GUI 基线 | 已查看主线截图。私聊两侧分别有「你好」和测试服务回复，显示输入 7、输出 3。等待时发送变灰，右栏显示第四批占位。停用截图是重新启动窗口后取得的。 | [GUI 截图包](https://github.com/zemeng5208/MengOS/actions/runs/46882964160/artifacts/15605280019) |
| ISO 与包清单 | 主线 dev.67 ISO 构建成功，包清单包含 `feather-terminal` 和 `featherbot`，都是 `0.0.1+67`。ISO 和更新源使用各自的运行号。 | [ISO #67](https://github.com/zemeng5208/MengOS/actions/runs/46882963980) · [快照的软件包检查](https://github.com/zemeng5208/MengOS/actions/runs/46885934136) |

### P0 补充验证

PR #21 的候选双包为 `0.0.1+69`，主线更新源基线为 `0.0.1+74`。在 Debian 13 的隔离 APT 状态中用真实包模拟安装，从 +74 选择候选包时显示两项降级，回到 +74 时显示两项升级，两次都是零移除。离线验证也确认候选包的 systemd 用户服务已注册，两个桌面启动器指向可执行程序。VMware 中的实际更新、重新登录自启和真实模型对话仍需按下表回填。[候选双包](https://github.com/zemeng5208/MengOS/actions/runs/46916960154/artifacts/15623524574)

## 选择验收版本

- **复查发布基线**：现有 MengOS 可以更新 deb。首次安装、BIOS/UEFI、安装器和新用户桌面图标使用 V1–V3 的 ISO。记录实际包版本和 ISO 文件名。`dev-latest` 会随主线构建更新。
- **验证本次修复**：从 [PR #21 的构建](https://github.com/zemeng5208/MengOS/actions/runs/46916960154) 下载较小的 `mengos-deb`。解压到空目录并传入测试虚拟机，在该目录运行 `sudo apt install ./feather-terminal*.deb ./featherbot*.deb`，关闭旧窗口并运行 `systemctl --user restart feather-botd`。记录 `dpkg-query -W feather-terminal featherbot` 的输出，用这组包复核 T19 A6。此步应在 A0 更新之后，否则更新脚本会把候选包换回主线版本。
- **本次回归**：保持同一个 FeatherBot 窗口打开，从 CLI 停用网关，再在窗口发送。黄色网关条、红色失败原因和恢复可用的输入区都应出现，历史中应当保留用户这句话。损坏 Key 文件的自动回归使用仓库约定的测试值，核对备份提示和调试输出均无文件原文。

## T3–T16 集中验收

T3–T6、T9–T16 的下列 VMware 项目均待用户回填。旧版 dev.14 上曾反馈过壁纸、粘贴和安装密码问题，已合并修复，下面用同一张 dev.67 镜像复查。T7/T8 的任务卡只要求查看 CI，仓库已记录 T7 核心库 7 项测试通过、T8 release 编译并上传二进制。T8 的桌面操作与 T9 一起测。[T7 构建](https://github.com/zemeng5208/MengOS/actions/runs/44108051242) · [T8 构建](https://github.com/zemeng5208/MengOS/actions/runs/44213101804) · [原任务卡](TASKBOOK.md)

从零验整套系统只需下载一次 `mengos-iso`，解压后在 Windows PowerShell 运行 `Get-FileHash .\MengOS-0.0.1-dev.67-amd64.iso -Algorithm SHA256`。应得 `4b08c99ccca67e7bbd94eb422ff065685859718360a20228d7dac359bf0f331e`。已有 MengOS 的用户可直接从 V4 的更新步骤开始，另记 V1–V3 的状态。[dev.67 产物](https://github.com/zemeng5208/MengOS/actions/runs/46882963980)

| 编号与任务卡 | 在 VMware 里操作 | 通过条件与失败证据 |
|---|---|---|
| V1 启动与外观（T3、T6、T10、T16 A4） | 新建空白虚拟机，4 核、6 GB 内存、60 GB 新虚拟盘、NAT。先用 BIOS 从 ISO 启动一次，再关机切到 UEFI、关闭安全引导，从同一 ISO 启动。在 Live 桌面打开 FeatherTerminal，依次查看六个侧栏页。打开菜单、调整 VMware 窗口大小，用 Thunar 将一个新建的测试文件移入回收站再恢复。 | 两种固件都能自动进入 Xfce，分辨率跟随宿主窗口。Live 终端的四页有实际内容，终端助手与密码库是占位页。可见渐变壁纸、单顶部面板、网络/音量/输入法/时钟、主文件夹/文件系统/回收站，窗口有阴影，回收站能恢复测试文件。记录固件、卡住的位置或桌面截图。 |
| V2 中文与桌面集成（T4、T9、T10） | 在 Mousepad 和 FeatherTerminal 各按一次 `Ctrl+空格` 输入 `nihao`。在宿主机复制测试文字，到 Mousepad 和终端右键粘贴。用 Firefox 打开 Debian 网站并播放一段有声内容。在 Live 终端看 `echo $SHELL`，输入 `gi` 后按 Tab。 | 能选择「你好」，网页中文可读，音量可调、有声音，Tab 可补全命令。分别记下两处粘贴结果与 Live shell 原文。粘贴失败时记录 VMware「客户机隔离 → 启用复制粘贴」的状态。 |
| V3 安装与断开光驱重启（T5、T10） | 在 V1 的新虚拟盘上双击「安装 MengOS」，选择中文、上海、抹除该空盘，检查默认文件系统，设置一个非空测试密码，关闭自动登录。装好关机，断开虚拟光驱，再开机登录。运行 `findmnt -no FSTYPE /`、`echo $SHELL`、`systemctl --failed`、`sudo apt update`。 | 安装完成，LightDM 接受设置的密码，进入中文桌面。根分区为 `btrfs`、shell 为 `/usr/bin/zsh`、失败单元为 0、软件源能更新。保存命令输出。安装中断时记下页面和 Calamares 的 `session.log` 错误行。 |
| V4 终端、更新与快照（T8–T10） | 从桌面启动 FeatherTerminal。依次运行 `echo hello`、`python3 -c 'print(42)'`、`btop` 后按 q、`sleep 30` 后按 Ctrl+C。选中文字用 `Ctrl+Shift+C` 复制到 Mousepad，检查终端右键菜单。最后一个标签运行 `exit`，确认窗口关闭。重新打开，再运行 `mengos-update-terminal`，关闭并重开窗口。关机保存 VMware 快照 `T10-clean`。 | 回显 hello、42，交互和中断有效。右键有复制、粘贴、全选、清屏。记录更新输出中的版本，新窗口标题显示相同版本。 |
| V5 标签、搜索与侧栏（T11、T12） | `Ctrl+Shift+T` 三次，在其中一页 `cd /etc`，用 `Ctrl+PageUp/PageDown` 切换，输入 `exit` 关闭一页。在 `ls /usr/bin` 输出中用 `Ctrl+Shift+F` 搜索 python，再搜不存在的词并按 Esc。点击侧栏六枚图标，拖宽，用 `Ctrl+Shift+B` 隐藏侧栏并重开窗口。确认仍然隐藏，再按一次显示，检查宽度后继续 V6。 | 四个标签相互独立，标题和侧栏目录在 1–2 秒内更新，搜索能定位和提示未找到，Esc 或点击页签图标后可继续输入。宽度和开关状态保留。文件更改、网络、文件树、个人资料有内容，终端助手和密码库仍显示占位。失败时记录按键顺序和截图。 |
| V6 文件与 Git（T13、T14） | 文件树中浏览 `/etc/apt` 的文本、`/usr/bin/ls` 和 `/usr/share/backgrounds` 的图片。用下方命令新建独立目录和测试仓库，按每行后的结果看「文件更改」。在文件树右键测试 HTML，依次试浏览器打开、复制路径、文件管理器定位。 | 文件夹在前，能预览文本和图片，二进制有说明。Firefox 显示 OK，复制得到完整路径，Thunar 定位成功。文件更改页随目录刷新，约 3 秒显示新状态。对照 `git diff` 与 `git diff --cached` 的内容及增删颜色。失败时记录命令输出和对应页截图。 |
| V7 当前标签的网络连接（T15） | 空闲标签打开网络页。标签一运行 `python3 -m http.server 8765 --bind 127.0.0.1`。标签二运行下方本机客户端，趁连接保持时切换两页，在第三个标签用 `ss -tnp` 对照。客户端结束后在标签一按 Ctrl+C。 | 空闲时为「暂无网络连接」。标签一显示 8765 的 LISTEN。标签二仅显示客户端到 127.0.0.1:8765 的 ESTABLISHED，行归属当前标签的进程。结束后约 2 秒消失。失败时记录页签、截图和 ss 输出。 |
| V8 个人资料（T16） | 对照 `id`、`uname -r`、`uptime -p` 与 `/etc/os-release`。在测试账号里多次运行 `ls`、`git status`、`echo demo-argument`，关闭再重新打开终端查看 Top 10。 | 用户、内核、开机时长和系统版本与本机相符。榜上只显示命令名，参数 demo-argument 不出现。本版本的 AI 使用统计显示「未关联」。记录有差异的字段。 |

V6 在测试虚拟机的终端逐行执行。第一步应显示「当前目录不是 Git 仓库」，初次提交后列表为空。改写 a.txt 后应显示红色 `-old` 和绿色 `+new`，创建 HTML 后多一个未跟踪文件，最后 a.txt 移入「已暂存」。所有写入都在新建的临时目录内。

```sh
cd "$(mktemp -d)"
git init -q
echo old > a.txt
git add a.txt
git -c user.name=test -c user.email=test@example.invalid commit -qm init
echo new > a.txt
echo '<h1>OK</h1>' > page.html
git add a.txt
```

V7 的客户端保持连接 30 秒，两端都运行在虚拟机内。

```sh
python3 -c "import socket,time; s=socket.create_connection(('127.0.0.1',8765)); time.sleep(30)"
```

## T17–T19　FeatherBot 集中验收

T17 是模型接口库。原卡的验收证据在 CI 的 `check` 日志，包括 17 个网关集成测试和依赖树中没有 `openssl-sys`。这组测试使用回环测试服务。T18、T19 的以下步骤在 VMware 中验证，使用新测试账号，避免让已有对话进入测试上下文。未配置真实服务时，可先完成第一组，其余适用项记「待验」。

### 第一组　安装、默认状态、界面与 Bot 管理

| 原卡编号 | 在 MengOS 中操作 | 通过时看到 |
|---|---|---|
| T18/T19 A0 | 已有 `mengos-update` 就直接运行。旧版先运行 `mengos-update-terminal`。两条命令都缺少时，从 [dev-latest](https://github.com/zemeng5208/MengOS/releases/tag/dev-latest) 下载 `feather-terminal_latest_amd64.deb`，在下载目录执行 `sudo apt install ./feather-terminal_latest_amd64.deb`，再运行 `mengos-update`。 | `dpkg-query -W feather-terminal featherbot` 列出两个包及版本。`command -v featherbot-gui` 返回程序路径。记下两个版本，关闭旧窗口。 |
| T18 A1、A2、A11 | 在测试账号执行 `systemctl --user start feather-botd`、`featherbot status`、`featherbot chat "你好"`。注销，重新登录同一账号，直接运行 `featherbot status`。 | 首次为「运行中」、DeepSeek、「未启用」「未设置」。聊天返回网关未启用提示。重新登录后服务自动运行。默认值仅针对新账号。 |
| T19 A1、A6、A8 | 从菜单搜索 FeatherBot 并打开。新装 ISO 也可测桌面图标。看三栏、点「右栏」收起再展开。点黄色条上的「设置」，查看预设、地址、模型、超时和 Key 状态，关闭后发送「测试」。 | 左栏有「助手」和灰色公共群聊，中间有私聊，右栏写「共享 GUI 工作区」「尚未实现（第四批）」。顶部有「模型网关未启用」，发送后出现红色错误。接着用第二组的 A6 验证已启用窗口中的状态变化。老账号通过 deb 升级后从菜单启动即可。 |
| T19 A3–A5 | 点「+ 新建 Bot」，创建「验收翻译官」，persona 填「把用户的话翻译成英文，只输出译文」。用名称旁菜单复制、将副本改名「验收翻译官2」、停用再启用，最后只删除这个副本。运行 `featherbot bots`。 | 名称和紫/灰状态点随操作改变。删除前有确认并说明会删除该 Bot 的私聊。CLI 列表与窗口一致，原 Bot 保留。 |

### 第二组　真实模型、上下文和用量

| 原卡编号 | 在测试账号中操作 | 通过时看到 |
|---|---|---|
| T18 A3–A5、A10 | 云端测试可选 `featherbot config preset deepseek` 或 `featherbot config preset dashscope`，通过 `featherbot key set` 隐藏输入。共享文件导入方式见下。运行 `stat -c '%a' ~/.config/mengos/featherbot/secrets.toml`。如虚拟机内已有 Ollama，可用 `featherbot config preset ollama` 并用 `featherbot config model 模型名` 指定实际已安装模型，免 Key。检查 `featherbot status` 后运行 `featherbot enable`，目的主机正确且愿意向它发送测试消息时输入 `y`。 | 导入或输入 Key 只显示长度，文件权限为 `600`。启用前提示与所选服务一致的主机。Ollama 路径将云 Key 项记为「不适用」。 |
| T18 A6–A8、T19 A1 | 先看 `featherbot usage`，再执行 `featherbot chat "用一句话介绍 Debian"` 和 `featherbot chat "我上一句问了什么？"`。再看 `featherbot usage`、`featherbot history`，重新打开 FeatherBot，选择「助手」。 | 两次真实回复，第二次能提到 Debian。CLI 给出耗时、供应商返回的 token 数或「供应商未返回」。成功调用比之前多两次，有 token 时输入、输出增量分别对应两次回复之和。此前未启用的发送也可能计入失败次数。窗口与 CLI 显示同一段对话。 |
| T19 A2、A3 | 给「助手」发送「今天适合学什么编程语言？」。再选「验收翻译官」，用 Ctrl+Enter 发送「我喜欢 Linux」。 | 请求期间显示「正在等待模型回复…」，输入框和发送按钮暂时禁用。完成后恢复。用户气泡靠右、回复靠左，带时间、用量说明和耗时。翻译 Bot 给出英文译文。 |
| T19 A6、A7、A9 | 保持窗口打开，另开终端执行 `featherbot disable`，回到窗口发送测试消息。点「设置」重新启用，核对确认框的主机，发一条测试消息。仅在「验收翻译官」的私聊标题菜单选择「清空本对话」并确认，再查 `featherbot history --bot 验收翻译官` 和 `featherbot history --bot 助手`。 | 同一窗口出现黄色状态条及红色错误。重新启用后收到真实回复。清空后测试 Bot 私聊为空，助手的记录仍在。 |

**共享文件导入（T18 A3）**　在 Windows 侧仅把本次用于导入的 `key.txt` 放入 VMware 共享目录。在虚拟机运行 `mengos-mount-shared`，再运行 `featherbot key import "$HOME/共享/共享名/key.txt"`，把「共享名」换为实际名称。看到「已保存（长度 N）」后，移除 Windows 侧的临时文件。

**仅在本机核对保密性（T18 A9）**　云端 Key 测试完成后，打开虚拟机内的 `bash`，逐行执行。前 8 位在隐藏提示中输入，匹配时只列出文件名。最后的退出码 `1` 表示无匹配，`0` 表示命中，`2` 表示读取失败。反馈只写结果及脱敏后的文件名。

```bash
read -rsp '输入 Key 前 8 位：' prefix
echo
if [ "${#prefix}" -eq 8 ]; then
    printf '%s\n' "$prefix" | grep -rFlf - -- ~/.local/share/mengos ~/.cache
    echo "grep 退出码 $?"
else
    echo '未检查：需要恰好 8 个字符'
fi
unset prefix
```

## 回填与开发顺序

用一行记录一次实际结果，例如 `T19 A6 · ISO dev.67 / deb <实际版本> · 通过／失败／待测 · 现象或截图`。V1–V8、VMware 共享文件夹与登录自启、T18 真实供应商对话、T19 真实模型交互目前均待用户实测。失败时附操作编号、包版本、实际现象和相应的非敏感输出。截图可裁到当前控件。

| 优先级 | 下一项 | 完成条件 |
|---|---|---|
| P0 | 复核当前交付并签收 | 按上表区分发布基线和候选包。旧系统升级后核对两个包。完成 T18 A6–A8 的两轮真实对话、T19 A6 的同窗停用和 A7 的重新启用。补记 VMware 阻塞项，优先处理失败编号。 |
| P1 | T20 公共群聊与按 Bot 选模型 | 在固定群聊 `group-public` 中，普通消息按顺序得到启用 Bot 的回复，@ 只唤起指定对象。一方出错后下一方继续，群聊与私聊上下文隔离。用双模型冒烟、至少 8 项测试及 `shot-group.png` 验收。 |
| P1，接 T20 | T21 终端助手与 AI 统计 | 终端侧栏和 FeatherBot 显示同一私聊。当前目录由用户选择附加，默认关闭。统计与 `featherbot usage` 一致，缺失 token 可辨。用至少 6 项测试和两张侧栏截图验收。 |
| P2，接 T21 | T22 第三批收尾 | 同步 README、中文手册、进度与决策。用一张新 ISO 核对 SHA256、包清单、首次登录的两个图标、默认禁用和真实对话。 |
| P2，接 T22 | T23 视觉可行性报告 | 在 Xfce / xfwm4 / VMware 条件下逐项评估至少 12 个设计元素，标出冲突、许可证、成本和待决定项，提交报告供用户选择。第四批再排 FeatherVault（KeePassXC）和共享 GUI 工作区。 |

T20 开发分支已用 Rust 1.100.0 补齐五个 workspace crate 的依赖锁。CI 使用 `cargo test --workspace --locked`，并检查构建后锁文件无变更。[工作区](../rust/Cargo.toml) · [依赖锁文件](../rust/Cargo.lock)

T20 候选提交 `8867865` 的 146 项 Rust 测试通过。已核对 `shot-group.png`，A机器人、B机器人依次回复，并各自显示响应中的模型名。CLI 单独 @B 时只输出 B 的回复。验证 T20 可从构建下载 `mengos-deb`，在空目录解压并运行 `sudo apt install ./feather-terminal*.deb ./featherbot*.deb`。两包均为 `0.0.1+70`，随后重启用户服务及窗口。VMware 和真实模型结果按任务卡 T20 A0–A6 回填。[Rust 和冒烟](https://github.com/zemeng5208/MengOS/actions/runs/46924380052) · [候选双包](https://github.com/zemeng5208/MengOS/actions/runs/46924379344/artifacts/15629467989)

## T21 终端助手与个人资料

候选分支为 `task/T21-assistant`。云端构建页的 `mengos-deb` 内有两个 amd64 包。解压到空目录，在 VMware 中运行下列命令，然后关闭旧窗口并重新打开 FeatherTerminal 和 FeatherBot。[PR #23 与检查](https://github.com/zemeng5208/MengOS/pull/23/checks)

```sh
sudo apt install ./feather-terminal*.deb ./featherbot*.deb
systemctl --user restart feather-botd
dpkg-query -W feather-terminal featherbot
```

| 任务卡 | 在 VMware 中验证 | 预期结果 |
|---|---|---|
| A1–A2 | 两个窗口都选「助手」，在终端第 4 页发送一条真实模型问题，再从独立窗口回一条。 | 两边自动出现同一私聊。发送后可以直接在助手输入框继续打字。 |
| A3–A4 | 先按 Esc，在 shell 运行 `cd /etc`。打开「附带当前目录路径」，从助手页发送「这个目录是做什么的？」。 | Esc 后输入进入 shell。启用目录选项后，私聊正文第一行为「（当前目录：/etc）」。 |
| A5 | 停止 `feather-botd` 用户服务，点助手页的「启动服务」。 | 页面显示服务状态与启动结果，恢复后可继续对话。 |
| A6–A7 | 点第 5 页，和 `featherbot usage` 核对总次数、失败数及 token。再点第 6 页。 | 资料页列出整体平均耗时、最常用 Bot 和模型，供应商缺失的 token 单列。密码库页写明第四批使用 KeePassXC。 |

云端冒烟使用回环测试模型和两个同时打开的 GTK 窗口，保存 `shot-assistant.png` 和 `shot-profile-ai.png`。实机回填请记录两个包版本、任务编号和实际现象。
