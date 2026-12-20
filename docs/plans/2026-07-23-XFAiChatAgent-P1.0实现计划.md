# XFAiChatAgent P1.0 实现计划

> **状态：** **P1.0 里程碑完成**（M1–M4 · 2026-07-23）  
> **专利：** 不考虑  

**Goal：** 整理增强 + 产出闭环 + 可备份 + 可分发起步。  
**Architecture：** 沿用 Tauri 2 + React + SQLite；增量 migration / commands / api / UI。  
**Tech Stack：** 同 P0  

**本期纳入：** D01′ 标签（钉选已有，强化展示）· D05′ 会话总结 + PDF · D02′ ChatGPT 导入 + 全库 ZIP 备份 · D10 便携包说明/脚本  
**不在本期：** 对话分支 UI、云同步、视觉/搜索、语音、插件完整体验、局域网 API  

---

## 里程碑

| M | 内容 | 预估 |
|---|------|------|
| M1 | 会话标签 CRUD + 筛选 | 1d |
| M2 | 会话总结（LLM）+ 导出 PDF | 1.5d |
| M3 | ChatGPT 导出导入 + 全库备份 ZIP | 1.5d |
| M4 | 便携包 build 脚本与说明 | 0.5d |

---

## Task 1: 标签（✓）

**Files:**
- Create: `src-tauri/migrations/002_tags.sql`
- Create: `src-tauri/src/commands/tag.rs`
- Modify: migrate.rs, lib.rs, conversation_list（可选 tagId 过滤）
- Create: `src/api/tag.ts`
- Modify: ConvSidebar / ChatPage

**Steps:**
- [x] migration tags + conversation_tags
- [x] tag_list / tag_upsert / tag_delete / conversation_tags_set / conversation_tags_get
- [x] 列表按 tag 筛选；会话行编辑标签
- [x] build

**验证：** F-P1-01 部分（标签）；钉选已存在

---

## Task 2: 会话总结 + PDF（✓）

**Files:**
- Create: `src-tauri/src/commands/summary.rs`（或扩展 chat）
- Modify: export PDF（打印 HTML→PDF 或简易 crate）
- Modify: ChatPage / Inspector

**Steps:**
- [x] Step 1: `conversation_summarize` 调当前模型写回侧栏/消息
- [x] Step 2: 导出 PDF（整会话 → 可打印 HTML）
- [x] Step 3: UI 入口 + 手测

**验证：** F-P1-05 部分（总结 + 打印稿 PDF；提问向导仍延后）

---

## Task 3: ChatGPT 导入 + 全库 ZIP（✓）

**Files:**
- Create: `src-tauri/src/commands/chatgpt.rs`、`backup.rs`
- Modify: `export.rs`（共享 insert）、`db`、Settings / ChatPage
- Create: `src/api/chatgpt.ts`、`backup.ts`

**Steps:**
- [x] Step 1: 解析 ChatGPT `conversations.json`（单条 mapping / 数组）并入库
- [x] Step 2: `backup_export_zip` / `backup_restore_zip`（含 manifest；API Key 仍在 vault）
- [x] Step 3: 设置页备份入口 + 聊天页 ChatGPT 导入 + build

**验证：** F-P1-02 部分（迁移导入 + 手动全库备份；云同步仍延后）

---

## Task 4: 便携包说明/脚本（✓）

**Files:** `scripts/build-portable.bat` · `docs/release/便携包构建说明.md`

**Steps:**
- [x] Step 1: 便携构建说明或 bat 脚本
- [x] Step 2: 文档挂钩 D10

**验证：** 内测可分发起步（exe 路径已文档化；完整安装包流水线仍可后置）
