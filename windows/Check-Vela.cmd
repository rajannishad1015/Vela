@echo off
setlocal EnableExtensions DisableDelayedExpansion
pushd "%~dp0" || exit /b 1
echo Vela 0.22.0 - portable installation check
powershell.exe -NoProfile -NonInteractive -Command "$ErrorActionPreference='Stop'; $root=(Get-Location).Path; $count=0; foreach ($line in Get-Content -LiteralPath 'SHA256SUMS.txt') { if ($line -notmatch '^([0-9a-f]{64})  (.+)$') { throw 'Invalid manifest' }; $hash=$Matches[1]; $name=$Matches[2]; $p=[IO.Path]::GetFullPath((Join-Path $root $name)); if (!$p.StartsWith($root+'\',[StringComparison]::OrdinalIgnoreCase)) { throw 'Unexpected package path' }; if ((Get-FileHash -LiteralPath $p -Algorithm SHA256).Hash -ne $hash) { throw ('Checksum mismatch  '+$name) }; $count++ }; if ($count -lt 3) { throw 'Short manifest' }; Write-Host 'Verified files ' $count; Write-Host 'Available MiB ' ([Math]::Floor((Get-Location).Drive.Free/1MB))"
if errorlevel 1 goto failed
".\vela-mcp.exe" --root "%CD%\exports" --doctor
if errorlevel 1 goto failed
echo Core ready. Optional modules are listed above. Open Start-Viewport to test your driver.
popd
pause
exit /b 0
:failed
echo Check failed. Extract an unchanged copy to a new writable local NTFS folder.
popd
pause
exit /b 1
