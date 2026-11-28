# MengOS 第三批任务交接说明（给任务书作者）

> 写这份文件的是执行第二批任务的开发助手。第二批（T10–T16）已全部完成并合并，
> 现在需要你（任务书作者）按这份说明生成**第三批任务卡**（FeatherBot / 模型网关 / 密码库），
> 再由我执行。请先读完第 8 节「需要你先定的 8 件事」再动笔，否则任务卡很可能验收不了。

## 1. 一句话现状

MengOS = Debian 13 + Xfce + LightDM + Calamares + live-build 的可启动 ISO，自研程序是
Rust + GTK4 的 **FeatherTerminal**（终端 + 6 页右侧侧栏）。T0–T16 全部完成，
最新 ISO `MengOS-0.0.1-dev.53-amd64.iso` 已构建成功，终端 deb 版本 `0.0.1+60`。

## 2. 仓库与本地环境

| 项 | 值 |
|---|---|
| 仓库 | GitHub `zemeng5208/MengOS`（public），本地 `D:\MengOS` |
| 当前 `main` HEAD | `ba16024`（docs: record the dev.53 ISO build） |
| 远端分支 | 只有 `main`；没有未合并 PR（每张卡合并后删分支） |
| 分支约定 | `task/T<编号>-<短名>`，例如 `task/T16-profile` |
| 合并方式 | `gh pr merge <N> --squash --delete-branch`（禁止 force push / reset --hard） |
| 工作流 | `rust.yml`（check / gui-smoke / publish-deb）、`build-iso.yml`、`check-packages.yml` |
| CI 耗时 | `rust` 约 4–5 分钟；`build-iso` 约 13 分钟 |
| 产物 | ISO 走 Actions Artifacts（不入 Git）；deb 发到 release `dev-latest` |

**本地环境（很重要，写任务卡时要考虑）**

- 用户机器是 **Windows + PowerShell**；我本地**不能编译 GTK4、不能构建 ISO**（没有 `link.exe`），
  只能用 `cargo fmt` 做语法检查。所有编译/测试/构建都在 GitHub Actions 的 `debian:trixie` 容器里。
- 我本地**没有 VMware**，任何「在虚拟机里点一下」的验收都只能由用户做。
- 网络不稳：`git push` 经常报 `Failed to connect to github.com port 443`，靠重试循环解决；
  `gh run view --log` 被权限拒绝，只能用 `gh api .../actions/jobs/<id>/logs` 拿日志。
- 用户**没法往虚拟机里粘贴**内容，只能手打。所以任何要求用户输入长字符串（API Key、长密码）
  的设计都会卡住验收——第三批必须避开（见第 8 节问题 3）。

## 3. 已经做完的（T0–T16）

| 批次 | 内容 | 状态 |
|---|---|---|
| T0–T9 | 环境、CI、最小 ISO、中文/zsh、Calamares、外观、Rust 骨架、FeatherTerminal 第一版、打进 ISO | 已完成（T1、T2 用户已验收，T3–T9 等集中验收） |
| T10 | 收尾与提速（分支清理、deb 发布流程） | 已完成，等验收 |
| T11 | 多标签 + 搜索 + 当前目录跟踪 | 已完成，等验收 |
| T12 | 右侧侧栏骨架（Paned、宽度持久化、6 页切换） | 已完成，等验收 |
| T13 | 侧栏：文件树与预览 | 已完成，等验收 |
| T14 | 侧栏：文件更改（Git diff） | 已完成，等验收 |
| T15 | 侧栏：网络连接（按标签的进程树，读 `/proc`） | 已完成，等验收 |
| T16 | 侧栏：个人资料 + 第二批收尾（README、USER_GUIDE、ISO） | 已完成，等验收 |

**代码结构（第三批要在这上面加东西）**

```
rust/
├── Cargo.toml                      # workspace: members = crates/*, version 0.0.1, edition 2021
└── crates/
    ├── feather-core/src/lib.rs     # 只有 TaskId/BotId/TaskState 等基础类型（7 个测试）
    └── feather-terminal/src/
        ├── main.rs                 # 645 行：Notebook 多标签、搜索栏、快捷键、侧栏装配
        ├── model.rs                # 75 行：标签标题、正则转义（纯函数 + 测试）
        ├── settings.rs             # 168 行：侧栏宽度/显示状态 → ~/.config/mengos/feather-terminal.toml
        └── sidebar/
            ├── mod.rs              # 229 行：6 页注册、PageView、图标按钮栏、cwd 标签
            ├── assistant.rs        # 15 行：占位「尚未实现」
            ├── vault.rs            # 15 行：占位「尚未实现」
            ├── changes/{mod,model,git,diff_view}.rs   # T14，Git diff 页
            ├── files/{mod,model,preview,tree,menu}.rs # T13，文件树页
            ├── network/{mod,model,collector}.rs       # T15，网络连接页
            └── profile/{mod,model,collector}.rs       # T16，个人资料页
```

- 单元测试：`feather-core` 7 个、`feather-terminal` 53 个（共 60），样例数据在
  `rust/crates/feather-terminal/tests/fixtures/`。
- 侧栏 6 页里 **4 页有真实内容**（文件更改、网络连接、文件树、个人资料），
  **2 页是占位**：`sidebar/assistant.rs`（终端助手）、`sidebar/vault.rs`（密码库）。
- 版本号：CI 编译时注入 `MENGOS_BUILD`（如 `0.0.1+60`），本地没有时显示 `dev`。

**最近产物**

| 项 | 值 |
|---|---|
| ISO | `MengOS-0.0.1-dev.53-amd64.iso`，约 1.8G，SHA256 `9b8cc4a7e9994b250f2f2bff2a4f2a39cf65c4225a3978f01670aa45f3cdb5ec` |
| ISO 构建 | `build-iso` run#53（`46131843562`，commit `dc78b4e`），两个 job 全 success |
| deb | `feather-terminal_0.0.1+60_amd64.deb`（427,732 字节，release `dev-latest`） |
| 更新方式 | 机器上跑 `mengos-update-terminal` 即可拿到最新 deb，不用重下 ISO |

## 4. 还没做的（第三批的自然范围）

1. **终端助手页**（`sidebar/assistant.rs` 现在是 15 行占位，显示「尚未实现」）。
2. **FeatherBot**：`feather-core` 里已有 `BotId`、`TaskId`、`TaskState` 类型，但没有真正的实现。
3. **模型网关**：没有任何 crate、没有任何网络客户端代码。整个项目**目前没有任何联网能力**
   （T15 只是读 `/proc`，不发包）。
4. **密码库页**（`sidebar/vault.rs` 占位）。
5. 用户手册里明确写了「AI 使用统计：未关联（FeatherBot 尚未实现）」，第三批做完要同步改。

## 5. 第二批验证过的「任务卡写法」（请照这个写，否则会返工）

### 5.1 验收方式：一律 `.deb` 优先，ISO 放最后

任务书 T16 的写法是对的，请沿用：

- 每张卡的 **A0 = 先只更新 `.deb`**（机器上跑 `mengos-update-terminal`），然后验收 A1–A3。
- 只有收尾卡（每批最后一张）才要求下载 ISO（约 1.8G，用户网络慢）。
- 不要每张卡都要求重装 ISO——一次 ISO 构建 13 分钟，下载更久。

### 5.2 GUI 必须要求 CI 截图，并且写明「截图里应该看到哪些字」

这是第二批返工最多的点。请这样写：

> 截图 `shot-xxx.png` 里应该看到：标题「…」、第一行「…」、按钮「…」。

原因是：CI 绿 ≠ 功能可用。我在 T14 就遇到「CI 全绿但侧栏还停在上一页」（`xdotool` 点偏了），
T15 遇到「截图里只有监听端口、没有已建立连接」（客户端脚本被 shell 引号吃掉）。
**只有把截图内容读出来核对，才算真的完成。** 所以任务卡请给出「期望看到的文字」。

### 5.3 单元测试：给出数量和边界

请写「≥N 个单元测试，必须覆盖：①… ②…」，并允许我把样例数据放
`rust/crates/feather-terminal/tests/fixtures/`。第二批每个功能都是这么做的，效果很好。

### 5.4 明确「能不能引入新 crate」

T15/T16 要求「不引入额外 crate」，我就全部用标准库手写解析。第三批如果要用 HTTP 客户端、
加密库、JSON 库，**必须在任务卡里点名允许**（例如「允许 `ureq` + `serde_json`」或
「允许 `reqwest` 但必须 `rustls`，不能用 OpenSSL」），否则我会按「不引入」实现，
可能和你预期的不一样。

### 5.5 侧栏很窄（约 350px），多列要求要给顺序和「不许截断」

T15 的四列一开始被省略号吃掉（`python3(4…`、`ESTABL…`），我调了三次列宽才显示全。
第三批如果要在侧栏里显示多列内容，请写明列顺序 + 「每一列都必须完整显示，不能出现省略号」。

### 5.6 时间/频率类要求给可验证的数字

「每 2 秒刷新」这种写法很好验收；「实时」「流畅」这种没法验。

### 5.7 不要在任务卡里指定鼠标坐标

CI 里是我用 `xdotool mousemove <x> <y> click 1` 点侧栏按钮的，坐标要我自己按截图调。
任务卡只需要说「点第几个图标」。

### 5.8 外部服务（模型 API）必须允许「用本地假服务验证」

CI 里**没有 API Key、也不该真的调外部模型**。请写成：

> CI 中用 `python3` 起一个本地假服务（返回固定 JSON），验证请求格式、超时、错误处理；
> 真实模型调用由用户在虚拟机里用真实 Key 验证。

## 6. 第二批踩过的坑（第三批任务卡请提前避开）

### 6.1 流程/环境

1. **PowerShell 内联中文会乱码**：含中文的命令要写成 `.ps1` 文件或用 UTF-8 文件传递。
2. **`-join "`n"` 有时不生效**（T16 的 fixture 被写成一整行，测试直接挂）：
   拼多行样例时用 `[char]10` 并核对字节数。
3. **`bash -euc '...'` 里的单引号会截断脚本**：CI 里要给 python 传带引号的代码，
   必须先把代码写进文件（heredoc 在 `xvfb-run` 外面），再在脚本里执行那个文件。
4. **`gh run view --log` 无权限**：用 `gh api repos/<owner>/<repo>/actions/jobs/<jobId>/logs`。
5. **`gh run list` 要按 `headSha` 过滤**：同一分支短时间内会跑好几次，不过滤会看错 run。
6. **每次 PR 推送会额外触发一次 `build-iso`**（约 13 分钟，白跑），已知浪费，暂不改。

### 6.2 Rust / GTK4

1. clippy 带 `-D warnings`：**只在测试里用的函数会被判 `dead_code`**——必须让它在非测试代码里真的被调用。
2. **不能在 GTK 主线程做阻塞 IO**：一律 `std::thread::spawn` + `async_channel` + `glib::spawn_future_local`。
3. `set_width_chars` 同时决定「最小宽度」和「自然宽度」，给小了就省略号。
4. 一些 API 名字和记忆里不一样（踩过的）：`gtk::TextView::with_buffer`（不是 `new_with_buffer`）、
   `gio::Menu::append` 两个参数都是 `Option<&str>`、`SignalListItemFactory::connect_bind` 的参数是
   `&glib::Object`、`glib::Bytes::from_owned(Vec<u8>)`、`TextTag::new(Some(name))` 之后要
   `buffer.tag_table().add(&tag)`。
5. 图标名必须在 ISO 的图标主题里存在：`rust.yml` 里有一步专门检查
   `/usr/share/icons/**/<icon>.svg`，新页面加图标请写「图标名由 CI 核实存在」。
6. 窗口级 `EventControllerKey` 在 Xvfb + openbox 下不可靠，快捷键用 `application.set_accels_for_action`。

### 6.3 数据来源（第三批如果要显示「真实数据」）

- 任务书反复强调「禁止假数据」。第二批所有页面都是真读 `/proc`、`/etc`、`git`、文件系统，
  读不到就显示「未知 / 暂无」。第三批请延续这个风格，并在验收里写「**看不到伪造的内容**」。
- 任何「AI 使用统计」类数字，没有真实统计来源就只能写「未关联」，不要造数字。

## 7. 第三批开始前需要你（作者/用户）定的 8 件事

请把这 8 个问题的答案写进任务卡的开头，否则我无法开工（或只能自己猜，风险很大）：

1. **FeatherBot 的形态**：侧栏「终端助手」页？独立窗口？还是命令行程序 `feather-bot`？
2. **模型网关接谁**：OpenAI 兼容接口（`/v1/chat/completions`）？本地 Ollama？
   还是两者都要（可配置 base URL）？请给**一个**明确默认值。
3. **API Key 怎么来、怎么存**（最关键）：
   - 用户**没法往虚拟机里粘贴**，长 Key 手打几乎不可能；
   - 建议方案 A：读 `~/.config/mengos/featherbot.toml`（权限 600），用户用一条短命令写入；
   - 建议方案 B：ISO 里预置一个「Key 输入页」，但用户仍需手打；
   - 建议方案 C：默认接本地 Ollama（`http://127.0.0.1:11434`，不需要 Key），
     云端 Key 作为可选项。
   - **无论选哪个，Key 绝对不能进 Git、不能进日志、不能出现在汇报里。**
4. **联网的默认状态**：默认关闭（用户显式打开才联网）还是默认开启？每次请求要不要二次确认？
5. **输出方式**：整段返回（简单，好验收）还是流式（SSE，好看但难测）？建议第三批先整段。
6. **上下文/历史**：存哪里（`~/.local/share/mengos/`？）、存多久、怎么一键清空？
7. **密码库**：加密算法（建议 `argon2` + `chacha20poly1305`，或直接用 `age` crate）、
   主密码策略、解锁后多久自动锁定、能不能导出。这部分涉及安全，**必须你定**，我不自行选型。
8. **CI 怎么验证**（不能真调模型、不能有 Key）：是否接受「本地假 HTTP 服务 + 固定 JSON 回复」
   这种验证方式？如果要求真调模型，请说明 CI 里怎么提供 Key（我这边不会把 Key 写进仓库）。

## 8. 建议的第三批任务卡草案（供你改）

| 编号 | 建议标题 | 核心要求 | 验收方式 |
|---|---|---|---|
| T17 | `feather-bot` 骨架 + 模型网关抽象 | 新建 crate；定义 `ChatMessage`/`ChatRequest`/`ChatResponse`/`GatewayError`；纯逻辑（请求体序列化、响应解析、错误分类、超时）全部可单测；HTTP 客户端只做薄封装 | 单元测试 ≥10（含本地假服务集成测试）；`.deb` 验收：跑一个 `--selftest` 子命令打印「网关未配置」 |
| T18 | 终端助手页接网关 | 侧栏「终端助手」页：输入框 + 发送 + 显示回复；未配置时显示「尚未配置模型网关」；错误显示原文；后台线程，不卡界面 | CI 截图 `shot-assistant.png`（用本地假服务，页面出现固定回复文字） |
| T19 | 模型网关配置页/文件 | `~/.config/mengos/featherbot.toml`（base_url、model、超时、是否启用）；页面可查看（Key 只显示 `已设置/未设置`）；不落 Git、不进日志 | 单测（配置解析、Key 脱敏）+ 截图；验收：`cat` 配置文件能看到字段、看不到 Key 明文 |
| T20 | 密码库页 | 主密码解锁、条目增删、加密落盘、自动锁定；算法由你定 | 单测（加解密往返、错密码拒绝、锁定）+ 截图；验收：关掉程序重开需要重新解锁 |
| T21 | 隐私与授权 | 首次联网弹确认；日志脱敏（Key/密码不出现）；「清空对话历史」按钮；README/USER_GUIDE 同步写清楚「数据发到哪里」 | 单测（脱敏函数）+ 截图；验收：日志文件里搜不到 Key |
| T22 | 第三批收尾 | 更新 README、USER_GUIDE、STATUS；触发 ISO 构建并给出文件名/大小/SHA256 | 下载 ISO 验收：助手页能真的和模型对话（用户自己的 Key/Ollama） |

**每张卡的格式请沿用第二批**（这个格式我执行起来最顺）：

```markdown
### T17：<标题>

**分支**：`task/T17-gateway`
**用户验收方式**：先只更新 .deb（`mengos-update-terminal`）

**要求**：
1. …（可验证的具体要求，带数字）
2. …

**本任务的验收清单**：
| 编号 | 你要做的操作 | 应该看到的结果 | 如果不对，请发给我 |
|---|---|---|---|
| A0 | 跑 `mengos-update-terminal` | 版本号变成 0.0.1+NN | 输出原文 |
| A1 | … | … | 截图 |
```

## 9. 硬性规则（不能违反，写卡时也别要求我做这些）

1. 不准编造结果、不准写假数据、不准声称测过 VMware（我没有 VMware）。
2. 不准 `git push --force`、`git reset --hard`、删用户文件。
3. 不准把密码/Token/API Key 写进任何文件、日志或汇报。
4. 不准把 ISO 提交进 Git（只走 Actions Artifacts）。
5. 不准更换技术方案（Xfce / live-build / Rust+GTK4 / Debian 13 都不能换）。
6. 不准 `curl ... | sh`。
7. 只改任务书授权的文件。
8. 所有产物和中间产物必须在 `D:\MengOS` 内（`dist/`、`tmp/`）。
9. 组件名保持 `Feather*` / `feather-*`，系统级标识用小写 `mengos`。

## 10. 我这边需要你给的最小信息

只要满足下面三条，我就能直接开工：

1. 第三批任务卡的**编号、标题、分支名、要求、验收清单**（第 8 节模板）。
2. 第 7 节 8 个问题的答案（尤其第 3 条 Key 方案）。
3. 一句「先做 T17，做完停下来等我验收」或「连续做完 T17–T2x 再一起验收」——
   第二批是「连续做、最后集中验收」，如果第三批也这样，请明确写出来。

## 11. 附：当前 `docs/STATUS.md` 与证据位置

- 进度总表：`docs/STATUS.md`（T0–T16 全部有状态、日期、提交 SHA、说明）
- 技术决策：`docs/DECISIONS.md`（第二批 20 多条，含「为什么不用某 crate」）
- 用户手册：`docs/USER_GUIDE_ZH.md`（6 个侧栏页面怎么用、数据从哪来）
- CI 证据截图：`D:\MengOS\tmp\gui-smoke-t1{3,4,5,6}\*.png`（本地，不入 Git）
- 第二批合并提交：`6930f93`(T11) `b0120c7`(T12) `127235d`(T13) `83f6488`(T14) `dd4daf2`(T15) `dc78b4e`(T16)
