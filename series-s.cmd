@echo off
set SANJAKE_STREAM_PRESSURE=1
set SANJAKE_PERF_OVERLAY=small
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0bin\launch.ps1" -SeriesS %*
pause
