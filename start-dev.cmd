@echo off
chcp 65001 >nul 2>&1
set "RUSTUP=C:\Users\寻鹤\.rustup\toolchains\stable-x86_64-pc-windows-msvc\bin"
set "CARGO=C:\Users\寻鹤\.cargo\bin"
set "PATH=%RUSTUP%;%CARGO%;F:\node-v24;%PATH%"

echo ==========================================
echo  轻量级项目管理客户端 - 启动中
echo ==========================================
echo.

cd /d f:\workBuddyTest\pm-client\src-tauri

echo [1] 检查 cargo 版本...
cargo --version
if errorlevel 1 (
    echo ERROR: cargo 未找到！
    pause
    exit /b 1
)

echo [2] 检查 npm 版本...
npm --version
if errorlevel 1 (
    echo ERROR: npm 未找到！
    pause
    exit /b 1
)

echo [3] 启动 tauri dev...
echo.
npx tauri dev
echo.
echo 进程结束，错误码: %ERRORLEVEL%
pause
