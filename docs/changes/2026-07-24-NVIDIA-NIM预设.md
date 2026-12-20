# 变更：模型连接增加 NVIDIA NIM 预设

- **日期：** 2026-07-24
- **做法：** `openai_compat` 预设；Base URL `https://integrate.api.nvidia.com/v1`；Key 从 [build.nvidia.com](https://build.nvidia.com/) 获取
- **推荐模型：** `meta/llama-3.3-70b-instruct` · `meta/llama-3.1-8b-instruct` · `nvidia/llama-3.1-nemotron-70b-instruct`（目录以「刷新模型」为准）
- **文件：** `src/pages/models/ModelSetupPage.tsx`
- **用法：** 模型连接 → 选 NVIDIA (NIM) → 填 API Key → 测通 → 刷新模型 / 选推荐 → 设为默认
