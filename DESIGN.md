# XFAiChatAgent Design System

> 状态：与已批准视觉一致（2026-07-23）  
> 引擎：Open Design · Mocks：`docs/design/XFAiChatAgent/mocks/`  
> 权威 CSS tokens：`docs/design/XFAiChatAgent/mocks/tokens.css`  
> 预览：`docs/design/XFAiChatAgent/design-system-preview.html`

## Brief（已解析）

| 维度 | 值 | 说明 |
|------|-----|------|
| palette | light_tool（产品定制） | 冷灰底 + 白表面，非刺眼纯白全屏 |
| accent | **teal `#0F766E`** | 用户确认；非默认 purple/electric_blue |
| typography | IBM Plex Sans + Noto Sans SC | 非 Inter |
| display | same_as_body（Semibold） | 工具型，无独立展示字体 |
| layout | sidebar + main + inspector | 桌面 C-IA 壳 |
| mood | professional_minimal | 冷静、清晰、少装饰 |
| density | balanced（中等） | 对应需求 U3=B |
| exclude | 紫靛渐变英雄、奶油衬线 terracotta、报纸密栏、按钮墙 | |

---

## 1. Visual Theme & Atmosphere

- **Mood：** professional_minimal — 专业桌面聊天工作站  
- **Feel：** 冷静、可信、信息优先；对标 TypingMind / ChatGPT 结构，Chatbox 桌面壳  
- **Intent：** 快速对话 + 清晰配置；强调可读代码与表格，不强调营销氛围  

## 2. Color Palette & Roles

| Role | Token | Hex |
|------|-------|-----|
| Background | `--bg` | `#F4F6F8` |
| Surface / Elevated | `--bg-elevated` | `#FFFFFF` |
| Subtle | `--bg-subtle` | `#EEF1F4` |
| Muted fill | `--bg-muted` | `#E8ECF0` |
| Border | `--border` | `#D5DBE3` |
| Border strong | `--border-strong` | `#B8C0CC` |
| Text primary | `--text` | `#1A2332` |
| Text secondary | `--text-secondary` | `#5A6577` |
| Text muted | `--text-muted` | `#8B95A5` |
| Accent | `--accent` | `#0F766E` |
| Accent hover | `--accent-hover` | `#0D9488` |
| Accent muted | `--accent-muted` | `#CCFBF1` |
| Danger | `--danger` | `#C2410C` |
| Danger bg | `--danger-bg` | `#FFF7ED` |
| Warning | `--warning` | `#B45309` |
| Success | `--success` | `#047857` |

**暗色（实现期）：** 跟随系统可切换；稿面以浅色为准。暗色 tokens 实现时保持同一 accent，反转表面层级。

## 3. Typography Rules

| 用途 | 字体 | 字重 / 规格 |
|------|------|-------------|
| UI / 标题 | `"IBM Plex Sans", "Noto Sans SC", system-ui, sans-serif` | 400 / 500 / 600；页面标题 ~18px；正文 14px / 1.45 |
| 代码 / Model ID | `"IBM Plex Mono", ui-monospace, monospace` | 400 / 500；12.5–13px |
| 侧栏分区标签 | 同上 UI | 11px · 600 · uppercase · letter-spacing 0.04em |

- 中英混排依赖 Noto Sans SC 回退。  
- 单视口内不引入第三套展示字体。  

## 4. Spacing & Radius

| Token | 值 |
|-------|-----|
| space 1–6 | 4 / 8 / 12 / 16 / 24 / 32 px |
| radius-sm / radius / radius-lg | 6 / 10 / 14 px |
| sidebar | 248px |
| inspector | 300px |
| menubar / pinbar | 36px / 44px |

## 5. Layout & Composition

```
┌ menubar (C-IA 菜单) ──────────────────────────┐
├ pinbar (≤9 常驻钉) ───────────────────────────┤
│ sidebar │ main (铺满)        │ inspector      │
│ 四分区  │ 对话 / 列表 / 表单  │ 分段检查器     │
└───────────────────────────────────────────────┘
```

- **侧栏分区（固定）：** 聊天 · 提示与角色 · 模型与插件 · 设置  
- **导航：** 一级图标 + 缩进二级；当前态用 accent-muted 底 + accent 字色  
- **窄屏 &lt;1100px：** 隐藏 inspector，主区铺满  
- **列表页：** 标题 + 副标题 + 主操作一眼可见；表/卡可切换  
- **表单：** 少字段 Modal；多字段独立页（B6=D）  
- **模型设置：** 三步分区（连接 → 当前模型 → 挑选）；底栏 sticky  

## 6. Component Stylings

### Buttons
- Primary：accent 底、白字、radius-sm；hover → accent-hover  
- Default：白底 + border；hover 加强边框  
- Danger：danger 字色 + danger-bg  
- Ghost：透明底，用于次要操作  
- Pinbar 钉：同 button；primary 钉用于「新会话 / 保存」等主任务  

### Inputs / Select
- 1px border、radius-sm、白底  
- focus：accent 边 + accent-muted 外光  
- Select **必须有展开态**（选项为中文可读标签，禁止只画收起框）  
- 密钥：掩码展示；不明文回显全文  

### Cards / Tables
- 表：表头 subtle 底；# 序号列（非 DB id）；排序指示；批选条；底部分页  
- 卡：surface + 细边框 + shadow-sm；仅用于可交互资源块  
- 禁止无交互装饰性大卡片墙  

### Chat
- 用户气泡：accent-muted  
- 助手气泡：surface + border + 轻阴影  
- 代码块：深底 `#0F172A` + Plex Mono  

### Feedback
- ok / warn / error callout 使用 success/warning/danger 语义色  
- Toast / Modal 与主壳同一 tokens  

## 7. Depth & Elevation

- `--shadow-sm`：列表/气泡轻抬升  
- `--shadow`：下拉、Modal、空态主卡片  
- 不以多层彩色 glow 表达层级  
- 边框优先于重阴影  

## 8. Motion & Interaction

- 过渡 150–220ms，ease-out；用于 hover/展开，不做营销视差  
- 生成中：进度条或明确「可取消」状态  
- 所有可交互元素需 `:focus-visible`  

## 9. Voice & Microcopy

- 语气：简洁、直接、中性专业（中英 UI）  
- 错误须含原因 + 下一步（如「打开模型连接」「重试」）  
- 路线图能力标「后期 / 路线图」，禁止 P0 假完成文案  

## 10. Do's and Don'ts

**DO**
- 只用本文 / `tokens.css` 色板  
- 保持侧栏四分区与 C-IA（菜单归类，禁止按钮墙）  
- 列表能力按已批 B-List 全套呈现（实现可分期，视觉不删入口除非变更）  
- 中英切换后主要文案同步  

**DON'T**
- 紫靛渐变、默认 Ant 未定制皮冒充定稿  
- Inter / Roboto / Arial 作为品牌主字体  
- 顶栏平铺 15+ 按钮  
- 巨型 `<select size>` 当模型主选型（用推荐卡 + 目录）  
- 把 DB 主键当用户可见第一列  

## 11. Responsive / Desktop

| 档 | 行为 |
|----|------|
| ≥1100px | 三栏：侧栏 + 主区 + 检查器 |
| &lt;1100px | 双栏：侧栏 + 主区 |
| 便携窗高不足 | 长设置页纵向滚动；底栏可 sticky |

## 12. Agent Prompt Guide（实现时遵守）

1. 颜色只引用 CSS 变量或本表 hex。  
2. Accent 每视口克制使用（主按钮、当前态、关键链接）。  
3. 新屏先对齐全 mocks 壳（menubar / pinbar / sidebar）。  
4. 有模型配置必过 model-connection-ui 三步结构。  
5. 组件库（T3 待设计期再定）必须重定制到本 tokens，禁止默认紫皮。  
6. 变更视觉 tokens → 同步改 `tokens.css` + 本 DESIGN.md + changes。  

## 13. 文件索引

| 文件 | 用途 |
|------|------|
| `DESIGN.md`（本文件） | 设计系统 SSOT |
| `docs/design/XFAiChatAgent/mocks/tokens.css` | 运行时 tokens |
| `docs/design/XFAiChatAgent/mocks/*.html` | 已批准高保真 |
| `docs/design/2026-07-23-XFAiChatAgent-视觉设计.md` | 视觉范围与批准记录 |
