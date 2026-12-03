# FeatherBot 通信协议（`featherbot` / 图形界面 ↔ `feather-botd`）

本文件描述 MengOS 的模型网关后台服务 `feather-botd` 对外提供的协议。
`featherbot` 命令行与 FeatherBot 窗口均通过本协议读取数据和调用模型。

- 传输层：Unix socket，路径 `$XDG_RUNTIME_DIR/mengos/featherbot.sock`，权限 `0600`。
- 编码：**每行一个 JSON**（UTF-8，`\n` 结尾），一问一答。
- 每个客户端连接由服务端单独开一个线程。私聊请求等模型返回，群聊发送请求立即返回本轮的信息，客户端轮询新增事件。
- 协议版本固定写在 `v` 字段里，目前是 `1`。版本不认识时服务端返回 `bad_version`。

## 1. 请求与响应

请求：

```json
{"v":1,"id":"6f1c3d2e-0000-4000-8000-000000000001","method":"ping","params":{}}
```

成功响应（`ok` 为 `true`，只有 `result`）：

```json
{"v":1,"id":"6f1c3d2e-0000-4000-8000-000000000001","ok":true,"result":{"pong":true,"version":"0.0.1+61"}}
```

失败响应（`ok` 为 `false`，只有 `error`）：

```json
{"v":1,"id":"6f1c3d2e-0000-4000-8000-000000000001","ok":false,"error":{"kind":"disabled","message":"模型网关未启用：请先启用网关（启用时会告诉你消息会发送到哪台服务器）"}}
```

`error.kind` 取值：

| kind | 含义 |
|---|---|
| `bad_request` | 这一行不是合法 JSON |
| `bad_version` | `v` 不是 1 |
| `bad_params` | `params` 字段不对或缺失 |
| `unknown_method` | 方法名不认识 |
| `not_found` | 找不到 Bot / 对话 |
| `conflict` | 重名等冲突 |
| `busy` | 公共群聊正在处理上一轮，请稍后再发送 |
| `bot_disabled` | 这个 Bot 已停用 |
| `storage` | 读写数据文件失败 |
| `disabled` | 网关未启用（此时**没有发出任何网络请求**） |
| `not_configured` | 没填接口地址或模型名 |
| `missing_key` | 这个预设需要 Key，但没设置 |
| `auth` | 模型服务返回 401 / 403 |
| `rate_limited` | 模型服务返回 429 |
| `server` | 模型服务返回 5xx |
| `timeout` | 超过配置的超时时间 |
| `network` | 连不上模型服务 |
| `bad_response` | 模型服务返回的内容不是预期结构 |

## 2. 方法与示例

### 2.1 `ping`

请求：

```json
{"v":1,"id":"r1","method":"ping","params":{}}
```

响应：

```json
{"v":1,"id":"r1","ok":true,"result":{"pong":true,"version":"0.0.1+61"}}
```

### 2.2 `status`

请求：

```json
{"v":1,"id":"r2","method":"status","params":{}}
```

响应：

```json
{"v":1,"id":"r2","ok":true,"result":{"version":"0.0.1+61","preset":"deepseek","preset_label":"DeepSeek","base_url":"https://api.deepseek.com/v1","model":"deepseek-chat","host":"api.deepseek.com","enabled":false,"key_set":false,"key_len":0,"timeout_secs":60,"max_context_messages":20,"bots":1}}
```

`key_set` / `key_len` 只是「有没有」「多长」，**协议里永远不会出现 Key 原文**。

### 2.3 `list_bots`

请求：

```json
{"v":1,"id":"r3","method":"list_bots","params":{}}
```

响应：

```json
{"v":1,"id":"r3","ok":true,"result":{"bots":[{"id":"0b6f…","name":"助手","persona":"你是 MengOS 中的中文助手，回答简洁准确。","model_override":null,"enabled":true,"created_at":1795869245}]}}
```

### 2.4 `create_bot`

请求：

```json
{"v":1,"id":"r4","method":"create_bot","params":{"name":"翻译官","persona":"你是翻译，只输出译文。","model_override":"qwen-plus"}}
```

响应：

```json
{"v":1,"id":"r4","ok":true,"result":{"bot":{"id":"7d21…","name":"翻译官","persona":"你是翻译，只输出译文。","model_override":"qwen-plus","enabled":true,"created_at":1795869300}}}
```

### 2.5 `update_bot`

`params` 里只给要改的字段；`model_override` 给空字符串表示恢复「用网关默认模型」。

请求：

```json
{"v":1,"id":"r5","method":"update_bot","params":{"id":"7d21…","name":"翻译官二号","enabled":false}}
```

响应：

```json
{"v":1,"id":"r5","ok":true,"result":{"bot":{"id":"7d21…","name":"翻译官二号","persona":"你是翻译，只输出译文。","model_override":"qwen-plus","enabled":false,"created_at":1795869300}}}
```

### 2.6 `copy_bot`

请求：

```json
{"v":1,"id":"r6","method":"copy_bot","params":{"id":"7d21…"}}
```

响应：

```json
{"v":1,"id":"r6","ok":true,"result":{"bot":{"id":"9a02…","name":"翻译官二号 副本","persona":"你是翻译，只输出译文。","model_override":"qwen-plus","enabled":false,"created_at":1795869400}}}
```

### 2.7 `delete_bot`

删除 Bot 时会同时删掉它的私聊记录（`conversations/private-<Bot ID>.jsonl`）。

请求：

```json
{"v":1,"id":"r7","method":"delete_bot","params":{"id":"7d21…"}}
```

响应：

```json
{"v":1,"id":"r7","ok":true,"result":{"bot":{"id":"7d21…","name":"翻译官二号","persona":"你是翻译，只输出译文。","model_override":"qwen-plus","enabled":false,"created_at":1795869300}}}
```

### 2.8 `list_conversations`

请求：

```json
{"v":1,"id":"r8","method":"list_conversations","params":{}}
```

响应：

```json
{"v":1,"id":"r8","ok":true,"result":{"conversations":[{"id":"private-0b6f…","bot_id":"0b6f…","bot_name":"助手","message_count":3,"updated_at":1795869500}]}}
```

### 2.9 `get_messages`

`limit` 可省略；给了就只返回最后 N 条。

请求：

```json
{"v":1,"id":"r9","method":"get_messages","params":{"conversation_id":"private-0b6f…","limit":20}}
```

响应：

```json
{"v":1,"id":"r9","ok":true,"result":{"conversation_id":"private-0b6f…","messages":[{"role":"user","content":"你好","at":1795869480},{"role":"assistant","content":"你好！有什么可以帮你的？","at":1795869482,"prompt_tokens":7,"completion_tokens":3,"latency_ms":1180,"model":"deepseek-chat"}]}}
```

`role` 取值：`user`（用户）、`assistant`（Bot）、`system`（系统提示，正常不会出现在对话文件里）、
`error`（界面上的红色错误提示）。

### 2.10 `send_message`

会真的调模型。**未启用时返回 `disabled` 且不发出任何网络请求**；调用失败时这条用户消息
仍然会被记下来，同时写一条 `outcome` 是错误类型的用量记录。

请求：

```json
{"v":1,"id":"r10","method":"send_message","params":{"bot_id":"0b6f…","text":"用一句话介绍 Debian"}}
```

响应：

```json
{"v":1,"id":"r10","ok":true,"result":{"conversation_id":"private-0b6f…","user":{"role":"user","content":"用一句话介绍 Debian","at":1795869600},"reply":{"role":"assistant","content":"Debian 是一个以稳定和自由软件著称的 Linux 发行版。","at":1795869602,"prompt_tokens":21,"completion_tokens":18,"latency_ms":1400,"model":"deepseek-chat"}}}
```

失败示例（网关没启用）：

```json
{"v":1,"id":"r10","ok":false,"error":{"kind":"disabled","message":"模型网关未启用：请先启用网关（启用时会告诉你消息会发送到哪台服务器）"}}
```

### 2.11 `clear_conversation`

传入私聊 ID 时只清空该 Bot 的私聊。传入固定 ID `group-public` 时只清空公共群聊，并取消正在处理的轮次。用量统计独立保留。

请求：

```json
{"v":1,"id":"r11","method":"clear_conversation","params":{"conversation_id":"private-0b6f…"}}
```

响应：

```json
{"v":1,"id":"r11","ok":true,"result":{"removed":3}}
```

### 2.12 `clear_all`

清空所有私聊、公共群聊与用量记录，保留 Bot、网关配置和 Key。清理前已提交给供应商的请求可能仍会运行。正在等待模型的私聊会返回 `history_cleared`，旧回复和用量均不会重新写入。清理后发起的私聊从空历史开始。

请求：

```json
{"v":1,"id":"r12","method":"clear_all","params":{}}
```

响应：

```json
{"v":1,"id":"r12","ok":true,"result":{"conversations":1,"usage_removed":true}}
```

### 2.13 `get_usage_summary`

请求：

```json
{"v":1,"id":"r13","method":"get_usage_summary","params":{}}
```

响应：

```json
{"v":1,"id":"r13","ok":true,"result":{"rows":[{"bot_id":"0b6f…","bot_name":"助手","model":"deepseek-chat","calls":2,"failures":0,"prompt_tokens":28,"completion_tokens":21,"avg_latency_ms":1300}],"total_calls":2,"total_failures":0,"total_prompt_tokens":28,"total_completion_tokens":21,"details":{"missing_usage_calls":0,"avg_latency_ms":1300,"top_bot":"助手","top_model":"deepseek-chat"}}}
```

`details` 自 T21 起返回。平均耗时按所有调用逐次计算，没有调用时为 `null`。成功回复缺少任一 token 计数时计入 `missing_usage_calls`，真实的零计数保留。最常用 Bot 按 ID 跨模型合计并显示最近的名字，模型跨 Bot 合计，并列时取排序最前的 ID 或模型名。旧版服务只返回原有汇总字段。

### 2.14 `get_config`

请求：

```json
{"v":1,"id":"r14","method":"get_config","params":{}}
```

响应：

```json
{"v":1,"id":"r14","ok":true,"result":{"preset":"deepseek","preset_label":"DeepSeek","base_url":"https://api.deepseek.com/v1","model":"deepseek-chat","host":"api.deepseek.com","enabled":true,"key_set":true,"key_len":35,"timeout_secs":60,"max_context_messages":20}}
```

### 2.15 `set_config`

只改给出的字段。切换预设时，如果不是 `custom`，`base_url` 与 `model` 会自动换成该预设的默认值。

请求：

```json
{"v":1,"id":"r15","method":"set_config","params":{"preset":"dashscope"}}
```

响应：

```json
{"v":1,"id":"r15","ok":true,"result":{"preset":"dashscope","preset_label":"阿里云百炼","base_url":"https://dashscope.aliyuncs.com/compatible-mode/v1","model":"qwen-plus","host":"dashscope.aliyuncs.com","enabled":false,"key_set":false,"key_len":0,"timeout_secs":60,"max_context_messages":20}}
```

启用网关（界面上的确认框应该在**调用这个方法之前**弹，并把 `host` 写进提示里）：

```json
{"v":1,"id":"r16","method":"set_config","params":{"enabled":true}}
```

### 2.16 `set_key`（本协议扩展）

请求：

```json
{"v":1,"id":"r17","method":"set_key","params":{"key":"<用户的 Key>"}}
```

响应：

```json
{"v":1,"id":"r17","ok":true,"result":{"key_set":true,"key_len":35}}
```

服务端把 Key 写进 `~/.config/mengos/featherbot/secrets.toml`（权限 `0600`），
**不会**写进 `config.toml`、日志、用量记录或任何错误信息。

### 2.17 `clear_key`（本协议扩展）

请求：

```json
{"v":1,"id":"r18","method":"clear_key","params":{}}
```

响应：

```json
{"v":1,"id":"r18","ok":true,"result":{"key_set":false,"key_len":0}}
```

### 2.18 `send_group_message`

每个用户的服务有一个公共群聊，对话 ID 为 `group-public`。提交一条消息后，服务先保存用户事件，再返回本轮 ID、该事件的 ID 和将要回复的 Bot 名单。`recipients` 按回复顺序排列。消息里有 @ 时只选匹配的已启用 Bot，没有 @ 时按 Bot 列表顺序选择所有已启用 Bot。没有匹配项时用户消息仍保留，`recipients` 为空数组。

请求与响应示例

```json
{"v":1,"id":"r19","method":"send_group_message","params":{"text":"@翻译官 我喜欢 Linux"}}
```

```json
{"v":1,"id":"r19","ok":true,"result":{"turn_id":"t1","user_event_id":"e1","recipients":["翻译官"]}}
```

每个 Bot 按自己的 persona 和模型配置处理群聊上下文。服务给最近 20 条群聊消息加上说话人前缀，本轮已发言成员的回复以输入角色传给后续 Bot，使其开始新的回答。群聊事件与已存历史仍保留原始角色。私聊各自保存。单个 Bot 的失败记为署名错误事件，后续 Bot 继续回复。收到 `busy` 表示服务尚在处理上一轮，客户端可继续读取事件。

### 2.19 `get_group_events`

首次读取传 `{}` 获取完整群史。后续每秒传上次读到的最后一条事件 ID（`after_id`），只取其后的事件，按写入顺序返回。事件的 `id`、`turn_id` 和 `speaker` 与 `role`、`content`、`at` 在同一层级。用户事件的 `speaker` 为「用户」，Bot 回复和错误的 `speaker` 为对应 Bot 名。模型名和 token 从供应商响应读取，缺少的可选字段会省略。

以下示例沿用上一步返回的用户事件游标。只等待自己本轮回复的客户端可从这里开始，按 `turn_id` 筛选事件。

```json
{"v":1,"id":"r20","method":"get_group_events","params":{"after_id":"e1"}}
```

```json
{"v":1,"id":"r20","ok":true,"result":{"events":[{"id":"e2","turn_id":"t1","speaker":"翻译官","role":"assistant","content":"I like Linux.","at":1795869701,"model":"qwen-plus","prompt_tokens":14,"completion_tokens":4,"latency_ms":820}],"reset":false,"active_turn":null}}
```

`active_turn` 为当前处理中的轮次 ID，空闲时为 `null`。即使本轮已结束，也要先读取这一批事件，最后一条回复可能刚刚写入。指定的游标已失效时（如群聊被清空），服务返回 `reset: true` 与当前完整群史。显示群史的客户端应替换旧列表，只等待某一轮的 CLI 此时结束等待。

清空群聊使用 `clear_conversation`。其他客户端下次使用旧游标轮询时会看到重置。

```json
{"v":1,"id":"r21","method":"clear_conversation","params":{"conversation_id":"group-public"}}
```

```json
{"v":1,"id":"r21","ok":true,"result":{"removed":2}}
```

## 3. 数据文件位置

| 文件 | 权限 | 内容 |
|---|---|---|
| `~/.config/mengos/featherbot/config.toml` | 0600 | 网关配置（**不含 Key**） |
| `~/.config/mengos/featherbot/secrets.toml` | 0600 | `[keys] default = "<Key>"` |
| `~/.local/share/mengos/featherbot/bots.json` | 0600 | Bot 列表 |
| `~/.local/share/mengos/featherbot/conversations/private-<Bot ID>.jsonl` | 0600 | 该 Bot 的私聊，每行一条消息 |
| `~/.local/share/mengos/featherbot/conversations/group-public.jsonl` | 0600 | 公共群聊，每行一个带说话人和轮次的事件 |
| `~/.local/share/mengos/featherbot/usage.jsonl` | 0600 | 每行一次调用：时间、Bot、对话、provider、model、token、耗时、结果。**不含消息内容** |

文件损坏时：改名为 `<文件名>.broken-<时间>`，使用默认值，在 stderr 打印警告，服务不退出。

目录与文件位置可以用环境变量改（测试与 CI 就是这么做的）：
`MENGOS_FEATHERBOT_CONFIG_DIR`、`MENGOS_FEATHERBOT_DATA_DIR`、`MENGOS_FEATHERBOT_SOCKET`。

## 4. 命令行与协议的对应

| 命令 | 方法 |
|---|---|
| `featherbot status` | `status` |
| `featherbot config preset/model/base-url` | `set_config` |
| `featherbot enable` / `disable` | `set_config`（`enabled`） |
| `featherbot key set` / `key import` | `set_key` |
| `featherbot key clear` | `clear_key` |
| `featherbot bots` | `list_bots` |
| `featherbot chat` | `list_bots` + `send_message` |
| `featherbot history` | `list_bots` + `get_messages` |
| `featherbot group "<消息>"` | `send_group_message` + `get_group_events`，每条回复或错误带 Bot 名 |
| `featherbot group-history` | `get_group_events`（省略游标） |
| `featherbot clear --group` | `clear_conversation`，传 `group-public` |
| `featherbot clear` | `clear_conversation` / `clear_all` |
| `featherbot usage` | `get_usage_summary` |
