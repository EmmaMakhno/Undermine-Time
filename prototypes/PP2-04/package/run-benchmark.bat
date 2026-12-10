@echo off
rem Runs the 60-second benchmark of the terrain view prototype (Undermine Time, PP2-04).
rem The result file terrain-view-bench-<date>.txt appears in this folder.
cd /d "%~dp0"
"%~dp0terrain-view.exe" -- --bench
echo.
echo The result file terrain-view-bench-*.txt is in this folder:
dir /b terrain-view-bench-*.txt
pause
