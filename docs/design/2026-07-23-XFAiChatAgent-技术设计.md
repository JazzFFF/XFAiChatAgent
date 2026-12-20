# 技术设计：XFAiChatAgent

> 状态：**已批准技术设计** 2026-07-23  
> 日期：2026-07-23  
> 技能：sdlc-design · 角色：资深系统架构师  
> 需求：`docs/requirements/2026-07-23-XFAiChatAgent-需求.md`（已批准）  
> 视觉：已批准 · `DESIGN.md` 已确认 · mocks `docs/design/XFAiChatAgent/mocks/`  
> 栈：Tauri 2 + React + TypeScript · SQLite · Windows 优先便携  
> 批准：用户原话「批准技术设计」 / 2026-07-23  
> 专利：跳过（用户不需要专利审查）  

---

## 0. 引用与门禁结论

| 项 | 结论 |
|----|------|
| I4 形态 | PC 桌面（多端愿景，本期桌面） |
| T1/I8 | Tauri 2 + React + TS |
| D-DB / I9 / R1 / T2 | **本地 SQLite**（用户「按默认」）；兼容 C0 |
| R-Env | bat 启动 · **自动端口** · **源码 dev 不打包**（按默认） |
| I7 | 中英 UI |
| 视觉 | 已批准；皮肤实现须对齐 `DESIGN.md` |
| 安全 I11/S | 本机单用户；Key 加密；内容→用户配置的第三方 API |

---

## 1. 架构概览

```
┌──────────────────────────────────────────────────────────┐
│  React (Vite)                                            │
│  pages / components / hooks / stores / api / i18n        │
│  仅通过 src/api/* → invoke / listen                      │
└───────────────────────────┬──────────────────────────────┘
                            │ IPC
┌───────────────────────────▼──────────────────────────────┐
│  Tauri Commands (Rust)  按领域拆分                        │
│  session · message · provider · prompt · settings ·      │
│  export · crypto_vault · stream_proxy                    │
└───┬──────────────┬──────────────────┬────────────────────┘
    │              │                  │
    ▼              ▼                  ▼
 SQLite        OS Keyring/        HTTP(S) to
 (app_data)    加密保险箱         User Providers
                                  + localhost Ollama
```

**原则**

1. 前端不直连文件系统/SQLite；一律 command。  
2. **流式生成**：Rust 侧发请求，经 Tauri **Event** 推 chunk 到前端（避免巨型单次返回）。  
3. **Provider 适配层**：统一 OpenAI-compatible Chat Completions；厂商差异用 capability flags。  
4. **插件（P1）**：预留 `PluginHost` 接口与权限清单；本期可只落扩展点，不对齐完整体验实现。  

---

## 2. 模块职责

| 模块 | 位置 | 职责 |
|------|------|------|
| `ui-shell` | `src/` | 路由、C-IA 壳、侧栏四区、主题/语言 |
| `chat` | `src/pages/chat` | 会话列表、消息流、composer、停止生成 |
| `model-setup` | `src/pages/models` | B-Model 三步 UI |
| `prompts` | `src/pages/prompts` | 提示词/角色 CRUD 列表 |
| `settings` | `src/pages/settings` | 通用设置 |
| `api` | `src/api/` | 全部 `invoke`/`listen` 封装 |
| `db` | `src-tauri/.../db` | SQLite 连接、migration |
| `providers` | `src-tauri/.../providers` | HTTP 客户端、流式解析、错误映射 |
| `vault` | `src-tauri/.../vault` | API Key 加解密/钥匙串 |
| `export` | `src-tauri/.../export` | MD（P0）；PDF/DOC P1 |
| `plugins` | `src-tauri/.../plugins` | P1 扩展点 |

---

## 3. 数据与存储（D-DB）

**库文件：** `{app_data_dir}/xfai_chat.db`（单一库，R7=A）  
**驱动：** Rust `sqlx` 或 `rusqlite` + 迁移目录 `migrations/`（推荐 sqlx migrate）

### 3.1 核心表（P0）

```sql
-- schema_version 由 migration 管理

CREATE TABLE providers (
  id            TEXT PRIMARY KEY,
  name          TEXT NOT NULL,
  kind          TEXT NOT NULL, -- openai_compat | ollama | custom
  base_url      TEXT NOT NULL,
  timeout_secs  INTEGER NOT NULL DEFAULT 120,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL
);

-- API Key 不入库明文；仅存 vault_ref
CREATE TABLE provider_secrets (
  provider_id   TEXT PRIMARY KEY REFERENCES providers(id) ON DELETE CASCADE,
  vault_ref     TEXT NOT NULL,
  key_hint      TEXT NOT NULL -- 掩码用后四位
);

CREATE TABLE models (
  id            TEXT PRIMARY KEY,
  provider_id   TEXT NOT NULL REFERENCES providers(id) ON DELETE CASCADE,
  model_id      TEXT NOT NULL,
  display_name  TEXT,
  caps_json     TEXT, -- vision/tools/context_window...
  UNIQUE(provider_id, model_id)
);

CREATE TABLE folders (
  id            TEXT PRIMARY KEY,
  name          TEXT NOT NULL,
  parent_id     TEXT,
  sort_order    INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE conversations (
  id            TEXT PRIMARY KEY,
  title         TEXT NOT NULL,
  folder_id     TEXT REFERENCES folders(id),
  model_ref     TEXT, -- provider_id/model_id 快照
  character_id  TEXT,
  system_prompt TEXT,
  params_json   TEXT, -- temperature, top_p, ...
  pinned        INTEGER NOT NULL DEFAULT 0,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL
);

CREATE TABLE messages (
  id              TEXT PRIMARY KEY,
  conversation_id TEXT NOT NULL REFERENCES conversations(id) ON DELETE CASCADE,
  role            TEXT NOT NULL, -- system|user|assistant|tool
  content         TEXT NOT NULL,
  parent_id       TEXT, -- 分支预留（P0 可恒为线性）
  status          TEXT NOT NULL DEFAULT 'complete', -- streaming|complete|error|cancelled
  error_json      TEXT,
  created_at      TEXT NOT NULL
);
CREATE INDEX idx_messages_conv ON messages(conversation_id, created_at);

CREATE TABLE prompts (
  id            TEXT PRIMARY KEY,
  title         TEXT NOT NULL,
  category      TEXT,
  body          TEXT NOT NULL,
  variables_json TEXT,
  updated_at    TEXT NOT NULL
);

CREATE TABLE characters (
  id            TEXT PRIMARY KEY,
  name          TEXT NOT NULL,
  system_prompt TEXT NOT NULL,
  updated_at    TEXT NOT NULL
);

CREATE TABLE settings (
  key           TEXT PRIMARY KEY,
  value_json    TEXT NOT NULL
);
```

### 3.2 初始化

1. 首次启动：跑 migrations → 写入默认 settings（主题=system、locale=zh）  
2. 无 provider：前端进引导（REQ-001）  
3. Schema 变更：只增 migration，禁止手改生产库  

### 3.3 大规模（P2=C）

- 会话列表：分页 + `updated_at` 索引  
- 消息区：按会话分页/窗口加载（虚拟列表）  
- 归档表 `conversations_archive` 可 P1+  

---

## 4. Command / Event 接口（P0 核心）

### 4.1 Commands

| Command | 入参 | 出参 | 错误 | 权限 |
|---------|------|------|------|------|
| `db_health` | — | `{ ok }` | Io | — |
| `settings_get` / `settings_set` | key/value | — | Validate | — |
| `provider_list` | — | `Provider[]` | — | — |
| `provider_upsert` | dto | id | Validate | — |
| `provider_set_key` | `{id, key}` | `{hint}` | Vault | — |
| `provider_clear_key` | id | — | Vault | — |
| `provider_test` | id | `{latency_ms}` | Network/Auth | http |
| `model_refresh` | provider_id | `Model[]` | Network | http |
| `conversation_list` | `{q, folder, page}` | page | — | — |
| `conversation_create` | dto | id | — | — |
| `conversation_update` | dto | — | NotFound | — |
| `conversation_delete` | id | — | — | dialog confirm 前端 |
| `message_list` | `{conv_id, cursor}` | msgs | — | — |
| `message_update` / `message_delete` | dto | — | — | — |
| `chat_start` | `{conv_id, content}` | `{assistant_msg_id}` | NoProvider/Network | http |
| `chat_stop` | `{assistant_msg_id}` | — | — | — |
| `prompt_*` / `character_*` | CRUD | — | Validate | — |
| `export_markdown` | `{conv_id, path?}` | `{path}` | Io | dialog/fs |
| `import_conversation` | path | id | Parse | dialog/fs |

### 4.2 Events（流式）

| Event | Payload |
|-------|---------|
| `chat://chunk` | `{ msg_id, delta }` |
| `chat://done` | `{ msg_id, usage? }` |
| `chat://error` | `{ msg_id, code, message }` |

前端：`listen` 后追加到对应消息；`chat_stop` 取消底层请求（`CancellationToken`）。

### 4.3 并行生成（R9=C）

- 允许多 `chat_start` 并存；以 `msg_id` 区分事件。  
- 全局不强制单飞；UI 各自显示停止。  

---

## 5. Provider 适配

```
ChatRequest { model, messages, params, stream: true }
        ↓
OpenAiCompatClient::stream(base_url, key, req)
        ↓
SSE / chunk 解析 → Event
```

| kind | 说明 |
|------|------|
| `openai_compat` | 默认路径（OpenAI / DeepSeek / OpenRouter / 自定义） |
| `ollama` | `http://127.0.0.1:11434`；可无 Key |
| `anthropic` 等 | P1：专用适配或经兼容网关 |

**参数：** temperature / frequency_penalty / presence_penalty / top_p / top_k → 按模型 caps 过滤未知字段。  
**上下文裁剪（REQ-011）：** 发送前按 `context_window` 从尾截断，保留 system + 最近 N 轮。  

---

## 6. 页面与组件结构（信息架构）

```
src/
  app/          Shell：Menubar、Pinbar、Sidebar、Inspector
  pages/
    chat/       主聊天
    onboarding/ 首次引导
    models/     模型连接
    prompts/    提示词 + 角色（tab）
    settings/   通用设置
    plugins/    P1 可占位路由
  components/   Markdown、DataTable、Select、Callout…
  hooks/        useChatStream、useI18n、useTheme
  api/          与 command 1:1
  types/
  i18n/         zh.json / en.json
```

路由与侧栏四区对齐 mocks。组件库：**实现期再定**（需求 T3），必须皮套 `DESIGN.md`。

---

## 7. 视觉与 UI 对齐

- 已批准视觉；实现以 mocks + `DESIGN.md` 为验收参考。  
- Accent `#0F766E`；C-IA；列表全能力（可分期实现，但表头/# /搜索/分页 P0 列表要有）。  

---

## 8. 错误处理

| 场景 | 行为 |
|------|------|
| 无 Provider / 无 Key | 拦截发送 → 引导 |
| 401/403 | 可读错误 + 链到模型连接 |
| 超时/网络 | 重试按钮；消息 status=error |
| 流中断 | 保留已生成；标 cancelled/error |
| 关窗且生成中 | 确认 → abort 所有 inflight → 退出 |

统一错误类型：`AppError { code, message, retryable }`，前端 i18n 映射。

---

## 9. 安全与威胁（桌面）

| 威胁 | 缓解 |
|------|------|
| Key 明文落盘 | vault：OS keyring 优先，否则 AES-GCM + 机绑密钥；仅 hint 入 DB |
| XSS（MD/代码） | Markdown 消毒；代码高亮不 `eval`；预览沙箱 P2 |
| 任意 FS | 仅 dialog 选定路径；capability 最小 |
| SSRF（用户 Base URL） | 允许用户自控；提示风险；默认不禁（本地工具） |
| 对外局域网 API（S4） | **P1**：必须鉴权；本期不启用监听 |
| 日志 | 禁止打印完整 Key |

**Capabilities（初稿）：** `core:default`、http client、dialog、fs scope 限 app_data + 用户导出路径。  

对照：`secure-dev-checklist` · desktop。

---

## 10. 性能策略（P）

| 来源 | 设计响应 |
|------|----------|
| P1=A 无硬指标 | 流畅优先；虚拟列表按需 |
| P2=C 大规模 | 分页、索引、消息窗口加载 |
| P3 长任务 | 取消令牌 + 进度事件 |
| P4 弱网 | 离线只读 DB；生成需网或 Ollama |

---

## 11. 运行与交付（R-Env 按默认）

| 项 | 值 |
|----|-----|
| R1 | Windows `.bat` / `.cmd`（UTF-8 BOM 或 ASCII；文案优先英文） |
| R2 | 自动端口 → 实现时写 `docs/ports.md` + registry |
| R3 | `tauri dev` 源码测试；**本期不排打包 Task**（便携包进后续计划，对齐需求 R3=D） |

---

## 12. i18n

- `i18n` 资源键；默认 zh，可切 en。  
- 业务数据（用户提示词）不强制翻译。  

---

## 13. 已知坑规避

| 来源 | 坑 | 设计对策 |
|------|----|----------|
| 桌面/Tauri | 流式阻塞 UI | Event 推送；勿在 UI 线程拼大字符串同步 render 无分片 |
| 安全 | Key 写入 settings.json | 强制 vault 模块，code review 禁区 |
| MD | XSS | 消毒组件统一出口 |
| SQLite | 长文本锁 | 写消息用短事务；避免 UI 持连接 |
| 跨平台脚本 | 中文 bat 乱码 | 启动脚本英文 + 编码规范 |
| 问题库 | 本期无命中专项条目 | N/A 持续；实现期遇坑入库 |

---

## 14. 方案对比（Provider 流式）

| 方案 | 优点 | 缺点 | 结论 |
|------|------|------|------|
| A. 前端直请求 | 简单 | Key 进渲染进程、CORS | 否 |
| B. Rust 代理 + Event 流 ★ | Key 留后端、统一取消 | 实现略重 | **采用** |
| C. 仅非流式 | 简单 | 体验差 | 否 |

---

## 15. 关键流程

### 发消息

1. UI `chat_start` → 插入 user + assistant(streaming)  
2. Rust 组 messages（含裁剪）→ 读 vault key → SSE  
3. `chat://chunk`* → UI 追加  
4. `chat://done` → status=complete；更新 conversation.updated_at  

### 首次运行

无 provider → Onboarding → `provider_upsert` + `provider_set_key` + `provider_test` → Chat  

---

## 16. 手动验证场景（概要）

1. 冷启 → 引导 → 配 DeepSeek/Ollama → 测通  
2. 多轮流式 → 停止 → 重启数据仍在  
3. 搜索会话 / 文件夹  
4. 提示词变量插入  
5. 导出 MD  
6. 无效 Key 错误可恢复  
7. 中英切换、主题跟随  
8. 双会话并行生成互不串台  

---

## 17. 专利 / IP（L0）

- 用户选择：**不需要专利审查**（2026-07-23）  
- 等同跳过；发布/上线前须再征询  
- 结论：本期技术设计不做专利冲突筛查；责任由用户知悉  

---

## 18. 批准栏

- [x] **批准技术设计**（架构/数据/接口/页面/安全/运行）— 用户原话「批准技术设计」/ 2026-07-23  
- [x] **批准视觉设计**（已于 2026-07-23）  
- [x] **DESIGN.md 确认**（已于 2026-07-23）  

下一阶段：`sdlc-planning`（实现计划 / Task 覆盖矩阵）