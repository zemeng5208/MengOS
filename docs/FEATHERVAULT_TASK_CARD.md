# 第四批任务卡草稿 · T24 FeatherVault

**待审阅**。建议把 FeatherVault 作为第四批第一张卡。目标是让一个已有 FeatherBot 账号把模型 Key 迁入自己选择的 KeePassXC 数据库，再用原来的 CLI、终端助手和独立 Bot 窗口继续对话。首次使用者直接在库中建立条目。视觉选择仍按 T23 的 D1–D6 后补。[第三批存储决定](DECISIONS.md) · [第四批交接](TASKBOOK.md) · [T23 待决定的问题](design/VISUAL_ASSESSMENT.md#需要用户决定的问题)

## 起点与实现建议

| 已核对的起点 | 建议的第一版 |
|---|---|
| FeatherTerminal 第六页是占位页。项目设计中 FeatherVault 是独立应用 | 给 FeatherVault 独立的应用菜单入口，第六页显示库状态和「打开 FeatherVault」。两处都能进入同一套 KeePassXC 原生建库、解锁、改密、加锁和条目管理流程。用同一账号打开两个入口时复用已有窗口。[第六页](../rust/crates/feather-terminal/src/sidebar/vault.rs) · [组件职责](design/VISUAL_BASELINE.md) |
| `feather-botd` 当前把 `[keys].default` 存在 `~/.config/mengos/featherbot/secrets.toml`，权限为 `0600`。配置通过 `key_id` 引用它 | KeePassXC 管理唯一的持久密码库、主密码和 KDBX 加解密。FeatherBot 通过当前用户会话的 Secret Service 访问用户在 KeePassXC 中明确开放的专用组。配置继续只保存引用。[旧格式与读写](../rust/crates/feather-bot/src/secrets.rs) · [配置](../rust/crates/feather-bot/src/config.rs) |
| Debian 13 trixie 同时有 `keepassxc-full` 与 `keepassxc-minimal`。元包 `keepassxc` 允许其中任一种满足依赖 | 建议明确依赖 `keepassxc-full`。已核对 `2.7.10+dfsg1-1` 的 Debian 构建规则，full 用 `WITH_XC_ALL=ON`。amd64 包实际提供 `/usr/bin/keepassxc`、`/usr/bin/keepassxc-cli` 和 `org.keepassxc.KeePassXC.desktop`。实施时在真实用户会话验证服务、集合和组暴露行为。[Debian 软件包](https://packages.debian.org/trixie/keepassxc-full) · [Debian 打包源](https://deb.debian.org/debian/pool/main/k/keepassxc/keepassxc_2.7.10+dfsg1-1.debian.tar.xz) · [KeePassXC 集成说明](https://keepassxc.org/docs/KeePassXC_UserGuide.html#_secret_service_integration) |

## 开发步骤

1. **先验证会话接口。** 在 Debian 13 的独立 D-Bus 会话中，用 KeePassXC 创建一次性 KDBX 和 `MengOS` 组，按用户指南在程序设置里启用 Secret Service，并在数据库设置里选定开放的组。验证未启动、库锁定、已解锁、用户拒绝授权以及其他程序占用 `org.freedesktop.secrets` 的情形。确认条目实际进入所选 KDBX，锁库后再解锁能读回。若当前服务提供者或目标集合无法识别，向用户显示配置入口，暂停写入。[Secret Service 规范](https://specifications.freedesktop.org/secret-service/latest/) · [KeePassXC 用户指南](https://keepassxc.org/docs/KeePassXC_UserGuide.html#_secret_service_integration)
2. **接入独立入口与终端第六页。** 原生窗口负责主密码输入、创建和解锁。侧栏只展示库状态、所需操作和打开按钮。自动锁定依照用户在 KeePassXC 中设置的空闲、锁屏、关闭数据库策略。状态更新和会话调用在后台完成，终端输入保持可用。
3. **接入网关。** `feather-botd` 是 MengOS 中负责模型 Key 的读写方。用应用标识与稳定的 `key_id` 定位专用条目，采用现成 Secret Service 客户端库。保留 `featherbot key set/import/clear`、GUI 设置和旧 socket 客户端的入口。状态区分「未设置」「已设置」「库已锁定」「服务不可用」。旧客户端能解析新增的可选状态。需要 Key 的请求遇到锁库时提示解锁，在解锁前不调用供应商。Ollama 的免 Key 对话可照常工作。
4. **迁移现有账号。** 在用户选择迁移时，读取现有 `key_id`，只处理对应旧条目。先检查库中是否已有匹配项，再写入并核对值。落盘后重新打开或解锁库验证可读，再持久记录迁移完成，最后清理旧文件中对应的字段。其余条目与文件权限保持原样。写入失败、取消、磁盘满或中途退出时保留仍可用的原记录。重试应识别已写入的同值条目，遇到异值让用户选保留哪一项。后台串行处理同一 Key 的迁移、修改和清除，避免重复条目或旧值覆盖新值。
5. **交付用户步骤。** 在中文手册写明初次建库、选择开放组、旧账号迁移、锁定提示、从文件导入及备份恢复。主密码只输入 KeePassXC，导入源文件由用户管理。日志、通知、展示用截图只保留状态和必要的非敏感信息。数据库备份使用 KeePassXC 的 KDBX 流程。

## 变更范围与交付物

| 范围 | 预计涉及文件和产物 |
|---|---|
| 软件包与桌面集成 | `iso/config/package-lists/mengos.list.chroot`、独立启动器和必要的 deb 资产映射。用构建清单确认 full 版本进入 ISO，核对已安装系统按 deb 更新时的依赖 |
| 后台和协议 | `rust/crates/feather-bot/src/{secrets,config,service,protocol}.rs` 及相应 CLI 客户端。补充真实 Secret Service 集成测试、迁移中断与重试测试、旧版配置读取测试 |
| 用户界面与说明 | `rust/crates/feather-terminal/src/sidebar/vault.rs`、与 Key 状态有关的 FeatherBot 设置、`docs/FEATHERBOT_PROTOCOL.md`、`docs/USER_GUIDE_ZH.md` 和 `docs/STATUS.md` |
| 交付证据 | 建议实施分支 `task/T24-feathervault`。PR 附锁定、解锁、迁移结果、CI 日志、相关候选 deb 和 ISO。测试使用临时库和生成的测试值，报告只写布尔结果、条目数、版本等可公开信息 |

## 验收清单

| 编号 | 操作 | 通过条件 |
|---|---|---|
| F1 新账号 | 在新虚拟机启动 FeatherVault，再从终端第六页打开。创建测试库并开放专用组 | 进入同一数据库。解锁在 KeePassXC 原生窗口完成，第六页显示当前状态 |
| F2 普通条目 | 在原生窗口添加、修改、删除一个自建的临时条目，锁库后重新打开 | 数据按操作持久化，锁定时侧栏不展示秘密，已有其他组和条目保持原样 |
| F3 Key 与已有客户端 | 用 `key set` 设置一次性测试值，再通过 `key import` 更新。在专用组内核对条目数，用本地测试服务校验一次请求。最后执行 `key clear` | 更新同一个条目。清除只影响对应 Key，导入文件保留，状态和旧客户端可用 |
| F4 锁定与免 Key | 锁库后分别尝试需要 Key 和免 Key 的预设，再解锁重试 | 前者提示解锁，测试服务收到 0 次请求。Ollama 可正常回复，解锁后原 Key 可继续使用 |
| F5 旧账号与中断 | 用旧包创建临时 `secrets.toml`。分别在写入前取消、已写入但尚未确认时退出、正常完成迁移，再重启 | 未完成时保留可恢复来源。重试后只留一个有效库条目。完成后旧明文字段已清理，Bot、私聊、群聊与用量保持原值 |
| F6 冲突与并发 | 在库中预置不同值，再启动迁移；另测迁移过程中同时修改或清除该 Key | 提示用户选择冲突项。取消时保留两方的原值。并发操作按确定顺序生效，重试不会复活已清除的值 |
| F7 提供者与会话 | 用另一 Secret Service 提供者占用会话名，另测 KeePassXC 未启动和服务重启 | 不向其他库写入。给出可恢复的状态，切回用户选定的 KeePassXC 后可继续，模型网关与桌面会话都能退出或重启 |
| F8 包与实机 | CI 在真实 KeePassXC 上跑 F3–F7 的自动部分，检查临时测试值是否出现在日志或新配置中。在 VMware 上完成 F1、锁屏／解锁、注销重登、备份恢复 | CI 和人工结果分别记载。重登后保持用户的锁定策略，备份的 KDBX 可由所有者重新打开。提交与截图均不包含测试值或数据库 |

## 实施前需要审阅的取舍

1. 建议首版采用「独立 FeatherVault 入口＋KeePassXC 原生管理＋终端状态页」。如果需要原创条目管理界面，应另估界面、权限提示和测试范围。
2. 建议新账号直接使用 KDBX，旧账号在明确迁移前沿用已有配置并显示迁移入口。迁移完成后只从所选库读取。若要求升级后立即停止使用旧 Key，需要在升级手册中说明首次解锁前对云端对话的影响。
3. 建议沿用用户自己的锁定与 KDBX 备份策略。第四批若需要统一的默认锁定时长或额外导出格式，再单独确认其影响。
