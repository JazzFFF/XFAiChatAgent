# XFAiChatAgent

桌面 AI 多模型聊天客户端（Tauri 2 + React + TypeScript + SQLite）。

## 文档

| 文档 | 路径 |
|------|------|
| 立项 | `docs/initiation/2026-07-23-XFAiChatAgent-立项.md` |
| 需求 | `docs/requirements/2026-07-23-XFAiChatAgent-需求.md` |
| 技术设计 | `docs/design/2026-07-23-XFAiChatAgent-技术设计.md` |
| 视觉 | `docs/design/2026-07-23-XFAiChatAgent-视觉设计.md` |
| DESIGN | `DESIGN.md` |
| 计划 | `docs/plans/2026-07-23-XFAiChatAgent-P0实现计划.md` |
| 端口 | `docs/ports.md` |
| 交接 | `docs/session-handoff.md` |

## 启动

```bat
scripts\dev.bat
```

或：`npm run tauri dev`（Vite strictPort **1460**）

## 便携构建（内测）

```bat
scripts\build-portable.bat
```

说明：`docs/release/便携包构建说明.md` · 产物：`src-tauri/target/release/xfai-chat-agent.exe`

## 约定

- 前端仅通过 `src/api/` 调用 `invoke`（后续 Task 添加）
- UI 对齐 `docs/design/XFAiChatAgent/mocks/` 与 `DESIGN.md`（accent `#0F766E`）
- 不写单元测试；验证靠 lint/build + 手跑
- 列表页用 `src/components/DataTable.tsx`（# / 排序 / 搜索 / 分页 / 批删 / 表卡）
- 关窗：`InflightProvider` + `useCloseGuard`；需 `core:window:allow-destroy`

## Tauri commands（当前）

| Command | 说明 |
|---------|------|
| `greet` | 示例；空名返回 `AppError VALIDATION` |
| `error_sample` | 返回结构化 `AppError`（前端映射测通） |
| `db_health` | SQLite 健康检查：路径 / schemaVersion / providerCount |
| `folder_*` | 文件夹 list/create/update/delete（删夹不删会话） |
| `conversation_*` | 会话 CRUD + 分页搜索（标题/正文） |
| `provider_list` / `provider_upsert` / `provider_delete` | Provider 元数据（无 Key） |
| `provider_set_key` / `provider_clear_key` | Key → vault；DB 仅 `vault_ref` + `key_hint` |
| `provider_test` | 测通；返回 `latencyMs` |
| `model_list` / `model_refresh` | 本地列表 / 远程拉取写入 `models` |
| `conversation_set_params` | 校验 temperature/topP/… → `params_json` |
| `conversation_summarize` / `conversation_get_summary` | 会话总结；可选 `instruction` 引导；描述存 `summary_instruction` |
| `chat_start` / `chat_stop` | 流式生成；Event `chat://chunk|done|error`；可并行多 msg_id |
| `message_list` / `message_update` / `message_delete` | 消息读写删；list 默认 active 枝路径；删为子树 |
| `message_resend` / `message_branch` | 分叉重发 / 从某消息开新枝并生成 |
| `message_siblings` / `conversation_set_leaf` | 兄弟枝切换；设置当前 leaf |
| `export_markdown` / `export_json` / `export_pdf` | 对话框选路径导出；PDF=可打印 HTML（浏览器 Ctrl+P）；取消 → CANCELLED |
| `export_message_markdown` | 单条消息导出 MD；取消无脏文件 |
| `import_conversation` | 本应用单会话 MD/JSON |
| `import_history` / `import_chatgpt` | 多源历史（自动识别 ChatGPT/Claude/xfai/Chatbox/DeepSeek类/通用）；chatgpt 为强制兼容入口 |
| `backup_export_zip` / `backup_restore_zip` | 全库 SQLite ZIP（含 manifest）；不含 API Key |
| `prompt_*` | 提示词 CRUD / 分类清空 / `prompt_render` 变量校验 |
| `tag_*` / `conversation_tags_*` | 标签 CRUD；会话打标；列表可按 tag 筛选 |
| `attachment_add` / `attachment_list` / `attachment_delete` | 会话附件（文本抽取进下一条消息上下文） |
| `settings_get` / `settings_set` | 应用设置 KV（JSON） |
| `web_search` | 网页搜索（DuckDuckGo / Tavily） |
| `plugin_list` / `plugin_set_enabled` / `plugin_import_json` / `plugin_delete` | 插件；内置 6 种 + 自定义 JSON（kind 白名单）；聊天前最多 2 轮 tools |
| `conversation_plugins_get` / `conversation_plugins_set` | 会话级插件覆盖（继承 / 强制开 / 强制关） |
| `app_lock_*` | 应用锁：salted SHA-256 存 settings；会话门闩 |
| `local_api_status` / `local_api_set_enabled` / `local_api_regenerate_token` | 本机/LAN API（默认 `127.0.0.1:1462`；可绑 `0.0.0.0`）；Bearer；CORS；`/health` `/conversations` `/chat` |
| `stt_transcribe` | Whisper 兼容转写；settings：`stt.endpoint` / `stt.api_key` / `stt.model` |

## 数据

- 库文件：`{app_data_dir}/xfai_chat.db`
- 迁移：`src-tauri/migrations/*.sql`（嵌入；`_migrations` 表）
- 驱动：`rusqlite`（bundled）
- **Vault：** OS Keyring 优先；失败则 `{app_data}/vault/*.bin` AES-GCM（机绑密钥）；禁止 Key 进日志 / DB 明文
- **TTS：** 前端 `speechSynthesis`（消息「朗读」）；无 Rust TTS 命令
- **STT：** Composer MediaRecorder → `stt_transcribe`（multipart）；设置页配置端点
- **内置目录：** 启动/列表时 `seed_catalog` 写入多行业提示词与角色（`builtin-*` id；OR IGNORE）
- **严谨模式：** settings `chat.rigorous_mode`（默认 true）→ 聊天注入防幻觉 system 约束

## 错误约定

- Rust：`src-tauri/src/error.rs` → `AppError { code, message, retryable }`
- 前端：仅经 `src/api/client.ts` → `apiInvoke`；页面禁止散落 `invoke`
- 文案：`localizeAppError` + i18n `errors.codes.*`

## Capabilities（default）

- `core:default` · `opener:default` · `dialog:default` · `http:default`
- `fs`：app / appdata 读写（非全盘）
