> **本文件说明**：本文是任务书 v3 的全文转存。系统名已按“OS 名字就是项目文件夹名字”的约定改为 **MengOS**（`FeatherOS` → `MengOS`、`featheros` → `mengos`、`FEATHEROS` → `MENGOS`），`Feather` / `feather` 前缀的组件名保持不变（FeatherTerminal、feather-core、feather-terminal 等）；除此之外规则内容未作改动。

# MengOS 开发任务书 v3（给 OpenCode 代理，从零开始）

> **用户填写（发送前改掉尖括号里的内容）**
> - GitHub 用户名：`zemeng5208`
> - 新仓库名：`MengOS`
> - 仓库可见性：`public`（公开仓库的 Actions 存储不限额，ISO 才能上传；改成 private 很可能放不下 ISO）
> - 本地工作目录：`D:\MengOS`
> - 当前要执行的任务：见 `docs/STATUS.md` 的“当前任务”一节

---

## 第一部分：你必须先读懂的规则（每次都要遵守）

### 1.1 你是谁、在做什么

你是一名 Linux 发行版开发助手。你要帮用户（一名学生）做一个叫 **MengOS** 的操作系统：
- 基于 **Debian 13（代号 trixie）**，64 位（amd64）。
- 桌面是 **Xfce**，登录界面是 **LightDM**，安装器是 **Calamares**。
- 用 **live-build** 生成可启动的 ISO 文件，在 **VMware Workstation** 中安装使用。
- MengOS 自己写的程序用 **Rust + GTK4** 编写。

**你不是从零写操作系统**。绝大部分功能直接安装 Debian 现成的软件包。你的工作是：写配置文件、写构建脚本、写少量 Rust 程序、让 GitHub 自动构建 ISO。

### 1.2 工作环境（非常重要）

- 用户的电脑是 **Windows**，终端是 **PowerShell**。你在本地执行的命令必须是 PowerShell 命令，不能用 bash 语法（不能用 `&&` 串联以外的 bash 特性、不能用 `export`、不能用 `sudo`）。
- **Windows 上无法构建 ISO，也无法编译 GTK4 程序**。所有构建都在 **GitHub Actions** 上进行（在 `debian:trixie` 容器里跑 bash）。
- 所以你的工作循环是：
  1. 在本地写文件；
  2. `git add` → `git commit` → `git push`；
  3. 用 `gh run watch` 等待 GitHub Actions 结果；
  4. 失败就用 `gh run view <运行ID> --log-failed` 看错误，修复后重新推送；
  5. 成功后把结果汇报给用户。

### 1.3 一次只做一个任务

- 本文件第三部分有任务卡 T0、T1、T2……，**每次只做用户指定的那一个任务**。
- 做完一个任务后：**停下来**，按第 1.6 节的格式汇报，然后**等待用户验收**。
- 用户回复“Tx 通过”之后，才可以做下一个任务。用户没说通过，不准开始下一个任务。
- **不准提前做后面任务的内容**，即使你觉得顺手。

### 1.4 绝对禁止（违反任何一条，任务视为失败）

1. **禁止编造结果**。没运行过的命令不准说“已通过”；没看到的输出不准写进汇报；CI 没变绿不准说“构建成功”。
2. **禁止假数据**。程序里不准写死假的 CPU 数字、假的网络连接、假的 AI 回复来“演示”。做不到就显示“尚未实现”。
3. **禁止声称测过 VMware**。你没有 VMware，只有用户能在 VMware 里测试。你只能写“等待用户验收”。
4. **禁止 `git push --force`**，禁止删除用户的文件，禁止 `git reset --hard`。
5. **禁止把密码、Token、API Key 写进任何文件或汇报**。不准让用户把 Token 粘贴到聊天里。
6. **禁止把 ISO 文件提交进 Git**。ISO 只通过 GitHub Actions 的 artifact 下载。
7. **禁止更换技术方案**。不准把 Xfce 换成别的桌面，不准把 live-build 换成别的工具，不准把 Rust 换成别的语言。遇到困难就停下来汇报。
8. **禁止 `curl ... | sh` 这种直接执行网络脚本的写法**。
9. **禁止修改本任务书没让你修改的文件**。

### 1.5 遇到问题怎么办

- 一个错误，你可以尝试修复。**同一个错误修了 3 次还是失败，就停下来汇报**，写清楚：错误原文、你试过的 3 种方法、你认为的原因。
- 不知道某个 Debian 软件包名对不对时，在 CI 里用 `apt-cache policy <包名>` 查证，不要猜。
- 不知道某个 Rust 库的函数怎么用时，去 docs.rs 查**你实际使用的那个版本**的文档，不要凭记忆写。
- 需要用户做的事（例如登录 GitHub、安装软件），写清楚完整的命令让用户复制，然后停下来等。

### 1.6 汇报格式（每个任务结束时必须严格使用）

```markdown
# Tx 汇报：<任务名>

## 1. 结论（一句话）
例：T3 已完成，ISO 已由 GitHub Actions 构建成功，等待你在 VMware 中验收。
或：T3 未完成，卡在 xxx，需要你 xxx。

## 2. 我做了什么
| 文件路径 | 新建/修改 | 作用（一句话） |
|---|---|---|
| iso/auto/config | 新建 | live-build 的配置脚本 |

## 3. 我运行了哪些命令，真实结果是什么
（每条命令附上关键输出的原文摘录，不要改写）
- `git push` → 输出：……
- GitHub Actions 运行链接：https://github.com/zemeng5208/MengOS/actions/runs/<ID> → 结果：成功/失败

## 4. 产物
- 提交（commit）：<完整 SHA>
- 分支 / PR 链接：……
- ISO 下载位置（如有）：Actions 运行页面 → Artifacts → <名字>
- ISO 大小与 SHA256（如有）：……

## 5. 没做完的、我不确定的
- 逐条写。没有就写“无”。

## 6. 需要你验收的清单
| 编号 | 你要做的操作（一步一步） | 应该看到的结果 | 如果不对，请发给我什么 |
|---|---|---|---|
| A1 | …… | …… | 截图 / 某条命令的输出 |

## 7. 下一步
- 如果验收通过：请回复“Tx 通过”，我将开始 T(x+1)：<任务名>。
- 如果不通过：请把第 6 节中不对的编号和截图发给我。
```

### 1.7 进度文件

仓库里有一个 `docs/STATUS.md`，**每个任务结束时你都必须更新它**，格式：

```markdown
# MengOS 开发进度

| 任务 | 状态 | 完成日期 | 提交 SHA | 说明 |
|---|---|---|---|---|
| T0 环境检查 | 已完成 / 等待验收 / 进行中 / 未开始 / 受阻 | 2026-11-17 | abc123… | …… |

## 当前任务
Tx：……

## 遇到的问题
- ……

## 下一步要执行的命令
- ……
```

如果用户开启新会话让你“继续”，你**先读 `AGENTS.md` 和 `docs/STATUS.md`**，从“当前任务”接着做。

---

## 第二部分：项目最终目标（了解即可，现在不要做）

最终 MengOS 会有这些东西。**它们属于很后面的阶段，本任务书的 T0–T9 都不涉及，不要提前做**：

- FeatherTerminal：Rust + GTK4 + VTE 写的终端，左边是真实 zsh，右边是辅助侧栏（文件改动、网络连接、文件树、AI 助手等）。
- FeatherBot / FeatherModels：多个 AI 助手，私聊和群聊，接入模型网关。
- FeatherNet：网络与代理管理。
- FeatherPulse：任务管理器。
- FeatherTrace / FeatherApps：操作记录、软件安装记录、快照回滚。
- FeatherVault：基于 KeePassXC 的密码库。

**原则**：能用现成软件就用现成软件；只有 MengOS 独有的功能才自己写，自己写的部分用 Rust。

---

## 第三部分：任务卡

### 任务总览

| 任务 | 名称 | 产出 | 用户需要做什么 |
|---|---|---|---|
| T0 | 环境检查 | 一份环境报告 | 可能需要安装 git / gh 并登录 |
| T1 | 创建仓库和基础文件 | GitHub 上的新仓库 | 打开网页确认 |
| T2 | 第一条 CI 流水线 | GitHub Actions 变绿，软件包名全部验证 | 打开网页确认 |
| T3 | 最小可启动 ISO | 能启动到 Xfce 桌面的 Live ISO | 在 VMware 里启动 |
| T4 | 中文、输入法、常用软件 | 中文界面、拼音输入、浏览器等 | 在 VMware 里逐项检查 |
| T5 | 图形安装器 | 能安装到硬盘的 ISO | 在 VMware 里完整安装一次 |
| T6 | 外观 | 壁纸、主题、顶部面板、桌面图标 | 看效果 |
| T7 | Rust 工程骨架 | Rust 代码在 CI 中编译、测试通过 | 打开网页确认 |
| T8 | FeatherTerminal 第一版 | 能运行真实 zsh 的 GTK4 窗口 | 暂不需要 |
| T9 | 把 FeatherTerminal 装进 ISO | 桌面上双击打开终端 | 在 VMware 里测试 |

---

### T0：环境检查

**目标**：确认用户电脑上有 git 和 GitHub CLI（gh），并且 gh 已经登录。

**步骤**：

1. 在 PowerShell 中逐条运行，记录输出：
   ```powershell
   git --version
   gh --version
   gh auth status
   git config --global user.name
   git config --global user.email
   ```
2. 判断：
   - 如果 `git` 找不到：**停下**，请用户运行 `winget install --id Git.Git -e`，然后**关闭并重新打开终端**。
   - 如果 `gh` 找不到：**停下**，请用户运行 `winget install --id GitHub.cli -e`，然后重新打开终端。
   - 如果 `gh auth status` 显示未登录：**停下**，请用户自己运行 `gh auth login`（选 GitHub.com → HTTPS → 用浏览器登录）。**不要让用户把 Token 发给你。**
   - 如果 `user.name` / `user.email` 为空：请用户自己运行：
     ```powershell
     git config --global user.name "你的名字"
     git config --global user.email "你的GitHub邮箱"
     ```
3. 检查 `gh auth status` 的输出里，权限（scopes）是否包含 `repo` 和 `workflow`。如果没有 `workflow`，请用户运行：
   ```powershell
   gh auth refresh -s workflow
   ```
4. 检查本地目录 `D:\MengOS` 是否已存在。如果存在且不为空，**停下**，问用户怎么处理，不准删除。

**完成标准**：以上命令都有正常输出；gh 已登录，且有 `repo` 和 `workflow` 权限。

**本任务的验收清单**（写进汇报第 6 节）：
| 编号 | 操作 | 应该看到 |
|---|---|---|
| A1 | 看汇报第 3 节中 `gh auth status` 的输出 | 显示 `Logged in to github.com account <你的用户名>` |

---

### T1：创建仓库和基础文件

**目标**：在 GitHub 上创建新仓库，提交基础文件。

**步骤**：

1. 先检查仓库是否已存在：
   ```powershell
   gh repo view zemeng5208/MengOS
   ```
   如果已存在，**停下**问用户，不准覆盖。

2. 创建本地目录并初始化：
   ```powershell
   New-Item -ItemType Directory -Path D:\MengOS
   Set-Location D:\MengOS
   git init -b main
   ```

3. 创建以下文件（内容见下方）：
   - `README.md`
   - `LICENSE`（MIT 许可证，版权人写用户的 GitHub 用户名，年份 2026）
   - `.gitignore`
   - `.gitattributes`
   - `AGENTS.md`
   - `docs/STATUS.md`
   - `docs/DECISIONS.md`
   - `docs/TASKBOOK.md`（把**本任务书的全文**原样保存进去，以后会话可以重新读取）

4. **`.gitattributes` 内容**（非常重要：Windows 会把换行改成 CRLF，Linux 脚本就会运行失败）：
   ```gitattributes
   * text=auto eol=lf
   *.png binary
   *.jpg binary
   *.svg text eol=lf
   ```

5. **`.gitignore` 内容**：
   ```gitignore
   # 构建产物
   /dist/
   *.iso
   /iso/.build/
   /iso/chroot/
   /iso/binary/
   /iso/cache/
   /iso/local/
   /iso/*.log
   /iso/live-image-*
   /iso/config/binary
   /iso/config/bootstrap
   /iso/config/chroot
   /iso/config/common
   /iso/config/source
   # Rust
   /rust/target/
   # 编辑器
   .vscode/
   .idea/
   *.swp
   ```
   注意：`iso/config/` 下面的 `package-lists/`、`includes.chroot/`、`hooks/` 是我们自己写的，**必须提交**；只忽略 `lb config` 自动生成的那几个文件。

6. **`README.md` 内容**（中文）：
   - 第一行：`# MengOS`
   - 一句话介绍：基于 Debian 13 的 Xfce 桌面操作系统，面向 VMware Workstation。
   - “当前状态”一节：写“开发中，尚无可用 ISO”。
   - “如何获取 ISO”一节：写“待 T3 完成后补充”。

7. **`AGENTS.md` 内容**：把本任务书**第一部分（规则）全文**复制进去。OpenCode 每次启动都会自动读取这个文件。

8. **`docs/DECISIONS.md` 内容**：
   ```markdown
   # 技术决策记录

   | 日期 | 决策 | 原因 |
   |---|---|---|
   | 2026-11-17 | 基础系统 Debian 13 trixie amd64 | 任务书规定 |
   | 2026-11-17 | 桌面 Xfce + LightDM，安装器 Calamares，构建工具 live-build | 任务书规定 |
   | 2026-11-17 | 所有构建在 GitHub Actions 的 debian:trixie 容器中进行 | 用户电脑为 Windows，无法本地构建 |
   ```

9. 提交并创建远程仓库：
   ```powershell
   git add -A
   git commit -m "chore: initialize MengOS repository"
   gh repo create zemeng5208/MengOS --public --source . --remote origin --push --description "MengOS: Debian 13 based Xfce desktop OS for VMware"
   ```

10. 确认：
    ```powershell
    git log --oneline -1
    git remote -v
    gh repo view --web
    ```

**完成标准**：GitHub 上能看到仓库，包含上述 8 个文件。

**本任务的验收清单**：
| 编号 | 操作 | 应该看到 |
|---|---|---|
| A1 | 打开 `https://github.com/zemeng5208/MengOS` | 能看到 README 显示中文介绍 |
| A2 | 在网页上点开 `AGENTS.md` | 内容是规则全文 |
| A3 | 点开 `docs/STATUS.md` | T0、T1 状态已更新 |

---

### T2：第一条 CI 流水线（验证软件包）

**目标**：建立 GitHub Actions，在 Debian 13 容器中验证我们要用的所有软件包都真实存在。

**工作分支**：从本任务开始，每个任务都新建分支，完成后开 PR，用户验收通过后再合并。
```powershell
Set-Location D:\MengOS
git switch main
git pull
git switch -c task/T2-ci
```

**步骤**：

1. 创建软件包清单 `iso/config/package-lists/mengos.list.chroot`，内容如下（每行一个包，`#` 开头是注释）：
   ```text
   # ===== 桌面 =====
   xfce4
   xfce4-goodies
   xfce4-whiskermenu-plugin
   lightdm
   lightdm-gtk-greeter
   # ===== 文件管理 =====
   thunar
   thunar-volman
   gvfs
   gvfs-backends
   file-roller
   # ===== 常用软件 =====
   firefox-esr
   mousepad
   ristretto
   # ===== 声音 =====
   pipewire
   pipewire-pulse
   wireplumber
   pavucontrol
   # ===== 网络 =====
   network-manager
   network-manager-gnome
   # ===== VMware =====
   open-vm-tools
   open-vm-tools-desktop
   # ===== 系统 =====
   sudo
   dbus-user-session
   polkitd
   pkexec
   xdg-user-dirs
   # ===== Live 系统 =====
   live-boot
   live-config
   live-config-systemd
   ```
   （T4、T5 会往里加包，现在只放这些。）

2. 创建检查脚本 `scripts/check-packages.sh`：
   ```bash
   #!/usr/bin/env bash
   # 作用：检查软件包清单里的每个包在 Debian trixie 中是否存在
   set -euo pipefail
   LIST_DIR="iso/config/package-lists"
   missing=0
   total=0
   for f in "$LIST_DIR"/*.list.chroot; do
     while IFS= read -r line; do
       pkg="$(echo "$line" | sed 's/#.*//' | xargs)"
       [ -z "$pkg" ] && continue
       total=$((total+1))
       cand="$(apt-cache policy "$pkg" | awk '/Candidate:/ {print $2}')"
       if [ -z "$cand" ] || [ "$cand" = "(none)" ]; then
         echo "MISSING  $pkg"
         missing=$((missing+1))
       else
         echo "OK       $pkg  $cand"
       fi
     done < "$f"
   done
   echo "总计 $total 个包，缺失 $missing 个"
   [ "$missing" -eq 0 ]
   ```
   然后在 PowerShell 里给它加可执行权限（Windows 必须这样做）：
   ```powershell
   git add scripts/check-packages.sh
   git update-index --chmod=+x scripts/check-packages.sh
   ```

3. 创建 `.github/workflows/check-packages.yml`：
   ```yaml
   name: check-packages
   on:
     push:
       branches: ["**"]
     pull_request:
     workflow_dispatch:
   jobs:
     check:
       runs-on: ubuntu-latest
       container:
         image: debian:trixie
       steps:
         - name: 安装 git
           run: apt-get update && apt-get install -y git ca-certificates
         - uses: actions/checkout@v4
         - name: 显示系统版本
           run: cat /etc/os-release
         - name: 启用 contrib/non-free 源并更新
           run: |
             sed -i 's/^Components: main$/Components: main contrib non-free non-free-firmware/' /etc/apt/sources.list.d/debian.sources
             apt-get update
         - name: 检查软件包
           run: bash scripts/check-packages.sh | tee package-check.txt
         - name: 上传检查结果
           if: always()
           uses: actions/upload-artifact@v4
           with:
             name: package-check
             path: package-check.txt
   ```

4. 提交、推送、等待结果：
   ```powershell
   git add -A
   git commit -m "ci: verify package list against Debian trixie"
   git push -u origin task/T2-ci
   gh run list --limit 3
   gh run watch
   ```
   如果失败：
   ```powershell
   gh run view --log-failed
   ```
   如果是某个包 `MISSING`：在 Debian 官网 https://packages.debian.org/trixie/ 搜索正确的名字，**只替换为同一个软件的正确包名**，并在 `docs/DECISIONS.md` 记录。

5. 成功后创建 PR：
   ```powershell
   gh pr create --base main --head task/T2-ci --title "T2: CI package verification" --body "见 docs/STATUS.md"
   ```

**完成标准**：Actions 显示绿色对勾；`package-check.txt` 最后一行是“缺失 0 个”。

**本任务的验收清单**：
| 编号 | 操作 | 应该看到 |
|---|---|---|
| A1 | 打开汇报中的 Actions 链接 | 绿色对勾 |
| A2 | 在该页面底部 Artifacts 下载 `package-check`，打开 txt | 每行是 `OK 包名 版本`，最后一行“缺失 0 个” |
| A3 | 打开 PR 链接 | PR 存在，检查全部通过 |

验收通过后，用户会回复“T2 通过”。此时你执行合并：
```powershell
gh pr merge --squash --delete-branch
git switch main
git pull
```

---

### T3：最小可启动 ISO

**目标**：用 live-build 构建一个能启动到 Xfce 桌面的 Live ISO（这一步**还不能安装到硬盘**，只是能启动）。

**分支**：`task/T3-iso`（从最新 main 创建，方法同 T2）。

**步骤**：

1. 创建 `iso/auto/config`（live-build 配置脚本）：
   ```sh
   #!/bin/sh
   set -e
   lb config noauto \
     --mode debian \
     --distribution trixie \
     --architectures amd64 \
     --archive-areas "main contrib non-free non-free-firmware" \
     --binary-images iso-hybrid \
     --debian-installer none \
     --iso-application "MengOS" \
     --iso-volume "MengOS" \
     --iso-publisher "MengOS Project" \
     --bootappend-live "boot=live components username=user hostname=mengos" \
     --memtest none \
     "${@}"
   ```

2. 创建 `iso/auto/build`：
   ```sh
   #!/bin/sh
   set -e
   lb build noauto "${@}" 2>&1 | tee build.log
   ```

3. 创建 `iso/auto/clean`：
   ```sh
   #!/bin/sh
   set -e
   lb clean noauto "${@}"
   rm -f config/binary config/bootstrap config/chroot config/common config/source
   rm -f build.log
   ```

4. 给三个文件加可执行权限：
   ```powershell
   git add iso/auto
   git update-index --chmod=+x iso/auto/config iso/auto/build iso/auto/clean
   ```

5. 创建构建脚本 `scripts/build-iso.sh`：
   ```bash
   #!/usr/bin/env bash
   # 作用：在 Debian trixie 中构建 MengOS ISO，输出到 dist/
   set -euo pipefail
   VERSION="${MENGOS_VERSION:-0.0.1-dev}"
   ROOT="$(cd "$(dirname "$0")/.." && pwd)"
   cd "$ROOT/iso"
   lb clean --purge || true
   lb config
   lb build
   mkdir -p "$ROOT/dist"
   ISO_SRC="$(ls -1 live-image-amd64*.iso | head -n1)"
   ISO_DST="$ROOT/dist/MengOS-${VERSION}-amd64.iso"
   mv "$ISO_SRC" "$ISO_DST"
   cp live-image-amd64.packages "$ROOT/dist/MengOS-${VERSION}-amd64.packages.txt" || true
   cd "$ROOT/dist"
   sha256sum "$(basename "$ISO_DST")" > "$(basename "$ISO_DST").sha256"
   ls -lh
   cat ./*.sha256
   ```
   并加可执行权限（`git update-index --chmod=+x scripts/build-iso.sh`）。

6. 创建 `.github/workflows/build-iso.yml`：
   ```yaml
   name: build-iso
   on:
     workflow_dispatch:
     pull_request:
       paths: ["iso/**", "scripts/build-iso.sh", ".github/workflows/build-iso.yml"]
     push:
       branches: [main]
       paths: ["iso/**", "scripts/build-iso.sh", ".github/workflows/build-iso.yml"]
   jobs:
     build:
       runs-on: ubuntu-latest
       timeout-minutes: 120
       container:
         image: debian:trixie
         options: --privileged
       steps:
         - name: 安装构建工具
           run: |
             apt-get update
             apt-get install -y git ca-certificates live-build debootstrap squashfs-tools xorriso \
               grub-pc-bin grub-efi-amd64-bin mtools dosfstools syslinux syslinux-common isolinux
         - uses: actions/checkout@v4
         - name: 构建 ISO
           env:
             MENGOS_VERSION: 0.0.1-dev.${{ github.run_number }}
           run: bash scripts/build-iso.sh
         - name: 上传构建日志
           if: always()
           uses: actions/upload-artifact@v4
           with:
             name: build-log
             path: iso/build.log
         - name: 上传 ISO
           uses: actions/upload-artifact@v4
           with:
             name: mengos-iso
             path: |
               dist/*.iso
               dist/*.sha256
               dist/*.packages.txt
             retention-days: 14
             compression-level: 0
   ```

7. 推送并等待（构建大约需要 20–40 分钟）：
   ```powershell
   git add -A
   git commit -m "feat(iso): minimal bootable live ISO with Xfce"
   git push -u origin task/T3-iso
   gh pr create --base main --head task/T3-iso --title "T3: minimal bootable ISO" --body "见 docs/STATUS.md"
   gh run watch
   ```

8. 构建失败时：
   - 运行 `gh run view --log-failed`，找到**第一条**真正的错误（通常是 `E:` 开头或 `error` 字样），不要只看最后一行。
   - 常见原因：脚本是 CRLF 换行（检查 `.gitattributes`）、脚本没有可执行权限、包名错误。

9. 成功后，在汇报中写出：ISO 文件名、大小、SHA256（从 Actions 日志的 `cat ./*.sha256` 一行复制）。

**完成标准**：Actions 绿色；artifact `mengos-iso` 中有 `.iso` 和 `.sha256` 文件。

**本任务的验收清单**（这一节请完整写进汇报，用户要照着做）：

| 编号 | 你要做的操作 | 应该看到的结果 | 如果不对，请发给我 |
|---|---|---|---|
| A1 | 打开汇报中的 Actions 链接，页面底部 Artifacts 里下载 `mengos-iso`，解压 | 得到一个 `.iso` 文件和一个 `.sha256` 文件 | 截图 |
| A2 | 在 PowerShell 中运行 `Get-FileHash .\MengOS-*.iso -Algorithm SHA256` | 输出的哈希值与 `.sha256` 文件内容一致（大小写不同没关系） | 两个值的截图 |
| A3 | 打开 VMware → 创建新的虚拟机 → 典型 → 安装程序光盘映像文件选这个 ISO → 客户机操作系统选“Linux / Debian 12.x 64 位” → 名称 MengOS-T3 → 磁盘 60GB → 自定义硬件：内存 6GB、处理器 4 核 → 完成 | 虚拟机创建成功 | 报错截图 |
| A4 | 关机状态下：虚拟机设置 → 选项 → 高级 → 固件类型选 **UEFI**，**不勾选**安全引导 | 设置保存成功 | — |
| A5 | 启动虚拟机，在启动菜单选第一项 | 1–3 分钟内进入 Xfce 桌面，**不需要输入密码** | 卡住画面的截图 |
| A6 | 在桌面上移动鼠标、打开左上角菜单 | 鼠标正常，菜单能打开 | 截图 |
| A7 | 拖动 VMware 窗口边缘改变大小 | 桌面分辨率跟着变化 | 不变的话说明一下 |
| A8 | 关机，把固件类型改成 **BIOS**，重新启动一次 | 同样能进入桌面 | 截图 |

---

### T4：中文、输入法、常用软件、zsh

**目标**：系统默认中文界面，能用拼音输入中文，有浏览器、zsh 终端。

**分支**：`task/T4-chinese`

**步骤**：

1. 在 `iso/config/package-lists/mengos.list.chroot` **末尾追加**：
   ```text
   # ===== 中文 =====
   locales
   fonts-noto-cjk
   fonts-noto-color-emoji
   fcitx5
   fcitx5-chinese-addons
   fcitx5-frontend-gtk3
   fcitx5-frontend-gtk4
   fcitx5-frontend-qt5
   fcitx5-config-qt
   im-config
   # ===== 终端与 Shell =====
   xfce4-terminal
   zsh
   zsh-autosuggestions
   zsh-syntax-highlighting
   fzf
   git
   python3
   btop
   # ===== 工具 =====
   xfce4-screenshooter
   ```
   说明：选择 `fcitx5-chinese-addons`（自带简体拼音，开箱即用）。在 `docs/DECISIONS.md` 记录这一条。

2. 修改 `iso/auto/config` 的 `--bootappend-live` 一行，改为：
   ```text
   --bootappend-live "boot=live components username=user hostname=mengos locales=zh_CN.UTF-8 keyboard-layouts=us timezone=Asia/Shanghai" \
   ```

3. 创建 hook 脚本 `iso/config/hooks/normal/0100-mengos-chinese.hook.chroot`（会在构建时于系统内部执行）：
   ```bash
   #!/bin/sh
   set -e
   # 生成中文和英文 locale
   sed -i 's/^# *zh_CN.UTF-8 UTF-8/zh_CN.UTF-8 UTF-8/' /etc/locale.gen
   sed -i 's/^# *en_US.UTF-8 UTF-8/en_US.UTF-8 UTF-8/' /etc/locale.gen
   locale-gen
   update-locale LANG=zh_CN.UTF-8
   # 默认输入法框架设为 fcitx5
   im-config -n fcitx5 || true
   # 新用户默认 shell 为 zsh
   sed -i 's|^DSHELL=.*|DSHELL=/usr/bin/zsh|' /etc/adduser.conf || true
   sed -i 's|^SHELL=.*|SHELL=/usr/bin/zsh|' /etc/default/useradd || true
   ```
   加可执行权限。

4. 创建新用户的默认 zsh 配置 `iso/config/includes.chroot/etc/skel/.zshrc`：
   ```zsh
   # MengOS 默认 zsh 配置
   autoload -Uz compinit && compinit
   HISTFILE=~/.zsh_history
   HISTSIZE=10000
   SAVEHIST=10000
   setopt HIST_IGNORE_DUPS SHARE_HISTORY
   PROMPT='%F{cyan}%n@%m%f %F{yellow}%~%f %# '
   [ -f /usr/share/zsh-autosuggestions/zsh-autosuggestions.zsh ] && source /usr/share/zsh-autosuggestions/zsh-autosuggestions.zsh
   [ -f /usr/share/doc/fzf/examples/key-bindings.zsh ] && source /usr/share/doc/fzf/examples/key-bindings.zsh
   [ -f /usr/share/zsh-syntax-highlighting/zsh-syntax-highlighting.zsh ] && source /usr/share/zsh-syntax-highlighting/zsh-syntax-highlighting.zsh
   ```
   注意：路径要在 CI 里用 `dpkg -L zsh-autosuggestions`、`dpkg -L fzf`、`dpkg -L zsh-syntax-highlighting` 核实。核实方法：在 `check-packages.yml` 中临时加一步安装这些包并打印 `dpkg -L` 结果，确认后删掉这一步。

5. 关于 Live 用户的 shell：Live 用户 `user` 是开机时由 live-config 创建的，**不一定**会使用上面设置的 zsh。本任务**不要**为此另写复杂脚本，只保证“安装后新建的用户”默认用 zsh（T5 验收）。在汇报第 5 节写明：“Live 用户的默认 shell 未确认，请看验收 A6 的结果。”

6. 推送、等待构建、开 PR（同 T3 第 7 步，提交信息 `feat(iso): Chinese locale, fcitx5 pinyin, zsh`）。

7. 构建成功后，从 artifact 的 `.packages.txt` 中确认 `fcitx5-chinese-addons`、`zsh`、`firefox-esr`、`fonts-noto-cjk` 确实在里面，把这几行原文贴进汇报。

**完成标准**：构建成功；`.packages.txt` 包含上述包。

**本任务的验收清单**：
| 编号 | 你要做的操作 | 应该看到的结果 | 如果不对，请发给我 |
|---|---|---|---|
| A1 | 下载新 ISO，核对 SHA256（同 T3 的 A2） | 一致 | — |
| A2 | 在 T3 建好的虚拟机设置里，把光驱换成新 ISO，启动 | 进入桌面 | 截图 |
| A3 | 看菜单和窗口文字 | 是中文 | 截图 |
| A4 | 打开 Mousepad（文本编辑器），按 `Ctrl+空格` 切换输入法，输入 `nihao` | 出现候选框，能选出“你好” | 截图 |
| A5 | 打开 Firefox，访问 https://www.debian.org | 页面正常显示，中文不乱码 | 截图 |
| A6 | 打开终端，输入 `echo $SHELL` 回车 | 记录输出（`/usr/bin/zsh` 或 `/bin/bash`） | 输出原文 |
| A7 | 在终端输入 `gi` 然后按 Tab | 能补全出 `git` 等命令 | 截图 |
| A8 | 在宿主机复制一段文字，到虚拟机的 Mousepad 粘贴 | 能粘贴 | 说明结果 |
| A9 | 打开 YouTube 或任意有声音的网页 / 系统音量调节 | 有声音，音量图标可调 | 说明结果 |

---

### T5：图形安装器 Calamares（安装到硬盘）

**目标**：Live 桌面上有“安装 MengOS”图标，能用 Calamares 安装到虚拟硬盘，默认使用 Btrfs 文件系统，重启后从硬盘进入系统，用密码登录。

**分支**：`task/T5-installer`

**步骤**：

1. 软件包清单末尾追加：
   ```text
   # ===== 安装器 =====
   calamares
   calamares-settings-debian
   btrfs-progs
   snapper
   grub-efi-amd64-bin
   grub-pc-bin
   efibootmgr
   ```

2. **先调查，再修改**。在 CI 中临时加一个步骤（可放在 `check-packages.yml`），安装 `calamares-settings-debian`，并打印以下内容，把结果贴进汇报：
   ```bash
   apt-get install -y calamares-settings-debian
   dpkg -L calamares-settings-debian
   cat /etc/calamares/settings.conf
   cat /etc/calamares/modules/partition.conf
   cat /usr/sbin/bootloader-config 2>/dev/null || cat /usr/lib/calamares/*bootloader* 2>/dev/null || true
   ```
   你要从输出中弄清楚：
   - `partition.conf` 中默认文件系统的配置项叫什么名字（通常是 `defaultFileSystemType`）；
   - 安装引导程序时需要哪些包，是从网络下载还是从 ISO 里取。
   调查完后删除这个临时步骤。

3. 根据调查结果，创建 hook `iso/config/hooks/normal/0200-mengos-calamares.hook.chroot`，把默认文件系统改成 btrfs。示例（**配置项名称以第 2 步实际看到的为准**）：
   ```bash
   #!/bin/sh
   set -e
   CONF=/etc/calamares/modules/partition.conf
   if [ -f "$CONF" ]; then
     sed -i 's/^defaultFileSystemType:.*/defaultFileSystemType: "btrfs"/' "$CONF"
     grep -n "defaultFileSystemType" "$CONF"
   else
     echo "找不到 $CONF" >&2
     exit 1
   fi
   ```
   加可执行权限。

4. 若第 2 步发现引导程序安装需要联网下载，在汇报“不确定”一节写明，并在验收清单中要求用户安装时保持 NAT 网络连接。**不要自己发明复杂的离线方案**，先让用户测一次再说。

5. 修改安装器显示的名称：如果 `settings.conf` 或 `branding` 目录中有 “Debian” 字样的产品名，**本任务不改**（T6 再处理），避免改坏。

6. 推送、构建、开 PR（提交信息 `feat(iso): Calamares installer with btrfs default`）。

**完成标准**：构建成功；构建日志中 hook 的 `grep` 输出显示 `defaultFileSystemType: "btrfs"`（把这行原文贴进汇报）。

**本任务的验收清单**（这是最重要的一次验收，请写得非常完整）：
| 编号 | 你要做的操作 | 应该看到的结果 | 如果不对，请发给我 |
|---|---|---|---|
| A1 | 新建一台虚拟机 MengOS-T5（配置同 T3 的 A3、A4，UEFI），网络用 NAT，用新 ISO 启动 | 进入 Live 桌面 | 截图 |
| A2 | 双击桌面上的安装图标（或菜单中“Install Debian / 安装系统”） | Calamares 安装器打开 | 截图 |
| A3 | 语言选“简体中文”，时区选上海，键盘默认 | 能进入下一步 | — |
| A4 | 分区页选“抹除磁盘”，看文件系统下拉框 | 默认是 **btrfs** | 截图 |
| A5 | 用户页：填写你的名字、用户名、**设置一个密码**，**不要**勾选自动登录 | 能进入下一步 | — |
| A6 | 确认并开始安装 | 进度条走完，提示安装完成，无红色报错 | 报错截图；并在终端运行 `cat ~/.cache/calamares/session.log` 或 `sudo cat /root/.cache/calamares/session.log` 拍照/复制 |
| A7 | 关机 → 虚拟机设置 → CD/DVD 取消勾选“启动时连接” → 开机 | 从硬盘启动，出现 LightDM 登录界面 | 截图 |
| A8 | 输入你设置的密码登录 | 进入中文 Xfce 桌面 | 截图 |
| A9 | 打开终端运行 `findmnt /` | `FSTYPE` 一列显示 `btrfs` | 输出原文 |
| A10 | 运行 `echo $SHELL` | 显示 `/usr/bin/zsh` | 输出原文 |
| A11 | 运行 `systemctl --failed` | 显示 `0 loaded units listed`（或列出失败的服务） | 输出原文 |
| A12 | 运行 `sudo apt update` | 能正常更新软件源 | 输出最后几行 |

---

### T6：外观

**目标**：简洁的浅色主题、MengOS 壁纸、顶部单面板、桌面图标。**不准使用 Apple 的图标、字体、壁纸或商标。**

**分支**：`task/T6-look`

**要求**：

1. 软件包清单追加：`greybird-gtk-theme`、`elementary-xfce-icon-theme`（先用 `check-packages.sh` 验证存在）。
2. 壁纸：用 SVG 自己画一张简单的渐变背景（浅蓝到浅灰），存为 `iso/config/includes.chroot/usr/share/backgrounds/mengos/default.svg`。**必须是你自己写的 SVG 代码，不准从网上下载图片。**
3. 默认桌面配置放在 `iso/config/includes.chroot/etc/xdg/xfce4/xfconf/xfce-perchannel-xml/` 下，至少包括：
   - `xsettings.xml`：GTK 主题 Greybird，图标主题 elementary-xfce；
   - `xfwm4.xml`：窗口主题 Greybird，启用合成器（`use_compositing` 为 true）；
   - `xfce4-desktop.xml`：壁纸路径指向上面的 SVG；桌面显示“主文件夹”“文件系统”“回收站”图标；
   - `xfce4-panel.xml`：**只保留一个顶部面板**，包含：Whisker 菜单、窗口按钮、通知区域、PulseAudio 音量插件、电源管理插件、时钟。**删除底部面板。**
4. 每个 XML 文件**先在 CI 中用 `xmllint --noout` 检查语法**（在 `build-iso.yml` 构建前加一步：`apt-get install -y libxml2-utils && find iso/config/includes.chroot -name '*.xml' -print0 | xargs -0 -r xmllint --noout`）。
5. 面板插件的 XML 写法：先在 CI 中安装 `xfce4-panel`，打印 `/etc/xdg/xfce4/panel/default.xml` 原文作参考，基于它修改，**不要凭空编写**。
6. 提交信息：`feat(look): MengOS theme, wallpaper and top panel`。

**本任务的验收清单**：
| 编号 | 你要做的操作 | 应该看到的结果 | 如果不对，请发给我 |
|---|---|---|---|
| A1 | 用新 ISO 启动 Live | 渐变壁纸、只有顶部一个面板 | 截图 |
| A2 | 看桌面 | 有主文件夹、文件系统、回收站图标 | 截图 |
| A3 | 打开几个窗口 | 窗口有阴影，主题一致 | 截图 |
| A4 | 启动后是否弹出“面板插件错误”之类的对话框 | 没有 | 截图 |
| A5 | 在 Thunar 中删除一个文件，打开回收站，恢复它 | 能删除、能恢复 | 说明结果 |
| A6 | 告诉我你对外观的意见 | — | 文字 |

---

### T7：Rust 工程骨架

**目标**：建立 Rust 工作区和 `feather-core` 库，在 CI 中编译和测试。

**分支**：`task/T7-rust`

**重要说明**：用户 Windows 上**不需要**安装 Rust。所有编译在 CI 中进行。

**步骤**：

1. 创建目录结构：
   ```text
   rust/
   ├── Cargo.toml            # 工作区
   ├── rust-toolchain.toml   # 固定 Rust 版本
   └── crates/
       └── feather-core/
           ├── Cargo.toml
           └── src/lib.rs
   ```

2. `rust/Cargo.toml`：
   ```toml
   [workspace]
   resolver = "2"
   members = ["crates/*"]

   [workspace.package]
   version = "0.0.1"
   edition = "2021"
   license = "MIT"
   ```

3. `rust/rust-toolchain.toml`：先查 Docker Hub 上 `rust` 官方镜像当前可用的 trixie 标签（例如 `rust:1.xx-trixie`），把版本号写在这里，并在 CI 中使用**同一版本**：
   ```toml
   [toolchain]
   channel = "1.xx.0"   # 替换为实际版本
   components = ["rustfmt", "clippy"]
   ```

4. `feather-core` 第一版只放最基础的东西（不要一次写太多）：
   - `TaskId`、`BotId`：包装 `String` 的结构体（newtype），实现 `Display`；
   - `TaskState` 枚举：`Queued`、`Running`、`Succeeded`、`Failed`、`Cancelled`；
   - 函数 `TaskState::can_transition_to(&self, next: &TaskState) -> bool`，规则：
     - `Queued` → `Running` 或 `Cancelled`
     - `Running` → `Succeeded`、`Failed` 或 `Cancelled`
     - 其他任何转换都返回 `false`
   - 至少 5 个单元测试，覆盖合法和非法转换。
   - 依赖只允许 `serde`（带 `derive` 特性），用 `cargo add` 添加，不要手写版本号。

5. 创建 `.github/workflows/rust.yml`：
   ```yaml
   name: rust
   on:
     push:
       branches: ["**"]
       paths: ["rust/**", ".github/workflows/rust.yml"]
     pull_request:
       paths: ["rust/**", ".github/workflows/rust.yml"]
   jobs:
     check:
       runs-on: ubuntu-latest
       container:
         image: rust:1.xx-trixie   # 与 rust-toolchain.toml 一致
       defaults:
         run:
           working-directory: rust
       steps:
         - uses: actions/checkout@v4
         - run: rustup component add rustfmt clippy
         - run: cargo fmt --all -- --check
         - run: cargo clippy --workspace --all-targets -- -D warnings
         - run: cargo test --workspace
   ```

6. `Cargo.lock` **必须提交**。由于本地没有 Rust，第一次推送后从 CI 中生成：在工作流里临时加一步 `cat Cargo.lock`，把内容复制回本地文件提交；或者让 CI 生成后上传 artifact，下载提交。确认 lock 已提交后删除临时步骤。

7. 提交信息：`feat(rust): workspace and feather-core basics`。

**完成标准**：`rust` 工作流绿色；汇报中贴出 `cargo test` 输出中的 `test result: ok. N passed` 一行原文。

**本任务的验收清单**：
| 编号 | 操作 | 应该看到 |
|---|---|---|
| A1 | 打开 rust 工作流的运行链接 | 绿色对勾 |
| A2 | 点开 `cargo test` 步骤 | 有 `test result: ok`，通过数 ≥ 5 |
| A3 | 在 GitHub 网页查看 `rust/Cargo.lock` | 文件存在 |

---

### T8：FeatherTerminal 第一版

**目标**：用 Rust + GTK4 + VTE 写一个窗口，里面运行**真实的 zsh**。本任务**只做终端本身**，不做侧栏。

**分支**：`task/T8-terminal`

**要求**：

1. 新建 crate `rust/crates/feather-terminal`（二进制程序）。
2. 依赖添加方式：
   ```text
   cargo add vte4
   cargo add gtk4 --rename gtk   （版本必须与 vte4 依赖的 gtk4 主版本一致）
   ```
   添加后在 CI 中运行 `cargo tree -i gtk4`，确认**只有一个** gtk4 版本，把输出贴进汇报。
3. CI 中编译需要系统库。在 `rust.yml` 的 steps 开头加：
   ```yaml
   - run: apt-get update && apt-get install -y libgtk-4-dev libvte-2.91-gtk4-dev pkg-config
   ```
4. 功能（逐项实现，每项都必须是真实功能）：
   - 窗口标题 “FeatherTerminal”，默认大小 1000×650；
   - 窗口内是一个 `vte4::Terminal`，用 `spawn_async` 启动 `/usr/bin/zsh`（如果不存在则用 `$SHELL`，再不存在用 `/bin/bash`），工作目录为用户主目录；
   - **函数签名以 docs.rs 上你实际锁定的 vte4 版本为准**，在汇报中写出你查阅的 docs.rs 链接；
   - zsh 退出时关闭窗口；
   - 快捷键：`Ctrl+Shift+C` 复制，`Ctrl+Shift+V` 粘贴（用 VTE 自带的复制粘贴方法）；
   - `Ctrl+C` **不要拦截**，让它传给终端里的程序。
5. **禁止**：用 `TextView` 或 `Label` 模拟终端；禁止自己写命令解析；禁止“输入框 + 发送按钮”。
6. CI 中把编译出的程序作为 artifact 上传（`cargo build --release -p feather-terminal`，上传 `rust/target/release/feather-terminal`）。
7. 提交信息：`feat(terminal): GTK4 + VTE window running real zsh`。

**完成标准**：rust 工作流绿色；release 二进制已上传；`cargo tree -i gtk4` 只有一个版本。

**本任务的验收清单**：
| 编号 | 操作 | 应该看到 |
|---|---|---|
| A1 | 打开 rust 工作流链接 | 绿色对勾，Artifacts 中有 feather-terminal |
| A2 | 阅读汇报第 3 节 | 有 `cargo tree -i gtk4` 输出和 docs.rs 链接 |
| A3 | （本任务不需要在 VMware 测试，T9 会装进 ISO 一起测） | — |

---

### T9：把 FeatherTerminal 装进 ISO

**目标**：把 T8 的程序打成 `.deb`，装进 ISO，桌面上有图标，双击打开。

**分支**：`task/T9-terminal-iso`

**要求**：

1. 用 `cargo-deb` 打包。在 `feather-terminal/Cargo.toml` 中加入 `[package.metadata.deb]`：
   - `maintainer`：用户的 GitHub 用户名；
   - `depends = "$auto, zsh"`；
   - `assets`：二进制装到 `usr/bin/feather-terminal`，`.desktop` 文件装到 `usr/share/applications/mengos-terminal.desktop`。
2. 创建 `rust/crates/feather-terminal/assets/mengos-terminal.desktop`：
   ```ini
   [Desktop Entry]
   Type=Application
   Name=FeatherTerminal
   Name[zh_CN]=FeatherTerminal 终端
   Comment=MengOS terminal
   Exec=feather-terminal
   Icon=utilities-terminal
   Terminal=false
   Categories=System;TerminalEmulator;
   ```
3. 修改 `build-iso.yml`，改为两个 job：
   - `build-deb`：在 `rust:1.xx-trixie` 容器中安装依赖，`cargo install cargo-deb --locked`，执行 `cargo deb -p feather-terminal`，上传 `.deb` 为 artifact；
   - `build-iso`：`needs: build-deb`，下载 `.deb` 到 `iso/config/packages.chroot/`（live-build 会自动安装这个目录里的 deb），然后构建 ISO。
   - 同时把 `build-iso.yml` 的触发路径加上 `rust/**`。
4. 让 Live 桌面上出现图标：创建 hook，把 `.desktop` 复制到 `/etc/skel/Desktop/`（新用户桌面目录）并加可执行权限；Xfce 可能提示“不受信任的启动器”，在汇报中如实写明用户会看到什么。
5. `.gitignore` 中加入 `/iso/config/packages.chroot/*.deb`（deb 只在 CI 中生成，不提交）。
6. 构建成功后，在 `.packages.txt` 中找到 `feather-terminal` 那一行贴进汇报。
7. 提交信息：`feat(iso): ship FeatherTerminal in the ISO`。

**本任务的验收清单**：
| 编号 | 你要做的操作 | 应该看到的结果 | 如果不对，请发给我 |
|---|---|---|---|
| A1 | 用新 ISO 启动 Live | 桌面上有 FeatherTerminal 图标 | 截图 |
| A2 | 双击图标（如提示“不受信任”，点“标记为可执行/信任并启动”） | 打开 FeatherTerminal 窗口 | 截图 |
| A3 | 输入 `echo hello` 回车 | 显示 `hello` | 截图 |
| A4 | 输入 `python3 -c 'print(42)'` 回车 | 显示 `42` | 截图 |
| A5 | 输入 `ping -c 3 debian.org` 回车，运行中按 `Ctrl+C` | ping 被中断 | 截图 |
| A6 | 用鼠标选中一段文字，按 `Ctrl+Shift+C`，再到 Mousepad 粘贴 | 能粘贴 | 说明 |
| A7 | 输入 `btop` 回车，然后按 `q` 退出 | btop 正常显示、能退出 | 截图 |
| A8 | 在终端里按 `Ctrl+空格`，输入 `nihao` | 出现中文候选框 | 截图 |
| A9 | 输入 `exit` | 窗口关闭 | 说明 |

**T9 完成后**：整个第一批任务结束。代理在汇报最后写：“第一批任务 T0–T9 已全部完成，请用户找任务书作者生成第二批任务卡（侧栏、FeatherBot 等）。”

---

# MengOS 第二批任务卡（T10–T16）：验收收尾 + FeatherTerminal 侧栏

> **给执行方**：本文件是第二批任务卡。请先把全文**追加**到 `docs/TASKBOOK.md` 末尾（在一个单独的提交中完成，提交信息 `docs: add batch 2 task cards`），然后只执行用户指定的任务。
> 第一部分规则（`AGENTS.md`）继续有效。汇报格式继续使用 7 段格式。
> 系统标识用小写 `mengos`，组件名保留 `Feather*`。

---

## 第零部分：派发方对第一批汇报第 8 节的决定

| 问题 | 决定 |
|---|---|
| 1. 第二批任务卡 | 见本文件 T10–T16。FeatherBot 等 AI 功能放到第三批，本批不做 |
| 2. 安装器改中文名 | **要改**。在 T10 完成 |
| 3. 密码策略 | **保持“任意非空密码”**（这是个人虚拟机系统）。在 `docs/DECISIONS.md` 记录这条决定及原因，本批不再改动 |
| 4. 本地 Docker 构建 | **不做**。改用 T10 的“只下载 .deb 更新已安装虚拟机”方案，从根本上减少 ISO 下载 |
| 5. 分支清理 | **允许**删除已合并的远端分支 `task/T2-ci` … `task/T9-terminal-iso`、`fix/acceptance-1`、`tmp/T6-probe`，以及本地的 `tmp/T6-probe`。删除前先用 `git branch -r --merged origin/main` 确认它们都已合并；**未合并的分支一律不删**，列出来汇报 |
| 风险 8：build-iso 重复触发 | 在 T10 修改触发条件 |

---

## 第一部分：本批新增规则（与 AGENTS.md 一起遵守）

### 1. 新的验收方式：尽量不下载 ISO

用户网络慢，1.8G 的 ISO 不能每个任务都下载。从 T11 开始：

- **只改了 FeatherTerminal（`rust/**`）的任务**：用户在**已经安装好 MengOS 的虚拟机**中，用 T10 建立的更新命令下载约 200KB 的 `.deb` 安装，然后验收。**不需要下载 ISO。**
- **改了 `iso/**` 的任务**：才需要下载新 ISO。
- 每个任务的验收清单第一行必须写明：**本次验收需要下载 ISO 还是只需要更新 .deb**。

### 2. CI 截图是每个 GUI 任务的必备证据

从 T10 起，CI 会在虚拟显示器（Xvfb）里启动 FeatherTerminal 并截图。每个改动 GUI 的任务，汇报第 3 节必须附上截图 artifact 的链接，并**用文字描述截图里能看到什么**。截图只证明程序能启动、画面大致正确，**不代替用户验收**。

### 3. GTK 程序不能卡住界面

- 运行外部命令（`git`、读取大目录、解析 `/proc`）**不准在 GTK 主线程里同步执行**。
- 做法：在后台线程或 `gio::spawn_blocking` 中执行，用 `async-channel` crate 把结果发回，在 `glib::spawn_future_local` 中接收并更新界面。
- **不要使用 `glib::MainContext::channel`**：新版 glib 已经删除了这个接口。
- 任何外部命令失败时，界面显示错误信息（例如“git 执行失败：……”），不准崩溃，不准显示假数据。

### 4. 代码组织

- 跟界面无关、可以单独测试的逻辑（解析 diff、解析 `/proc/net/tcp`、统计历史命令等），放在 `feather-terminal` 内单独的模块中（如 `src/model/`），并写单元测试。
- 单元测试用的样例数据放在 `rust/crates/feather-terminal/tests/fixtures/`，**只能在测试里使用**，不准出现在正式运行的界面中。
- 每个任务结束时 `cargo fmt`、`cargo clippy -D warnings`、`cargo test` 必须全部通过。

---

## 第二部分：任务总览

| 任务 | 名称 | 改动范围 | 用户验收方式 |
|---|---|---|---|
| T10 | 收尾 + 提速 | iso + CI + rust | **下载一次 ISO**，完整安装一次（这是后续所有验收的基础） |
| T11 | 多标签 + 搜索 + 当前目录跟踪 | rust | 更新 .deb |
| T12 | 右侧侧栏骨架 | rust | 更新 .deb |
| T13 | 侧栏：文件树与预览 | rust | 更新 .deb |
| T14 | 侧栏：文件更改（Git Diff） | rust | 更新 .deb |
| T15 | 侧栏：网络连接 | rust | 更新 .deb |
| T16 | 侧栏：个人资料 + 第二批收尾 | rust + iso | 下载一次 ISO |

---

## 第三部分：任务卡

### T10：收尾与提速

**分支**：`task/T10-polish`

**目标**：处理第一批遗留问题；建立“只更新 .deb”的快速验收通道；CI 增加 GUI 截图；用户在一个干净的 ISO 上完整验收一次。

**步骤**：

1. **分支清理**（按第零部分第 5 条执行）：
   ```powershell
   git fetch --prune
   git branch -r --merged origin/main
   ```
   只删除输出中出现、且属于允许清单的分支：
   ```powershell
   git push origin --delete task/T2-ci
   # ……逐个删除，每条命令的输出都要贴进汇报
   git branch -D tmp/T6-probe
   ```

2. **build-iso 触发条件**：修改 `.github/workflows/build-iso.yml`，触发条件改为：
   - `pull_request`（路径过滤保持不变）
   - `push` 到 `main`（路径过滤保持不变）
   - `workflow_dispatch`
   - **删除对任意分支 push 的触发**。
   修改后在汇报里写明：一次 PR 推送只会触发一次 build-iso。

3. **安装器中文名**：
   - 先在 CI 中查清安装器图标的 `.desktop` 文件实际路径（`dpkg -L calamares-settings-debian | grep desktop`），贴进汇报。
   - 用 hook 修改它：`Name=安装 MengOS`，`Name[zh_CN]=安装 MengOS`，`Comment=将 MengOS 安装到硬盘`。图标保持系统自带的安装图标即可，**不要自己画**。
   - 如果 Live 桌面上的安装图标是另一个副本（在 `/etc/skel/Desktop` 或 live-config 生成），也要一起改；查不清楚时在汇报第 5 节说明。

4. **建立 .deb 快速更新通道**（**用户已同意**在本仓库创建一个名为 `dev-latest` 的**预发布版本（pre-release）**，专门存放最新的 .deb）：
   - 在 `rust.yml` 中新增一个 job `publish-deb`：仅在 `push` 到 `main` 时运行；用 `cargo deb` 打包 `feather-terminal`；然后用 `gh release` 把 deb 上传到 tag `dev-latest` 的预发布版本，**覆盖同名旧文件**（`gh release upload dev-latest <文件> --clobber`）。如果 release 不存在，先 `gh release create dev-latest --prerelease --title "dev-latest" --notes "自动构建，仅供开发验收"`。
   - 上传的文件名固定为 `feather-terminal_latest_amd64.deb`（另外再上传一个带版本号的副本也可以）。
   - 工作流需要 `permissions: contents: write`。使用 `GITHUB_TOKEN`，**不准使用个人 Token**。
   - 在仓库中新增脚本 `iso/config/includes.chroot/usr/local/bin/mengos-update-terminal`（安装后的系统里就会自带这个命令；**现有虚拟机**里，用户按验收清单手动创建一次）：
     ```bash
     #!/usr/bin/env bash
     # 作用：下载并安装最新的 FeatherTerminal 开发版
     set -euo pipefail
     URL="https://github.com/zemeng5208/MengOS/releases/download/dev-latest/feather-terminal_latest_amd64.deb"
     TMP="$(mktemp -d)"
     echo "正在下载：$URL"
     wget -q --show-progress -O "$TMP/feather-terminal.deb" "$URL"
     sudo apt install -y "$TMP/feather-terminal.deb"
     dpkg -s feather-terminal | grep -E '^(Package|Version):'
     rm -rf "$TMP"
     echo "更新完成。请关闭所有 FeatherTerminal 窗口后重新打开。"
     ```
     加可执行权限（`git update-index --chmod=+x`）。确认 `wget` 在包清单中，没有就加上。
   - 为了让用户能看出装的是不是最新版：deb 的版本号改为 `0.0.1+<CI 运行号>`，例如 `0.0.1+31`（在 CI 中用 `cargo deb --deb-version` 参数设置，具体参数名以 `cargo deb --help` 实际输出为准）。
   - FeatherTerminal 窗口标题改为 `FeatherTerminal <版本号>`，版本号在编译时由 CI 用环境变量传入（例如 `option_env!("MENGOS_BUILD")`，没有时显示 `dev`）。

5. **CI 截图**：在 `rust.yml` 中新增 job `gui-smoke`（在 `debian:trixie` 或 `rust:1.100.0-trixie` 容器中运行）：
   ```bash
   apt-get update
   apt-get install -y xvfb xauth imagemagick zsh libgtk-4-1 libvte-2.91-gtk4-0 dbus-x11 fonts-noto-cjk
   # 构建或下载 feather-terminal 二进制（与 check job 相同方式）
   export GSK_RENDERER=cairo
   export NO_AT_BRIDGE=1
   xvfb-run -a -s "-screen 0 1280x800x24" bash -c '
     ./feather-terminal &
     APP=$!
     sleep 8
     import -window root shot-start.png
     kill $APP || true
   '
   ```
   - 把 `shot-start.png` 作为 artifact `gui-smoke` 上传。
   - 如果程序在 8 秒内崩溃，job 必须失败（检查进程是否还活着）。
   - 以后的任务会在这个 job 里加更多截图（例如自动输入命令后的截图）。如何向终端自动输入：用 `xdotool type` 和 `xdotool key Return`（安装 `xdotool`），先用 `xdotool search --name FeatherTerminal windowactivate` 激活窗口。本任务先做到：启动 → 输入 `echo hello-from-ci` → 回车 → 截图 `shot-echo.png`。

6. **记录密码策略决定**到 `docs/DECISIONS.md`。

7. 提交信息：`chore: batch-1 polish, deb fast channel, CI GUI smoke`。合并后确认 main 上 `rust.yml` 的 `publish-deb` 已成功，并在汇报中给出 release 页面链接和 deb 文件大小。

**完成标准**：
- build-iso、rust（含 gui-smoke、publish-deb）全部成功；
- `https://github.com/zemeng5208/MengOS/releases/tag/dev-latest` 存在，有 `feather-terminal_latest_amd64.deb`；
- `shot-echo.png` 中能看到 `hello-from-ci`（在汇报中描述）；
- 新 ISO 已构建。

**本任务的验收清单**（这一轮请用户**完整做一次**，以后的任务都建立在这台虚拟机上）：

| 编号 | 你要做的操作 | 应该看到的结果 | 如果不对，请发给我 |
|---|---|---|---|
| A0 | **本次需要下载 ISO**（约 1.8G）。下载 artifact，`Get-FileHash` 核对 SHA256 | 一致 | 两个值 |
| A1 | 新建虚拟机 `MengOS-dev`（4 核 / 6GB / 60GB / UEFI / 不勾安全引导 / NAT），用新 ISO 启动 | 进入 Live 桌面，壁纸是 MengOS 的渐变壁纸 | 截图 |
| A2 | 看桌面上的安装图标 | 名字是“安装 MengOS” | 截图 |
| A3 | 看顶部面板右侧 | 有网络图标、音量、输入法、时钟（虚拟机没有电池，看不到电池图标是正常的） | 截图 |
| A4 | 双击“安装 MengOS”，中文、上海时区、抹除磁盘（确认 btrfs）、设置用户名和密码、不勾自动登录，开始安装 | 安装完成，无报错 | 报错截图 + `session.log` |
| A5 | 关机，CD/DVD 取消“启动时连接”，开机 | 出现登录界面，密码登录后进入桌面，壁纸正确 | 截图 |
| A6 | 打开 FeatherTerminal，看窗口标题 | 显示 `FeatherTerminal 0.0.1+<数字>` | 截图 |
| A7 | 在终端里右键 | 弹出“复制 / 粘贴 / 全选 / 清屏”菜单 | 截图 |
| A8 | 在宿主机复制文字，到虚拟机终端右键 → 粘贴（如果不行，先在 VMware 菜单：虚拟机 → 设置 → 选项 → 客户机隔离，勾选“启用复制粘贴”，再试） | 能粘贴 | 说明结果 |
| A9 | 终端运行 `findmnt /`、`echo $SHELL`、`systemctl --failed` | btrfs、`/usr/bin/zsh`、0 个失败 | 输出原文 |
| A10 | 终端运行 `mengos-update-terminal` | 下载并安装成功，最后显示 `Version: 0.0.1+<数字>` | 输出原文 |
| A11 | 关机，在 VMware 中给这台虚拟机**拍一个快照**，命名 `T10-clean` | 快照成功（以后测坏了可以一键恢复） | — |

---

### T11：多标签 + 搜索 + 当前目录跟踪

**分支**：`task/T11-tabs`
**用户验收方式**：更新 .deb（不需要下载 ISO）

**要求**：

1. **多标签页**：
   - 使用 `gtk::Notebook`（或 libadwaita 的 TabView；**本任务不引入 libadwaita**，就用 Notebook）。
   - `Ctrl+Shift+T` 新建标签，`Ctrl+Shift+W` 关闭当前标签，`Ctrl+PageUp/PageDown` 切换。
   - 每个标签是一个独立的 `vte4::Terminal` + 独立的 zsh 进程。
   - 标签上有关闭按钮；标签标题显示当前目录的最后一级名称（见第 3 条）。
   - 某个标签里的 zsh 退出时，只关闭这个标签；最后一个标签关闭时关闭窗口。
2. **搜索**：
   - `Ctrl+Shift+F` 在终端上方显示搜索栏（`gtk::SearchBar` + `gtk::SearchEntry`），回车查找下一个，`Shift+回车` 查找上一个，`Esc` 关闭。
   - 使用 VTE 自带的搜索接口（`search_set_regex`、`search_find_next`、`search_find_previous`，以 docs.rs 上 vte4 0.10.0 的实际名称为准）。正则用 `vte4::Regex`，注意 PCRE2 的标志参数，输入内容要转义成普通文本匹配。
   - 找不到时搜索框显示红色或提示“未找到”。
3. **当前目录跟踪**：
   - 在 `spawn_async` 的回调中拿到 zsh 的 PID，保存到这个标签对应的结构体中。
   - 每 1 秒（`glib::timeout_add_seconds_local`）读取 `/proc/<PID>/cwd` 的链接目标，得到当前目录。读取失败时保持上一次的值。
   - 把“当前目录”做成这个标签对象的一个可读取的值，后续侧栏任务都要用到它。**要求**：写一个函数 `fn current_dir(&self) -> Option<PathBuf>`，并在代码注释中说明数据来源是 `/proc/<pid>/cwd`。
4. **右键菜单**增加“新建标签页”。
5. **gui-smoke** 增加截图：启动 → `Ctrl+Shift+T` → 在第二个标签输入 `cd /tmp` 回车 → 等 2 秒 → 截图 `shot-tabs.png`（应能看到两个标签，第二个标签标题为 `tmp`）。
6. 单元测试：把“从路径得到标签标题”（如 `/home/user` → `user`，`/` → `/`）写成纯函数并测试。
7. 提交信息：`feat(terminal): tabs, search and cwd tracking`。

**完成标准**：CI 全绿；`shot-tabs.png` 中能看到两个标签且第二个标题为 `tmp`（文字描述）。

**本任务的验收清单**：
| 编号 | 你要做的操作 | 应该看到的结果 | 如果不对，请发给我 |
|---|---|---|---|
| A0 | **只需更新 .deb**：在 MengOS-dev 虚拟机里打开任意终端，运行 `mengos-update-terminal` | 显示新的版本号 | 输出原文 |
| A1 | 打开 FeatherTerminal，按 `Ctrl+Shift+T` 三次 | 共 4 个标签 | 截图 |
| A2 | 在某个标签输入 `cd /etc` | 1–2 秒内该标签标题变为 `etc` | 截图 |
| A3 | `Ctrl+PageUp/PageDown` 切换标签 | 能切换 | — |
| A4 | 在某个标签输入 `exit` | 只关闭这个标签 | — |
| A5 | 运行 `ls /usr/bin`，按 `Ctrl+Shift+F`，输入 `python`，按回车几次 | 依次高亮匹配项；输入不存在的词时提示未找到 | 截图 |
| A6 | 按 `Esc` | 搜索栏关闭，焦点回到终端，可以继续打字 | — |
| A7 | 中文输入（`Ctrl+空格`，输入 `nihao`）在新标签中仍可用 | 出现候选框 | 截图 |

---

### T12：右侧侧栏骨架

**分支**：`task/T12-sidebar`
**用户验收方式**：更新 .deb

**要求**：

1. 窗口布局改为 `gtk::Paned`（水平）：**左边是 T11 的标签页终端，右边是侧栏**。
   - 侧栏默认宽度 360 像素，可以拖动分隔线调整；最小 260 像素。
   - `Ctrl+Shift+B` 显示/隐藏侧栏；隐藏后终端占满窗口。
   - 记住侧栏宽度和是否显示：保存到 `~/.config/mengos/feather-terminal.toml`（用 `serde` + `toml` crate；目录不存在时创建；文件损坏时使用默认值并在 stderr 打印警告，不准崩溃）。
2. 侧栏结构：
   - 上方大部分区域是一个 `gtk::Stack`，放 6 个页面；
   - **左下角**一排 6 个图标按钮（`gtk::ToggleButton`，同一时间只有一个按下），点击切换页面；鼠标悬停显示提示文字；
   - 图标用系统图标名（例如 `document-edit-symbolic`、`network-wired-symbolic`、`folder-symbolic`、`user-available-symbolic`、`avatar-default-symbolic`、`dialog-password-symbolic`），**在 CI 中确认这些图标在 elementary-xfce 或 Adwaita 图标主题中存在**，不存在就换成存在的，并在汇报中列出最终使用的图标名。
3. 6 个页面（顺序固定）及本任务的内容：

   | 顺序 | 页面 | 本任务显示内容 |
   |---|---|---|
   | 1 | 文件更改 | “尚未实现（T14）” |
   | 2 | 网络连接 | “尚未实现（T15）” |
   | 3 | 文件树 | “尚未实现（T13）” |
   | 4 | 终端助手 | “尚未实现（第三批：FeatherBot）” |
   | 5 | 个人资料 | “尚未实现（T16）” |
   | 6 | 密码库 | “尚未实现（后续批次：FeatherVault）” |

   每个页面顶部有标题，并显示一行小字：“当前目录：<当前标签的目录>”，切换标签或 `cd` 后 1–2 秒内更新。这是为了证明侧栏能拿到 T11 的当前目录。
4. **焦点规则**：点击侧栏按钮后，键盘焦点要回到终端（用户继续打字时输入应进入终端，而不是按钮）。
5. 代码结构：每个页面一个模块（`src/sidebar/changes.rs`、`network.rs`、`files.rs`、`assistant.rs`、`profile.rs`、`vault.rs`），每个模块对外提供一个创建页面的函数和一个“当前目录变化时调用”的函数。后续任务只改对应模块。
6. gui-smoke 增加截图 `shot-sidebar.png`。
7. 提交信息：`feat(terminal): sidebar skeleton with six pages`。

**本任务的验收清单**：
| 编号 | 你要做的操作 | 应该看到的结果 | 如果不对，请发给我 |
|---|---|---|---|
| A0 | **只需更新 .deb**：运行 `mengos-update-terminal` | 新版本号 | 输出原文 |
| A1 | 打开 FeatherTerminal | 左边终端，右边侧栏，侧栏左下角有一排 6 个图标 | 截图 |
| A2 | 逐个点击 6 个图标，鼠标悬停看提示 | 页面切换，每页显示“尚未实现（…）”和当前目录 | 截图 |
| A3 | 点完图标后直接打字 | 文字输入到终端里 | — |
| A4 | 在终端 `cd /usr/share` | 侧栏“当前目录”1–2 秒内变为 `/usr/share` | 截图 |
| A5 | 拖动分隔线改宽度；按 `Ctrl+Shift+B` 隐藏再显示 | 都正常 | — |
| A6 | 关闭窗口重新打开 | 侧栏宽度和显示状态保持上次的样子 | — |

---

### T13：侧栏页面——文件树与预览

**分支**：`task/T13-files`
**用户验收方式**：更新 .deb

**要求**：

1. 显示**当前标签的当前目录**下的文件树：
   - 使用 `gtk::ListView` + `gtk::TreeListModel` + `gio::File` 枚举子项（**懒加载**：只有展开文件夹时才读取它的内容）。
   - 文件夹排在前面，按名称排序；默认不显示隐藏文件，顶部有一个“显示隐藏文件”开关。
   - 读取目录在后台进行（见第一部分第 3 条）；一个目录超过 2000 项时只显示前 2000 项并提示“已截断”。
   - 当前目录变化时，文件树切换到新目录。
   - 顶部有“刷新”按钮。
2. **预览**（文件树下方，上下用 `gtk::Paned` 分开）：
   - 单击文本类文件（按 MIME 类型判断：`text/*`、`application/json`、`application/x-shellscript` 等，用 `gio` 的内容类型判断）：显示前 200KB 的内容，等宽字体，只读；超过 200KB 显示“文件过大，仅显示前 200KB”。
   - 二进制文件显示“二进制文件，无法预览”和文件大小。
   - 图片（`image/*`）：用 `gtk::Picture` 显示缩略。
   - 读取失败（没有权限等）显示具体错误。
   - **本任务不做** Markdown 渲染和语法高亮。
3. 右键文件（或选中后点预览区右上角的 `···` 按钮）弹出菜单：
   - “用默认程序打开”：`gio::AppInfo::launch_default_for_uri`；
   - “在文件管理器中显示”：用 `gio` 的 D-Bus 接口 `org.freedesktop.FileManager1.ShowItems`，失败时退回到用 Thunar 打开所在目录；
   - “复制路径”：复制到剪贴板；
   - 对 `.html` 文件，第一项文字改为“在默认浏览器中打开”。**不在终端里内嵌网页预览。**
4. 双击文件夹：进入该文件夹（只改变文件树的显示，**不改变终端的当前目录**，并在顶部显示“正在浏览：<路径>（与终端目录不同）”，再有一个“回到终端目录”按钮）。
5. 单元测试：“是否截断”“排序规则”写成纯函数并测试。
6. gui-smoke：启动后打开文件树页截图 `shot-files.png`。
7. 提交信息：`feat(terminal): file tree and preview page`。

**本任务的验收清单**：
| 编号 | 你要做的操作 | 应该看到的结果 | 如果不对，请发给我 |
|---|---|---|---|
| A0 | **只需更新 .deb** | 新版本号 | 输出原文 |
| A1 | 打开文件树页 | 显示主目录内容，文件夹在前 | 截图 |
| A2 | 终端 `cd /etc` | 文件树切换到 `/etc` | 截图 |
| A3 | 展开 `apt` 文件夹，单击 `sources.list.d` 里的文件 | 下方显示文件内容 | 截图 |
| A4 | 单击 `/usr/bin/ls` | 显示“二进制文件，无法预览” | 截图 |
| A5 | 终端运行 `echo '<h1>你好</h1>' > ~/test.html; cd ~`，在文件树右键 `test.html` → 在默认浏览器中打开 | Firefox 打开并显示“你好” | 截图 |
| A6 | 右键任意文件 → 复制路径，到终端里粘贴 | 粘贴出完整路径 | — |
| A7 | 右键 → 在文件管理器中显示 | Thunar 打开并选中该文件（或至少打开所在目录） | 说明结果 |
| A8 | 打开 `/usr/share/backgrounds` 里的图片 | 显示图片预览 | 截图 |

---

### T14：侧栏页面——文件更改（Git Diff）

**分支**：`task/T14-changes`
**用户验收方式**：更新 .deb

**要求**：

1. 判断当前目录是否在 Git 仓库中：在后台执行 `git -C <当前目录> rev-parse --show-toplevel`。
   - 不是 Git 仓库：显示“当前目录不是 Git 仓库，无法显示文件更改。（非 Git 文件需要基线快照才能对比，本功能暂不支持）”。
   - 系统没有 git：显示“未安装 git”。
2. 是 Git 仓库时：
   - 执行 `git -C <仓库根> status --porcelain=v1 -z` 得到更改的文件列表（新增、修改、删除、未跟踪），列表显示文件路径和状态标记；
   - 单击某个文件，执行 `git -C <仓库根> diff --no-color --no-ext-diff -- <文件>`（已暂存的改动另外用 `--cached` 获取，两部分都显示并标明“已暂存 / 未暂存”）；
   - 未跟踪文件：显示“新文件（未跟踪）”并预览前 200KB 内容，全部按新增行显示；
   - 显示规则：`+` 开头的行绿色背景，`-` 开头的行红色背景，`@@` 行蓝灰色，其他行普通颜色；等宽字体，只读。用 `gtk::TextView` + `TextTag` 实现。
   - diff 超过 5000 行时只显示前 5000 行并提示“已截断”。
3. 刷新：页面可见时，每 3 秒自动刷新一次文件列表（后台执行）；页面不可见时**不刷新**；顶部有“刷新”按钮。
4. **所有数据必须来自真实的 git 命令输出。** 不准缓存假结果，不准自己比较文件内容。
5. 把“解析 `status --porcelain=v1 -z`”和“给 diff 每一行分类（新增/删除/块头/上下文）”写成纯函数，并用 `tests/fixtures/` 中的样例写至少 8 个单元测试（包括文件名含空格、含中文、重命名、删除的情况）。
6. gui-smoke：在 CI 中创建一个临时 Git 仓库，提交一个文件后修改它，让终端 `cd` 进去，打开文件更改页，截图 `shot-changes.png`。
7. 提交信息：`feat(terminal): git changes page`。

**本任务的验收清单**：
| 编号 | 你要做的操作 | 应该看到的结果 | 如果不对，请发给我 |
|---|---|---|---|
| A0 | **只需更新 .deb** | 新版本号 | 输出原文 |
| A1 | 终端 `cd ~`，打开文件更改页 | 显示“不是 Git 仓库” | 截图 |
| A2 | 运行：`mkdir ~/demo && cd ~/demo && git init && git config user.email a@b.c && git config user.name test && echo 第一行 > a.txt && git add . && git commit -m init` | 页面显示“没有更改”之类的提示 | 截图 |
| A3 | 运行 `echo 第二行 >> a.txt` | 3 秒内列表出现 `a.txt`，点击后看到绿色的 `+第二行` | 截图 |
| A4 | 运行 `echo 新文件 > b.txt` | 出现 `b.txt`（未跟踪） | 截图 |
| A5 | 运行 `git add a.txt` | `a.txt` 的改动显示在“已暂存”部分 | 截图 |
| A6 | 运行 `rm b.txt; git commit -qm x; sed -i 's/第一行/改过的第一行/' a.txt` | 点击 `a.txt` 看到红色 `-第一行`、绿色 `+改过的第一行` | 截图 |
| A7 | 运行 `git diff`，对比终端输出和侧栏显示 | 内容一致 | 不一致时两张截图 |

---

### T15：侧栏页面——网络连接

**分支**：`task/T15-network`
**用户验收方式**：更新 .deb

**目标**：显示**当前标签里运行的程序**（zsh 及其所有子孙进程）的真实 TCP/UDP 连接。

**要求**：

1. **找出进程**：从当前标签的 zsh PID 出发，读取 `/proc/*/stat` 的父进程号，找出所有子孙进程（包括 zsh 本身）。
2. **找出连接**：
   - 对每个进程读取 `/proc/<pid>/fd/` 中形如 `socket:[inode]` 的链接，得到 socket inode 集合；
   - 读取 `/proc/net/tcp`、`/proc/net/tcp6`、`/proc/net/udp`、`/proc/net/udp6`，按 inode 匹配；
   - 解析出：协议、本地地址:端口、远端地址:端口、状态（TCP 状态码转成 `ESTABLISHED` 等文字）、所属进程名和 PID。
   - 地址是十六进制小端格式，IPv6 也要正确解析。**解析代码自己写成纯函数**（不引入额外 crate），在 `docs/DECISIONS.md` 记录原因：“逻辑简单，便于用样例数据测试”。
3. **显示**：
   - 列表每行：`进程名(PID)  协议  远端地址:端口  状态`；
   - 顶部一行极简路径：`当前程序 → 本机网络 → 远端地址`（本批不涉及代理，代理部分在后续 FeatherNet 阶段加入）；
   - 没有连接时显示“暂无网络连接”；
   - 页面底部一行固定说明：“数据来源：本机连接表（/proc/net）。仅表示本机存在该连接，不代表对方已收到数据。”
   - 监听中的端口（`LISTEN`）单独分组显示。
4. 刷新：页面可见时每 2 秒刷新（后台执行）；页面不可见时不刷新。
5. **只能看到当前用户自己的进程**（普通权限即可），**不要求 root**，不准用 sudo。读取失败的进程直接跳过。
6. **禁止**：显示任何不是从 `/proc` 读出来的连接；禁止添加“发包”“扫描”按钮。
7. 单元测试（至少 10 个）：十六进制地址解析（IPv4、IPv6、IPv4 映射的 IPv6）、端口解析、TCP 状态码转换、从 `fixtures` 中的 `/proc/net/tcp` 样例解析出正确条目、父子进程树计算。
8. gui-smoke：在 CI 中让终端运行 `python3 -m http.server 8765 &` 和 `python3 -c "import socket,time;s=socket.create_connection(('127.0.0.1',8765));time.sleep(30)" &`，打开网络页截图 `shot-network.png`。
9. 提交信息：`feat(terminal): per-tab network connections page`。

**本任务的验收清单**：
| 编号 | 你要做的操作 | 应该看到的结果 | 如果不对，请发给我 |
|---|---|---|---|
| A0 | **只需更新 .deb** | 新版本号 | 输出原文 |
| A1 | 新开一个标签，打开网络页 | “暂无网络连接” | 截图 |
| A2 | 在该标签运行 `python3 -m http.server 8000` | 2 秒内“监听中”出现 `python3 ... 8000 LISTEN` | 截图 |
| A3 | 再开一个标签，运行 `curl -s -o /dev/null https://www.debian.org; python3 -c "import urllib.request,time;urllib.request.urlopen('https://www.debian.org');time.sleep(20)"` | 切到这个标签时，20 秒内能看到 python3 到某个远端地址 `:443` 的 `ESTABLISHED` 连接 | 截图 |
| A4 | 切回第一个标签 | 只显示 http.server 的监听，**不显示**第二个标签的连接 | 截图 |
| A5 | 在终端运行 `ss -tnp`，对比 | 侧栏显示的连接都能在 `ss` 输出里找到 | 截图 |
| A6 | 在 http.server 标签按 `Ctrl+C` | 2 秒内连接消失，显示“暂无网络连接” | — |

---

### T16：侧栏页面——个人资料 + 第二批收尾

**分支**：`task/T16-profile`
**用户验收方式**：下载一次 ISO（第二批的最终版本）

**要求**：

1. **个人资料页**显示（全部来自真实数据，取不到就显示“未知”）：
   - 用户名、UID、所属组（`id` 的信息，用 `nix` crate 或读取 `/etc/group` 实现）；
   - 主机名、系统版本（`/etc/os-release` 的 `PRETTY_NAME`）、内核版本（`uname`）；
   - 当前 shell、FeatherTerminal 版本号；
   - 本次开机时长（`/proc/uptime`）；
   - **常用命令 Top 10**：读取 `~/.zsh_history`，**只统计每行第一个单词（命令名）**，例如 `git commit -m 密码123` 只计为 `git`。注意 zsh 扩展历史格式 `: 1700000000:0;命令`，要去掉前缀。
     - 页面上写明：“只统计命令名称，不显示参数。数据只在本机读取，不上传。”
     - 历史文件不存在时显示“暂无历史记录”。
   - “AI 使用统计”一栏：显示“未关联（FeatherBot 尚未实现）”。
2. 单元测试：解析 zsh 扩展历史格式、只取命令名、跳过空行和注释、统计排序（至少 6 个）。
3. **第二批收尾**：
   - 更新 `README.md`：当前状态、如何下载 ISO、如何用 `mengos-update-terminal` 更新终端、FeatherTerminal 快捷键列表（`Ctrl+Shift+T/W/F/B/C/V`、`Ctrl+PageUp/PageDown`）；
   - 新建 `docs/USER_GUIDE_ZH.md`：面向学生用户，写清楚 FeatherTerminal 每个侧栏页面怎么用、显示的数据从哪里来、哪些页面尚未实现；
   - 更新 `docs/STATUS.md`，把 T10–T16 的状态填写完整；
   - 触发一次 ISO 构建（`gh workflow run build-iso.yml --ref main`），在汇报中给出新的 ISO 文件名、大小、SHA256。
4. gui-smoke：截图 `shot-profile.png`。
5. 提交信息：`feat(terminal): profile page; docs for batch 2`。

**本任务的验收清单**：
| 编号 | 你要做的操作 | 应该看到的结果 | 如果不对，请发给我 |
|---|---|---|---|
| A0 | **先只更新 .deb**，验收 A1–A3 | 新版本号 | 输出原文 |
| A1 | 打开个人资料页 | 用户名、系统版本、内核、开机时长都正确 | 截图 |
| A2 | 运行几次 `ls`、`git status`、`echo 秘密参数`，关闭并重新打开 FeatherTerminal，看个人资料页 | Top 10 中出现 `ls`、`git`、`echo`，**看不到“秘密参数”** | 截图 |
| A3 | 看“AI 使用统计” | 显示“未关联” | — |
| A4 | **下载新 ISO**，核对 SHA256；用 VMware 快照 `T10-clean` 之外的新虚拟机，用新 ISO 启动 Live | 桌面上的 FeatherTerminal 打开后，6 个侧栏页面中 4 个有真实内容，2 个显示“尚未实现” | 截图 |
| A5 | 看 GitHub 上的 README 和 `docs/USER_GUIDE_ZH.md` | 中文说明清楚，能看懂 | 意见 |

**T16 完成后**：在汇报最后写：“第二批任务 T10–T16 已全部完成，请用户找任务书作者生成第三批任务卡（FeatherBot / 模型网关）。”

---

# MengOS 第三批任务卡（T17–T23）：FeatherBot 与模型接入

> **给执行方**：先读完第零部分和第一部分再开工。
> 本文件、`VISUAL_BASELINE.md`、`visual-reference.jpg` 都在 `D:\MengOS\tmp\batch3\`。
> `AGENTS.md` 的规则、7 段汇报格式、第二批的写法约定（`docs/HANDOFF_BATCH3.md` 第 5、6 节）继续有效。

---

## 第零部分：对 `HANDOFF_BATCH3.md` 第 7 节 8 个问题的回答

| # | 问题 | 决定 |
|---|---|---|
| 1 | FeatherBot 的形态 | **三部分，按原设计**：① 用户级后台服务 `feather-botd`（所有 Bot、对话、模型调用都在这里）；② **独立窗口应用** FeatherBot（Bot 管理、私聊、群聊）；③ 命令行 `featherbot`（配置、导入 Key、测试对话）。FeatherTerminal 的“终端助手”页只是 `feather-botd` 的**客户端**，每个终端**不**自己调模型。 |
| 2 | 模型网关接谁 | **OpenAI 兼容接口** `POST <base_url>/chat/completions`。预置 4 个选项：DeepSeek `https://api.deepseek.com/v1`（模型 `deepseek-chat`）、阿里云百炼兼容模式 `https://dashscope.aliyuncs.com/compatible-mode/v1`（模型 `qwen-plus`）、本地 Ollama `http://127.0.0.1:11434/v1`（无需 Key）、自定义。**默认预设为 DeepSeek，但默认状态是“未启用”**。模型名用户可改。以后接入 LiteLLM 时，LiteLLM 本身就是一个 OpenAI 兼容地址，填进 base_url 即可，**本批不安装 LiteLLM**。 |
| 3 | API Key 怎么来、怎么存 | **来**：两种方式都要支持——① `featherbot key set`：隐藏输入，手打；② `featherbot key import <文件>`：从文件读取（用户把 Key 存成 txt 放到 VMware 共享文件夹，见 T18 的 `mengos-mount-shared`），导入成功后提示用户删除该文件。**存**：本批存在 `~/.config/mengos/featherbot/secrets.toml`，权限必须 `0600`，配置文件里只写 `key_id`。这是**过渡方案**，第四批随 FeatherVault 迁到 KeePassXC。Key 不进 Git、不进日志、不进汇报、不进截图，界面上只显示“已设置（长度 N）/ 未设置”。 |
| 4 | 联网默认状态 | **默认不联网**：没有启用网关之前，项目不发出任何网络请求。用户第一次启用时显示确认，写明“将把你输入的消息发送到 <主机名>”。启用后**每次请求不再二次确认**。**不自动发送终端输出、文件内容或命令历史**，只发送用户亲手输入的文字。 |
| 5 | 输出方式 | **整段返回**，`stream: false`。流式输出以后再做。 |
| 6 | 上下文与历史 | 存在 `~/.local/share/mengos/featherbot/`，每个对话一个 JSONL 文件，文件权限 `0600`；**保留到用户手动删除为止**；提供“清空本对话”和“清空全部历史”（CLI 和 GUI 都要有）。发给模型的上下文 = 该对话最近 20 条消息（可在配置里改）。 |
| 7 | 密码库 | **本批不做**。原设计规定密码库以 **KeePassXC** 作为唯一存储底层，**不写任何加密代码**，所以 `argon2 + chacha20poly1305` 和 `age` 都不采用。FeatherVault 放到第四批。本批 `sidebar/vault.rs` 保持占位，文字改为“尚未实现（第四批：FeatherVault，基于 KeePassXC）”。 |
| 8 | CI 怎么验证 | **接受**用本地假服务验证。Rust 集成测试里用 `std::net::TcpListener` 起假 HTTP 服务（不需要 python），gui-smoke 里可以用 python3 假服务。CI **永远不调真实模型、不放任何 Key**。真实模型由用户在虚拟机里验证。 |

### 执行节奏（`HANDOFF` 第 10 节第 3 条）

- **第一段**：连续做完 **T17 → T18**，然后**停下等用户验收**。这一段最关键：要证明在虚拟机里能用真实 Key 跟模型对话。
- **第二段**：用户回复“T18 通过”后，连续做 **T19 → T20 → T21**，然后停下等验收。
- **第三段**：**T22**（收尾 + ISO），停下等验收。
- **T23**（视觉可行性评估，只写报告不改代码）在 T22 之后做。

---

## 第一部分：本批新增规则

### 1. 允许引入的 crate（只允许这些，版本用 `cargo add` 自动选择，需要其他 crate 先停下汇报）

| crate | 用途 | 限制 |
|---|---|---|
| `serde`（derive）、`serde_json` | JSON | — |
| `toml` | 配置文件 | — |
| `thiserror` | 错误类型 | — |
| `ureq` | HTTP 客户端（同步，配合后台线程） | **只能用 rustls**，禁止启用 `native-tls`；`cargo tree -i openssl-sys` 必须为空，汇报中贴出输出 |
| `rpassword` | `featherbot key set` 的隐藏输入 | — |
| `uuid`（v4） | Bot、对话、消息 ID | — |
| `async-channel` | GTK 后台线程通信（第二批已在用） | — |

时间戳一律用 `std::time::SystemTime` 转成 Unix 秒，不引入 `chrono`。

### 2. 密钥保护（违反任何一条，本批任务视为失败）

1. 存放 Key 的结构体**手写 `Debug`**，只输出 `"<redacted>"`；不准 `#[derive(Debug)]`。
2. 写一个脱敏函数 `redact(text: &str, secrets: &[&str]) -> String`，所有写入日志、错误信息、stderr 的内容都要先过它。
3. HTTP 错误信息里**不准带请求头**。
4. 单元测试必须覆盖：`format!("{:?}", config)` 中不含 Key；错误信息中不含 Key；日志行中不含 Key。
5. CI 中用的假 Key 固定为 `sk-test-FAKE-0000`，并在 CI 最后一步执行：`grep -r "sk-test-FAKE-0000" ~/.local/share/mengos ~/.cache 2>/dev/null` 必须**找不到任何结果**（secrets.toml 除外）。

### 3. 真实数据规则（延续第二批）

- Token 数量只能来自模型返回的 `usage` 字段；没有返回就显示“供应商未返回”，**不准估算后冒充真实值**。
- 未配置、未启用、服务没运行、网络错误，都要显示明确的中文提示 + 错误原文，**不准显示预先写好的“AI 回复”**。
- 假服务的固定回复只能出现在测试和 CI 中。

### 4. 视觉规则（只用于本批新写的 FeatherBot 窗口）

- 参考 `VISUAL_BASELINE.md` 和 `visual-reference.jpg`：蓝紫 + 暖桃配色、圆角、留白、清晰的分区。
- 用 `gtk::CssProvider` 写一个 CSS 文件，**颜色只在这一个文件里定义**。建议：主色 `#7B6CF6`，强调色 `#F4B89A`，浅背景 `#F7F6FB`，文字 `#26243A`。
- **本批不改**桌面、面板、FeatherTerminal 的外观。这些在 T23 先做评估，用户批准后才能改。
- 效果图是“概念效果图”，**功能以本任务卡为准**；效果图里有、任务卡里没写的东西不准做。

---

## 第二部分：任务总览

| 任务 | 名称 | 新增/修改 | 用户验收方式 |
|---|---|---|---|
| T17 | 设计资料入库 + `feather-gateway` 模型接口库 | 新 crate、docs | 看 CI（无界面） |
| T18 | `feather-botd` 后台服务 + `featherbot` 命令行 + 打包 | 新 crate、新 deb | 更新 deb，**用真实 Key 在命令行对话** |
| T19 | FeatherBot 独立窗口：Bot 管理 + 私聊 | 新 crate | 更新 deb |
| T20 | 公共群聊 + 每个 Bot 指定模型 | botd + GUI | 更新 deb |
| T21 | 终端助手页 + 个人资料页的 AI 统计 | feather-terminal | 更新 deb |
| T22 | 第三批收尾 | docs + ISO | 下载 ISO |
| T23 | 视觉改造可行性评估（只写报告） | docs | 阅读报告并做决定 |

---

## 第三部分：任务卡

### T17：设计资料入库 + `feather-gateway` 模型接口库

**分支**：`task/T17-gateway`
**用户验收方式**：只看 CI 和汇报（本任务没有界面）

**要求**：

1. **设计资料入库**（新文件，不修改已有设计文档）：
   - 把 `tmp/batch3/VISUAL_BASELINE.md` 复制为 `docs/design/VISUAL_BASELINE.md`，把 `tmp/batch3/visual-reference.jpg` 复制为 `docs/design/visual-reference.jpg`；
   - 文中图片链接 `MengOS_approved_visual_reference.png` 改为 `visual-reference.jpg`，**其他内容一个字都不改**；
   - 把本任务卡全文追加到 `docs/TASKBOOK.md` 末尾；
   - 在 `docs/DECISIONS.md` 中按第零部分记录 8 条决定。
   - 以上放在一个单独的提交中：`docs: add batch-3 task cards and visual baseline`。
2. 新建库 crate `rust/crates/feather-gateway`，**不依赖 GTK**。包含：
   - 配置结构 `GatewayConfig { preset, base_url, model, timeout_secs, enabled, max_context_messages }` 和 4 个预设（见第零部分第 2 条）；
   - `ChatMessage { role: Role, content: String }`，`Role` 为 `System` / `User` / `Assistant`；
   - `ChatRequest`：序列化为 `{"model": ..., "messages": [...], "stream": false}`；
   - `ChatResponse { content: String, prompt_tokens: Option<u32>, completion_tokens: Option<u32>, model: String, latency_ms: u64 }`，从 `choices[0].message.content` 和 `usage` 中解析；
   - `GatewayError` 分类（每类有中文说明）：`NotConfigured`（未配置）、`Disabled`（未启用）、`MissingKey`（缺少 Key）、`Auth`（401/403）、`RateLimited`（429）、`Server`（5xx）、`Timeout`（超时）、`Network`（连不上）、`BadResponse`（返回内容无法解析）；错误信息中附上服务端返回的错误文字（**先脱敏**，最长 500 字符）；
   - 函数 `fn chat(config: &GatewayConfig, api_key: Option<&Secret>, messages: &[ChatMessage]) -> Result<ChatResponse, GatewayError>`；Ollama 预设不需要 Key，其他预设没有 Key 时返回 `MissingKey`；
   - `Secret` 类型：手写 `Debug`（见第一部分第 2 条）；
   - `redact` 脱敏函数。
3. 使用 `ureq` 时，要能读取 4xx/5xx 的响应体（ureq 3 默认会把 4xx/5xx 当错误，需关闭这个行为，具体方法以 docs.rs 上实际版本为准，并在汇报中写出你查阅的链接）。
4. **测试 ≥ 15 个**，必须覆盖：
   ① 请求体 JSON 格式；② 正常响应解析（有 usage）；③ 没有 usage 时 token 为 `None`；④ `choices` 为空 → `BadResponse`；⑤ 401 → `Auth`；⑥ 429 → `RateLimited`；⑦ 500 → `Server`；⑧ 超时（假服务故意 sleep 超过超时时间）→ `Timeout`；⑨ 连接被拒 → `Network`；⑩ 未启用 → `Disabled`，且**没有发出任何连接**（假服务计数为 0）；⑪ 缺 Key → `MissingKey`；⑫ Ollama 预设不带 Key 也能请求成功；⑬ `Debug` 输出不含 Key；⑭ 错误信息不含 Key（假服务把收到的 Authorization 头原样放进错误体返回，验证被脱敏）；⑮ 请求头中确实带了 `Authorization: Bearer <key>`（由假服务检查）。
   ⑤–⑮ 用 `std::net::TcpListener` 在测试中起假服务，端口用 `127.0.0.1:0` 自动分配。
5. 在 feather-terminal 的 deb 中新增脚本 `/usr/bin/mengos-update`（以后统一用它更新所有 MengOS 的 deb）：依次从 `dev-latest` 下载 `feather-terminal_latest_amd64.deb`，以及**存在时**下载 `featherbot_latest_amd64.deb`，用 `sudo apt install -y` 安装，最后打印各包的版本。这样用户只要再运行一次 `mengos-update-terminal`，以后就有 `mengos-update` 命令，**不用手打脚本**。
6. 提交信息：`feat(gateway): OpenAI-compatible gateway library`。

**完成标准**：CI 全绿；`cargo test -p feather-gateway` ≥ 15 个通过（贴 `test result` 原文）；`cargo tree -i openssl-sys` 为空（贴原文）。

**验收**：T17 不需要用户操作，直接继续 T18。

---

### T18：`feather-botd` 后台服务 + `featherbot` 命令行 + 打包

**分支**：`task/T18-botd`
**用户验收方式**：更新 deb，用真实 Key 在命令行和模型对话

**要求**：

1. 新建 crate `rust/crates/feather-bot`，编译出两个程序：`feather-botd`（后台服务）、`featherbot`（命令行）。公共代码放在库里。
2. **存储位置**（目录不存在就创建；文件权限 `0600`、目录 `0700`）：
   - `~/.config/mengos/featherbot/config.toml`：网关配置（不含 Key）；
   - `~/.config/mengos/featherbot/secrets.toml`：`[keys] default = "<Key>"`；
   - `~/.local/share/mengos/featherbot/bots.json`：Bot 列表；
   - `~/.local/share/mengos/featherbot/conversations/<对话ID>.jsonl`：消息记录；
   - `~/.local/share/mengos/featherbot/usage.jsonl`：每次调用一行：时间、Bot、对话、provider、model、prompt_tokens、completion_tokens、latency_ms、成功/错误类型。**不记录消息内容。**
   - 文件损坏时：备份为 `.broken-<时间>`，使用默认值，在 stderr 打印警告，不准崩溃。
3. **Bot 数据**：`id, name, persona（系统提示词）, model_override（可为空，空则用网关默认模型）, enabled, created_at`。首次运行时自动创建一个默认 Bot：名字“助手”，persona“你是 MengOS 中的中文助手，回答简洁准确。”
4. **通信协议**：
   - Unix socket：`$XDG_RUNTIME_DIR/mengos/featherbot.sock`，权限 `0600`；
   - 每行一个 JSON 请求，每行一个 JSON 响应：请求 `{"v":1,"id":"<请求ID>","method":"...","params":{...}}`，响应 `{"v":1,"id":"...","ok":true,"result":...}` 或 `{"v":1,"id":"...","ok":false,"error":{"kind":"...","message":"..."}}`；
   - 方法：`ping`、`status`、`list_bots`、`create_bot`、`update_bot`、`copy_bot`、`delete_bot`、`list_conversations`、`get_messages`、`send_message`、`clear_conversation`、`clear_all`、`get_usage_summary`、`get_config`、`set_config`；
   - 每个客户端连接一个线程；模型调用阻塞在该线程，不影响其他客户端；
   - `get_config` 返回的内容中 Key 只显示 `{"key_set": true, "key_len": N}`；
   - 协议写进 `docs/FEATHERBOT_PROTOCOL.md`，每个方法给出请求和响应的示例。
5. **systemd 用户服务**：`/usr/lib/systemd/user/feather-botd.service`，`Restart=on-failure`，`RestartSec=3`；deb 安装后执行 `systemctl --global enable feather-botd.service`（对以后登录的用户生效）。当前已登录的会话需要用户手动启动一次，在验收清单中写出命令。
6. **`featherbot` 命令行**（全部通过 socket 与 botd 通信；连不上时提示“feather-botd 未运行，请执行：systemctl --user start feather-botd”）：
   - `featherbot status`：服务状态、网关预设、base_url、模型、是否启用、Key 是否已设置（只显示长度）；
   - `featherbot config preset <deepseek|dashscope|ollama|custom>`、`config model <名字>`、`config base-url <地址>`；
   - `featherbot enable`：显示“将把你输入的消息发送到 <主机名>，是否继续？[y/N]”，输入 y 才启用；`featherbot disable`；
   - `featherbot key set`：隐藏输入；`featherbot key import <文件>`：读取文件第一行、去掉首尾空白后保存，成功后提示“已保存（长度 N）。请删除原文件：<路径>”；`featherbot key clear`；
   - `featherbot bots`：列出 Bot；
   - `featherbot chat "<消息>" [--bot <名字>]`：发送到该 Bot 的私聊并打印回复，最后一行打印 `tokens: 输入 X / 输出 Y`（未返回时打印“供应商未返回”）和耗时；
   - `featherbot history [--bot <名字>]`、`featherbot clear [--bot <名字> | --all]`（`--all` 需要输入 y 确认）；
   - `featherbot usage`：按 Bot 和模型汇总调用次数、token、平均耗时。
7. **共享文件夹脚本** `/usr/bin/mengos-mount-shared`（帮助用户把 Key 文件放进虚拟机）：
   - 创建 `~/共享`，执行 `vmhgfs-fuse .host:/ ~/共享 -o subtype=vmhgfs-fuse`；
   - 已挂载就提示“已挂载”；失败时提示“请先在 VMware：虚拟机 → 设置 → 选项 → 共享文件夹 中启用并添加一个文件夹”；
   - 在 CI 中确认 `vmhgfs-fuse` 命令由哪个包提供（`dpkg -S`），把这个包写入 deb 的依赖。
8. **打包**：`featherbot` deb 包含 `feather-botd`、`featherbot`、systemd 单元、`mengos-mount-shared`；版本号与 feather-terminal 使用同一套规则；`publish-deb` 同时发布 `featherbot_latest_amd64.deb`。把 `featherbot` 加入 ISO 的构建（`build-deb` job 生成两个 deb）。
9. **测试 ≥ 15 个**：配置读写与损坏恢复；secrets 文件权限为 0600；Bot 增删改复制；对话 JSONL 读写和“只取最近 20 条”；清空单个/全部；usage 汇总计算；协议请求/响应的序列化；未知方法返回错误；**集成测试**：在临时目录启动 botd（用环境变量指定 socket 和数据目录），连接假模型服务，跑一遍 `send_message`，检查回复、JSONL、usage 都正确，并检查数据目录中找不到假 Key。
10. **CI 冒烟**（`rust.yml` 新增 job `bot-smoke`）：启动假模型服务（固定回复“这是来自测试服务的回复”）→ 启动 `feather-botd` → `featherbot config preset custom` → `config base-url http://127.0.0.1:<端口>/v1` → 通过 stdin 设置假 Key → `featherbot enable`（输入 y）→ `featherbot chat "你好"`。日志中应看到：`这是来自测试服务的回复`、`tokens: 输入`。最后执行第一部分第 2 条第 5 点的 grep 检查。
11. 提交信息：`feat(bot): feather-botd service and featherbot CLI`。

**完成标准**：CI 全绿；bot-smoke 日志中有上面两段文字（贴原文）；`dev-latest` 中有 `featherbot_latest_amd64.deb`（给出大小）。

**本任务的验收清单**（写进汇报，用户照着做）：

| 编号 | 你要做的操作 | 应该看到的结果 | 如果不对，请发给我 |
|---|---|---|---|
| A0 | **只需更新 deb**。打开终端运行 `mengos-update-terminal`，然后运行 `mengos-update` | 显示 feather-terminal 和 featherbot 两个包的版本 | 输出原文 |
| A1 | 运行 `systemctl --user start feather-botd`，再运行 `featherbot status` | 服务运行中；网关“未启用”；Key“未设置” | 输出原文 |
| A2 | 运行 `featherbot chat "你好"` | 提示“网关未启用”，**没有**任何假回复 | 输出原文 |
| A3 | **准备 Key**（任选一种）：①手打：`featherbot key set`，输入时屏幕不显示；②导入文件：在 Windows 上把 Key 存成 `key.txt`，VMware 中启用共享文件夹并添加这个文件所在目录，虚拟机中运行 `mengos-mount-shared`，然后运行 `featherbot key import ~/共享/<文件夹名>/key.txt` | 显示“已保存（长度 N）”。用②时，导入后在 Windows 里删除 key.txt | 错误原文（**不要把 Key 发给任何人**） |
| A4 | 如果你的 Key 不是 DeepSeek 的，运行对应命令，例如 `featherbot config preset dashscope` | `featherbot status` 显示对应地址 | 输出原文 |
| A5 | 运行 `featherbot enable`，看提示内容后输入 `y` | 提示中写明要发送到的主机名；之后状态为“已启用” | 输出原文 |
| A6 | 运行 `featherbot chat "用一句话介绍 Debian"` | 收到**真实**模型回复；最后显示 token 数和耗时 | 输出原文 |
| A7 | 再运行 `featherbot chat "我上一句问了什么？"` | 回答能提到 Debian（说明带上了上下文） | 输出原文 |
| A8 | 运行 `featherbot usage` | 有 2 次调用记录，token 数与 A6、A7 一致 | 输出原文 |
| A9 | 运行 `grep -r "<你的 Key 的前 8 位>" ~/.local/share/mengos ~/.cache` | **没有任何输出** | 有输出时只告诉我文件名 |
| A10 | 运行 `ls -l ~/.config/mengos/featherbot/` | `secrets.toml` 的权限是 `-rw-------` | 输出原文 |
| A11 | 注销后重新登录，直接运行 `featherbot status` | 服务已自动运行（不需要再手动 start） | 输出原文 |

---

### T19：FeatherBot 独立窗口——Bot 管理 + 私聊

**分支**：`task/T19-bot-gui`
**用户验收方式**：更新 deb（`mengos-update`）

**要求**：

1. 新建 crate `rust/crates/feather-bot-ui`，程序名 `featherbot-gui`，打包进 `featherbot` deb；新增 `/usr/share/applications/mengos-featherbot.desktop`（名称“FeatherBot”，图标名由 CI 核实存在），并让它出现在桌面（与 FeatherTerminal 相同的方式）。
2. GUI **只通过 socket 和 `feather-botd` 通信**，不直接读写数据文件，不直接调用模型。所有 socket 请求在后台线程中执行。
3. **布局**（窗口默认 1100×700）：
   - **左栏**（宽 260px）：上面是“Bot”列表（名称 + 状态点：启用为紫色、停用为灰色），下面是“公共群聊”入口（T20 实现，本任务显示为灰色并提示“T20 实现”）；左栏底部有“+ 新建 Bot”按钮；
   - **中间**：当前 Bot 的私聊。上方显示 Bot 名称和所用模型；中间是消息列表（用户消息靠右、浅紫底；Bot 消息靠左、白底；每条消息下面一行小字：时间，Bot 消息还显示 token 数和耗时）；下方是多行输入框 + “发送”按钮，`Ctrl+Enter` 发送；
   - **右栏**（宽 300px，可隐藏）：标题“共享 GUI 工作区”，内容“尚未实现（第四批）：所有 Bot 共用一个独立的图形工作环境，操作冲突自动排队。”——**不准放假画面**。
4. **Bot 管理**：右键 Bot（或点名称旁的 `···`）弹出菜单：编辑、复制、停用/启用、删除（删除需确认，并说明会删除该 Bot 的私聊记录）。编辑对话框可修改：名称、persona、模型（留空 = 使用网关默认模型）。
5. **发送消息时**：输入框和发送按钮变为不可用，显示“正在等待模型回复…”；收到回复后恢复。错误时在消息列表中插入一条红色的系统提示，内容为错误的中文说明 + 原文。
6. **网关状态条**（窗口顶部）：未启用时显示黄色提示条“模型网关未启用”+ 按钮“设置”；点击打开设置对话框：预设、base_url、模型、超时、Key 状态（只显示“已设置（长度 N）/ 未设置”）、“设置 Key”（隐藏输入框）、“启用”开关（第一次打开时弹出确认，写明主机名）。
7. **清空**：私聊标题栏菜单中有“清空本对话”（需确认）。
8. 样式按第一部分第 4 条，CSS 单独一个文件。
9. **测试**：纯逻辑（消息列表的展示模型、时间格式化、token 文字“输入 X / 输出 Y / 供应商未返回”）≥ 6 个单元测试。
10. **gui-smoke**：启动假模型服务 + botd + `featherbot-gui`，自动输入“你好”并发送，截图 `shot-bot.png`。截图中应看到：左栏 Bot“助手”；中间用户消息“你好”；Bot 回复“这是来自测试服务的回复”；右栏标题“共享 GUI 工作区”。再截一张未启用网关时的 `shot-bot-disabled.png`，应看到黄色提示条“模型网关未启用”。
11. 提交信息：`feat(bot-ui): FeatherBot window with bot management and private chat`。

**本任务的验收清单**：

| 编号 | 你要做的操作 | 应该看到的结果 | 如果不对，请发给我 |
|---|---|---|---|
| A0 | **只需更新 deb**：运行 `mengos-update` | 新版本号 | 输出原文 |
| A1 | 双击桌面上的 FeatherBot（或在菜单中搜索） | 窗口打开，左栏有“助手”，T18 验收 A6、A7 中的对话已显示 | 截图 |
| A2 | 给“助手”发送“今天适合学什么编程语言？” | 显示“正在等待…”，然后出现真实回复和 token 数 | 截图 |
| A3 | 新建 Bot：名称“翻译官”，persona“把用户的话翻译成英文，只输出译文”，发送“我喜欢 Linux” | 回复英文译文 | 截图 |
| A4 | 复制“翻译官”，把副本改名“翻译官2”，再删除它 | 列表正确变化；删除前有确认 | 截图 |
| A5 | 在终端运行 `featherbot bots` | 与窗口中的 Bot 列表一致 | 输出原文 |
| A6 | 运行 `featherbot disable`，然后在窗口中发送消息 | 顶部出现黄色提示条，发送后显示“网关未启用”的红色提示，**没有假回复** | 截图 |
| A7 | 点“设置”，重新启用 | 弹出确认并写明主机名，启用后可正常对话 | 截图 |
| A8 | 看右栏 | 显示“共享 GUI 工作区：尚未实现（第四批）”，没有假画面 | 截图 |
| A9 | 对“翻译官”使用“清空本对话” | 消息列表变空；`featherbot history --bot 翻译官` 也为空 | 截图 |

---

### T20：公共群聊 + 每个 Bot 指定模型

**分支**：`task/T20-group`
**用户验收方式**：更新 deb

**要求**：

1. **公共群聊**（全系统只有一个，ID 固定为 `group-public`）：
   - 用户在群里发一条消息后：如果消息中有 `@Bot名称`，只有被 @ 的 Bot 回复；如果没有 @ 任何人，所有**已启用**的 Bot 按列表顺序**依次**回复；
   - 每个 Bot 回复时，发给模型的上下文 = 该 Bot 的 persona + 群聊最近 20 条消息，每条消息前加说话人，例如 `[用户] …`、`[翻译官] …`；
   - 一个 Bot 出错不影响后面的 Bot，错误作为一条系统消息显示在群里；
   - 回复是一个一个出现的：每个 Bot 回复完成后立即显示，不要等全部完成；
   - Bot 的私聊记录和群聊记录相互隔离：Bot 在私聊里说过的话不会出现在群聊上下文中，反之亦然。
2. **协议**：新增 `send_group_message`（返回本轮会回复的 Bot 列表）和 `get_group_events`（客户端每 1 秒轮询一次，获取新消息，参数为上次收到的最后一条消息 ID）。写进 `docs/FEATHERBOT_PROTOCOL.md`。
3. **每个 Bot 指定模型**：T19 编辑对话框中的“模型”字段在请求时真正生效；消息下面的小字显示实际使用的模型名（来自响应的 `model` 字段）。
4. **GUI**：左栏的“公共群聊”可点击；群聊中每条 Bot 消息显示 Bot 名字；输入 `@` 时弹出已启用 Bot 名称的补全列表。
5. **CLI**：`featherbot group "<消息>"`：打印每个 Bot 的回复（带名字）；`featherbot group-history`；`featherbot clear --group`。
6. **测试 ≥ 8 个**：解析 @（包括中文名、多个 @、@ 不存在的名字、名字是另一个名字的前缀）；只有启用的 Bot 回复；上下文拼接格式；私聊与群聊隔离；一个 Bot 出错后其他 Bot 继续。
7. **CI**：假服务根据请求中的模型名返回不同回复（例如模型 `fake-a` 返回“我是A”，`fake-b` 返回“我是B”）。bot-smoke 中建两个 Bot 分别指定这两个模型，群发“大家好”，日志中应依次看到“我是A”“我是B”；再发“@B机器人 你好”，只看到“我是B”。gui-smoke 截图 `shot-group.png`，应看到群聊中两个 Bot 各自的回复和名字。
8. 提交信息：`feat(bot): public group chat and per-bot model`。

**本任务的验收清单**：

| 编号 | 你要做的操作 | 应该看到的结果 | 如果不对，请发给我 |
|---|---|---|---|
| A0 | **只需更新 deb**：`mengos-update` | 新版本号 | 输出原文 |
| A1 | 确保有“助手”和“翻译官”两个已启用的 Bot，进入“公共群聊”，发送“大家好，请各自介绍一下” | 两个 Bot 依次回复，每条消息有名字 | 截图 |
| A2 | 发送“@翻译官 今天天气很好” | 只有翻译官回复 | 截图 |
| A3 | 输入 `@` | 弹出 Bot 名称列表 | 截图 |
| A4 | 停用“翻译官”，再群发一条消息 | 只有“助手”回复 | 截图 |
| A5 | （如果你的服务商有第二个模型，例如 DeepSeek 的 `deepseek-reasoner`）编辑“助手”，模型填这个名字，发一条消息 | 消息下方显示的模型名变成新模型 | 截图 |
| A6 | 打开“翻译官”的私聊 | 看不到群聊里的消息 | 截图 |

---

### T21：终端助手页 + 个人资料页的 AI 统计

**分支**：`task/T21-assistant`
**用户验收方式**：更新 deb

**要求**：

1. 把 `sidebar/assistant.rs` 的占位替换为真实页面（侧栏宽度约 350px，按 HANDOFF 第 5.5 条注意不要被截断）：
   - 顶部：Bot 下拉框（来自 `list_bots`，只列出已启用的）+ “在 FeatherBot 中打开”按钮（启动 `featherbot-gui`）；
   - 中间：与所选 Bot 的**私聊**消息（与 FeatherBot 窗口中是同一个对话，两边内容一致）；
   - 底部：多行输入框 + 发送按钮，`Ctrl+Enter` 发送；
   - 一个开关“附带当前目录路径”（默认关闭）：打开后在消息前加一行 `（当前目录：<路径>）`。**本批不提供附带终端输出、文件内容、命令历史的功能。**
   - 页面底部固定一行小字：“只发送你输入的文字。终端内容不会被自动发送。”
2. **状态提示**（不准有假回复）：
   - botd 没运行：“FeatherBot 服务未运行”+ 按钮“启动服务”（执行 `systemctl --user start feather-botd`，执行结果显示出来）；
   - 网关未启用：“模型网关未启用”+ 按钮“打开设置”（启动 `featherbot-gui`）；
   - 没有启用的 Bot：“没有可用的 Bot”。
3. **焦点**：在助手页输入时，键盘输入进入助手输入框；按 `Esc` 焦点回到终端。发送后焦点**留在**输入框。
4. **个人资料页**：把“AI 使用统计：未关联”替换为来自 `get_usage_summary` 的真实数据：总调用次数、输入/输出 token 总数（区分“供应商未返回”的调用次数）、平均耗时、最常用的 Bot 和模型。botd 未运行时显示“未关联（FeatherBot 服务未运行）”。
5. 密码库页文字改为：“尚未实现（第四批：FeatherVault，基于 KeePassXC）”。
6. **测试 ≥ 6 个**：消息加上目录前缀的格式；统计数字的展示文字；各种状态提示的判断逻辑。
7. **gui-smoke**：启动假服务 + botd + FeatherTerminal，点侧栏**第 4 个**图标，输入“你好”并发送，截图 `shot-assistant.png`：应看到 Bot 下拉框显示“助手”、用户消息“你好”、回复“这是来自测试服务的回复”、底部小字“只发送你输入的文字”。再点**第 5 个**图标截图 `shot-profile-ai.png`：应看到“总调用次数 1”。
8. 提交信息：`feat(terminal): assistant page connected to feather-botd`。

**本任务的验收清单**：

| 编号 | 你要做的操作 | 应该看到的结果 | 如果不对，请发给我 |
|---|---|---|---|
| A0 | **只需更新 deb**：`mengos-update` | 新版本号 | 输出原文 |
| A1 | 打开 FeatherTerminal，点侧栏第 4 个图标 | 显示与“助手”的私聊，内容与 FeatherBot 窗口中一致 | 截图 |
| A2 | 发送“ls -la 是什么意思？” | 收到真实回复；FeatherBot 窗口中同一对话也出现这条消息 | 截图 |
| A3 | 打开“附带当前目录路径”，`cd /etc` 后发送“这个目录一般放什么？” | 回复提到 `/etc` 的用途 | 截图 |
| A4 | 在助手输入框打字后按 `Esc`，继续打字 | 文字进入终端 | — |
| A5 | 运行 `systemctl --user stop feather-botd`，看助手页 | 显示“FeatherBot 服务未运行”和“启动服务”按钮；点击后恢复 | 截图 |
| A6 | 点第 5 个图标（个人资料） | AI 统计显示真实的调用次数和 token，与 `featherbot usage` 一致 | 截图 + 输出 |
| A7 | 点第 6 个图标 | 显示“尚未实现（第四批：FeatherVault，基于 KeePassXC）” | — |

---

### T22：第三批收尾

**分支**：`task/T22-wrapup`
**用户验收方式**：下载一次 ISO

**要求**：

1. 更新 `README.md`：FeatherBot 的组成（botd / GUI / CLI）、如何配置模型和导入 Key（含共享文件夹方法）、`mengos-update` 的用法、数据存放位置、如何清空历史。
2. 更新 `docs/USER_GUIDE_ZH.md`：新增“FeatherBot”一章和“终端助手页”一节；写清楚**“数据发到哪里”**：只有你输入的文字会发送到你配置的服务商地址；Key 存在哪里、权限是什么；当前 Key 存储是过渡方案，第四批迁到 KeePassXC。
3. 更新 `docs/STATUS.md`（T17–T22）和 `docs/DECISIONS.md`。
4. 触发 ISO 构建，汇报 ISO 文件名、大小、SHA256。确认 `.packages.txt` 中有 `featherbot` 一行（贴原文）。
5. 提交信息：`docs: batch-3 wrap-up`。

**本任务的验收清单**：

| 编号 | 你要做的操作 | 应该看到的结果 | 如果不对，请发给我 |
|---|---|---|---|
| A0 | **下载新 ISO**，`Get-FileHash` 核对 SHA256 | 一致 | 两个值 |
| A1 | 新建虚拟机，用新 ISO 安装（或用 Live 模式），登录 | 桌面上有 FeatherTerminal 和 FeatherBot 两个图标 | 截图 |
| A2 | 运行 `featherbot status` | 服务已自动运行，网关“未启用”，Key“未设置”（新系统不带任何 Key） | 输出原文 |
| A3 | 按 T18 的 A3–A6 配置 Key 并对话 | 真实回复 | 截图 |
| A4 | 阅读 GitHub 上的 README 和用户手册 | 能看懂如何配置和使用 | 意见 |

---

### T23：视觉改造可行性评估（只写报告，不改任何代码和配置）

**分支**：`task/T23-visual-assessment`
**用户验收方式**：阅读报告并做决定

**背景**：用户认可了 `docs/design/visual-reference.jpg` 的视觉方向，但 `VISUAL_BASELINE.md` 第 6 节规定：真正改造前必须先核对可行性、明确修改范围、获得用户批准。

**要求**：新建 `docs/design/VISUAL_ASSESSMENT.md`，**只写报告**，内容包括：

1. **逐项对照表**：把效果图拆成至少 12 个元素（壁纸、顶部栏、顶部栏左侧应用菜单、顶部栏右侧状态区、桌面图标、窗口圆角与阴影、窗口按钮样式、深色 FeatherTerminal、FeatherPulse 小部件、右侧控制中心、通知中心、底部 Dock、应用图标风格），每项写：
   - 当前 MengOS 的实际状态；
   - 在 Xfce 4.20 + xfwm4 + VMware 上能否实现，用什么现成组件实现（例如 Xfce 面板插件、xfwm4 主题、GTK CSS、Debian 现有的软件包）；
   - 需要的工作量（小 / 中 / 大）；
   - 对性能的影响（VMware 下是否需要合成器特效）。
2. **与已有设计的冲突清单**：例如原任务书写过“不做仿 Dock、不加底部启动栏”，而效果图底部有 Dock——这类冲突**不准自己决定**，逐条列出，写明两种选择各自的影响，交给用户选择。
3. **建议的分阶段方案**：例如“阶段 1：配色、壁纸、GTK/xfwm4 主题、深色终端配色；阶段 2：图标；阶段 3：控制中心/通知中心……”，每个阶段列出会修改的文件范围。
4. **原创图标的来源方案**：说明如何在不使用 Apple 素材的前提下得到统一风格的图标（例如自己写 SVG、使用自由许可的图标主题并注明许可证），每种方案的许可证情况。
5. 报告最后列出“需要用户决定的问题”，编号列出。
6. 提交信息：`docs: visual feasibility assessment`。

**本任务的验收清单**：

| 编号 | 你要做的操作 | 应该看到的结果 |
|---|---|---|
| A1 | 在 GitHub 上打开 `docs/design/VISUAL_ASSESSMENT.md` | 有逐项对照表、冲突清单、分阶段方案 |
| A2 | 确认这个 PR 只改了 `docs/` 下的文件 | PR 的“Files changed”中只有 docs 文件 |
| A3 | 回答报告最后的问题，把答案发给任务书作者 | — |

**T23 完成后**：在汇报最后写：“第三批任务 T17–T23 已全部完成，请用户找任务书作者生成第四批任务卡（FeatherVault / 共享 GUI 工作区 / 视觉改造）。”
