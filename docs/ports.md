# 端口声明

> 权威登记：`~/.cursor/ports/registry.yaml`  
> 本文件为项目副本，冲突以全局表为准。

| 角色 | 端口 | 配置位置 | 备注 |
|------|------|----------|------|
| frontend | **1460** | `vite.config.ts` / `src-tauri/tauri.conf.json` | Tauri scaffold 号段；strictPort |
| frontend_hmr | **1461** | `vite.config.ts` | 仅 `TAURI_DEV_HOST` 时 |
| local_api | **1462** | settings `local_api.port`（默认） | 可选；默认 `127.0.0.1`；可绑 `0.0.0.0`（LAN）；Bearer token + CORS |

## 共享依赖（WSL Ubuntu 24.04）

| 服务 | 地址 | 本项目 |
|------|------|--------|
| Ollama | localhost:11434 | 本地模型（可选） |
| Postgres / Redis | — | 本期不用 |

## 启动命令

```bat
scripts\dev.bat
```

或：

```bash
npm run tauri dev
```
