@echo off
setlocal EnableExtensions DisableDelayedExpansion
pushd "%~dp0" || exit /b 1
title Vela 0.22 - Native path tracing
echo.
echo    V E L A    /    FINAL RENDER
echo.
echo    A   Aurelia - fluted ceramic, glass and brass
echo    C   Cascade - baked simulation
echo    S   Most recent VelaEdit save with a camera
choice /C ACS /N /M "Scene [A/C/S]  "
if errorlevel 255 goto failed
if errorlevel 3 goto saved
if errorlevel 2 goto cascade
if errorlevel 1 goto aurelia
goto failed
:saved
set "scene="
for /f "delims=" %%i in ('dir /b /a-d /o-d "exports\VelaEdit-*.vela" 2^>nul ^| findstr /R /I /X "VelaEdit-[0-9][0-9]*\.vela"') do if not defined scene set "scene=%%i"
if not defined scene goto failed
goto device
:cascade
set "scene=CascadeBaked.vela"
goto device
:aurelia
set "scene=Aurelia.vela"
:device
echo.
echo    C   CPU - no GPU required
echo    A   Auto - try OpenGL 4.3 then CPU
choice /C CA /N /M "Device [C/A]  "
if errorlevel 255 goto failed
if not errorlevel 1 goto failed
if errorlevel 2 (set "device=auto") else (set "device=cpu")
echo.
echo    1   Draft     480 x 288    6 samples
echo    2   Standard  800 x 480   32 samples
echo    3   Fine     1120 x 672   96 samples
choice /C 123 /N /M "Quality [1/2/3]  "
if errorlevel 255 goto failed
if not errorlevel 1 goto failed
if errorlevel 3 (set "quality=1120 672 96 6") else if errorlevel 2 (set "quality=800 480 32 6") else (set "quality=480 288 6 4")
set "out=VelaRender-%RANDOM%-%RANDOM%.png"
echo Rendering %scene%. Fine can take several minutes on CPU.
".\vela-render.exe" exports "%scene%" "%out%" %device% %quality% clean first 68
if errorlevel 1 goto failed
echo Saved exports\%out%
start "" "exports\%out%"
popd
pause
exit /b 0
:failed
echo Render stopped. Check for a camera and a writable exports folder.
popd
pause
exit /b 1
