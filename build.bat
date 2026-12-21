@echo off
setlocal
title SearchAnything - Build
echo ==============================================
echo   SearchAnything  -  by cybersecpwner
echo ==============================================
echo.

where cargo >nul 2>nul
if errorlevel 1 (
    echo [!] Rust was not found.
    echo     Install it from https://rustup.rs  ^(also install the "Visual Studio C++ Build Tools" if asked^),
    echo     then close this window and run build.bat again.
    echo.
    pause
    exit /b 1
)

echo [*] Building release binary ^(first build takes a few minutes^)...
cargo build --release
if errorlevel 1 (
    echo.
    echo [!] Build failed. Scroll up for the error message.
    pause
    exit /b 1
)

if not exist dist mkdir dist
copy /Y target\release\searchanything.exe dist\SearchAnything.exe >nul
if exist dist\plugins rmdir /S /Q dist\plugins
if exist dist\themes rmdir /S /Q dist\themes
xcopy /E /I /Y /Q plugins dist\plugins >nul
xcopy /E /I /Y /Q themes dist\themes >nul

echo.
echo [+] Done!  ->  dist\SearchAnything.exe   ^(with plugins and themes folders^)
echo.
set /p RUN="Launch it now? (y/n): "
if /I "%RUN%"=="y" start "" "dist\SearchAnything.exe"
endlocal
