# MengOS 桌面视觉可行性评估

2026-12-03 · T23 · Debian 13 amd64、Xfce 4.20、xfwm4、VMware Workstation

蓝紫与暖桃的波浪壁纸、浅色顶栏、深色终端，可以用现有桌面和应用实现。底部 Dock 会改变 T6 的单面板约定。图中的全屏毛玻璃、常驻控制中心和 FeatherPulse 卡片所需的实现与验证各不相同，建议分别决定。本文的性能判断是工程预估，VMware 结果待实机验收。[参考图](visual-reference.jpg) · [已确认的视觉与架构约定](VISUAL_BASELINE.md) · [任务书](../TASKBOOK.md)

## 对照依据

- 当前桌面读取一套 Xfce 系统默认值。面板高 32 像素，图标 22 像素。GTK 与窗口装饰采用 Greybird，图标为 elementary-xfce，中文界面字体为 Noto Sans CJK SC。xfwm4 默认开启合成。[面板](../../iso/config/includes.chroot/etc/xdg/xfce4/xfconf/xfce-perchannel-xml/xfce4-panel.xml) · [主题与字体](../../iso/config/includes.chroot/etc/xdg/xfce4/xfconf/xfce-perchannel-xml/xsettings.xml) · [窗口管理器](../../iso/config/includes.chroot/etc/xdg/xfce4/xfconf/xfce-perchannel-xml/xfwm4.xml)
- 桌面图标由 xfdesktop 管理，登录脚本按实际显示器输出名应用壁纸。创建账号时，系统从 `/etc/skel/Desktop` 提供 FeatherTerminal、FeatherBot 两个启动器。[桌面配置](../../iso/config/includes.chroot/etc/xdg/xfce4/xfconf/xfce-perchannel-xml/xfce4-desktop.xml) · [壁纸脚本](../../iso/config/includes.chroot/usr/local/bin/mengos-set-wallpaper) · [启动器安装](../../iso/config/hooks/normal/0300-mengos-terminal-icon.hook.chroot)
- FeatherTerminal 为每个标签创建 VTE，右侧工作台有文件、Diff、网络、终端助手等页面。FeatherBot 有独立窗口和配色，共享 GUI 区域显示占位说明。仓库中的工作区尚无 FeatherPulse 程序。[终端](../../rust/crates/feather-terminal/src/main.rs) · [侧栏](../../rust/crates/feather-terminal/src/sidebar/mod.rs) · [FeatherBot](../../rust/crates/feather-bot-ui/src/app.rs) · [Rust 工作区](../../rust/Cargo.toml)

## 参考图逐项对照

小表示改素材或已有配置，中表示需要配合修改多个组件及其测试，大表示需要新交互、数据接入或常驻进程。性能栏给出 VMware 中应观察的现象和可用的降级方式。

| 元素 | 当前 MengOS | 在 Xfce 上的实现与边界 | 工作量 | VMware 性能与降级 |
|---|---|---|---|---|
| 1. 蓝紫、暖桃波浪壁纸 | 原创 1920×1080 SVG，浅蓝灰渐变与地平线 | 保留现有路径，重画渐变和波形。宽屏、4∶3、双屏分别检查裁切 | 小 | 静态图无需合成。登录及改分辨率时检查重绘 |
| 2. 浅色顶栏 | 单条顶栏铺满屏幕，含窗口列表 | 沿用 xfce4-panel，调高度、留白和背景。半透明只作用于底色，图标与文字保持清晰 | 小 | 实色无需合成。开透明后检查窗口经过顶栏时文字对比度 |
| 3. 顶栏左侧应用菜单 | 左侧是 Whisker 菜单，后接任务列表 | 用原创 MengOS 图标打开现有分类与搜索。图中「文件／编辑」若指前台应用的全局菜单，各工具包支持程度不同 | 小，跨应用菜单大 | Whisker 无需合成。保留每个应用自己的菜单可覆盖 GTK4 等应用 |
| 4. 顶栏右侧状态区 | 托盘、音量、电源、时钟已有面板槽位 | 沿用 systray、PulseAudio 面板插件、Power Manager、clock。由 NetworkManager 提供实际连接状态，按来宾实际设备显示图标 | 小 | 无需合成。VMware 呈现有线网卡或无电池时，显示真实设备状态 |
| 5. 桌面纵列与应用入口 | 48 像素，显示主目录、文件系统、回收站、可移动设备，有两个 Feather 启动器 | 调 xfdesktop 图标间距。图中的 Projects、下载等快捷方式可由用户添加。变更默认布局只在新账号验收 | 小 | 无需合成。用低分辨率检查标签折行、图标是否挡住窗口 |
| 6. 圆角、阴影和玻璃层 | Greybird 装饰，xfwm4 合成已开 | xfwm4 提供透明度与阴影。GTK CSS 可给应用自己绘制的卡片做圆角。统一裁切所有客户窗口、实时模糊背后的内容超出现有合成器能力 | 中 | 阴影与跨窗透明依赖合成，拖动时可能增加重绘。关闭合成后使用实色卡片和细边框 |
| 7. 标题栏按钮 | xfwm4 用 `O\|HMC`，GTK 客户端另有 `menu:minimize,maximize,close` | 为 xfwm4 主题画原创按钮，分别验收服务端装饰和 GTK 自绘标题栏。关闭、最大化、最小化用符号和悬停态区分 | 中 | 按钮图像无需合成。分别检查缩放、键盘焦点、命中区 |
| 8. 深色 FeatherTerminal | VTE 使用默认配色，标签和侧栏随 GTK，Diff 标签已有浅色底 | 用 VTE 调色板控制终端字符、光标与 ANSI 色。应用内 GTK4 CSS 控制侧栏和标签，单独核对 Diff 选中、增、删行颜色 | 中 | 实色无需合成。用中文、长输出滚动、文本选择及红绿色弱可辨识的符号验收 |
| 9. FeatherPulse 监控卡片 | 清单已有 btop。参考图里的 CPU 曲线、磁盘和温度卡片尚待开发 | 面板可选 CPU Graph 或 System Load 看来宾指标。完整卡片需独立 FeatherPulse，用真实采样并在传感器缺失时显示「不可用」 | 面板小，应用大 | 定时采样与刷新产生负载，无需合成。窗口隐藏时暂停曲线重绘 |
| 10. 右侧控制中心 | 已有系统设置、网络与音量工具，顶栏分开进入 | 先组合 XFCE 设置、NetworkManager、pavucontrol 的入口。自定义浮层需逐项接设备和权限，来宾没有无线、蓝牙或背光时禁用相应控件 | 入口小，浮层大 | 按需打开可免常驻刷新。实色底可在关闭合成时工作 |
| 11. 通知中心 | 现有面板 XML 未配置通知历史按钮，图中的构建、AI、更新事件没有统一的通知接入 | 可选 xfce4-notifyd 的日志、面板插件和勿扰。每种 MengOS 事件需有真实发送方，通知预览按来源选择，避免显示对话与凭据正文 | 标准日志中，专用事件中至大 | 标准弹窗可用实色。控制日志保留量，验证勿扰和历史清除 |
| 12. 居中 Dock | 当前只有顶部面板，任务列表也在顶部 | 若批准，可用第二个短 xfce4-panel、launcher 和可选 tasklist，验证自动隐藏、最大化及屏幕下边缘。若保留单栏，可继续从 Whisker 和桌面启动 | 中 | 普通启动器无需合成。关闭透明和动画可减少边缘重绘 |
| 13. 应用图标与紫色文件夹 | elementary-xfce。两个 Feather 启动器分别用 `utilities-terminal`、`dialog-information-symbolic` | 先为两个应用绘制具名 SVG，安装到 hicolor。统一文件夹需要单独的主题继承方案，保留第三方应用的识别性 | 两个图标小，整套中至大 | 静态图标无需合成。检查 16、22、48 像素及 2 倍缩放 |
| 14. 文件管理器和 AI 窗口排布 | Thunar、FeatherTerminal 和 FeatherBot 都可独立打开。终端助手与独立 Bot 共享私聊 | Thunar 可通过 GTK3 主题获得间距与选中色。终端右侧工作台和 FeatherBot 三栏分别调整。概念图中的多 Bot 排版不改变服务、窗口归属和共享 GUI 的隔离要求 | 视觉中 | 普通布局无需合成。缩小窗口检查侧栏折叠、焦点和真实终端输入 |

已用 Debian trixie 的 amd64 软件包索引核对候选组件。面板为 4.20.4-1、xfwm4 为 4.20.0-1、xfdesktop4 为 4.20.1-1、xfce4-notifyd 为 0.9.7-2。表中可选插件可从 Debian 获取，实际启用情况以镜像包清单和当前账号的 xfconf 为准。[镜像包清单源](../../iso/config/package-lists/mengos.list.chroot) · [Xfce Panel](https://docs.xfce.org/xfce/xfce4-panel/start) · [xfwm4 合成设置](https://docs.xfce.org/xfce/xfwm4/wmtweaks) · [通知服务](https://docs.xfce.org/apps/notifyd/start) · [VTE 调色板](https://gnome.pages.gitlab.gnome.org/vte/gtk4/method.Terminal.set_colors.html)

## 现有约定与效果图的冲突

| 取舍 | 方案 A 及影响 | 方案 B 及影响 |
|---|---|---|
| D1 单顶栏与底部 Dock | 保留 T6 的顶栏、任务列表和桌面启动器，给终端留出底部空间 | 增加可关闭的居中启动栏。需更新 T6 决策并定义顶部任务列表与底栏的分工 |
| D2 Whisker 与图中的横向菜单 | 保留可搜索的应用菜单，窗口自己的「文件／编辑」继续可用 | 顶栏增加 MengOS 固定入口，占用任务列表宽度。若要求随前台应用变化，应单独立项验证 GTK3、GTK4、Qt 和 Firefox |
| D3 浅色 Greybird 与深色终端 | 仅给 VTE 内容区深色调色板，侧栏及标题沿用桌面主题 | 整个 FeatherTerminal 用深色，桌面与 FeatherBot 保留浅色。需新增 GTK4 侧栏、Diff 与失焦状态的配色验收 |
| D4 圆角玻璃与来宾机流畅度 | 默认实色卡片、细边框，关闭合成仍可读 | 开启合成时增加有限透明和阴影，保留实色回退。实时背景模糊需另行评估合成路线 |
| D5 常驻卡片与独立应用 | 首版用按需打开的设置、通知日志和独立监控窗口，节省桌面空间 | 可将 FeatherPulse 紧凑视图和控制浮层列入第四批，需定义采样、设备缺失、通知来源及关闭行为 |
| D6 通用图标与原创范围 | 只替换 MengOS 自有启动器，沿用现有文件夹及第三方图标，维护量小 | 统一文件夹、动作和应用图标，需处理多尺寸、主题继承、缺失图标及逐文件许可 |

效果图把多 Bot 管理画在终端附近。两种视觉布局均保留右侧终端工作台、原侧栏入口和独立 FeatherBot。共享 GUI 的隔离及排队属于第四批功能，排版决定不改变这些职责。[已确认的组件职责](VISUAL_BASELINE.md#4-功能与架构完全按原文档执行最高优先级) · [T6 设计记录](../DECISIONS.md)

## 可分阶段实施的范围

以下是批准后的候选文件范围。各阶段可独立验收，已有账号的 xfconf 与新账号系统默认值分别检查。

| 阶段 | 候选文件与范围 | 验收观察点 |
|---|---|---|
| 1. 壁纸、配色、终端 | `iso/config/includes.chroot/usr/share/backgrounds/mengos/default.svg`、Xfce 配置目录下的 `xsettings.xml` 和 `xfwm4.xml`。终端涉及 `rust/crates/feather-terminal/src/main.rs`、`src/sidebar/changes/diff_view.rs` 和应用内样式，按 D3 确定边界 | 对照同一屏幕的改前、改后截图，核对中文、ANSI 颜色、Diff、选区与焦点。关闭合成后重复 |
| 2. 原创图标 | 两个 Rust 包 `assets/` 下的启动器及图标、各自 `Cargo.toml` 的 deb 资产映射。若扩大为系统主题，再涉及 `usr/share/icons/`、`xsettings.xml`、包清单和版权说明 | 新账号的菜单、桌面、任务列表在多尺寸下可识别，缺少自有图标时可回退 |
| 3. 面板与桌面布局 | Xfce 配置目录下的 `xfce4-panel.xml`、`xfce4-desktop.xml` 和批准使用的面板插件。新增依赖才改 `iso/config/package-lists/mengos.list.chroot` | 用 1280×800 及宽屏检查任务列表、最大化窗口、自动隐藏与通知历史。验证旧账号的启动器仍可用 |
| 4. 动态控件 | 单独立卡开发 FeatherPulse 或控制中心。届时才涉及独立 Rust 包、桌面启动器、通知事件发送方和打包规则，按 D5 划范围 | 对照来宾的实际指标。无传感器、无无线设备和勿扰模式分别验收。暂停采样后检查空闲负载 |

在同一 VMware 快照上固定 vCPU、内存、分辨率和缩放，每轮只切换一项。分别记录 3D 加速开／关，以及 xfwm4 合成开／关。保存启动后相同空闲时段的 CPU、内存，试拖窗口、滚动 VTE、展开面板。记录异常对应的组合、截图和镜像版本，再决定默认特效。[当前验收记录](../ACCEPTANCE.md)

## 图标来源与许可证

| 路径 | 许可证与交付物 | 使用范围 |
|---|---|---|
| 从空白画布制作 MengOS SVG | 可沿用仓库 MIT，保留作者及版权声明，随包提供可编辑 SVG。图形轮廓、配色、羽毛或终端符号由项目原创。[仓库许可证](../../LICENSE) | 优先覆盖 FeatherTerminal、FeatherBot，另做小尺寸单色版。苹果图标、字体、商标、壁纸和 WhiteSur 素材均排除在素材来源之外 |
| 继承现有 elementary-xfce | trixie 的 0.21-1 版权表将大部分文件列为 GPL-3+，另列有 GPL-2+ 和 CC-BY-SA-2.0 等例外。复用时按实际文件保留许可与署名。主题继承可直接使用 Debian 安装的资源。[Debian 逐文件版权表](https://metadata.ftp-master.debian.org/changelogs/main/e/elementary-xfce/elementary-xfce_0.21-1_copyright) | 只覆盖 MengOS 名称下的图标，其余交给父主题，最容易与现有 ISO 连续使用 |
| 选用 Papirus 自由图标作底层主题 | trixie 的 20250501-1 标为 GPL-3。随包提供上游版权和许可证。修改、分发衍生图标时提供相应源码并遵守 GPL，单独保留第三方标识的权利说明。[Debian 版权表](https://metadata.ftp-master.debian.org/changelogs/main/p/papirus-icon-theme/papirus-icon-theme_20250501-1_copyright) | 适合需要整套文件夹与动作图标时评估。须另验 ISO 增量、符号图标对比度及品牌图标表现 |

## 需要用户决定的问题

1. **D1 启动入口**　保留单顶栏，还是允许额外的居中底栏？若需要底栏，顶栏是否继续显示已打开的窗口？
2. **D2 顶栏菜单**　保留 Whisker，增加固定的 MengOS 快捷入口，还是为跨应用全局菜单另立验证任务？
3. **D3 深色范围**　只改 VTE 内容区，还是将标签、右侧工作台和 Diff 一起改为深色？
4. **D4 默认特效**　默认用实色，还是在 VMware 实测流畅后默认启用轻透明和阴影？
5. **D5 桌面组件**　首版使用现有设置与通知入口，还是在第四批优先开发某个组件？若开发，请在 FeatherPulse 紧凑视图、控制中心、通知历史中选首项。
6. **D6 图标**　先做两个 MIT 原创 Feather 图标并沿用 elementary-xfce，还是要把文件夹和动作图标也纳入？若扩大范围，选择扩展 elementary-xfce 或评估 Papirus。
