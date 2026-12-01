@echo off
setlocal
title Building the OverDrive in-game mod
cd /d "%~dp0"

set "TOOLS=%LOCALAPPDATA%\OverDrive\buildtools"
set "JDK=%TOOLS%\jdk25"
set "GRADLE_VER=9.8.2"
set "GRADLE=%TOOLS%\gradle-%GRADLE_VER%"
set "LOG=%~dp0mod-build-log.txt"
for /f "tokens=2 delims==" %%v in ('findstr /b "mod_version=" mod\gradle.properties') do set "MODVER=%%v"
if not exist "%TOOLS%" mkdir "%TOOLS%"

echo Building the OverDrive in-game mod. The first time takes a few minutes. > "%LOG%"

rem ---- Java 25 (needed to build Minecraft mods) ----
if not exist "%JDK%\bin\javac.exe" (
    echo Downloading Java 25...
    echo Downloading Java 25... >> "%LOG%"
    powershell -NoProfile -ExecutionPolicy Bypass -Command ^
      "$ProgressPreference='SilentlyContinue'; Invoke-WebRequest 'https://api.adoptium.net/v3/binary/latest/25/ga/windows/x64/jdk/hotspot/normal/eclipse' -OutFile '%TOOLS%\jdk25.zip'; Expand-Archive '%TOOLS%\jdk25.zip' '%TOOLS%\jdk25-tmp' -Force; $d = Get-ChildItem '%TOOLS%\jdk25-tmp' -Directory | Select-Object -First 1; Move-Item $d.FullName '%JDK%'; Remove-Item '%TOOLS%\jdk25-tmp' -Recurse -Force; Remove-Item '%TOOLS%\jdk25.zip'" >> "%LOG%" 2>&1
)
if not exist "%JDK%\bin\javac.exe" (
    echo Couldn't download Java 25. >> "%LOG%"
    echo Couldn't download Java 25. Check your internet and try again.
    pause
    exit /b 1
)

rem ---- Gradle (the build tool Fabric mods use) ----
if not exist "%GRADLE%\bin\gradle.bat" (
    echo Downloading Gradle...
    echo Downloading Gradle... >> "%LOG%"
    powershell -NoProfile -ExecutionPolicy Bypass -Command ^
      "$ProgressPreference='SilentlyContinue'; Invoke-WebRequest 'https://services.gradle.org/distributions/gradle-%GRADLE_VER%-bin.zip' -OutFile '%TOOLS%\gradle.zip'; Expand-Archive '%TOOLS%\gradle.zip' '%TOOLS%' -Force; Remove-Item '%TOOLS%\gradle.zip'" >> "%LOG%" 2>&1
)
if not exist "%GRADLE%\bin\gradle.bat" (
    echo Couldn't download Gradle. >> "%LOG%"
    echo Couldn't download Gradle. Check your internet and try again.
    pause
    exit /b 1
)

rem ---- build ----
echo Building the mod (downloads Minecraft + Fabric the first time)...
set "JAVA_HOME=%JDK%"
set "PATH=%JDK%\bin;%PATH%"
pushd mod
call "%GRADLE%\bin\gradle.bat" build --no-daemon --console=plain >> "%LOG%" 2>&1
set "RESULT=%ERRORLEVEL%"
popd

if not "%RESULT%"=="0" (
    echo BUILD FAILED >> "%LOG%"
    echo The mod didn't build. Ask Claude to look at mod-build-log.txt.
    exit /b 1
)

rem ---- hand it to the launcher ----
set "OUT=%APPDATA%\.overdrive\overdrive-mod"
if not exist "%OUT%" mkdir "%OUT%"
copy /y "mod\build\libs\overdrive-%MODVER%.jar" "%OUT%\overdrive-1.21.11.jar" >> "%LOG%"
echo BUILD OK - the launcher will add the mod when you press Play >> "%LOG%"
echo Done! Press Play in OverDrive Client, then Right Shift in-game.
timeout /t 4 >nul
