@echo off
REM XFAiChatAgent dev launcher (ASCII). Port: 1460
cd /d "%~dp0.."
echo Starting XFAiChatAgent (tauri dev, vite :1460)...
call npm run tauri dev
