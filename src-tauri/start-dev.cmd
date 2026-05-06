@echo off
set PATH=C:\Users\寻鹤\.cargo\bin;%PATH%
cd /d f:\workBuddyTest\pm-client\src-tauri
echo PATH set to: %PATH%
echo.
echo Starting Tauri dev...
npm run tauri dev 2>&1
echo Exit code: %ERRORLEVEL%
pause
