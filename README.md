# XFAiChatAgent · 桌面 AI 多模型聊天客户端

> 基于 Tauri 2 + React 的桌面 AI 多模型聊天客户端，支持多模型接入与会话管理。

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](./LICENSE)

---

## 一、项目简介

**XFAiChatAgent** 是一个桌面 AI 多模型聊天客户端。基于 Tauri 2 + React 的桌面 AI 多模型聊天客户端，支持多模型接入与会话管理。

关键词：AI 聊天, 多模型, Tauri, React, 桌面客户端、开源、源码、huazesec。

## 二、功能与特性

基于 Tauri 2 + React 的桌面 AI 多模型聊天客户端，支持多模型接入与会话管理。

## 三、技术栈

- `package.json: @tauri-apps/api, @tauri-apps/plugin-opener, react, react-dom, react-markdown, react-router-dom`

## 四、目录结构

```text
├─ docs/
├─ public/
├─ scripts/
├─ src/
├─ src-tauri/
├─ AGENTS.md
├─ DESIGN.md
└─ README.md
```

## 五、安装与运行

## 启动

```bat
scripts\dev.bat
```

或：`npm run tauri dev`（Vite strictPort **1460**）

> 若项目包含 `.env`，请参考仓库内的 `*.env.example` 模板配置；不要把真实密钥提交到仓库。

## 六、常见问题（FAQ）

**Q：需要商业授权或付费 API 吗？**
A：本项目以 MIT 许可证开源，可自由使用与修改。部分项目若接入第三方服务（如大模型、云服务），相关密钥与费用由对应服务商提供，需自行配置。

**Q：文档在哪里？**
A：仓库内 `docs/` 或 `all_docs/` 目录包含设计、计划、QA 与变更记录；根目录的 `AGENTS.md`、`QUICKSTART.md` 等提供快速指引。

**Q：如何参与开发？**
A：见 [CONTRIBUTING.md](./CONTRIBUTING.md)，可通过 Gitee Issue 反馈问题或提交 Pull Request。

## 七、贡献与许可证

欢迎贡献，规范见 [CONTRIBUTING.md](./CONTRIBUTING.md)。本项目基于 [MIT License](./LICENSE) 开源。

## 八、相关链接

- 作者主页：<https://gitee.com/huazesec>
