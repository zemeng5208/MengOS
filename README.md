# MengOS

基于 Debian 13（trixie）的 Xfce 桌面操作系统，面向 VMware Workstation。

## 当前状态

本分支是第三批候选版本。可以在 FeatherBot 窗口管理 Bot、私聊或群聊，也可以在 FeatherTerminal 第 4 页继续同一段私聊。第 5 页显示调用次数、token 和耗时。网关默认停用。[中文手册](docs/USER_GUIDE_ZH.md)

截至 2026-12-03，主线已包含 T17–T19。dev.76 候选包已接入真实 Ollama，验证了两轮私聊、T20 双模型群聊及 T21 的双窗口同步和用量。VMware 首次登录、共享目录和用户实际使用的外部模型服务仍待实测。[实测结果与截图](docs/ACCEPTANCE.md#真实-ollama-模型验收) · [下一步](docs/STATUS.md#下一步)

## 如何下载 ISO

| 你要使用的版本 | 下载位置 |
|---|---|
| 当前验收镜像（dev.76），含窗口清理和 Ollama 修复 | [下载 MengOS-0.0.1-dev.76-amd64.iso](https://github.com/zemeng5208/MengOS/actions/runs/47130948508/artifacts/15738611032) · [构建 #76](https://github.com/zemeng5208/MengOS/actions/runs/47130948508/job/144342530022) |
| T22 原始候选镜像（dev.74） | [下载 MengOS-0.0.1-dev.74-amd64.iso](https://github.com/zemeng5208/MengOS/actions/runs/47111816413/artifacts/15723887155) · [构建 #74](https://github.com/zemeng5208/MengOS/actions/runs/47111816413) |
| 主线镜像，含已合并功能 | [主线 ISO 构建](https://github.com/zemeng5208/MengOS/actions/workflows/build-iso.yml?query=branch%3Amain) |

dev.76 镜像大小为 1,912,602,624 字节，SHA256 为 `7d1df436ee3affc62261b2237a2efc6458d47e8b87cf55964635e85deb801586`。将下载的 `mengos-iso` 压缩包解压到空目录，在 Windows PowerShell 执行 `Get-FileHash .\MengOS-*.iso -Algorithm SHA256`，与同目录 `.sha256` 文件核对。两值相同后，把 ISO 挂到新 VMware 虚拟机启动。[验收步骤 A0–A4](docs/STATUS.md#t22-实机验收)

## 更新 FeatherTerminal 和 FeatherBot

在已有 MengOS 中运行 `mengos-update`，更新两个主线 deb。旧系统若只有 `mengos-update-terminal`，先执行它，再运行 `mengos-update`。查看命令末尾的两个包版本，关闭旧窗口，重启当前用户的服务，再从应用菜单打开 FeatherTerminal 或 FeatherBot。[主线更新源](https://github.com/zemeng5208/MengOS/releases/tag/dev-latest)

```sh
systemctl --user restart feather-botd
featherbot status
```

已有测试系统可直接下载 dev.76 的 `mengos-deb`。在空目录解压后，运行 `sudo apt install ./feather-terminal*.deb ./featherbot*.deb`，再重启服务与两个窗口。用 `dpkg-query -W feather-terminal featherbot` 确认两包均为 `0.0.1+76`。[dev.76 候选双包](https://github.com/zemeng5208/MengOS/actions/runs/47130948508/artifacts/15734869786)

**如何分辨两个 `+74`**　截至 2026-12-03，`mengos-update` 取到的是 Rust #74 发布的 T19 包，T22 的包来自 build-iso #74。两个构建都显示 `0.0.1+74`。在候选系统运行 `featherbot help | grep group-history` 应能看到群聊命令。下载文件可按构建来源及包的 SHA256 核对。[版本校验](docs/STATUS.md#t22-实机验收)

## FeatherBot 入门

`feather-botd` 是当前用户的后台服务，负责保存 Bot、对话和用量，并向配置的模型服务发请求。独立窗口 `featherbot-gui`、命令行 `featherbot` 和终端助手都通过本机套接字连接它。

在新账号中，先运行 `featherbot status` 查看网关与 Key 状态。下面这组命令使用 DeepSeek，并在启用后发送第一条消息。

```sh
featherbot config preset deepseek
featherbot key set
featherbot status
featherbot enable
featherbot chat "用一句话介绍 Debian。"
```

`key set` 隐藏输入。`enable` 会显示接收消息的主机名，核对后输入 `y`。也可从 VMware 共享文件夹导入。在主机上将 Key 放在共享文件夹的 `key.txt` 第一行，在虚拟机运行 `mengos-mount-shared`，再运行 `featherbot key import "$HOME/共享/共享名/key.txt"`。将“共享名”换成实际名称，导入成功后移除主机上的临时文件。[服务商配置与共享导入](docs/USER_GUIDE_ZH.md#9-featherbot)

默认配置与 Key 分别在 `~/.config/mengos/featherbot/config.toml` 和 `secrets.toml`（权限 `0600`）。Bot、对话和用量在 `~/.local/share/mengos/featherbot/`。启用后，模型服务会收到本次输入、该 Bot 的角色说明和当前对话的近期历史。终端输出、文件内容和命令历史留在本机，当前目录由你勾选后附带。

查看用量用 `featherbot usage`。清理单个私聊用 `featherbot clear --bot 助手`，清理公共群聊用 `featherbot clear --group`。只有确实要删除所有对话与用量时才运行 `featherbot clear --all`，它会要求确认。

## FeatherTerminal 快捷键

| 快捷键 | 作用 |
|---|---|
| `Ctrl+Shift+T` | 新建标签页 |
| `Ctrl+Shift+W` | 关闭当前标签页 |
| `Ctrl+Shift+F` | 打开/关闭搜索栏 |
| `Ctrl+Shift+B` | 显示/隐藏右侧侧栏 |
| `Ctrl+Shift+C` | 复制选中的文字 |
| `Ctrl+Shift+V` | 粘贴 |
| `Ctrl+PageUp` | 切换到上一个标签页 |
| `Ctrl+PageDown` | 切换到下一个标签页 |

## 侧栏 6 个页面

| 页面 | 状态 | 数据来源 |
|---|---|---|
| 文件更改 | 已实现 | `git status` / `git diff` |
| 网络连接 | 已实现 | `/proc/<pid>/fd` + `/proc/net` |
| 文件树 | 已实现 | 文件系统（`read_dir`） |
| 终端助手 | 候选版可用 | `feather-botd` 中所选 Bot 的私聊 |
| 个人资料 | 已实现，候选版含 AI 用量 | 本机系统资料、zsh 历史中的命令名、`feather-botd` 用量 |
| 密码库 | 第四批计划 | FeatherVault，基于 KeePassXC |

每个页面怎么用，见 [docs/USER_GUIDE_ZH.md](docs/USER_GUIDE_ZH.md)。

## 技术栈

| 项目 | 选择 |
|---|---|
| 基础系统 | Debian 13（trixie），amd64 |
| 桌面环境 | Xfce |
| 登录界面 | LightDM |
| 安装器 | Calamares |
| ISO 构建工具 | live-build |
| 自研程序 | Rust + GTK4 |
| 构建方式 | GitHub Actions（`debian:trixie` 容器） |

## 目录结构

| 路径 | 作用 |
|---|---|
| `iso/` | live-build 配置（`auto/`、`config/package-lists/`、`config/includes.chroot/`、`config/hooks/`） |
| `scripts/` | 构建与检查脚本 |
| `rust/` | FeatherTerminal、FeatherBot 服务和窗口、模型网关及公共类型的 Rust 工作区 |
| `docs/` | 任务书、进度、技术决策、用户手册 |
| `dist/` | ISO 等构建产物（不入 Git） |

## 文档

- 任务书：[docs/TASKBOOK.md](docs/TASKBOOK.md)
- 开发进度：[docs/STATUS.md](docs/STATUS.md)
- 技术决策：[docs/DECISIONS.md](docs/DECISIONS.md)
- 用户手册（中文）：[docs/USER_GUIDE_ZH.md](docs/USER_GUIDE_ZH.md)
