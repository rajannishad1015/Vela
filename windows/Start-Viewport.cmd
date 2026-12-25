@echo off
setlocal EnableExtensions DisableDelayedExpansion
pushd "%~dp0" || exit /b 1
title Vela 0.22.0 - Viewport
echo.
echo    V E L A     /     OpenGL 3.3 viewport
echo.
echo    1   Solstice - HDRI villa
echo    2   Orbit lamp
echo    3   Material board
echo    4   Original Terrace villa
echo    5   Veranda - editable cedar screen
echo    6   Twin Bore - native mesh modifiers
echo    7   Workshop - Loop Cut, Knife and snapping
echo    8   Latest editor save
echo    9   Cut Block - saved modeling example
echo    0   Dusk Key - UV islands and texture paint
echo    R   Reef - manual seams, UV editing and paint layers
echo    S   Kiko - Sculpt and dynamic topology
echo    L   Luma - multires sculpt and masks
echo    V   Voxel - remeshed vessel
echo    D   Reduced - decimated vessel
echo    T   Solis - original high-poly flacon
echo    B   Solis - baked low-poly flacon
echo    A   Atlas - pose and inverse kinematics
echo    W   Atlas - automatic skin weights
echo    M   Reach - animation timeline and graph editor
echo    J   Relay - Dope Sheet, layers and animated GLB
echo    N   Duet - NLA strips, poses and motion paths
echo    P   Cascade - rigid bodies, cloth and particles
choice /C 1234567890RSLVDTBAWMJNP /N /M "Choose a scene [0-9, R, S, L, V, D, T, B, A, W, M, J, N or P]  "
if errorlevel 255 goto done
if errorlevel 23 goto cascade
if errorlevel 22 goto duet
if errorlevel 21 goto relay
if errorlevel 20 goto motion
if errorlevel 19 goto weights
if errorlevel 18 goto armature
if errorlevel 17 goto baked
if errorlevel 16 goto originalhigh
if errorlevel 15 goto reduced
if errorlevel 14 goto voxel
if errorlevel 13 goto luma
if errorlevel 12 goto sculpt
if errorlevel 11 goto reef
if errorlevel 10 goto paint
if errorlevel 9 goto block
if errorlevel 8 goto latest
if errorlevel 7 goto workshop
if errorlevel 6 goto mesh
if errorlevel 5 goto veranda
if errorlevel 4 goto original
if errorlevel 3 goto board
if errorlevel 2 goto lamp
if errorlevel 1 goto villa
goto done
:cascade
set "scene=Cascade.vela"
goto view
:duet
set "scene=Duet.vela"
goto view
:relay
set "scene=Relay.vela"
goto view
:motion
set "scene=Reach.vela"
goto view
:armature
set "scene=Atlas.vela"
goto view
:weights
set "scene=AtlasAuto.vela"
goto view
:baked
set "scene=Solis.vela"
goto view
:originalhigh
set "scene=SolisHigh.vela"
goto view
:reduced
set "scene=Reduced.vela"
goto view
:voxel
set "scene=Voxel.vela"
goto view
:luma
set "scene=Luma.vela"
goto view
:sculpt
set "scene=Kiko.vela"
goto view
:reef
set "scene=Reef.vela"
goto view
:paint
set "scene=DuskKey.vela"
goto view
:block
set "scene=CutBlock.vela"
goto view
:latest
powershell.exe -NoProfile -Command "$ErrorActionPreference='Stop'; $folder=(Resolve-Path -LiteralPath '.\exports').Path; $save=Get-ChildItem -LiteralPath $folder -File -Filter 'VelaEdit-*.vela' | Where-Object { $_.Name -match '^VelaEdit-[0-9]+[.]vela$' } | Sort-Object Name -Descending | Select-Object -First 1; if (!$save) { Write-Host 'No editor saves yet. Use Ctrl+S in the viewport.'; exit 1 }; Write-Host $save.Name; & '.\vela-mcp.exe' --root $folder --view $save.Name; exit $LASTEXITCODE"
if errorlevel 1 pause
goto done
:workshop
set "scene=Workshop.vela"
goto view
:mesh
set "scene=TwinBore.vela"
goto view
:veranda
set "scene=Veranda.vela"
goto view
:board
set "scene=SurfaceBoard.vela"
goto view
:lamp
set "scene=Aster.vela"
goto view
:original
set "scene=Terrace.vela"
goto view
:villa
set "VELA_LIGHTING=1"
set "scene=Solstice.vela"
:view
".\vela-mcp.exe" --root "%CD%\exports" --view "%scene%"
if errorlevel 1 (
 echo Check the graphics driver, vela-view.exe, SDL2.dll and the exports folder.
 echo You can still use the core with Start-Vela.cmd.
 pause
)
:done
popd
endlocal
