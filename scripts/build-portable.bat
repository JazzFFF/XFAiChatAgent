@echo off
REM XFAiChatAgent portable / release build (ASCII). Produces release exe + optional bundles.
cd /d "%~dp0.."
echo.
echo === XFAiChatAgent portable build ===
echo Requires: Rust toolchain, Node.js, WebView2 (Windows)
echo.

call npm run tauri build
if errorlevel 1 (
  echo.
  echo BUILD FAILED
  exit /b 1
)

echo.
echo === Done ===
echo Portable exe (run without installer):
echo   src-tauri\target\release\xfai-chat-agent.exe
echo.
echo Installer / bundles (if enabled in tauri.conf.json):
echo   src-tauri\target\release\bundle\
echo.
echo Notes:
echo   - Data lives under %%APPDATA%%\com.xfai.chatagent\ (not next to the exe)
echo   - API keys are in OS vault / appdata vault — not inside the exe
echo   - See docs\release\便携包构建说明.md
echo.
