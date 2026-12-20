# 视觉设计：XFAiChatAgent

> 状态：**已批准视觉设计** 2026-07-23  
> 日期：2026-07-23  
> 引擎：**Open Design（A）**  
> V-Scope：**V3**  
> 平台：PC 桌面（Tauri）  
> 参考：TypingMind / ChatGPT / Chatbox  
> 批准：用户原话「批准视觉设计」 / 2026-07-23  

## 定调（已确认）

| 项 | 值 |
|----|-----|
| Accent | `#0F766E` |
| 字体 | IBM Plex Sans + Noto Sans SC；代码 IBM Plex Mono |
| 默认稿 | 浅色；设置示意可切暗色 |
| 导航 | 左侧栏四区：聊天 · 提示与角色 · 模型与插件 · 设置 |
| 命令壳 | **C-IA**（菜单 + 钉 + 右侧检查器） |
| 列表 | 能力全要 |
| 模型 UI | `modelConnectionUI: full` |
| 表单 | 少 Modal / 多 Page |
| adaptiveFillScale | 主区铺满；窄屏隐藏检查器（见 CSS） |

## Mocks 入口

打开：[`XFAiChatAgent/mocks/index.html`](./XFAiChatAgent/mocks/index.html)  
设计系统：根目录 [`DESIGN.md`](../DESIGN.md) · 预览 [`XFAiChatAgent/design-system-preview.html`](./XFAiChatAgent/design-system-preview.html)

| 文件 | 内容 |
|------|------|
| 01-main-chat | 主聊天深做 |
| 02-onboarding | 首次引导空态 |
| 03-model-setup | B-Model 三步 |
| 04-prompts-characters | 提示词列表全能力 + 角色卡 |
| 05-settings | 设置 + Select 展开 |
| 06-plugins | 插件中心 |
| 07-advanced-flows | 导出/分支/语音搜索等 |
| 08-team-preview | 团队白标示意 |
| 09-states | 空/载/错 |

## 未画清单

| 能力 | 原因 |
|------|------|
| 托盘 / 开机启动 | R2=A |
| 支付 / 自有云登录 | 不做 |
| 更多语种完整管理 UI | 仅灰态入口 |

## 批准

- 用户原话：批准视觉设计  
- 日期：2026-07-23  
- 下一阶段：`sdlc-design` 技术/架构设计（可并行补设计系统文档）→ `sdlc-planning`