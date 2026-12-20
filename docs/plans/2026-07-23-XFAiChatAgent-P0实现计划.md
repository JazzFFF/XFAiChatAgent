# XFAiChatAgent P0 实现计划

**Goal：** 交付已批个人桌面 MVP：配模型 → 多轮流式对话 → 会话持久可搜 → 提示词/角色 → 导出 MD；对齐技术设计与视觉 tokens。  
**Architecture：** React(Vite) ↔ Tauri invoke/Event ↔ SQLite + Key vault + OpenAI-compatible 流式代理。  
**Tech Stack：** Tauri 2 + React + TypeScript + SQLite（sqlx/rusqlite）  
**引用设计：** `docs/design/2026-07-23-XFAiChatAgent-技术设计.md`  
**引用需求：** `docs/requirements/2026-07-23-XFAiChatAgent-需求.md`  
**视觉 / DESIGN：** 已批准 · `DESIGN.md` · mocks  
**运行：** bat + 自动端口 + `tauri dev`（不打包）  
**状态：** **已确认计划** 2026-07-23（用户原话「确认计划」）→ 可进入实现  

---

## 需求覆盖矩阵（已批 P0 全集）

| REQ-ID | 摘要 | 对应 Task | 验收要点 | 状态 |
|--------|------|-----------|----------|------|
| REQ-001 | 首次引导配置模型 | T1, T5, T6, T11 | 无配置进引导；测通；空态非白屏 | 纳入 |
| REQ-002 | 多轮流式对话 | T7, T8, T12 | 流式；可停止；无网错误可读 | 纳入 |
| REQ-003 | 消息操作 | T8, T12 | 复制/编辑重发/删除 | 纳入 |
| REQ-004 | 会话 CRUD 持久化 | T3, T4, T12 | 重启可找回；删除确认 | 纳入 |
| REQ-005 | 文件夹与搜索 | T4, T12 | 文件夹；搜索；空结果 | 纳入 |
| REQ-006 | 导入导出基础 | T9, T13 | MD/JSON 导入导出；坏文件报错 | 纳入 |
| REQ-007 | 多供应商与自定义端点 | T5, T6, T11 | OpenAI 兼容+国内+自定义+Ollama；切换生效 | 纳入 |
| REQ-008 | 模型参数面板 | T6, T12 | temp/penalty/top_p/top_k 校验并生效 | 纳入 |
| REQ-009 | 提示词库与角色 | T10, T14 | CRUD/分类/变量/角色注入 | 纳入 |
| REQ-010 | Key 加密与设置 | T2, T5, T15 | 非明文；设置增删；关于 | 纳入 |
| REQ-011 | 动态上下文限制 | T7 | 超限裁剪或明确提示 | 纳入 |
| REQ-012 | MD/代码渲染 | T12 | 渲染+代码复制 | 纳入 |
| REQ-013 | 导出 Markdown | T9, T13 | 单条/整会话落盘 | 纳入 |
| REQ-014 | 主题语言快捷键宽屏 | T1, T15 | 中英；主题持久；快捷键 | 纳入 |
| REQ-015 | 关窗与生成中确认 | T12, T16 | 无托盘；生成中确认 | 纳入 |
| REQ-016 | 错误可恢复与回流 | T7, T12, T16 | 错误+重试；二次打开继续 | 纳入 |
| REQ-017 | 本地模型引导测通 | T5, T6, T11 | localhost 错误明确；测通可选 | 纳入 |
| REQ-018 | 并行生成 | T7, T8, T12 | 多会话并行；停止隔离 | 纳入 |

**P0 遗漏检查：** 无（REQ-001～018 均纳入）。

---

## 里程碑

| 里程碑 | 内容 | Task |
|--------|------|------|
| M1 | 脚手架 + 壳 + i18n/主题 + AppError | T1–T2 |
| M2 | SQLite + migration + settings/vault | T3–T4 |
| M3 | Provider/模型/测通 | T5–T6 |
| M4 | 流式聊天核心 | T7–T8 |
| M5 | 导出导入 + 提示词角色 | T9–T10 |
| M6 | 全页面联调（对齐 mocks） | T11–T15 |
| M7 | 边界/关窗/启动脚本/ports | T16–T17 |

---

## 任务列表

### Task 1: 脚手架与应用壳

**Files:**
- Create: `package.json`, `vite.config.ts`, `src-tauri/**`（create-tauri-app 结构）
- Create: `src/app/AppShell.tsx`, `src/main.tsx`, `src/styles/tokens.css`（自 DESIGN.md）
- Create: `src/i18n/zh.json`, `src/i18n/en.json`

**Steps:**
- [x] Step 1: 初始化 Tauri 2 + React + TS 工程
- [x] Step 2: 接入路由与四区侧栏壳（对照 mocks）
- [x] Step 3: 复制 tokens；主题 system/light/dark 切换持久
- [x] Step 4: i18n 切换中英
- [x] Step 5: 手动：壳可开、语言主题切换（`npm run build` 通过；可用 `scripts\dev.bat` / `npm run tauri dev`）

**验证 REQ：** 014（部分）

---

### Task 2: 错误类型与 capabilities

**Files:**
- Create: `src-tauri/src/error.rs`
- Modify: `src-tauri/capabilities/*.json`

**Steps:**
- [x] Step 1: 定义 `AppError { code, message, retryable }`
- [x] Step 2: 配置最小 capabilities（http、dialog、fs app_data）
- [x] Step 3: 前端错误码 → i18n 映射表

**验证 REQ：** 016（基础）

---

### Task 3: SQLite 与 migration

**Files:**
- Create: `src-tauri/src/db/mod.rs`, `migrations/*.sql`
- Create: `src/api/db.ts`

**Steps:**
- [x] Step 1: 选定 sqlx 或 rusqlite；库路径 app_data → **rusqlite bundled**
- [x] Step 2: 落地技术设计 §3.1 表结构 migration
- [x] Step 3: 启动时 migrate + `db_health`
- [x] Step 4: 手动：设置页 Check db_health；`cargo check` / `npm run build`

**验证 REQ：** 004

---

### Task 4: 会话/文件夹/搜索 commands

**Files:**
- Create: `src-tauri/src/commands/conversation.rs`
- Create: `src/api/conversation.ts`

**Steps:**
- [x] Step 1: conversation CRUD + folder CRUD
- [x] Step 2: 列表分页 + 标题/内容搜索
- [x] Step 3: 前端 api 封装
- [x] Step 4: 手动：建删改、搜索、文件夹（Chat 页联调入口）

**验证 REQ：** 004, 005

---

### Task 5: Vault + Provider CRUD + Key

**Files:**
- Create: `src-tauri/src/vault.rs`, `commands/provider.rs`
- Create: `src/api/provider.ts`

**Steps:**
- [x] Step 1: Keyring/AES 保险箱；DB 仅 vault_ref + hint
- [x] Step 2: provider upsert/list/set_key/clear_key
- [x] Step 3: 禁止 Key 进日志
- [x] Step 4: 手动：保存后文件无明文 Key（Models 页）

**验证 REQ：** 001, 007, 010, 017

---

### Task 6: 测通、模型列表、参数

**Files:**
- Modify: `commands/provider.rs`, `providers/mod.rs`
- Create: `src/api/model.ts`

**Steps:**
- [x] Step 1: `provider_test` 延迟回报
- [x] Step 2: `model_refresh`（OpenAI 兼容 / Ollama tags）
- [x] Step 3: 参数校验写入 conversation.params_json
- [x] Step 4: 手动：DeepSeek 或 Ollama 测通 + 刷新列表（Models / Chat 页）

**验证 REQ：** 001, 007, 008, 017

---

### Task 7: 流式聊天代理 + 上下文裁剪

**Files:**
- Create: `src-tauri/src/providers/openai_compat.rs`
- Create: `src-tauri/src/commands/chat.rs`
- Create: `src/hooks/useChatStream.ts`, `src/api/chat.ts`

**Steps:**
- [x] Step 1: 实现 SSE/流式解析 → Event `chat://chunk|done|error`
- [x] Step 2: `chat_start` / `chat_stop` + CancellationToken
- [x] Step 3: 发送前上下文裁剪（REQ-011）
- [x] Step 4: 支持并行多 msg_id
- [x] Step 5: 手动：流式显示、停止、双会话并行（Chat 页）

**验证 REQ：** 002, 011, 016, 018

---

### Task 8: 消息持久化与操作

**Files:**
- Create: `src-tauri/src/commands/message.rs`
- Modify: chat 流程写库

**Steps:**
- [x] Step 1: message_list / update / delete
- [x] Step 2: 流式结束落库；取消保留已生成策略按设计
- [x] Step 3: 编辑用户消息后重发（删后续或分支策略：P0 线性重发）
- [x] Step 4: 手动：复制（前端）、编辑重发、删除

**验证 REQ：** 002, 003, 018

---

### Task 9: 导出/导入 MD·JSON

**Files:**
- Create: `src-tauri/src/commands/export.rs`
- Create: `src/api/export.ts`

**Steps:**
- [x] Step 1: `export_markdown`（dialog 选路径）
- [x] Step 2: `import_conversation` JSON/MD 约定格式
- [x] Step 3: 坏文件返回 Parse 错误
- [x] Step 4: 手动：导出可打开；导入可聊（Chat 页 Import / Export）

**验证 REQ：** 006, 013

---

### Task 10: 提示词与角色 CRUD

**Files:**
- Create: `src-tauri/src/commands/prompt.rs`, `character.rs`
- Create: `src/api/prompt.ts`

**Steps:**
- [x] Step 1: prompts/characters 表 CRUD
- [x] Step 2: 变量校验（未填提示）
- [x] Step 3: 会话绑定 character / 插入 composer
- [x] Step 4: 手动：CRUD + 注入系统提示（Prompts / Chat 页）

**验证 REQ：** 009

---

### Task 11: 页面 — Onboarding + Model Setup

**Files:**
- Create: `src/pages/onboarding/OnboardingPage.tsx`
- Create: `src/pages/models/ModelSetupPage.tsx`

**Steps:**
- [x] Step 1: 无 provider 路由到引导（对照 mock 02）
- [x] Step 2: 三步 UI（对照 mock 03）：连接/当前/挑选
- [x] Step 3: Select 展开、密钥掩码、测通/保存/清除
- [x] Step 4: 手动：完整首次配置路径

**验证 REQ：** 001, 007, 017

---

### Task 12: 页面 — 主聊天

**Files:**
- Create: `src/pages/chat/ChatPage.tsx`, `MessageList.tsx`, `Composer.tsx`, `ConvSidebar.tsx`
- Create: `src/components/MarkdownView.tsx`

**Steps:**
- [x] Step 1: 会话列表+文件夹+搜索 UI
- [x] Step 2: 消息流 + Markdown/代码复制
- [x] Step 3: Composer、停止、模型切换、检查器参数
- [x] Step 4: C-IA 顶栏钉：新会话/导出/停止
- [x] Step 5: 手动：对照 mock 01 主路径

**验证 REQ：** 002, 003, 004, 005, 008, 012, 015, 016, 018

---

### Task 13: 页面 — 导出入口

**Files:**
- Modify: ChatPage 导出菜单；可选简易导出对话框

**Steps:**
- [x] Step 1: 单条/整会话导出入口
- [x] Step 2: 取消导出无脏文件
- [x] Step 3: 手动验证 REQ-013

**验证 REQ：** 006, 013

---

### Task 14: 页面 — 提示词/角色列表

**Files:**
- Create: `src/pages/prompts/PromptsPage.tsx`
- Create: `src/components/DataTable.tsx`（#/排序/搜索/分页/批删/表卡 — P0 最小可用集）

**Steps:**
- [x] Step 1: 列表全能力最小实现（排序、搜索、分页、#、CRUD、批删、表/卡）
- [x] Step 2: 少字段 Modal 新建/编辑
- [x] Step 3: 手动：对照 mock 04

**验证 REQ：** 009

---

### Task 15: 页面 — 设置

**Files:**
- Create: `src/pages/settings/SettingsPage.tsx`

**Steps:**
- [x] Step 1: 主题/语言/数据目录只读/关于
- [x] Step 2: 快捷键说明；返回聊天
- [x] Step 3: 手动：对照 mock 05

**验证 REQ：** 010, 014

---

### Task 16: 关窗确认与回流

**Files:**
- Modify: `src/app/AppShell.tsx`, 窗口关闭钩子（Tauri window event）

**Steps:**
- [x] Step 1: 检测 inflight 生成 → 确认框
- [x] Step 2: 确认后 stop 全部再退出
- [x] Step 3: 启动打开最近会话或列表
- [x] Step 4: 手动：生成中关窗；二次打开

**验证 REQ：** 015, 016

---

### Task 17: 运行脚本与 ports

**Files:**
- Create: `scripts/dev.bat`（或根目录）
- Create: `docs/ports.md`
- Modify: 按 `dev-port-allocator` 登记

**Steps:**
- [x] Step 1: 自动分配端口写入 docs/ports.md + registry（Vite **1460** / HMR **1461**）
- [x] Step 2: Windows bat 启动 `tauri dev`（英文文案）
- [x] Step 3: 手动：一键启动成功

**验证：** R-Env 默认；无单独 REQ

---

## 风险

| 风险 | 影响 | 缓解 |
|------|------|------|
| 流式 SSE 各厂差异 | 解析失败 | 先 OpenAI 兼容；单测手跑 DeepSeek+Ollama |
| Keyring 在部分环境不可用 | 存 Key 失败 | 回退 AES 文件保险箱 |
| 列表全能力工作量大 | 拖期 | DataTable 先最小集，列宽拖拽可用面板示意 |
| 无真实 API Key | 测通受限 | Ollama 本地路径保底验收 |

---

## 不在此次计划内（合法排除）

| 项 | 理由 | 目标期 |
|----|------|--------|
| PDF/DOC 导出、对话分支、标签、ChatGPT 迁移 | 需求 P1 | P1 |
| 插件 TypingMind 体验、视觉/文档/搜索/TTS | 需求 P1 | P1 |
| DALL·E、沙箱预览、更多语种 | 需求 P2 | P2 |
| 团队白标/ACL | 路线图 | 产品线B |
| 托盘/开机/自动更新/安装包 | 需求不做或后置 | 分发阶段 |
| 对外局域网 API 监听 | S4 分期 P1 | P1 |
| 单元测试套件 | 项目约定不写 | N/A |
| 打包便携产物 | R3 默认不打包；需求 R3=D 后置 | 发布准备 |

详见 `docs/backlog/deferred.md`。

---

## 确认栏

- 用户原话：确认计划  
- 日期：2026-07-23  
- 下一阶段：`sdlc-implementation`（自 Task 1 / M1 起）
