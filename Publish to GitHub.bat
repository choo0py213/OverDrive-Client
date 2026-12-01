@echo off
setlocal EnableExtensions EnableDelayedExpansion
title Publishing OverDrive to GitHub
cd /d "%~dp0"

rem ============================================================
rem  Publishes OverDrive to GitHub. Run it again after every change:
rem  GitHub then builds the launcher + mod, makes a new download
rem  and updates the website by itself.
rem ============================================================

set "REPO=overdrive-client"
set "TOOLS=%LOCALAPPDATA%\OverDrive\buildtools"
if not exist "%TOOLS%" mkdir "%TOOLS%"

rem ---- Git ----
where git >nul 2>nul
if errorlevel 1 (
    if not exist "%TOOLS%\mingit\cmd\git.exe" (
        echo Downloading Git...
        powershell -NoProfile -ExecutionPolicy Bypass -Command "$ProgressPreference='SilentlyContinue'; $r = Invoke-RestMethod 'https://api.github.com/repos/git-for-windows/git/releases/latest'; $a = $r.assets | Where-Object { $_.name -match '^MinGit-[0-9.]+-64-bit\.zip$' } | Select-Object -First 1; Invoke-WebRequest $a.browser_download_url -OutFile '%TOOLS%\mingit.zip'; Expand-Archive '%TOOLS%\mingit.zip' '%TOOLS%\mingit' -Force; Remove-Item '%TOOLS%\mingit.zip'"
    )
    set "PATH=%TOOLS%\mingit\cmd;!PATH!"
)
where git >nul 2>nul
if errorlevel 1 (
    echo Couldn't get Git. Check your internet and try again.
    pause
    exit /b 1
)

rem ---- GitHub CLI ----
where gh >nul 2>nul
if errorlevel 1 (
    if not exist "%TOOLS%\gh\bin\gh.exe" (
        echo Downloading the GitHub tool...
        powershell -NoProfile -ExecutionPolicy Bypass -Command "$ProgressPreference='SilentlyContinue'; $r = Invoke-RestMethod 'https://api.github.com/repos/cli/cli/releases/latest'; $a = $r.assets | Where-Object { $_.name -match '_windows_amd64\.zip$' } | Select-Object -First 1; Invoke-WebRequest $a.browser_download_url -OutFile '%TOOLS%\gh.zip'; Expand-Archive '%TOOLS%\gh.zip' '%TOOLS%\gh' -Force; Remove-Item '%TOOLS%\gh.zip'"
    )
    set "PATH=%TOOLS%\gh\bin;!PATH!"
)
where gh >nul 2>nul
if errorlevel 1 (
    echo Couldn't get the GitHub tool. Check your internet and try again.
    pause
    exit /b 1
)

rem ---- Sign in (only the first time) ----
gh auth status >nul 2>nul
if errorlevel 1 (
    echo.
    echo ================= Sign in to GitHub =================
    echo  1. Press Enter when it asks - your browser opens.
    echo  2. Sign in to GitHub there and type the code shown here.
    echo =====================================================
    echo.
    gh auth login --hostname github.com --git-protocol https --web --scopes workflow
)
gh auth status >nul 2>nul
if errorlevel 1 (
    echo Sign-in didn't finish. Run this again.
    pause
    exit /b 1
)
rem pushing the build instructions needs the "workflow" permission
gh auth status 2>&1 | findstr /i "workflow" >nul
if errorlevel 1 gh auth refresh --hostname github.com --scopes workflow
gh auth setup-git >nul 2>nul

for /f "delims=" %%u in ('gh api user --jq .login') do set "GHUSER=%%u"
for /f "delims=" %%i in ('gh api user --jq .id') do set "GHID=%%i"
if "%GHUSER%"=="" (
    echo Couldn't read your GitHub name. Run this again.
    pause
    exit /b 1
)
echo Signed in to GitHub as %GHUSER%

rem ---- The GitHub build instructions ----
if not exist ".github\workflows" mkdir ".github\workflows"
copy /y "setup\release.yml" ".github\workflows\release.yml" >nul

rem ---- Save this version ----
if not exist ".git" git init -b main >nul
git config user.name "%GHUSER%"
git config user.email "%GHID%+%GHUSER%@users.noreply.github.com"
git config core.autocrlf true
git add -A
git commit -q -m "OverDrive update %DATE% %TIME%" >nul 2>nul

rem ---- Make the GitHub project (first time only) ----
gh repo view "%GHUSER%/%REPO%" >nul 2>nul
if errorlevel 1 (
    echo Making github.com/%GHUSER%/%REPO% ...
    gh repo create "%GHUSER%/%REPO%" --public --description "OverDrive Client - a fast Minecraft launcher with its own in-game menu" --homepage "https://%GHUSER%.github.io/%REPO%/"
    if errorlevel 1 (
        echo Couldn't make the GitHub project.
        pause
        exit /b 1
    )
)

rem ---- Turn on the website ----
gh api -X POST "repos/%GHUSER%/%REPO%/pages" -f build_type=workflow >nul 2>nul
gh api -X PUT "repos/%GHUSER%/%REPO%/pages" -f build_type=workflow >nul 2>nul

rem ---- Upload ----
git remote get-url origin >nul 2>nul
if errorlevel 1 git remote add origin "https://github.com/%GHUSER%/%REPO%.git"
echo Uploading...
git push -u origin main
if errorlevel 1 (
    rem GitHub has something we don't (like a README made on the website): merge it in, keep our files
    echo Merging in what's already on GitHub...
    git pull --no-rebase --allow-unrelated-histories -X ours --no-edit origin main
    git push -u origin main
)
if errorlevel 1 (
    echo.
    echo Upload failed. Ask Claude what the message above means.
    pause
    exit /b 1
)

echo.
echo ===================================================================
echo  Published. GitHub is now building OverDrive - takes about 10 min.
echo.
echo  Website:   https://%GHUSER%.github.io/%REPO%/
echo  Downloads: https://github.com/%GHUSER%/%REPO%/releases
echo  Progress:  https://github.com/%GHUSER%/%REPO%/actions
echo ===================================================================
start "" "https://github.com/%GHUSER%/%REPO%/actions"
pause
