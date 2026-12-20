# XFAiChatAgent P1.x 全量实现计划（A+B+C+D）

> **状态：** **已确认范围 · 执行中**（用户 2026-07-23：「A B C D全做」）  
> **专利：** 不考虑  
> **功能拆解：** `docs/plans/2026-07-23-XFAiChatAgent-P1功能拆解.md`  
> **引用设计：** `docs/design/2026-07-23-XFAiChatAgent-技术设计.md`  
> **引用需求：** F-P1-01～07

**Goal：** 闭合 P1 余量：分支+向导 → 多模态+搜索 → 插件 tools → 语音+应用密码+局域网 API。  
**Architecture：** Tauri 2 + React + SQLite；增量 migration/commands/api/UI；插件与 API 为进程内扩展。  
**Tech Stack：** 同 P0/P1.0  

**本期纳入：** 包 A/B/C/D 全部  
**不在本期：** 云同步 · 正式安装包签名流水线 · P2（DALL·E/DOC/沙箱/多语种/分享）· 产品线 B · 托盘/支付  

**默认拍板（Pl）：** 原生 PDF crate 不做（沿用打印稿）· 云同步不做 · 手测验收 · 不写单测  

---

## 覆盖矩阵

| REQ / 能力 | Task | 包 |
|------------|------|-----|
| F-P1-01 对话分支 | T1–T2 | A |
| F-P1-05 提问向导 | T3 | A |
| F-P1-03 文档上传 | T4 | B |
| F-P1-03 视觉 | T5 | B |
| F-P1-03 网页搜索 | T6 | B |
| F-P1-06 插件+tools | T7–T9 | C |
| F-P1-04 TTS/语音输入 | T10–T11 | D |
| F-P1-07 应用密码 | T12 | D |
| F-P1-07 局域网 API | T13 | D |

---

## 里程碑

| M | 内容 | 预估 |
|---|------|------|
| M1 / A | 对话分支 + 提问向导 | 4–5d |
| M2 / B | 文档上传 + 视觉 + 网页搜索 | 5.5d |
| M3 / C | 插件模型 + tools 环 + 示例插件 | 6.5d |
| M4 / D | TTS + 语音输入 + 应用密码 + 局域网 API | 8d |

执行顺序固定：**A → B → C → D**（B3 搜索可复用 C 的 tools；若 C 未完，B3 先用内置 HTTP 搜索适配器）。

---

## Task 1: 分支数据与 commands（A1）

**Files:**
- Create: `src-tauri/migrations/004_branch.sql`（`conversations.active_leaf_id`；必要时索引）
- Modify: `src-tauri/src/commands/message.rs` / `chat.rs`
- Create: `src/api/branch.ts`（或扩展 chat）

**Steps:**
- [x] Step 1: migration：`active_leaf_id`；回填为各会话最新消息
- [x] Step 2: `message_list` 支持 `branch=active|all`；默认沿 leaf→root 链
- [x] Step 3: `message_branch`：从指定消息分叉
- [x] Step 4: `conversation_set_leaf`：切换当前叶子
- [x] Step 5: `chat_start` / `message_resend` 写入正确 `parent_id`，更新 leaf
- [x] Step 6: 注册 lib.rs + AGENTS.md

**验证：** F-P1-01 — 同一会话可存在两条兄弟枝；切换 leaf 后消息列表只显示该路径

---

## Task 2: 分支 UI（A1）

**Files:**
- Modify: `src/pages/chat/MessageList.tsx`、`ChatPage.tsx`
- Create: `src/pages/chat/BranchBar.tsx`（可选）

**Steps:**
- [x] Step 1: 消息操作「从此分叉」
- [x] Step 2: 气泡旁「← 枝 N/M →」切换同级兄弟
- [x] Step 3: i18n 中英文案
- [x] Step 4: `npm run build`

**验证：** 手测分叉、切换、继续生成不串枝

---

## Task 3: 提问向导（A2）

**Files:**
- Create: `src-tauri/migrations/005_wizards.sql`（或 JSON 存 settings/prompts 扩展）
- Create: `src/pages/wizard/AskWizardPage.tsx` 或 Chat 内抽屉
- Modify: `src/api/prompt.ts` / 新建 `wizard.ts`

**Steps:**
- [x] Step 1: 内置 2～3 个向导定义（目标/约束/输出格式等多步）
- [x] Step 2: UI 逐步收集 → 拼成 user 消息
- [x] Step 3: 「生成并开聊」→ `conversation_create` + `chat_start`
- [x] Step 4: i18n + 入口（聊天顶栏）
- [x] Step 5: build

**验证：** F-P1-05 向导 — 填完可开出带首条消息的会话

---

## Task 4: 文档/附件上传（B1）

**Files:**
- Create: `src-tauri/migrations/006_attachments.sql`
- Create: `src-tauri/src/commands/attachment.rs`
- Modify: Composer / ChatPage

**Steps:**
- [ ] Step 1: 表 `attachments`（id, message_id?, conv_id, path, mime, size, text_extract）
- [ ] Step 2: `attachment_add` 对话框选文件 → 复制到 appdata/attachments
- [ ] Step 3: 文本类抽取进上下文（体积上限；超限提示）
- [ ] Step 4: Composer 附件芯片 + 发送时绑定
- [ ] Step 5: build

**验证：** F-P1-03 文档 — txt/md/pdf(文本层) 可进上下文

---

## Task 5: 视觉（B2）

**Files:**
- Modify: `openai_compat` 支持 image_url / multipart parts
- Modify: chat_start 消息构造；Composer 贴图

**Steps:**
- [ ] Step 1: 模型 caps 标记 vision（刷新时或手动）
- [ ] Step 2: 图片附件 → data URL / 本地路径读入 base64
- [ ] Step 3: 非 vision 模型明确 `VALIDATION`/`UNSUPPORTED`
- [ ] Step 4: UI 缩略图 + build

**验证：** 有视觉能力的模型能描述图片

---

## Task 6: 网页搜索（B3）

**Files:**
- Create: `src-tauri/src/commands/search.rs` 或插件 `web_search`
- Modify: 设置页搜索 Provider Key；chat 可选「带搜索」

**Steps:**
- [ ] Step 1: 配置项（endpoint + key）；未配置时禁用并提示
- [ ] Step 2: 搜索 → 摘要片段注入 system/tool 消息
- [ ] Step 3: 气泡展示引用来源
- [ ] Step 4: 若包 C 已就绪则改为 tool；否则内置适配器
- [ ] Step 5: build

**验证：** F-P1-03 搜索 — 一次查询有引用且回答用到结果

---

## Task 7: 插件数据模型（C1）

**Files:**
- Create: `src-tauri/migrations/007_plugins.sql`
- Create: `src-tauri/src/commands/plugin.rs`、`src/api/plugin.ts`
- Modify: Models/Plugins 页

**Steps:**
- [ ] Step 1: plugins 表（id, name, enabled, config_json, source）
- [ ] Step 2: list/upsert/set_enabled；会话级覆盖可选
- [ ] Step 3: UI 开关列表
- [ ] Step 4: build

**验证：** F-P1-06 — 开关持久化

---

## Task 8: Tools 进对话环（C2）

**Files:**
- Modify: `openai_compat`、`chat.rs`
- Create: `src-tauri/src/plugins/runtime.rs`

**Steps:**
- [ ] Step 1: 请求带 `tools`；解析 tool_calls
- [ ] Step 2: 执行本地 handler（超时/取消）；结果 role=tool
- [ ] Step 3: 循环直至无 tool_calls 或达上限
- [ ] Step 4: 消息列表展示 tool 行（可折叠）
- [ ] Step 5: build

**验证：** 启用插件后模型能触发并完成一轮 tool

---

## Task 9: 示例插件（C3）

**Files:**
- Create: `src-tauri/src/plugins/builtin/{time,http_get}.rs`

**Steps:**
- [ ] Step 1: `current_time` 无网插件
- [ ] Step 2: `http_get` 只读 GET + 域名允许列表
- [ ] Step 3: 文档写入 AGENTS / 设置说明
- [ ] Step 4: build

**验证：** 两插件可独立开关并在对话中调用

---

## Task 10: TTS（D1）

**Files:**
- Create: `src-tauri/src/commands/tts.rs`、`src/api/tts.ts`
- Modify: MessageList

**Steps:**
- [x] Step 1: 系统朗读（speechSynthesis；无 Rust TTS 命令）
- [x] Step 2: 消息「朗读」按钮；停止
- [x] Step 3: i18n + build

**验证：** F-P1-04 TTS

---

## Task 11: 语音输入（D2）

**Files:**
- Create: `src-tauri/src/commands/stt.rs`
- Modify: Composer

**Steps:**
- [x] Step 1: 录音（WebView MediaRecorder→传后端）
- [x] Step 2: Whisper 兼容端点转写 → 填入 draft
- [x] Step 3: 未配置端点时提示
- [x] Step 4: build

**验证：** F-P1-04 语音输入

---

## Task 12: 应用密码（D3）

**Files:**
- Modify: settings + vault 旁路哈希；`src/app/AppLock.tsx`
- Create: commands `app_lock_*`

**Steps:**
- [ ] Step 1: 设置/验证/清除密码（argon2 或 sha256+salt 存 settings）
- [ ] Step 2: 启动与失焦超时锁屏门闩
- [ ] Step 3: build

**验证：** F-P1-07 密码 — 错密不可进主界面

---

## Task 13: 可鉴权局域网 API（D4）

**Files:**
- Create: `src-tauri/src/local_api/mod.rs`（axum/tiny HTTP）
- Modify: 设置页开关 + token

**Steps:**
- [x] Step 1: 默认关闭；仅 bind 127.0.0.1（可选 LAN `0.0.0.0` 需二次确认）
- [x] Step 2: Bearer token；路由：健康检查 / 会话列表 / 发消息（子集）；CORS；可换 token
- [x] Step 3: 与 chat runtime 共用；错误映射
- [x] Step 4: 文档 + build

**验证：** F-P1-07 API — 无 token 401；有 token 可 list/send

---

## 风险

| 风险 | 缓解 |
|------|------|
| 分支 UI 复杂 | 先「路径+兄弟切换」，不做完整树编辑 |
| 中文 PDF | 不做原生 PDF（已拍板） |
| 厂商 tools 差异 | 仅 OpenAI-compat；失败降级纯文本 |
| 语音权限/设备 | 明确错误码；无麦可跳过手测项 |
| 局域网暴露 | 默认 localhost；开 LAN 强提示 |

## 不在此次

云同步 · NSIS 签名流水线 · DALL·E · DOC · 沙箱预览 · 更多语种 · 分享 · 团队 ACL · 托盘/支付/自有云 · 单元测试
