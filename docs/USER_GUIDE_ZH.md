# MengOS 用户手册（中文）

本手册适用于第三批候选镜像。文件、进程和命令统计在虚拟机内读取。FeatherBot 的模型网关默认停用。启用后，聊天内容会发往你选定的模型服务。初次配置可从第 9 节开始。[FeatherBot](#9-featherbot)

## 0. 先认识窗口

打开 FeatherTerminal 后，窗口分成三块：

- **左边**：终端本体，可以开多个标签页（`Ctrl+Shift+T` 新建，`Ctrl+Shift+W` 关闭）。
- **右边**：侧栏，共 6 个页面。
- **左下角一排图标**：点一下切换侧栏页面；按 `Ctrl+Shift+B` 可以把整个侧栏收起来。

侧栏顶部永远显示两行：页面名字，和「当前目录」——它跟着**当前标签页**里的 shell 走，
你在终端里 `cd` 到哪，它就显示到哪。

## 1. 文件更改（第 1 个图标，铅笔）

**用途**：看当前目录所在 Git 仓库里「改了哪些文件」，以及每个文件具体改了哪几行。

**怎么用**

1. 在终端里 `cd` 到某个 Git 仓库（例如 `cd ~/我的项目`）。
2. 点侧栏第 1 个图标。
3. 上面列出所有有更改的文件，每行前面的两个字母就是 `git status --short` 的状态码
   （`M` 改过、`A` 新加进暂存区、`D` 删了、`??` 还没被 Git 跟踪……）。
4. 点某个文件，下面显示它的 diff：
   - 绿底 `+` 开头 = 新增的行
   - 红底 `-` 开头 = 删除的行
   - 蓝灰加粗 `@@` = 这一段改动的位置
   - 灰色 = Git 自己的信息行（`diff --git`、`index`、`---`、`+++` 等）
5. 顶部「刷新」按钮可以立刻重读；页面显示着的时候每 3 秒也会自动刷新文件列表。

**数据来源**：真的调用 `git status --porcelain=v1` 和 `git diff`（不是自己比文件内容）。
所以显示的内容和你自己在终端里敲 `git diff` 看到的一致。

**注意**

- 当前目录不是 Git 仓库时，页面会写「当前目录不是 Git 仓库，无法显示文件更改」。
- 没装 git 时会写「未安装 git」。
- diff 超过 5000 行只显示前 5000 行，并提示「已截断」。
- 未跟踪的新文件会显示「新文件（未跟踪）」和它的内容（最多 200KB），按全部新增行显示。

## 2. 网络连接（第 2 个图标，网络）

**用途**：看**当前这个标签页里运行的程序**开了哪些网络连接。

**怎么用**

1. 在终端里跑一个联网程序，例如 `python3 -m http.server 8000`。
2. 点第 2 个图标，2 秒内就能看到：
   - 「监听中的端口」分组里出现 `python3(1234) TCP 监听 0.0.0.0:8000 LISTEN`
   - 有程序连上来时，「连接」分组里出现 `... ESTABLISHED`
3. 换到另一个标签页，页面会立刻按那个标签的程序重新统计。

**数据来源**：全部从 `/proc` 读——先用 `/proc/<pid>/stat` 的父进程号找出当前 shell 的整棵
进程树，再读每个进程 `/proc/<pid>/fd/` 里的 `socket:[编号]`，最后到
`/proc/net/tcp`、`tcp6`、`udp`、`udp6` 里按编号匹配。

**注意**

- 只能看到**你自己的**进程；别人的进程读不到，会直接跳过。不需要 root，也不用 sudo。
- 底部那行说明很重要：「数据来源：本机连接表（/proc/net）。仅表示本机存在该连接，
  不代表对方已收到数据。」
- 页面不可见时不会刷新（省电）；切回来会立刻刷新。

## 3. 文件树（第 3 个图标，文件夹）

**用途**：用鼠标浏览当前目录，不用敲 `ls`。

**怎么用**

1. 点第 3 个图标，列出当前目录里的东西。
2. 点文件夹左边的三角展开，点文件在下面看内容预览（最多显示 32MB）。
3. 顶部「显示隐藏文件」开关控制要不要显示 `.` 开头的文件；「刷新」立刻重读。

**数据来源**：直接读文件系统（Rust 的 `read_dir`），不经过任何缓存或索引。

## 4. 终端助手（第 4 个图标，灯泡）

1. 选择一个已启用的 Bot。点「在 FeatherBot 中打开」可在独立窗口查看同一私聊。两边都开着时，从任意一边发送的消息和收到的回复都会出现在另一边。
2. 在多行输入框里打字，点「发送」或按 `Ctrl+Enter`。发送后可以继续在这里打字。按 `Esc` 把焦点交回左侧终端。
3. 「附带当前目录路径」默认关闭。需要解释当前目录时，勾选它再发一条消息。例如在终端 `cd /etc` 后发问，正文第一行会是 `（当前目录：/etc）`。页面底部提示「只发送你输入的文字。终端内容不会被自动发送。」

看到「FeatherBot 服务未运行」时，点「启动服务」，页面会显示启动结果。「模型网关未启用」时点「打开设置」配置服务商。「没有可用的 Bot」时，打开 FeatherBot，在 Bot 菜单中启用一个，或新建一个。[配置与私聊](#9-featherbot)

## 5. 个人资料（第 5 个图标，人像）

**用途**：看这台机器和这个账号的基本情况，以及你最常用哪些命令。

**怎么用**：点第 5 个图标，「刷新」按钮可以重读一遍。

**显示内容与数据来源**

| 显示项 | 来源 |
|---|---|
| 用户名、UID、所属组 | `/proc/self/status` + `/etc/passwd` + `/etc/group` |
| 主机名 | `/proc/sys/kernel/hostname` |
| 系统版本 | `/etc/os-release` 的 `PRETTY_NAME` |
| 内核版本 | `/proc/sys/kernel/osrelease`（等于 `uname -r`） |
| 当前 shell | 环境变量 `SHELL` |
| 终端版本 | 编译时注入的版本号 |
| 本次开机 | `/proc/uptime` |
| 常用命令 Top 10 | `~/.zsh_history`（或 `$HISTFILE`） |
| AI 使用统计 | 当前用户的 `feather-botd` 汇总本地用量记录 |

**隐私说明**

- 常用命令**只统计命令名**：`git commit -m 密码123` 只算作 `git`，参数一律不显示。
- 页面已经写明：「只统计命令名称，不显示参数。数据只在本机读取，不上传。」
- 历史文件不存在时显示「暂无历史记录」。

**核对 AI 用量**　打开资料页或点「刷新」重读数据。总调用次数含失败调用，输入和输出 token 取自服务商返回的计数。成功调用如果缺少任一项，会单列到「供应商未返回 token」的次数。平均耗时按逐次调用计算，最常用的 Bot 和模型分别按次数统计。运行 `featherbot usage` 可以按 Bot 和模型对照明细。服务停止时显示「未关联（FeatherBot 服务未运行）」。

## 6. 密码库（第 6 个图标，钥匙）

页面显示「尚未实现（第四批：FeatherVault，基于 KeePassXC）」。当前模型 Key 的存放位置见第 9 节。

## 7. 常用快捷键

| 快捷键 | 作用 |
|---|---|
| `Ctrl+Shift+T` | 新建标签页 |
| `Ctrl+Shift+W` | 关闭当前标签页 |
| `Ctrl+Shift+F` | 打开/关闭搜索栏 |
| `Ctrl+Shift+B` | 显示/隐藏侧栏 |
| `Ctrl+Shift+C` | 复制选中文字 |
| `Ctrl+Shift+V` | 粘贴 |
| `Ctrl+PageUp` / `Ctrl+PageDown` | 上一个 / 下一个标签页 |
| `Ctrl+Enter` | 在助手或 FeatherBot 输入框内发送消息 |
| `Esc` | 从助手输入框回到当前终端 |

## 8. 出问题怎么办

- 页面显示「未知」「暂无」：多半是那台机器上确实没有这个文件（例如还没有 zsh 历史）。
- 页面一直空着：先在终端里确认对应命令（`git status`、`ss -tnp`）本身有输出。
- 升级主线版本时，在终端运行 `mengos-update`，检查输出的 `feather-terminal`、`featherbot` 两个版本，运行 `systemctl --user restart feather-botd`，重开两个窗口。复核候选功能时，请从同一次候选构建取得 ISO 或双包。[版本和下载](../README.md#如何下载-iso)

## 9. FeatherBot

FeatherBot 有一个独立聊天窗口、一个命令行客户端和一个用户级后台服务。窗口可从应用菜单启动，也可运行 `featherbot-gui`。窗口、命令行和终端助手共用当前登录账号的 Bot、私聊、群聊和用量。

### 第一次连接模型

1. 运行 `featherbot status`。新账号默认使用 DeepSeek 预设，显示网关未启用、Key 未设置。若提示服务未运行，先执行 `systemctl --user start feather-botd`。
2. 在窗口点「设置」，或用下表的 CLI 命令选服务商。已有账号要更换服务商时，先运行 `featherbot disable`。每个账号只保存一份当前 Key，网关会把它放在发往所选地址的认证头里。换用其他云服务时，先换入该服务的 Key，再启用。

| 服务 | 选择与配置 |
|---|---|
| DeepSeek | `featherbot config preset deepseek`，默认模型为 `deepseek-chat`。 |
| 阿里云百炼 | `featherbot config preset dashscope`，默认模型为 `qwen-plus`。 |
| 本地 Ollama | 在运行 MengOS 的虚拟机内启动 Ollama 并准备好模型，执行 `featherbot config preset ollama`，再用 `featherbot config model 模型名` 指定已安装的模型。地址默认为 `http://127.0.0.1:11434/v1`。此预设免 Key。从云端预设切换时，先用 `featherbot key clear` 清除之前保存在 MengOS 的 Key，再启用。 |
| 自定义兼容接口 | 执行 `featherbot config preset custom`，再依次用 `featherbot config base-url 地址` 和 `featherbot config model 模型名` 填写服务商给出的值。基础地址通常以 `/v1` 结尾，程序会追加 `/chat/completions`。此预设要求设置 Key。 |

3. 需要 Key 的服务可用 `featherbot key set` 隐藏输入，或在设置窗口点「设置 Key」。若 Key 在 Windows 上，可按下一小节导入。
4. 再次运行 `featherbot status` 检查地址、模型和 Key 状态，运行 `featherbot enable`，确认提示中的主机名后输入 `y`。
5. 运行 `featherbot chat "用一句话介绍 Debian。"`，再发送 `featherbot chat "我上一句问了什么？"`。用 `featherbot history --bot 助手` 查看记录，或在独立窗口左栏选「助手」。要暂停模型请求时运行 `featherbot disable`。

### 从 VMware 共享文件夹导入 Key

在 Windows 上打开 VMware 的「虚拟机设置 → 选项 → 共享文件夹」。添加一个专用目录，例如共享名为 `MengOSKeys`。在其 `key.txt` 第一行放入本次使用的 Key。用以下命令挂载共享目录并导入文件。

```sh
mengos-mount-shared
featherbot key import "$HOME/共享/MengOSKeys/key.txt"
featherbot status
```

若共享名不同，把命令中的 `MengOSKeys` 换成挂载工具列出的名称。成功后会显示保存的长度，可以移除 Windows 共享目录中的临时文件。用 `stat -c '%a' ~/.config/mengos/featherbot/secrets.toml` 核对权限，预期输出 `600`。

### 私聊和公共群聊

在窗口左侧点「+ 新建 Bot」，填写名称和角色说明。模型留空会使用网关默认值，填写模型名可为该 Bot 单独选模型。用名称旁的菜单编辑、复制、停用或删除 Bot。删除前的确认框会说明同时清除该 Bot 的私聊。

点「公共群聊」并发送「大家好」，已启用的 Bot 会按列表顺序依次回复。要只问其中一个，在输入框键入 `@` 选名字，例如 `@翻译官 你好`。某个 Bot 请求失败时，群内会显示错误，后续 Bot 继续处理。回复下方可查看实际返回的模型名。命令行也可以操作同一群聊。

```sh
featherbot bots
featherbot group "大家好"
featherbot group-history
featherbot usage
```

### 数据发到哪里

点发送后，`feather-botd` 向当前配置的模型地址发送请求。当前输入可以是你打的字，也可以是你主动粘贴的内容。私聊附带该 Bot 的角色说明和本对话近期记录，默认最近 20 条，包含本次输入。群聊使用带说话人名字的近期群消息，最多 20 条，分别由各 Bot 处理。私聊与群聊分别保存和取上下文。终端输出、命令历史和文件内容留在本机。勾选「附带当前目录路径」时，目录会成为消息正文的一部分，进入该次对话历史。

| 默认位置 | 用途 |
|---|---|
| `~/.config/mengos/featherbot/config.toml` | 网关启用状态、预设、地址、模型及 Key 引用。 |
| `~/.config/mengos/featherbot/secrets.toml` | 当前 Key，以明文保存，文件权限 `0600` 只给所有者读写权限。界面显示是否已设置和长度。这是第三批的过渡存储，第四批计划随 FeatherVault 迁到 KeePassXC。 |
| `~/.local/share/mengos/featherbot/bots.json` | 当前账号的 Bot 名称、角色、启用状态与模型设置。 |
| `~/.local/share/mengos/featherbot/conversations/` | 每个私聊一个 `private-<Bot ID>.jsonl`，公共群聊为 `group-public.jsonl`。 |
| `~/.local/share/mengos/featherbot/usage.jsonl` | 每次调用的 Bot、模型、token、耗时和结果。 |

### 清理历史

| 想清理的内容 | 操作与影响 |
|---|---|
| 一个私聊 | 在对应会话菜单点「清空本对话」并确认，或执行 `featherbot clear --bot 助手`。CLI 会直接清空指定私聊，用量保留。 |
| 公共群聊 | 在群聊菜单点「清空本对话」并确认，或执行 `featherbot clear --group`。私聊和用量保留。 |
| 所有对话与用量 | 在 FeatherBot 的「对话菜单」选「清空全部历史…」。确认框默认选「取消」，点「清空全部历史」才会删除所有私聊、公共群聊和用量。也可执行 `featherbot clear --all` 并输入 `y`。Bot 列表、网关配置和 Key 保留。T22 的 dev.74 镜像请用 CLI，窗口入口随该镜像之后的修复提供。 |
| 保存的 Key | `featherbot key clear` 删除当前账号在 MengOS 保存的 Key。供应商账号中的 Key 由供应商管理。 |
