# MengOS

基于 Debian 13（trixie）的 Xfce 桌面操作系统，面向 VMware Workstation。

## 当前状态

T17–T19 已合并。FeatherBot 提供用户级后台服务、命令行和独立的 GTK4 窗口，可管理 Bot 并进行私聊。模型网关默认停用。FeatherTerminal 已有多标签、搜索和四个可用的侧栏页，终端助手排在 T21，密码库排在第四批。

当前集中验收覆盖 T3–T19。已有系统可先更新 deb，首次安装使用 ISO。VMware 安装、登录自启和真实供应商调用的结果待回填。[验收步骤、构建证据与下一步开发清单](docs/ACCEPTANCE.md)

## T19 发布基线

| 项目 | 已验证版本 |
|---|---|
| ISO | `MengOS-0.0.1-dev.67-amd64.iso`，约 1.8 GiB |
| ISO SHA256 | `4b08c99ccca67e7bbd94eb422ff065685859718360a20228d7dac359bf0f331e` |
| 构建 | [build-iso #67](https://github.com/zemeng5208/MengOS/actions/runs/46882963980)，提交 `a1719d2`，镜像内两个包均为 `0.0.1+67` |
| 更新源 | [Rust #74](https://github.com/zemeng5208/MengOS/actions/runs/46882964160) 发布 `feather-terminal` 和 `featherbot` 的 `0.0.1+74` 包 |

## 如何下载 ISO

1. 复查上表基线时打开 [build-iso #67](https://github.com/zemeng5208/MengOS/actions/runs/46882963980)
2. 需要较新的主线版本时，在 [build-iso 的 main 运行](https://github.com/zemeng5208/MengOS/actions/workflows/build-iso.yml?query=branch%3Amain) 中选择成功的构建并记录运行号
3. 页面底部 **Artifacts** → 下载 `mengos-iso`
4. 解压得到 `MengOS-<版本>-amd64.iso`，用 VMware Workstation 新建虚拟机挂载启动

在 Windows PowerShell 的解压目录运行 `Get-FileHash .\MengOS-*.iso -Algorithm SHA256`，与所选运行中 `.sha256` 的值对比。

## 更新 FeatherTerminal 和 FeatherBot

在 MengOS 终端运行 `mengos-update`，更新源为 [dev-latest](https://github.com/zemeng5208/MengOS/releases/tag/dev-latest)。旧版若提示找不到命令，先运行一次 `mengos-update-terminal`，再运行 `mengos-update`。确认输出列出两个包的版本，关闭旧窗口。在当前登录会话运行以下命令以加载新版本。

```sh
systemctl --user restart feather-botd
featherbot status
```

从应用菜单打开 FeatherBot。新测试账号应显示网关未启用、Key 未设置。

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
| 终端助手 | 尚未实现 | — |
| 个人资料 | 已实现 | `/proc`、`/etc/passwd`、`/etc/group`、`~/.zsh_history` |
| 密码库 | 尚未实现 | — |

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

## 许可

本仓库中权利人有权重新授权的自有材料采用 [MIT + NO CLAUDE（MITNC-1.0）](LICENSE)。Debian、Xfce、ISO 内的第三方软件包及其他上游材料仍适用各自许可证和版权声明。已发布版本继续适用发布时的条款；[旧版 MIT 文本](LICENSES/MIT-prior-releases.txt)仅供核对，不构成对新版本的额外授权。
