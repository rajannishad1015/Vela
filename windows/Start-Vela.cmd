@echo off
setlocal EnableExtensions DisableDelayedExpansion
pushd "%~dp0" || exit /b 1
title Vela MCP - local 3D tools
echo.
echo   VELA   /   0.22.0   /   Windows x64
echo.
if not exist "vela-mcp.exe" goto missing
".\vela-mcp.exe" --version
if errorlevel 1 goto failed
if not exist "exports\" mkdir "exports"
if not exist "exports\" goto failed
echo.
echo   1    Create the sample GLB
echo   2    Connect to Codex CLI for the current user
echo   3    Open exports
echo   4    Exit
echo.
choice /C 1234 /N /M "Select 1-4  "
if errorlevel 4 goto finish
if errorlevel 3 goto folder
if errorlevel 2 goto connect
if errorlevel 1 goto sample
goto finish
:sample
if exist "exports\Vela-Pavilion.glb" goto exists
".\vela-mcp.exe" --root "%CD%\exports" --demo
if errorlevel 1 goto failed
echo Created exports\Vela-Pavilion.glb.
goto folder
:exists
echo The demo file already exists. Keeping it unchanged.
:folder
start "" explorer.exe "%CD%\exports"
goto finish
:connect
".\vela-mcp.exe" --root "%CD%\exports" --doctor
if errorlevel 1 goto failed
where codex >nul 2>nul
if errorlevel 1 goto nocodex
echo.
echo This registers the local Vela server as vela17 in your Codex configuration.
echo Executable  "%CD%\vela-mcp.exe"
echo Output      "%CD%\exports"
echo Keep the extracted folder in this location.
choice /C YN /N /M "Register Vela now? [Y/N] "
if errorlevel 2 goto finish
powershell.exe -NoProfile -Command "$ErrorActionPreference='Stop'; $bin=(Resolve-Path -LiteralPath '.\vela-mcp.exe').Path; $dir=(Resolve-Path -LiteralPath '.\exports').Path; $app=(Get-Command codex -CommandType Application -ErrorAction Stop | Select-Object -First 1).Source; $list= & $app mcp list --json; if ($LASTEXITCODE -ne 0) { exit 1 }; $servers=ConvertFrom-Json -InputObject ($list -join [Environment]::NewLine); if ($servers.name -contains 'vela17') { Write-Host 'A vela17 entry already exists. Kept it unchanged.'; exit 2 }; & $app mcp add vela17 -- $bin --root $dir; if ($LASTEXITCODE -ne 0) { exit 1 }; & $app mcp get vela17; exit $LASTEXITCODE"
if errorlevel 2 goto wait
if errorlevel 1 goto failed
echo Restart Codex and ask it to call vela_status.
goto wait
:nocodex
echo Codex CLI is missing from PATH. See README.md for manual setup.
goto wait
:missing
echo Extract all files before starting Vela.
goto wait
:failed
echo Vela could not finish. Check the message above and README.md.
:wait
pause
:finish
popd
endlocal
