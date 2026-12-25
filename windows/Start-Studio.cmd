@echo off
setlocal EnableExtensions DisableDelayedExpansion
pushd "%~dp0" || exit /b 1
title Vela Studio - optional Blender worker
echo.
echo    VELA STUDIO    /    Blender 4.3 or newer
echo    Choose a new output in the exports folder.
echo.
echo    1    Solstice HDRI - editable Blender copy
echo    2    Solstice HDRI - PNG still
echo    3    Aster lamp     - editable Blender copy
echo    4    Aster lamp     - PNG still
echo    5    Material board - editable Blender copy
echo    6    Material board - PNG still
echo    7    Exit
echo.
choice /C 1234567 /N /M "Select [1-7]  "
if errorlevel 7 goto done
if errorlevel 6 goto board_png
if errorlevel 5 goto board_blend
if errorlevel 4 goto lamp_png
if errorlevel 3 goto lamp_blend
if errorlevel 2 goto villa_png
if errorlevel 1 goto villa_blend
goto done
:board_blend
set "VELA_LIGHTING=1"
set "task=SurfaceBoard.vela SurfaceBoard.blend daylight"
goto run
:board_png
set "VELA_LIGHTING=1"
set "task=SurfaceBoard.vela SurfaceBoard.png daylight"
goto run
:villa_blend
set "VELA_LIGHTING=1"
set "task=Solstice.vela Solstice.blend blue_hour"
goto run
:villa_png
set "VELA_LIGHTING=1"
set "task=Solstice.vela Solstice.png blue_hour"
goto run
:lamp_blend
set "task=Aster.vela Aster.blend product"
goto run
:lamp_png
set "task=Aster.vela Aster.png product"
:run
echo Starting the local Blender worker. Leave this window open until it finishes.
".\vela-mcp.exe" --root "%CD%\exports" --studio %task%
if errorlevel 1 goto error
echo Saved a new file in exports.
start "" explorer.exe "%CD%\exports"
goto done
:error
echo Check Blender 4.3 or newer, denoiser support and the output name.
echo Existing files are preserved. Choose a fresh name with the CLI or MCP for another copy.
pause
:done
popd
endlocal
