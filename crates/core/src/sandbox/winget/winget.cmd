@echo off
rem A made-up winget for the demo and the tests. It installs nothing.
if "%~1"=="export" copy /y "%~dp0export.json" "%~3" >nul & exit /b 0
if "%~1"=="list" type "%~dp0list.txt" & exit /b 0
if not "%~1"=="install" exit /b -1978335230
ping -n 2 127.0.0.1 >nul
if "%~3"=="Telegram.TelegramDesktop" exit /b -1978335224
if "%~3"=="Python.Python.3.13" exit /b -1978334967
if "%~3"=="Valve.Steam" mkdir "%~dp0..\New Steam" 2>nul
exit /b 0
