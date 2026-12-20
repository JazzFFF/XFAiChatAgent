# XFAiChatAgent P0 打磨补完计划

> **状态：** **已确认并实现完成** 2026-07-23（用户「确认计划」→ T1–T10 已落地；`npm run build` 通过）  
> **角色：** 资深项目经理 · sdlc-planning  
> **性质：** **P0 缺口补完与体验打磨**（非整项 Missing；关闭 Partial / Fragile / 假控件）  
> **非本期：** P1 目录能力（标签分支完整体验、插件、语音、局域网 API 等）仍挂 `docs/backlog/deferred.md`

**Goal：** 消除「按钮点了没反应」与 P0 验收半成品感，使 REQ-001～018 达到可对外手测通过水准。  
**Architecture：** 沿用现有 React ↔ invoke/Event ↔ SQLite；本计划以前端接线与少量 command/UX 为主，无新栈。  
**Tech Stack：** Tauri 2 + React + TypeScript + SQLite  
**引用：** 需求 / 技术设计 / P0 计划已批；审计结论见会话（假菜单、快捷键、文件夹移动、参数面板等）

**门禁答案（本轮）：**  
Pl1=B（已完成主路径 + 选定补完）· Pl2=A · Pl3=A · Pl4=A（不写单测）· Pl5=自定义下表 · Pl6=排除 P1/P2/不做清单

---

## 需求覆盖矩阵（本计划纳入的 P0 补完）

| REQ-ID | 缺口类型 | 对应 Task | 本计划验收要点 | 状态 |
|--------|----------|-----------|----------------|------|
| REQ-001 | Partial | T4 | 无模型发送 → 回流 `/models` 或 `/onboarding`；与「稍后再说」一致可解释 | 纳入 |
| REQ-005 | Partial | T3 | 会话可移入/移出文件夹；搜索无结果有空态 | 纳入 |
| REQ-008 | Partial | T5 | 参数面板含 temp/topP/freq/presence/topK/maxTokens/contextWindow；切会话回填 | 纳入 |
| REQ-010 | Fragile | T7 | 设置页备份/卸载与数据目录说明可读 | 纳入 |
| REQ-011 | Fragile | T5, T6 | 超限裁剪有可读提示（或 callout）；contextWindow 可配 | 纳入 |
| REQ-012 | Fragile | T8 | 代码块可读性增强（基础高亮或主题 class）；Copy 仍可用 | 纳入 |
| REQ-014 | Partial | T2 | Ctrl+N / Ctrl+K / Esc / Enter / Ctrl+Shift+L 均实装或表内只列已装 | 纳入 |
| REQ-016 | Partial | T4 | 错误区有 Retry；二次打开回流已有，不回退 | 纳入 |
| REQ-018 | Fragile | T6 | 切会话仍能看到本会话 inflight 缓冲或完成后刷新一致 | 纳入 |
| （壳层 UX） | 假控件 | T1 | Menubar 真下拉或不可点；侧栏 later 无假点击；角色 Nav 深链 | 纳入 |
| （i18n） | 硬编码 | T9 | Chat 主路径关键文案走 i18n | 纳入 |

**已相对 Done、本计划不重做：** REQ-002/003/004/006/007/009/013/015/017（仅顺带回归手测）。

**P0 遗漏检查：** 无新增砍项；本计划专治审计列出的 Partial/Fragile/假按钮。

---

## 里程碑与排期

> 粒度按 **Agent 工作日**（约 1 人专注实现+自测 build）；日历可按并行压缩。  
> 建议顺序严格依赖：T1 先消假菜单 → T2 快捷键 → 功能补洞 → 文案。

| 里程碑 | 内容 | Task | 预估 |
|--------|------|------|------|
| **M0** | 计划确认 | — | 0.1d（用户确认） |
| **M1** | 假控件清零 | T1–T2 | **1.0d** |
| **M2** | 会话整理与引导 | T3–T4 | **1.0d** |
| **M3** | 参数 / 流式 / 上下文 | T5–T6 | **1.5d** |
| **M4** | 设置说明 / MD / i18n | T7–T9 | **1.0d** |
| **M5** | 手测收口 + 文档勾选 | T10 | **0.5d** |
| | **合计** | | **约 5.0–5.5 工作日** |

**建议日历（单线）：**

| 日 | 交付 |
|----|------|
| D1 | T1 Menubar + 侧栏深链；T2 快捷键 |
| D2 | T3 文件夹移动 + 空态；T4 Retry / 引导回流 |
| D3–D3.5 | T5 全参数面板 + 回填；T6 流式缓冲/裁剪提示 |
| D4 | T7 设置说明；T8 Markdown；T9 i18n |
| D5 | T10 对照 REQ 手测 + handoff / 计划勾选 |

---

## 任务列表

### Task 1: Menubar 真动作 + 侧栏假点击消除

**Files:**
- Modify: `src/app/AppShell.tsx`
- Create: `src/app/MenubarMenus.tsx`（或内联）
- Modify: `src/styles/app.css`（下拉 / `.nav-item.later` cursor）
- Modify: `src/pages/prompts/PromptsPage.tsx`（读 `?tab=characters`）
- Modify: `src/App.tsx` 路由无需改；NavLink query

**Steps:**
- [x] Step 1: 文件 — 导入会话、导出（委托 pin/chat）、打开设置、关于（跳转 settings#about）
- [x] Step 2: 编辑 — 新建会话、停止生成（委托 pin）
- [x] Step 3: 会话 — 聚焦搜索（发自定义事件 / 回调）、全部会话
- [x] Step 4: 模型 — 跳转 `/models`；插件/帮助 — 禁用态文案「后期」或打开 settings 关于
- [x] Step 5: 视图 — 主题循环 / 语言切换（接 Prefs）
- [x] Step 6: 侧栏「AI 角色」→ `/prompts?tab=characters`；later 项 `aria-disabled` + `cursor: default` + 无 hover 可点感
- [x] Step 7: `npm run build`；手点每个菜单项有可见结果

**验证 REQ：** 014（壳）、UX

---

### Task 2: 快捷键实装（与设置表一致）

**Files:**
- Modify: `src/app/AppShell.tsx` 或 `src/app/useAppHotkeys.ts`
- Modify: `src/pages/chat/ConvSidebar.tsx`（搜索框 `ref` + 聚焦 API）
- Modify: `src/pages/settings/SettingsPage.tsx`（仅列已实现；或实现后保持表）
- Modify: `src/app/ChatPinContext.tsx`（可选：暴露 focusSearch）

**Steps:**
- [x] Step 1: Ctrl+N → `pin.newChat`（无 pin 时 navigate `/` 再新建或 toast）
- [x] Step 2: Ctrl+K → 聚焦会话搜索框（聊天页）
- [x] Step 3: Esc → `pin.stopAll`（有 inflight 时）
- [x] Step 4: 保留 Enter 发送、Ctrl+Shift+L；输入框内 Ctrl+N 不误触（按需 `target` 判断）
- [x] Step 5: 设置页快捷键表与实现同步；手测五键

**验证 REQ：** 014

---

### Task 3: 会话移文件夹 + 列表空态

**Files:**
- Modify: `src/pages/chat/ConvSidebar.tsx`
- Modify: `src/pages/chat/ChatPage.tsx`
- Modify: `src/api/conversation.ts`（确认 `conversationUpdate({ folderId })` 已暴露）
- Modify: `src/i18n/index.ts`

**Steps:**
- [x] Step 1: 会话行操作「移到…」→ 选择文件夹 / 无文件夹
- [x] Step 2: 调用 `conversationUpdate` 写 `folderId`；刷新列表
- [x] Step 3: 搜索无命中 / 夹下无会话：明确空态文案（非白屏）
- [x] Step 4: 可选：夹重命名（`folder_update` 若已有则接线）
- [x] Step 5: build + 手测移动后筛选正确

**验证 REQ：** 005

---

### Task 4: 错误 Retry + 无模型回流

**Files:**
- Modify: `src/pages/chat/ChatPage.tsx`
- Modify: `src/app/RequireProvider.tsx`（必要时收紧 fail-open）
- Modify: `src/i18n/index.ts`

**Steps:**
- [x] Step 1: 错误 callout 增加「重试」：对最近一次 send/resend 再触发（或引导用户点 Send）
- [x] Step 2: 发送时无 `modelRef` / 无 provider → `navigate('/models')` 或 `/onboarding`，不再只 setErr
- [x] Step 3: 核对「稍后再说」与 RequireProvider 行为写进 handoff 一句
- [x] Step 4: 手测：断网错误出现 Retry；无模型跳转配置页

**验证 REQ：** 001, 016

---

### Task 5: 参数面板全量 + 切会话回填 + 模型落库

**Files:**
- Modify: `src/pages/chat/ChatInspector.tsx`
- Modify: `src/pages/chat/ChatPage.tsx`
- Modify: `src/api/conversation.ts`（`conversationUpdate` 含 `modelRef`）
- 参考: `src-tauri/src/commands/params.rs`

**Steps:**
- [x] Step 1: UI 增加 frequencyPenalty / presencePenalty / topK / maxTokens / contextWindow 字段
- [x] Step 2: Save → `conversation_set_params` 提交全量 JSON
- [x] Step 3: `selectedId` 变化时从 `paramsJson` 解析回填；无则默认
- [x] Step 4: 切换 modelRef 时 `conversationUpdate({ modelRef })`（不必等首条消息）
- [x] Step 5: build + 手测：切会话参数不串、保存后再开仍在

**验证 REQ：** 008, 011（contextWindow）

---

### Task 6: 流式切会话一致性 + 裁剪提示

**Files:**
- Modify: `src/pages/chat/ChatPage.tsx`
- Modify: `src/app/InflightContext.tsx`（可选：按 conversationId 缓冲）
- Modify: `src-tauri/src/commands/chat.rs`（若需 emit 裁剪事件；优先前端提示）

**Steps:**
- [x] Step 1: 维护 `Map<convId, streaming msgs>` 或全局 msgs 缓存；切回会话合并 inflight 内容
- [x] Step 2: done/error 后与 `message_list` 对齐
- [x] Step 3: 上下文裁剪时：Rust emit 提示或前端在超长时 callout「已裁剪较早消息」
- [x] Step 4: 手测：A 会话生成中切到 B 再回 A，内容不丢

**验证 REQ：** 011, 018

---

### Task 7: 设置 — 数据安全与备份说明

**Files:**
- Modify: `src/pages/settings/SettingsPage.tsx`
- Modify: `src/i18n/index.ts`

**Steps:**
- [x] Step 1: 「数据与安全」增加：备份建议（导出会话 / 复制数据目录）、卸载不影响第三方 Key 云端
- [x] Step 2: Key 仅本机加密、不上传自有云（已有 callout 可扩展）
- [x] Step 3: 手测中英切换文案齐全

**验证 REQ：** 010

---

### Task 8: Markdown / 代码可读性

**Files:**
- Modify: `src/components/MarkdownView.tsx`
- Modify: `src/styles/app.css`

**Steps:**
- [x] Step 1: 代码块语言 class + 轻量样式（可不引入重型高亮库；若加依赖须声明）
- [x] Step 2: 保持 Copy；暗色主题对比度检查
- [x] Step 3: build + 手测代码块

**验证 REQ：** 012

---

### Task 9: Chat 主路径 i18n

**Files:**
- Modify: `src/pages/chat/*.tsx`
- Modify: `src/i18n/index.ts`

**Steps:**
- [x] Step 1: 抽出硬编码：Import/Export/New chat/Stop/Copy/Delete/Save params/空态等
- [x] Step 2: zh/en 成对补齐
- [x] Step 3: 切换语言主聊天区无大块残留英文

**验证 REQ：** 014

---

### Task 10: 手测收口与文档

**Files:**
- Modify: `docs/plans/2026-07-23-XFAiChatAgent-P0打磨补完计划.md`（本文件勾选）
- Modify: `docs/session-handoff.md`
- Modify: `docs/backlog/roadmap-remaining.md`（若无则创建）
- Optional: `docs/changes/2026-07-23-P0打磨范围确认.md`

**Steps:**
- [x] Step 1: 对照本矩阵逐 REQ 手测 P/F
- [x] Step 2: `npm run build` +（可选）`tauri dev` 关窗/快捷键
- [x] Step 3: 更新 handoff；未吞入项回写 deferred
- [x] Step 4: 用户确认「P0 打磨完成」后再开 P1.0

**验证：** 全表纳入项

---

## 风险

| 风险 | 影响 | 缓解 |
|------|------|------|
| Menubar 与 Pinbar 动作重复 | 用户困惑 | 菜单委托同一 handler，文案统一 |
| 流式缓冲复杂度 | 回归丢消息 | 先内存 Map，done 后以 DB 为准 |
| 引入语法高亮依赖体积 | 包变大 | 优先 CSS；需要再选轻量方案 |
| 快捷键与输入法/系统冲突 | Ctrl+N 被浏览器吃 | Tauri 窗内监听；web preview 注明限制 |

---

## 不在此次计划内（合法排除）

| 项 | 理由 | 目标期 |
|----|------|--------|
| 对话分支 UI / 完整标签体系 | 需求 P1（D01） | P1.0+ |
| ChatGPT 迁移 / 云同步 / PDF / 总结 | P1（D02/D05） | P1.0 |
| 视觉上传 / 搜索 / TTS | P1（D03/D04） | P1.x |
| 插件 TypingMind 体验 | P1（D06） | P1 插件期 |
| 应用密码 / 局域网 API | P1（D07） | P1 安全期 |
| 便携安装包完整发布流水线 | D10 | 发布准备 |
| 托盘 / 支付 / 自有云 | 不做清单 | — |
| 单元测试 | 项目约定 | — |
| 消息列表虚拟化 | P2=C 大规模 | P2 或流量触发 |

---

## 确认话术

请回复 **「确认计划」**（或注明要砍掉的 Task 编号）后开始按 T1→T10 实现。  
确认即视为：Pl 门禁生效；本矩阵为 P0 打磨验收合同。
