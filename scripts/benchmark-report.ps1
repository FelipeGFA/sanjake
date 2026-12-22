# Final benchmark report: reads the session's frame-times CSV, memory samples, GPU samples
# and the engine's BENCH_RESULT line (or falls back to frame-times), and writes report.json
# and report.txt. Called by scripts\run-benchmark.ps1 when the game exits; can also be run
# on its own over a finished run folder.
param(
    [Parameter(Mandatory = $true)][string]$RunDir,
    [string]$ReportFile = '',
    [ValidateSet('record', 'replay')][string]$Mode = 'record',
    [string]$LogFile = '',
    [int]$Route = 0,
    [int]$RouteBefore = 0,
    [int]$RecordSeconds = 0,
    [string]$Preset = '',
    [string]$Reason = '',
    [string]$DataDir = '',
    [string]$BinDir = '',
    [string]$Console = '',
    [string]$Tag = '',
    [string]$FrameTimes = '',
    [string]$StartedUtc = '',
    [string]$FinishedUtc = ''
)

$ErrorActionPreference = 'Stop'
$utf8NoBom = New-Object System.Text.UTF8Encoding($false)
if (-not $RunDir) { $RunDir = Split-Path -Parent $ReportFile }
if (-not $ReportFile) { $ReportFile = Join-Path $RunDir 'report.json' }
if (-not $FrameTimes) { $FrameTimes = Join-Path $RunDir 'frame-times.csv' }
if (-not $LogFile) { $LogFile = Join-Path $RunDir 'game.log' }
$repoRoot = Split-Path -Parent $PSScriptRoot
if (-not $BinDir) { $BinDir = Join-Path $repoRoot 'bin' }
if (-not $DataDir) {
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
    $DataDir = if ($prefs.data_dir) { $prefs.data_dir } else { Join-Path $env:LOCALAPPDATA 'sanjake\data' }
}

function To-Double([string]$s) {
    $v = 0.0
    if ([double]::TryParse($s.Trim(), [Globalization.NumberStyles]::Float, [Globalization.CultureInfo]::InvariantCulture, [ref]$v)) { return $v }
    return $null
}
function Round2($v) {
    if ($null -eq $v) { return $null }
    return [math]::Round([double]$v, 2)
}
function Find-RouteFile([int]$n) {
    if ($n -eq 1 -and $env:SANJAKE_BENCH_TRACK) { return $env:SANJAKE_BENCH_TRACK }
    if ($n -lt 1) { return $null }
    foreach ($folder in @((Join-Path $DataDir 'benchmark'), (Join-Path $BinDir 'benchmark'))) {
        $candidate = Join-Path $folder ("route-$n.txt")
        if (Test-Path -LiteralPath $candidate) { return $candidate }
    }
    return $null
}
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

$logText = ''
if (Test-Path -LiteralPath $LogFile) {
    try { $logText = ([regex]'\x1b\[[0-9;]*m').Replace([IO.File]::ReadAllText($LogFile), '') } catch { $logText = '' }
}

# Route saved / replayed.
$resultRoute = 0
$routeFile = $null
if ($Mode -eq 'replay') {
    $resultRoute = $Route
    $routeFile = Find-RouteFile $Route
} else {
    $next = $RouteBefore + 1
    $candidate = Find-RouteFile $next
    if ($candidate -and (Test-Path -LiteralPath $candidate)) {
        $resultRoute = $next
        $routeFile = $candidate
    } elseif ($logText -match 'benchmark: route recorded') {
        # Fallback if the pre-launch count was off: newest route file in the data folder.
        $folder = Join-Path $DataDir 'benchmark'
        if (Test-Path -LiteralPath $folder) {
            $newest = Get-ChildItem -LiteralPath $folder -Filter 'route-*.txt' -ErrorAction SilentlyContinue |
                Sort-Object LastWriteTime -Descending | Select-Object -First 1
            if ($newest) {
                $routeFile = $newest.FullName
                $m = [regex]::Match($newest.Name, '^route-(\d+)\.txt$', [System.Text.RegularExpressions.RegexOptions]::IgnoreCase)
                if ($m.Success) { $resultRoute = [int]$m.Groups[1].Value }
            }
        }
    }
}
$routeSeconds = Get-RouteSeconds $routeFile
$routeSaved = [bool]($routeFile -and (Test-Path -LiteralPath $routeFile))

# Engine result: one BENCH_RESULT line from bench.rs (precise gameplay phase).
$metrics = $null
$metricsSource = 'none'
$m = [regex]::Matches($logText, 'BENCH_RESULT mode=(\w+) route=(\d+) seconds=([\d.]+) frames=(\d+) average=([\d.]+) low1=([\d.]+) low01=([\d.]+) least=([\d.]+) most=([\d.]+) median_ms=([\d.]+) p99_ms=([\d.]+)(?: p95_ms=([\d.]+) over33=(\d+) over50=(\d+) over100=(\d+))?')
if ($m.Count -gt 0) {
    $g = $m[$m.Count - 1].Groups
    $least = [double]$g[8].Value
    $metrics = [ordered]@{
        seconds = [double]$g[3].Value
        frames = [int]$g[4].Value
        average = [double]$g[5].Value
        low1 = [double]$g[6].Value
        low01 = [double]$g[7].Value
        least = $least
        most = [double]$g[9].Value
        medianMs = [double]$g[10].Value
        p99Ms = [double]$g[11].Value
        p95Ms = $(if ($g[12].Success) { [double]$g[12].Value })
        over33 = $(if ($g[13].Success) { [int]$g[13].Value })
        over50 = $(if ($g[14].Success) { [int]$g[14].Value })
        over100 = $(if ($g[15].Success) { [int]$g[15].Value })
        worstMs = $(if ($least -gt 0) { 1000.0 / $least } else { $null })
    }
    $metricsSource = 'engine'
}

# Fallback: calculate the frame metrics from RUST_FRAME_TIMES.
function Read-FrameTimes([string]$path, [double]$windowSeconds) {
    if (-not (Test-Path -LiteralPath $path)) { return $null }
    $secs = New-Object 'System.Collections.Generic.List[double]'
    $vals = New-Object 'System.Collections.Generic.List[double]'
    $first = $true
    foreach ($line in Get-Content -LiteralPath $path -ErrorAction SilentlyContinue) {
        if ($first) { $first = $false; if ($line -match '^\s*seconds\s*,') { continue } }
        if (-not $line) { continue }
        $p = $line -split ','
        if ($p.Count -ne 2) { continue }
        $s = To-Double $p[0]
        $v = To-Double $p[1]
        if ($null -ne $s -and $null -ne $v -and $v -gt 0) { $secs.Add($s); $vals.Add($v) }
    }
    if ($vals.Count -lt 2) { return $null }
    $lastSec = $secs[$secs.Count - 1]
    if ($windowSeconds -gt 0) {
        $keep = New-Object 'System.Collections.Generic.List[double]'
        for ($i = 0; $i -lt $vals.Count; $i++) {
            if ($secs[$i] -ge ($lastSec - $windowSeconds - 0.5)) { $keep.Add($vals[$i]) }
        }
        if ($keep.Count -ge 2) { $vals = $keep }
    }
    $count = $vals.Count
    $sum = 0.0
    foreach ($v in $vals) { $sum += $v }
    if ($sum -le 0) { return $null }
    $sorted = New-Object 'System.Collections.Generic.List[double]'
    $sorted.AddRange($vals)
    $sorted.Sort()
    function Low-Fps($sorted, [double]$share) {
        $n = [math]::Max(1, [int][math]::Ceiling($sorted.Count * $share))
        $s = 0.0
        for ($i = $sorted.Count - $n; $i -lt $sorted.Count; $i++) { $s += $sorted[$i] }
        return 1000.0 / ($s / $n)
    }
    $mid = [int][math]::Floor($count / 2)
    $median = if ($count % 2 -eq 1) { $sorted[$mid] } else { ($sorted[$mid - 1] + $sorted[$mid]) / 2.0 }
    $p99Index = [math]::Max(0, $count - 1 - [int][math]::Floor(($count - 1) * 0.01))
    $worst = $sorted[$count - 1]
    $least = 1000.0 / $worst
    return [ordered]@{
        seconds = $sum / 1000.0
        frames = $count
        average = $count * 1000.0 / $sum
        low1 = Low-Fps $sorted 0.01
        low01 = Low-Fps $sorted 0.001
        least = $least
        most = 1000.0 / $sorted[0]
        medianMs = $median
        p99Ms = $sorted[$p99Index]
        p95Ms = $sorted[$count - 1 - [int][math]::Floor(($count - 1) * 0.05)]
        over33 = @($sorted.Where({ $_ -gt 33.33 })).Count
        over50 = @($sorted.Where({ $_ -gt 50 })).Count
        over100 = @($sorted.Where({ $_ -gt 100 })).Count
        worstMs = $worst
    }
}

$blocked = $Reason -in @('STOPPED', 'EXITED', 'CLOCK_STALLED', 'TIMEOUT', 'GPU_FAILURE')
if ($blocked) {
    $metrics = $null
    $metricsSource = 'none'
} elseif ($null -eq $metrics -and $Mode -ne 'replay') {
    $window = if ($routeSeconds) { $routeSeconds } elseif ($Mode -eq 'record' -and $RecordSeconds -gt 0) { $RecordSeconds } else { 0 }
    $fallback = Read-FrameTimes $FrameTimes $window
    if ($null -ne $fallback) { $metrics = $fallback; $metricsSource = 'frame-times' }
}

# Memory samples from profile_sampler.ps1: private, working set, GPU dedicated/shared, threads.
function Read-Memory([string]$path) {
    if (-not (Test-Path -LiteralPath $path)) { return $null }
    $n = 0
    $sumPrivate = 0.0; $sumWorking = 0.0; $sumDed = 0.0; $sumShared = 0.0
    $peakPrivate = 0.0; $peakWorking = 0.0; $peakDed = 0.0; $peakShared = 0.0
    $peakThreads = 0
    $first = $true
    foreach ($line in Get-Content -LiteralPath $path -ErrorAction SilentlyContinue) {
        if ($first) { $first = $false; if ($line -match '^\s*seconds\s*,') { continue } }
        $p = $line -split ','
        if ($p.Count -ne 6) { continue }
        $priv = To-Double $p[1]; $work = To-Double $p[2]
        $threads = To-Double $p[3]; $ded = To-Double $p[4]; $shared = To-Double $p[5]
        if ($null -eq $priv -or $null -eq $work -or $null -eq $ded -or $null -eq $shared) { continue }
        $n++
        $sumPrivate += $priv; $sumWorking += $work; $sumDed += $ded; $sumShared += $shared
        if ($priv -gt $peakPrivate) { $peakPrivate = $priv }
        if ($work -gt $peakWorking) { $peakWorking = $work }
        if ($ded -gt $peakDed) { $peakDed = $ded }
        if ($shared -gt $peakShared) { $peakShared = $shared }
        if ($null -ne $threads -and [int]$threads -gt $peakThreads) { $peakThreads = [int]$threads }
    }
    if ($n -eq 0) { return $null }
    return [ordered]@{
        samples = $n
        privateAvgGb = Round2 ($sumPrivate / $n); privatePeakGb = Round2 $peakPrivate
        workingAvgGb = Round2 ($sumWorking / $n); workingPeakGb = Round2 $peakWorking
        gpuDedicatedAvgGb = Round2 ($sumDed / $n); gpuDedicatedPeakGb = Round2 $peakDed
        gpuSharedAvgGb = Round2 ($sumShared / $n); gpuSharedPeakGb = Round2 $peakShared
        threadsPeak = $peakThreads
    }
}

# GPU engine use from profile_sampler.ps1's gpu.csv (sum of engines per sample).
function Read-Gpu([string]$path) {
    if (-not (Test-Path -LiteralPath $path)) { return $null }
    $bySecond = @{}
    $first = $true
    foreach ($line in Get-Content -LiteralPath $path -ErrorAction SilentlyContinue) {
        if ($first) { $first = $false; if ($line -match '^\s*seconds\s*,') { continue } }
        $p = $line -split ','
        if ($p.Count -ne 5) { continue }
        $v = To-Double $p[3]
        if ($null -eq $v) { continue }
        $key = $p[0]
        if (-not $bySecond.ContainsKey($key)) { $bySecond[$key] = 0.0 }
        $bySecond[$key] += $v
    }
    if ($bySecond.Count -eq 0) { return $null }
    $total = 0.0; $peak = 0.0
    foreach ($v in $bySecond.Values) {
        $total += $v
        if ($v -gt $peak) { $peak = $v }
    }
    return [ordered]@{
        samples = $bySecond.Count
        avgPct = Round2 ($total / $bySecond.Count)
        peakPct = Round2 $peak
    }
}

$memory = Read-Memory (Join-Path $RunDir 'memory.csv')
$gpu = Read-Gpu (Join-Path $RunDir 'gpu.csv')

$report = [ordered]@{
    mode = $Mode
    tag = $Tag
    route = $resultRoute
    routeFile = $routeFile
    routeSeconds = $(if ($null -ne $routeSeconds) { Round2 $routeSeconds } else { $null })
    routeSaved = [bool]$routeSaved
    console = $Console
    preset = $Preset
    startedUtc = $StartedUtc
    finishedUtc = $FinishedUtc
    reason = $Reason
    metricsSource = $metricsSource
    p95Ms = $metrics.p95Ms
    over33 = $metrics.over33
    over50 = $metrics.over50
    over100 = $metrics.over100
    durationSeconds = $(if ($metrics) { Round2 $metrics.seconds } else { $null })
    frames = $(if ($metrics) { $metrics.frames } else { $null })
    averageFps = $(if ($metrics) { Round2 $metrics.average } else { $null })
    low1Fps = $(if ($metrics) { Round2 $metrics.low1 } else { $null })
    low01Fps = $(if ($metrics) { Round2 $metrics.low01 } else { $null })
    leastFps = $(if ($metrics) { Round2 $metrics.least } else { $null })
    mostFps = $(if ($metrics) { Round2 $metrics.most } else { $null })
    medianMs = $(if ($metrics) { Round2 $metrics.medianMs } else { $null })
    p99Ms = $(if ($metrics) { Round2 $metrics.p99Ms } else { $null })
    worstMs = $(if ($metrics) { Round2 $metrics.worstMs } else { $null })
    memory = $memory
    gpu = $gpu
    logFile = $LogFile
    frameTimesFile = $FrameTimes
}

$json = $report | ConvertTo-Json -Depth 6
[IO.File]::WriteAllText($ReportFile, $json, $utf8NoBom)

$lines = New-Object System.Collections.Generic.List[string]
$lines.Add("SANJAKE benchmark - $Mode - $Reason")
$lines.Add("inicio: $StartedUtc UTC  fim: $FinishedUtc UTC")
if ($Console) { $lines.Add("console: $Console") }
if ($Preset) { $lines.Add("preset: $Preset") }
if ($resultRoute -gt 0) {
    $lines.Add("rota: $resultRoute ($(if ($routeSaved) { 'salva' } else { 'nao salva' }))$(if ($null -ne $routeSeconds) { ", $([math]::Round($routeSeconds, 1)) s" } else { '' })")
} else {
    $lines.Add('rota: nenhuma')
}
if ($metrics) {
    $lines.Add(("frames: {0} em {1} s - media {2} fps, 1% low {3}, 0,1% low {4}, pior {5} ms ({6} fps), p99 {7} ms, mediana {8} ms" -f `
        $report.frames, $report.durationSeconds, $report.averageFps, $report.low1Fps, $report.low01Fps, $report.worstMs, $report.leastFps, $report.p99Ms, $report.medianMs))
} else {
    $lines.Add('frames: sem dados suficientes')
}
if ($memory) {
    $lines.Add(("memoria: privada {0} GB (pico {1}), working set {2} GB (pico {3}), VRAM {4} GB (pico {5}), GPU compartilhada {6} GB (pico {7}), threads pico {8}" -f `
        $memory.privateAvgGb, $memory.privatePeakGb, $memory.workingAvgGb, $memory.workingPeakGb, $memory.gpuDedicatedAvgGb, $memory.gpuDedicatedPeakGb, $memory.gpuSharedAvgGb, $memory.gpuSharedPeakGb, $memory.threadsPeak))
} else {
    $lines.Add('memoria: sem amostras')
}
if ($gpu) {
    $lines.Add(("gpu: uso medio {0}% (pico {1}%) em {2} amostras" -f $gpu.avgPct, $gpu.peakPct, $gpu.samples))
}
$lines.Add("log: $LogFile")
[IO.File]::WriteAllLines((Join-Path $RunDir 'report.txt'), [string[]]$lines, $utf8NoBom)
Write-Output ("Benchmark: {0} fps em media, 1% low {1}, 0,1% low {2} ({3} quadros) - {4}" -f `
    $report.averageFps, $report.low1Fps, $report.low01Fps, $report.frames, $ReportFile)
