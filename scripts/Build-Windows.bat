@echo off
setlocal
chcp 65001 >nul
cd /d "%~dp0.."

echo ==================================================
echo   Kadro - Build Standalone Windows EXE
echo ==================================================
echo.

if not exist "node_modules" (
    echo [ERROR] node_modules not found. Please run Install-Windows.bat first.
    goto :fail
)

where cargo >nul 2>nul
if errorlevel 1 (
    echo [ERROR] Rust / Cargo not found. Please install Rust via rustup first.
    echo         https://rustup.rs/
    goto :fail
)

echo [1/2] Building frontend and release EXE (Tauri --no-bundle)...
where pnpm.cmd >nul 2>nul
if not errorlevel 1 (
    call pnpm.cmd tauri build --no-bundle
) else (
    call npm.cmd run tauri build -- --no-bundle
)
if errorlevel 1 goto :fail

echo.
echo [2/2] Copying executable and fonts to release\...
if not exist "release" mkdir "release"
if not exist "release\fonts" mkdir "release\fonts"

copy /Y "src-tauri\target\release\kadro.exe" "release\Kadro.exe" >nul
if errorlevel 1 goto :fail

if exist "assets\fonts" (
    xcopy /E /I /Y "assets\fonts\*" "release\fonts\" >nul
    if errorlevel 1 goto :fail
)

echo.
echo ==================================================
echo   [OK] EXE built successfully!
echo   Ready to run: %CD%\release\Kadro.exe
echo   Source path : %CD%\src-tauri\target\release\kadro.exe
echo ==================================================
echo.
if /i not "%NO_PAUSE%"=="1" pause
exit /b 0

:fail
echo.
echo [FAILED] Build stopped due to an error.
echo.
if /i not "%NO_PAUSE%"=="1" pause
exit /b 1
