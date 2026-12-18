# Non-destructive profiler launcher for RX 6650 XT (8 GB VRAM) + Ryzen 5 5600 (6C/12T) + 16 GB RAM.
# Mirrors bin\launch.ps1 -SeriesS while enabling SANJAKE_CARD_TIMES=1 (per-pass GPU timing + framewaits)
# and writing to logs\profile-<Tag>.log without modifying options.ini or user saves.
param(
    [string]$Tag = 'baseline',
    [switch]$Tuning,
    [switch]$NoCardTimes,
    [int]$Workers = 0,
    [int]$StreamBudget = 0,
    [int]$KeptMipsMb = 0,
    [switch]$Intro
)

$ErrorActionPreference = 'Stop'
$here = $PSScriptRoot
$bin = Join-Path $here 'bin'

$gameFile = Join-Path $here 'game-dir.txt'
if (-not (Test-Path $gameFile)) { throw 'no game-dir.txt: run configure.cmd first' }
$gameDir = (Get-Content $gameFile -TotalCount 1).Trim()
$title = Join-Path $gameDir 'game_scarlett_master.exe'
if (-not (Test-Path $title)) { throw "no game at ${title}: run configure.cmd again" }

$ini = Join-Path $here 'options.ini'
$opt = @{
    frame_rate = 'default'; stream_budget = 'default'; wave_lanes = 'default'
    darner_mouse = 'default'; fsr_fg_version = 'default'; gpu_debug = 'on'
    mesh_counts = 'default'; heap_first_lane = 'default'; audio_gain = 'default'
    audio_reverb = 'on'; byte_views = 'default'; shader_replace = 'on'
    pipeline_wait = 'full'; cpu_cores = 'fast'; compile_threads = 'default'
    leave_out = 'none'; fg_hudless = 'off'; heap_nonuniform = 'default'
    no_live_quads = 'default'; amd_leave_out = 'default'; defer_discards = 'off'
    pipeline_hold = 'drawn'; fg_proxy = 'off'; antilag2 = 'menu'
    xess_fg = '2'; game_taa = 'auto'
    subrender_workers = 'default'; kept_mips_mb = 'default'; pipeline_bg_threads = 'default'
}
if (Test-Path $ini) {
    foreach ($line in Get-Content $ini) {
        $t = ($line -replace '[;#].*$', '').Trim()
        if (-not $t) { continue }
        $k, $v = $t -split '=', 2 | ForEach-Object { $_.Trim().ToLowerInvariant() }
        if ($null -ne $v -and $opt.ContainsKey($k)) { $opt[$k] = $v }
    }
}

if ($Tuning) {
    if ($Tag -eq 'baseline') { $Tag = 'tuning' }
    $opt['game_taa'] = 'auto'
    $opt['gpu_debug'] = 'off'
    if ($StreamBudget -le 0) { $StreamBudget = 2500 }
    if ($Workers -le 0) { $Workers = 6 }
    if ($KeptMipsMb -le 0) { $KeptMipsMb = 512 }
}
if ($StreamBudget -gt 0) { $opt['stream_budget'] = "$StreamBudget" }

Get-ChildItem env:SANJAKE_* -ErrorAction SilentlyContinue | ForEach-Object { Remove-Item "env:$($_.Name)" }
$env:SANJAKE_CACHE_DIR = Join-Path $env:LOCALAPPDATA 'sanjake\cache'
$env:SANJAKE_DATA_DIR  = Join-Path $env:LOCALAPPDATA 'sanjake\data'
$env:SANJAKE_DLSS_PATH = Join-Path $bin 'dlss'
$env:SANJAKE_FSR_PATH  = Join-Path $bin 'fsr'

if ($opt['frame_rate'] -ne 'default')      { $env:SANJAKE_FRAME_RATE = $opt['frame_rate'] }
if ($opt['wave_lanes'] -ne 'default')      { $env:SANJAKE_HOST_MAX_WAVE = $opt['wave_lanes'] }
if ($opt['darner_mouse'] -eq 'on')         { $env:SANJAKE_MNK = '1' }
if ($opt['fsr_fg_version'] -ne 'default')  { $env:SANJAKE_FSR_FG_VERSION = $opt['fsr_fg_version'] }
if ($opt['gpu_debug'] -eq 'on')            { $env:SANJAKE_D3D12_DRED = '1' }
if ($opt['pipeline_wait'] -ne 'full')      { $env:SANJAKE_PIPELINE_WAIT_MS = $opt['pipeline_wait'] }
if ($opt['cpu_cores'] -ne 'fast')          { $env:SANJAKE_CORES = $opt['cpu_cores'] }
if ($opt['compile_threads'] -ne 'default') { $env:SANJAKE_PRELOAD_THREADS = $opt['compile_threads'] }
if ($opt['leave_out'] -ne 'none')          { $env:SANJAKE_LEAVE_OUT = $opt['leave_out'] }
if ($opt['fg_hudless'] -eq 'off')          { $env:SANJAKE_FG_HUDLESS = '0' }
if ($opt['heap_nonuniform'] -ne 'default') { $env:SANJAKE_HEAP_NONUNIFORM = $opt['heap_nonuniform'] }
if ($opt['mesh_counts'] -eq 'exact')       { $env:SANJAKE_MESH_COUNTS = 'exact' }
if ($opt['no_live_quads'] -eq 'off')       { $env:SANJAKE_NO_LIVE_QUADS = '0' }
elseif ($opt['no_live_quads'] -ne 'default') { $env:SANJAKE_NO_LIVE_QUADS = $opt['no_live_quads'] }
if ($opt['amd_leave_out'] -ne 'default')   { $env:SANJAKE_LEAVE_OUT = $opt['amd_leave_out'] }
if ($opt['defer_discards'] -eq 'on')       { $env:SANJAKE_DEFER_DISCARDS = '1' }
$env:SANJAKE_PIPELINE_HOLD = $opt['pipeline_hold']
if ($opt['fg_proxy'] -eq 'on')             { $env:SANJAKE_FSR_FG_PROXY = '1' }
if ($opt['game_taa'] -eq 'keep')           { $env:SANJAKE_KEEP_GAME_TAA = '1' }
if ($opt['antilag2'] -eq 'on')             { $env:SANJAKE_ANTILAG2 = '1' }
if ($opt['antilag2'] -eq 'off')            { $env:SANJAKE_ANTILAG2 = '0' }
if ($opt['heap_first_lane'] -eq 'on')      { $env:SANJAKE_HEAP_FIRST_LANE = '1' }
if ($opt['heap_first_lane'] -eq 'off')     { $env:SANJAKE_HEAP_FIRST_LANE = '0' }
if ($opt['audio_gain'] -ne 'default')      { $env:SANJAKE_DSP_GAIN = $opt['audio_gain'] }
if ($opt['audio_reverb'] -eq 'off')        { $env:SANJAKE_DSP_CONVOLVE = '0' }
if ($opt['byte_views'] -eq 'off')          { $env:SANJAKE_BYTE_VIEWS = '0' }
if ($opt['shader_replace'] -eq 'off')      { $env:SANJAKE_SHADER_REPLACE = '0' }
if ($opt['subrender_workers'] -ne 'default') { $env:SANJAKE_SUBRENDER_WORKERS = $opt['subrender_workers'] }
if ($opt['kept_mips_mb'] -ne 'default')      { $env:SANJAKE_KEPT_MIPS_MB = $opt['kept_mips_mb'] }
if ($opt['pipeline_bg_threads'] -ne 'default') { $env:SANJAKE_PIPELINE_BACKGROUND_THREADS = $opt['pipeline_bg_threads'] }

if (-not $NoCardTimes)  { $env:SANJAKE_CARD_TIMES = '1' }
if ($Workers -gt 0)     { $env:SANJAKE_SUBRENDER_WORKERS = "$Workers" }
if ($KeptMipsMb -gt 0)  { $env:SANJAKE_KEPT_MIPS_MB = "$KeptMipsMb" }

$logs = Join-Path $here 'logs'
New-Item -ItemType Directory -Force $env:SANJAKE_CACHE_DIR, $env:SANJAKE_DATA_DIR, $logs | Out-Null
$log = Join-Path $logs "profile-$Tag.log"

$builtExe = Join-Path $here 'target\release\sanjake.exe'
$binExe = Join-Path $bin 'sanjake.exe'
if ((Test-Path $builtExe) -and ((-not (Test-Path $binExe)) -or ((Get-Item $builtExe).LastWriteTimeUtc -gt (Get-Item $binExe).LastWriteTimeUtc))) {
    Copy-Item -LiteralPath $builtExe -Destination $binExe -Force
}

$args_ = @('run', "`"$title`"", '--execute', '--console', 'series-s')
if ($opt['stream_budget'] -ne 'default') { $args_ += @('--stream-budget', $opt['stream_budget']) }
$args_ += '--'
if (-not $Intro) { $args_ += '-skipToIIS' }

Write-Host "=== SANJAKE RX 6650 XT PROFILER ($Tag) ==="
Write-Host "CARD_TIMES=$($env:SANJAKE_CARD_TIMES) GAME_TAA=$($opt['game_taa']) GPU_DEBUG=$($opt['gpu_debug']) STREAM_BUDGET=$($opt['stream_budget']) WORKERS=$($env:SANJAKE_SUBRENDER_WORKERS) KEPT_MIPS_MB=$($env:SANJAKE_KEPT_MIPS_MB)"
Write-Host "log: $log"
Set-Location $here
$p = Start-Process -FilePath $binExe -ArgumentList $args_ -NoNewWindow -PassThru `
    -RedirectStandardOutput $log -RedirectStandardError "$log.err"
$null = $p.Handle
$p.WaitForExit()
if (Test-Path "$log.err") {
    Get-Content "$log.err" | Add-Content $log
    Remove-Item -LiteralPath "$log.err" -Force -ErrorAction SilentlyContinue
}
Write-Host "exit $($p.ExitCode)"
exit $p.ExitCode
