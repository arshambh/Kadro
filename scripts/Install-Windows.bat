@echo off
setlocal
chcp 65001 >nul
cd /d "%~dp0.."

echo ==================================================
echo   Kadro - Install Initial Dependencies (Windows)
echo ==================================================
echo.

where node >nul 2>nul
if errorlevel 1 (
    echo [ERROR] Node.js not found. Please install Node.js LTS first.
    echo         https://nodejs.org/
    goto :fail
)

where cargo >nul 2>nul
if errorlevel 1 (
    echo [ERROR] Rust / Cargo not found. Please install Rust via rustup first.
    echo         https://rustup.rs/
    goto :fail
)

echo [1/2] Installing frontend packages...
where pnpm.cmd >nul 2>nul
if not errorlevel 1 (
    call pnpm.cmd install
) else (
    echo [INFO] pnpm not found, falling back to npm install...
    call npm.cmd install
)
if errorlevel 1 goto :fail

echo.
echo [2/2] Fetching Rust / Cargo crates...
cargo fetch --manifest-path "src-tauri\Cargo.toml"
if errorlevel 1 goto :fail

echo.
echo ==================================================
echo   Checking optional tools...
echo ==================================================
where ffmpeg >nul 2>nul
if errorlevel 1 (
    echo [INFO] ffmpeg is not on PATH. Kadro will auto-offer downloading portable
    echo        FFmpeg into core\ on startup, or detect Shotcut/WinGet.
) else (
    echo [OK] ffmpeg found on PATH.
)

echo.
echo [OK] All dependencies installed successfully!
echo      Now you can run Build-Windows.bat to build release\Kadro.exe.
echo.
if /i not "%NO_PAUSE%"=="1" pause
exit /b 0

:fail
echo.
echo [FAILED] Installation stopped due to an error.
echo.
if /i not "%NO_PAUSE%"=="1" pause
exit /b 1
