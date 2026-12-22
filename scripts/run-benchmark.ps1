# Launcher benchmark harness: starts the game through bin\launch.ps1 with the selected
# preset (options.ini, launcher.ini, launcher-ui.ini), records or replays a benchmark in
# the layer (crates\sanjake-hle\src\modules\gameinput\bench.rs), closes the game when the
# benchmark ends, and runs scripts\benchmark-report.ps1 over the session's frame times,
# memory samples and engine result.
param(
    [Parameter(Mandatory = $true)][ValidateSet('record', 'replay')][string]$Mode,
    [string]$Tag = '',
    [int]$RecordSeconds = 0,
    [int]$Route = 0,
    [ValidateRange(1, 10)][int]$Runs = 1,
    [switch]$Warmup,
    [string]$Virage = '',
    [switch]$Visual,
    [string]$Console = '',
    [string]$Preset = '',
    [string]$RunDir = '',
    [string]$ReportFile = '',
    [int]$MaxSeconds = 0
)

$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent $PSScriptRoot
$bin = Join-Path $repoRoot 'bin'
$launcher = Join-Path $bin 'launch.ps1'
if (-not (Test-Path -LiteralPath $launcher)) { throw "bin\launch.ps1 nÃ£o encontrado em $repoRoot" }
$gameExe = Join-Path $bin 'sanjake.exe'

function Get-SanjakeGame {
    $wanted = [IO.Path]::GetFullPath($gameExe)
    Get-Process -Name 'sanjake' -ErrorAction SilentlyContinue | Where-Object {
        try { $_.Path -and ([IO.Path]::GetFullPath($_.Path) -ieq $wanted) } catch { $false }
    } | Select-Object -First 1
}
if (Get-SanjakeGame) { throw 'O SANJAKE jÃ¡ estÃ¡ em execuÃ§Ã£o. Feche o jogo antes do benchmark.' }

if (-not $Tag) { $Tag = 'bench-' + (Get-Date -Format 'yyyyMMdd-HHmmss') }
if (-not $RunDir) { $RunDir = Join-Path $repoRoot (Join-Path 'logs\benchmark' $Tag) }
New-Item -ItemType Directory -Force $RunDir | Out-Null
if (-not $ReportFile) { $ReportFile = Join-Path $RunDir 'report.json' }
if ($Virage) {
    if ($Mode -ne 'replay') { throw 'VIrage requires replay mode' }
    $params = @('run', $Virage, '--out', $RunDir, '--runs', $Runs)
    if ($Visual) { $params += '--visual' }
    if ($Warmup) { $params += '--warmup' }
    if ($Console) { $params += @('--console', $Console) }
    if ($Preset) { $params += @('--preset', $Preset) }
    & python -B (Join-Path $PSScriptRoot 'virage\suite.py') @params
    if ($LASTEXITCODE) { throw 'VIrage failed. See the run folder.' }
    return
}

if (-not $Console) {
    $consoleFile = Join-Path $repoRoot 'launcher.ini'
    if (Test-Path -LiteralPath $consoleFile) {
        $first = (Get-Content -LiteralPath $consoleFile -TotalCount 1).Trim().ToLowerInvariant()
        $Console = if ($first -eq 's') { 's' } else { 'x' }
    } else {
        $Console = 'x'
    }
}
$isSeriesS = $Console -match '^(s|series-s)$'

# Same data/cache folders as bin\launch.ps1 (launcher-ui.ini preferences, else LocalAppData).
$prefs = @{ data_dir = ''; cache_dir = '' }
$prefsFile = Join-Path $repoRoot 'launcher-ui.ini'
if (Test-Path -LiteralPath $prefsFile) {
    foreach ($line in Get-Content -LiteralPath $prefsFile) {
        $t = $line.Trim()
        if (-not $t -or $t.StartsWith(';') -or $t.StartsWith('#')) { continue }
        $k, $v = $t -split '=', 2 | ForEach-Object { $_.Trim() }
        $k = $k.ToLowerInvariant()
        if ($null -ne $v -and $prefs.ContainsKey($k)) { $prefs[$k] = $v }
    }
}
$dataDir = if ($prefs.data_dir) { $prefs.data_dir } else { Join-Path $env:LOCALAPPDATA 'sanjake\data' }
$cacheDir = if ($prefs.cache_dir) { $prefs.cache_dir } else { Join-Path $env:LOCALAPPDATA 'sanjake\cache' }

function Get-RouteSeconds([string]$path) {
    if (-not $path -or -not (Test-Path -LiteralPath $path)) { return $null }
    try {
        foreach ($line in (Get-Content -LiteralPath $path -Tail 5 -ErrorAction Stop)) {
            $m = [regex]::Match($line, '^end\s+(\d+)\s*$')
            if ($m.Success) { return ([double]$m.Groups[1].Value) / 1000000.0 }
        }
    } catch {}
    return $null
}

function Find-RouteFile([int]$n) {
    if ($n -eq 1 -and $env:SANJAKE_BENCH_TRACK) { return $env:SANJAKE_BENCH_TRACK }
    foreach ($folder in @((Join-Path $dataDir 'benchmark'), (Join-Path $bin 'benchmark'))) {
        $candidate = Join-Path $folder ("route-$n.txt")
        if (Test-Path -LiteralPath $candidate) { return $candidate }
    }
    return $null
}

function Get-LastRouteNumber {
    $max = 0
    foreach ($folder in @((Join-Path $dataDir 'benchmark'), (Join-Path $bin 'benchmark'))) {
        if (-not (Test-Path -LiteralPath $folder)) { continue }
        foreach ($file in Get-ChildItem -LiteralPath $folder -Filter 'route-*.txt' -ErrorAction SilentlyContinue) {
            $m = [regex]::Match($file.Name, '^route-(\d+)\.txt$', [System.Text.RegularExpressions.RegexOptions]::IgnoreCase)
            if ($m.Success) { $n = [int]$m.Groups[1].Value; if ($n -gt $max) { $max = $n } }
        }
    }
    return $max
}

$routeBefore = Get-LastRouteNumber
$routeFile = $null
if ($Mode -eq 'replay') {
    if ($Route -lt 1) { throw 'Rota de benchmark invÃ¡lida.' }
    $routeFile = Find-RouteFile $Route
    if (-not $routeFile) { throw "Rota $Route nÃ£o encontrada em benchmark\." }
}

if ($Runs -gt 1 -or $Warmup) {
    if ($Mode -ne 'replay') { throw 'Runs and Warmup require replay mode.' }
    . (Join-Path $PSScriptRoot 'benchmark-series.ps1')
    Invoke-BenchmarkSeries -Runner $PSCommandPath
    return
}
$started = [DateTime]::UtcNow
$startedUtc = $started.ToString('yyyy-MM-dd HH:mm:ss')
$frameTimes = Join-Path $RunDir 'frame-times.csv'
if (Test-Path -LiteralPath $frameTimes) { Remove-Item -LiteralPath $frameTimes -Force -ErrorAction SilentlyContinue }

$routeSeconds = Get-RouteSeconds $routeFile
if ($MaxSeconds -le 0) {
    if ($Mode -eq 'record') {
        if ($RecordSeconds -gt 0) { $MaxSeconds = $RecordSeconds + 300 } else { $MaxSeconds = 0 }
    } else {
        $MaxSeconds = if ($routeSeconds) { [int][math]::Ceiling($routeSeconds) + 300 } else { 360 }
    }
}

# Memory/CPU/GPU sampler: ends by itself when sanjake.exe exits.
$samplerOut = Join-Path $RunDir 'sampler.log'
$samplerErr = Join-Path $RunDir 'sampler.log.err'
$samplerProc = $null
$sampler = Join-Path $repoRoot 'profile_sampler.ps1'
if (Test-Path -LiteralPath $sampler) {
    $samplerArgs = @(
        '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "`"$sampler`"",
        '-Out', "`"$RunDir`"", '-Exe', "`"$gameExe`"", '-Every', '2', '-MapEvery', '999999', '-WaitStart', '180'
    )
    try {
        $samplerProc = Start-Process -FilePath 'powershell.exe' -ArgumentList $samplerArgs -WorkingDirectory $repoRoot `
            -WindowStyle Hidden -PassThru -RedirectStandardOutput $samplerOut -RedirectStandardError $samplerErr
    } catch { $samplerProc = $null }
}

# The game itself: launch.ps1 owns the option/env translation and waits for the game to exit.
$launchOut = Join-Path $RunDir 'launch.log'
$launchErr = Join-Path $RunDir 'launch.log.err'
# Never read a previous session's BENCH_RESULT while the launcher is starting.
$gameLog = Join-Path $RunDir ("play-" + [guid]::NewGuid().ToString('N') + ".log")
$gameErr = "$gameLog.err"
Remove-Item -LiteralPath $launchOut, $launchErr -Force -ErrorAction SilentlyContinue
$launchArgs = @(
    '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "`"$launcher`"",
    '-BenchMode', $Mode, '-BenchSeconds', "$RecordSeconds", '-BenchRoute', "$Route",
    '-BenchLog', "`"$gameLog`"", '-FrameTimes', "`"$frameTimes`""
)
if ($isSeriesS) { $launchArgs += '-SeriesS' }
$launchProc = Start-Process -FilePath 'powershell.exe' -ArgumentList $launchArgs -WorkingDirectory $repoRoot `
    -WindowStyle Hidden -PassThru -RedirectStandardOutput $launchOut -RedirectStandardError $launchErr

Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class SanjakeBenchInput {
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hWnd, int nCmdShow);
    [DllImport("user32.dll")] public static extern bool BringWindowToTop(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern IntPtr SetFocus(IntPtr hWnd);
    [DllImport("kernel32.dll")] public static extern uint GetCurrentThreadId();
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint pid);
    [DllImport("user32.dll")] public static extern bool AttachThreadInput(uint attach, uint attachTo, bool doAttach);
    [DllImport("user32.dll")] public static extern void keybd_event(byte bVk, byte bScan, uint dwFlags, UIntPtr dwExtraInfo);
    public static bool PressEnter(IntPtr hwnd) {
        if (hwnd == IntPtr.Zero) return false;
        uint pid;
        uint fgThread = GetCurrentThreadId();
        IntPtr fg = GetForegroundWindow();
        if (fg != IntPtr.Zero) fgThread = GetWindowThreadProcessId(fg, out pid);
        uint self = GetCurrentThreadId();
        AttachThreadInput(self, fgThread, true);
        ShowWindow(hwnd, 9);
        BringWindowToTop(hwnd);
        SetForegroundWindow(hwnd);
        SetFocus(hwnd);
        AttachThreadInput(self, fgThread, false);
        if (GetForegroundWindow() != hwnd) {
            keybd_event(0x12, 0, 0, UIntPtr.Zero);
            keybd_event(0x12, 0, 2, UIntPtr.Zero);
            ShowWindow(hwnd, 9);
            SetForegroundWindow(hwnd);
        }
        if (GetForegroundWindow() != hwnd) return false;
        keybd_event(0x0D, 0x1C, 0, UIntPtr.Zero);
        System.Threading.Thread.Sleep(140);
        keybd_event(0x0D, 0x1C, 2, UIntPtr.Zero);
        return true;
    }
}
"@

function Read-SharedText([string]$path) {
    if (-not (Test-Path -LiteralPath $path)) { return '' }
    try {
        $fs = [IO.File]::Open($path, [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::ReadWrite)
        $sr = New-Object IO.StreamReader($fs)
        $txt = $sr.ReadToEnd()
        $sr.Close(); $fs.Close()
        return $txt
    } catch { return '' }
}

$ansi = [regex]'\x1b\[[0-9;]*m'
$reason = ''
$inputReadyAt = $null
$pipelineHoldAt = $null
$pipelineSeconds = 0
$enterSent = $false
$benchStarted = $false
$sawResult = $false

while ($true) {
    $now = [DateTime]::UtcNow
    $elapsed = ($now - $started).TotalSeconds

    $content = $ansi.Replace((Read-SharedText $gameLog) + "`n" + (Read-SharedText $gameErr), '')
    if ($content) {
        if ($content -match 'host GPU failure|device removed|0x887A0005|0x887A0006') {
            $reason = 'GPU_FAILURE'
            break
        }
        # Compilation time does not consume the route timeout or trigger Enter.
        if (-not $inputReadyAt) {
            if (-not $pipelineHoldAt -and $content -match 'pipelines: the title is held') {
                $pipelineHoldAt = $now
            }
            if ($content -match 'pipelines: (?:those drawn and dispatched before are made, the title gets its input|every queued one is made, the title gets its input|the rest is made)' -or $benchStarted) {
                $inputReadyAt = $now
                if ($pipelineHoldAt) { $pipelineSeconds = ($now - $pipelineHoldAt).TotalSeconds }
            }
        }
        if (-not $benchStarted -and ($content -match 'benchmark: (a recording started by itself|recording a route|a run started by itself|a run starts)')) {
            $benchStarted = $true
            if ($env:SANJAKE_VIRAGE_VIDEO) {
                $window = (Get-SanjakeGame).MainWindowHandle
                if ($window -and $window -ne [IntPtr]::Zero) {
                    [IO.File]::WriteAllText((Join-Path $RunDir 'window.txt'), $window.ToInt64().ToString())
                }
            }
        }
        if ($Mode -eq 'record') {
            if ($content -match 'benchmark: route recorded') {
                $reason = 'RECORDED'
                $sawResult = $true
                break
            }
            if ($content -match 'benchmark: SANJAKE_BENCH_AUTO_RECORD, but no recording can start') { $reason = 'NO_START'; break }
            if ($content -match 'benchmark: the recording was too short') { $reason = 'TOO_SHORT'; break }
            if ($content -match 'benchmark: the route could not be written') { $reason = 'NOT_WRITTEN'; break }
        } else {
            if ($content -match 'BENCH_RESULT mode=run') {
                $reason = 'RUN_OK'
                $sawResult = $true
                break
            }
            if ($content -match 'benchmark: the run presented too few frames') { $reason = 'NO_FRAMES'; break }
            if ($content -match 'benchmark: no scripted camera could be made|benchmark: the title does not show the scripted camera') {
                $reason = 'NO_CAMERA'
                break
            }
            if ($content -match 'benchmark: (SANJAKE_BENCH_RUNS, but no run can start|no run)') { $reason = 'NO_RUN'; break }
            if ($content -match "benchmark: the route's clock stopped") { $reason = 'CLOCK_STALLED'; break }
        }
        if ($content -match 'benchmark: stopped') { $reason = 'STOPPED'; break }
        if (-not $benchStarted -and -not $enterSent -and $inputReadyAt -and (($now - $inputReadyAt).TotalSeconds -ge 12.0)) {
            $gp = Get-SanjakeGame
            if ($gp -and $gp.MainWindowHandle -ne [IntPtr]::Zero) {
                $enterSent = [SanjakeBenchInput]::PressEnter($gp.MainWindowHandle)
                if ($enterSent) { Write-Host "Benchmark: Enter sent once at $elapsed s" }
            }
        }
    }

    if ($launchProc.HasExited) {
        if ($reason) { break }
        # Give the log a last read after launch.ps1 merged stdout/stderr.
        $content = $ansi.Replace((Read-SharedText $gameLog) + "`n" + (Read-SharedText $gameErr), '')
        if ($Mode -eq 'record' -and $content -match 'benchmark: route recorded') { $reason = 'RECORDED' }
        elseif ($Mode -eq 'replay' -and $content -match 'BENCH_RESULT mode=run') { $reason = 'RUN_OK' }
        elseif ($content -match 'benchmark: the recording was too short') { $reason = 'TOO_SHORT' }
        elseif ($content -match "benchmark: the route's clock stopped") { $reason = 'CLOCK_STALLED' }
        elseif ($content -match 'benchmark: stopped') { $reason = 'STOPPED' }
        elseif ($Mode -eq 'record') { $reason = if ($content -match 'benchmark: (a recording started|recording a route)') { 'GAME_EXITED' } else { 'NO_START' } }
        else { $reason = 'EXITED' }
        break
    }
    if ($MaxSeconds -gt 0 -and (-not $pipelineHoldAt -or $inputReadyAt) -and ($elapsed - $pipelineSeconds) -ge $MaxSeconds) { $reason = 'TIMEOUT'; break }
    Start-Sleep -Milliseconds 500
}

if ($sawResult) { Start-Sleep -Milliseconds 500 }

function Close-SanjakeGame {
    $gp = Get-SanjakeGame
    if ($gp) {
        $asked = $false
        try { $asked = $gp.CloseMainWindow() } catch {}
        if (-not $asked) {
            try { & taskkill.exe /PID $gp.Id | Out-Null } catch {}
        }
        $deadline = (Get-Date).AddSeconds(8)
        while ((Get-Date) -lt $deadline) {
            Start-Sleep -Milliseconds 250
            try { $gp.Refresh() } catch { break }
            if ($gp.HasExited) { break }
        }
        try { $gp.Refresh() } catch {}
        if (-not $gp.HasExited) {
            try { Stop-Process -Id $gp.Id -Force -ErrorAction SilentlyContinue } catch {}
        }
    }
    if ($launchProc -and -not $launchProc.HasExited) {
        try { [void]$launchProc.WaitForExit(12000) } catch {}
        if (-not $launchProc.HasExited) {
            try { Stop-Process -Id $launchProc.Id -Force -ErrorAction SilentlyContinue } catch {}
        }
    }
}
Close-SanjakeGame

# Ao sair normalmente, o jogo grava a rota em finish_on_exit mesmo sem a linha de log.
if ($Mode -eq 'record' -and $reason -in @('GAME_EXITED', 'NO_START', 'EXITED')) {
    $nextRoute = Join-Path (Join-Path $dataDir 'benchmark') ("route-$($routeBefore + 1).txt")
    if (Test-Path -LiteralPath $nextRoute) { $reason = 'RECORDED' }
}

if ($samplerProc) {
    try { [void]$samplerProc.WaitForExit(15000) } catch {}
    if (-not $samplerProc.HasExited) {
        try { Stop-Process -Id $samplerProc.Id -Force -ErrorAction SilentlyContinue } catch {}
    }
}

$finished = [DateTime]::UtcNow
$finishedUtc = $finished.ToString('yyyy-MM-dd HH:mm:ss')
$gameLogCopy = Join-Path $RunDir 'game.log'
if (Test-Path -LiteralPath $gameLog) {
    Move-Item -LiteralPath $gameLog -Destination $gameLogCopy -Force
} else {
    Set-Content -LiteralPath $gameLogCopy -Value '' -Encoding UTF8
}

$reportScript = Join-Path $PSScriptRoot 'benchmark-report.ps1'
$reportArgs = @{
    RunDir = $RunDir
    ReportFile = $ReportFile
    Mode = $Mode
    LogFile = $gameLogCopy
    Route = $Route
    RouteBefore = $routeBefore
    RecordSeconds = $RecordSeconds
    Preset = $Preset
    Reason = $reason
    DataDir = $dataDir
    BinDir = $bin
    Console = $(if ($isSeriesS) { 'Xbox Series S' } else { 'Xbox Series X' })
    Tag = $Tag
    FrameTimes = $frameTimes
    StartedUtc = $startedUtc
    FinishedUtc = $finishedUtc
}
try {
    & $reportScript @reportArgs
    if (-not (Test-Path -LiteralPath $ReportFile)) {
        throw "O relatÃ³rio nÃ£o foi gerado em $ReportFile"
    }
    Write-Host "Benchmark $Mode terminou ($reason). RelatÃ³rio: $ReportFile"
} catch {
    $err = $_.Exception.Message
    Write-Host "Benchmark $Mode falhou ao gerar o relatÃ³rio: $err"
    $minimal = [ordered]@{
        mode = $Mode; tag = $Tag; route = $Route; preset = $Preset; console = $(if ($isSeriesS) { 'Xbox Series S' } else { 'Xbox Series X' })
        startedUtc = $startedUtc; finishedUtc = $finishedUtc; reason = $reason
        error = $err; logFile = $gameLogCopy
    }
    $json = $minimal | ConvertTo-Json -Depth 4
    [IO.File]::WriteAllText($ReportFile, $json, (New-Object System.Text.UTF8Encoding($false)))
}
