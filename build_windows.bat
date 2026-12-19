@echo off
chcp 65001 >nul
echo ====================================================
echo   LinguaSub Studio - Tauri v2 + Rust Windows Builder
echo ====================================================
echo.

where node >nul 2>nul
if errorlevel 1 (
    echo [ERROR] Node.js not found. Please install Node.js LTS from https://nodejs.org/
    pause
    exit /b 1
)

where cargo >nul 2>nul
if errorlevel 1 (
    echo [ERROR] Rust/Cargo not found. Please install Rust via https://rustup.rs/
    pause
    exit /b 1
)

echo [1/2] Installing @tauri-apps/cli...
call npm install
if errorlevel 1 (
    echo [ERROR] npm install failed.
    pause
    exit /b 1
)

echo [2/2] Building ultra-lightweight NSIS (.exe) and MSI (.msi) installers...
call npm run tauri build
if errorlevel 1 (
    echo [ERROR] tauri build failed. Make sure Visual Studio Build Tools C++ & WebView2 are installed.
    pause
    exit /b 1
)

echo.
echo [DONE] Installers generated under:
echo   src-tauri\target\release\bundle\nsis\
echo   src-tauri\target\release\bundle\msi\
pause
