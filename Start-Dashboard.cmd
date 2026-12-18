@echo off
cd /d "%~dp0"
start "RunbookDNA server" "%~dp0runbookdna.exe" serve
timeout /t 2 /nobreak >nul
start "" http://127.0.0.1:7878/
