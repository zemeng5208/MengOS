# MengOS 视觉基准：原始生成提示词与最终决定

**确认日期：2026-11-21**  
**性质：视觉参考 / UI 排版约定，不是开发任务书，不替代任何现有功能或架构设计文档。**

## 1. 参考图片

![用户认可的 MengOS 桌面概念效果图](visual-reference.jpg)


- 认可的最新概念图：`MengOS_approved_visual_reference.png`（同一压缩包内）。
- 用户反馈：**“差不多是这个效果，对就是这样子的，但是这只是个视觉效果而已，你可不能乱改我的设计文档，不过可以按照你做的排版这样来😊”**
- 注意：图像为 AI 生成的**概念效果图**，不是 MengOS 当前运行状态的截图，也不是已有功能实现证明。

## 2. 上一次认可效果图的原始图像生成提示词（逐字保留）

```text
Create a highly detailed, realistic MengOS desktop screenshot—not merely a style mockup—blending cool blue-violet freshness with warm, soft peach tones. Show a wide, modern interface with wavy lavender/peach hills, translucent rounded glass panels, Chinese UI text, a top menu bar, overlapping File Manager and dark FeatherTerminal windows with AI multi-bot tools and code diff controls, a FeatherPulse stats widget, a right-side Control Center and notifications, and a centered dock of labeled MengOS app icons; preserve all specified labels, metrics, dates, Git output, controls, toggles, and visual details.
```

**解释：**以上是生成工具接收到的原始英文图像提示词，并非最终确定的产品功能布局。提示词中将多 Bot 工具与终端放在同一视觉场景只是出图的组合方式，不能据此更改 FeatherBot 的独立应用定位或其他已确认架构。

## 3. 用户最终确认的视觉方向

1. **整体定位：原创 MengOS 桌面**；不是 macOS 的 1:1 复刻，也不采用用户已经明确否定的 WhiteSur 类现成仿 Mac 效果作为最终视觉答案。
2. **风格来源：融合早前第 1 张蓝紫柔光效果图与第 3 张暖色极简效果图。** 保留第 3 张中的**深色终端**，再融合到蓝紫 + 暖桃的桌面中。
3. **色彩与材质：**冷蓝、淡紫、暖桃的柔和渐变；带层次的波浪壁纸；轻玻璃质感、适度透明、柔和阴影、统一圆角与留白；视觉清晰优先，避免低对比度和过重的毛玻璃。
4. **图标：不使用用户不喜欢的苹果风格图标。** 采用有 MengOS 自己辨识度、统一且现代的原创应用图标；不直接使用 Apple 官方图标、壁纸、字体等受限制的素材。
5. **界面排版参考：**保留被认可效果图中的宽屏桌面结构、顶部简洁栏、底部应用 Dock、独立浮动窗口与清晰的信息分区；这些只定义**表现方式**，不代表要求把每个窗口改成常驻面板、把独立应用合并或改变已定功能。
6. **终端：**在视觉效果图中保留此前图三那种深色 FeatherTerminal。实际系统须维持真实 zsh + PTY + VTE 的交互，不得模拟终端；右侧智能辅助工作台的位置、内容及其图标的布局以原设计为准。
7. **系统性能：**目标运行在 VMware；视觉效果以流畅、稳定为优先。可以用有限阴影和透明效果，不强制上高成本的全局动态模糊、复杂合成器动画。

## 4. 功能与架构完全按原文档执行（最高优先级）

- 权威设计资料：仓库 `https://github.com/zemeng5208/MengOS` 中的 `docs/TASKBOOK.md`、`docs/DECISIONS.md`、`AGENTS.md`、`docs/STATUS.md`，以及用户之后明确确认的设计决策。
- **系统名统一为 MengOS；`Feather` / `feather` 组件名前缀保留。**
- FeatherTerminal：真正终端，而非聊天应用；**辅助工作台在右侧**，原确认的图标位于侧栏左下角。Diff、网络连接拓扑、用户/Bot 信息、凭证库、文件树与预览、Bot 入口的实际功能不由效果图增删。
- FeatherBot：独立应用；支持 Bot 私聊、群聊及协作工作区。**所有 Bot 共享同一个独立于主用户桌面的 GUI 工作环境**，GUI 冲突智能排队；不因效果图把它降格成终端里的单一对话框，也不为每个 Bot 创建一个独立桌面。
- FeatherPulse、FeatherNet、FeatherTrace、FeatherModels、FeatherVault 等保留各自独立应用及原定系统服务职责；不能因概念图将它们合并为一个总控制台。
- 权限与操作自动化、模型网关、用户可定义工作流等已确认能力继续按原设计讨论和实施。未经明确授权，不得根据效果图创造、取消或改写需求。
- 开发路线仍是 Debian 13 + Xfce + Rust-first 原创模块 + 成熟开源项目复用；无需从零写内核/驱动/终端引擎。
- **如果视觉图和功能文档发生冲突，功能文档及用户最新明确指令优先。**

## 5. 未来再次生成 MengOS 设计图时使用的增强提示词（基于最终决定整理，非原始提示词）

> 请基于已确认的 MengOS 产品设计绘制高保真桌面概念图。美术设计采用蓝紫柔光与暖桃极简的融合风格，原创统一图标，不使用 Apple 图标/官方资产。清爽顶栏、居中 Dock、柔和波浪壁纸、半透明圆角窗口、中文界面。保留第 3 张风格的深色 FeatherTerminal，终端内显示真实 PTY/zsh 外观，右侧有独立辅助工作台，涵盖 Git Diff、当前终端进程网络连接、文件树与预览及 Bot 入口，严格保留原侧栏图标结构。FeatherBot 作为独立窗口呈现私聊、群聊及共享 GUI 状态；FeatherPulse 等为独立系统应用。图像重在展现**用户已设计好的系统功能如何在桌面中合理布局**，不可凭出图方便擅自把组件合并或改变工作原理。所有数据、状态和交互仅为示意，画面必须标注为“概念效果图”，不得暗示当前仓库已经实现了所有功能。

## 6. 对文件和代码的保护约定

**本文件只用于保留视觉设计和已确认的边界。没有任何授权去修改 MengOS 仓库的设计文档、代码、功能要求或技术选型。** 真正实施视觉改造之前，应先对照仓库现状核对可行性，明确修改范围，再获得用户批准。

## 7. FeatherBot 窗口的实际配色与布局（T19 已实现的部分）

配色只写在 `rust/crates/feather-bot-ui/assets/featherbot.css`（`src/*.rs` 里没有任何颜色字面量，`grep '#[0-9A-Fa-f]{6}'` 零命中）：

- 主色 `#7B6CF6`：新建 Bot / 发送按钮、Bot 列表选中行、启用状态点、按钮与文字悬停；
- 浅背景 `#F7F6FB`：窗口底色；文字 `#26243A`：正文与小标题；
- 用户气泡 `#EDE9FE`（主色淡化）靠右，Bot 气泡纯白 + `#E7E3F5` 细边框靠左；
- 网关未启用提示条 `#FDF1DA` 底 + `#7A5B00` 字（任务书要求「黄色提示条」），按钮同色系描边；
- 错误行 `#FDECEC` 底 + `#B4232B` 字；临时提示条 `#EFECFD` 底 + `#4A3FA8` 字；
- 强调色 `#F4B89A` 暂未使用（原因见 `docs/DECISIONS.md` 2026-12-02 那条）。

布局 1100×700：左栏 260px（Bot 列表 / 「公共群聊 · T20 实现」占位 / 底部「+ 新建 Bot」）、中间私聊、右栏 300px 可折叠「共享 GUI 工作区」。

与效果图的关系：效果图里 FeatherBot 是独立窗口，本任务按功能文档实现私聊 + Bot 管理；「共享 GUI 工作区」按任务书只放占位文字，不放假画面。
