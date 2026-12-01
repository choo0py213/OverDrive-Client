@echo off
title OverDrive Client
cd /d "%~dp0"
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"

rem ===== 1. Install Rust if it isn't installed yet =====
where cargo >nul 2>nul
if %errorlevel%==0 goto haverust

echo Rust isn't installed yet. Downloading the official installer from rustup.rs...
curl -sSfL -o "%TEMP%\rustup-init.exe" https://win.rustup.rs/x86_64
if errorlevel 1 (
    echo Couldn't download Rust. Check your internet connection and try again.
    pause
    exit /b 1
)
"%TEMP%\rustup-init.exe" -y --default-toolchain stable --profile minimal
if errorlevel 1 (
    echo Rust didn't install correctly.
    pause
    exit /b 1
)

:haverust
rustup show active-toolchain >nul 2>nul || rustup default stable

rem ===== 2. Pick a linker =====
set "TOOLCHAIN="
set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
set "HAVEMSVC="
if exist "%VSWHERE%" (
    for /f "usebackq delims=" %%i in (`"%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "HAVEMSVC=1"
)
if not defined HAVEMSVC (
    rustup toolchain install stable-x86_64-pc-windows-gnu --profile minimal >nul 2>nul
    set "TOOLCHAIN=+stable-x86_64-pc-windows-gnu"
)

rem ===== 3. Build, then start the launcher =====
rem close a launcher that's already open, so the new build can replace it
taskkill /im overdrive-client.exe /f >nul 2>nul
echo Building OverDrive Client (can take a few minutes the first time)...
cargo %TOOLCHAIN% build --release > build-log.txt 2>&1
if errorlevel 1 (
    type build-log.txt
    echo.
    echo Build failed. Send build-log.txt to Claude.
    pause
    exit /b 1
)
rem a copy to share / download
if not exist "download" mkdir "download"
copy /y "target\release\overdrive-client.exe" "download\OverDrive Client.exe" >nul
start "" "target\release\overdrive-client.exe"
