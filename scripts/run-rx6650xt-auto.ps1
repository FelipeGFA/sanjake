# Automated benchmark & profiling harness for sanjake on RX 6650 XT (8 GB VRAM) + Ryzen 5 5600 + 16 GB RAM.
# - Preserves user saves and options.ini (never deletes saves or edits options.ini)
# - Waits for "the title gets its input", then focuses sanjake window and presses Enter until world entry (>= 1500 draws/frame)
# - Holds in world for -WorldHoldSeconds, triggers on-demand PNG captures (<CaptureDir>\now), logs HW_UTIL, and exits cleanly.
param(
    [string]$Tag = 'w0-baseline',
    [int]$WorldHoldSeconds = 90,
    [int]$MaxSeconds = 300,
    [switch]$CardTimes,
    [switch]$Tuning,
    [string]$GameTaa = '',
    [string]$GpuDebug = '',
    [int]$StreamBudget = 0,
    [int]$Workers = 0,
    [int]$KeptMipsMb = 0,
    [string]$FgHudless = '',
    [string]$WaveLanes = '',
    [string]$CaptureDir = '',
    [string]$LogFile = '',
    [hashtable]$ExtraEnv = @{},
    [switch]$UseInstalled,
    [switch]$NoCapture
)

$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent $PSScriptRoot
$bin = Join-Path $repoRoot 'bin'
if (Get-Process -Name 'sanjake' -ErrorAction SilentlyContinue) {
    throw 'An existing sanjake process is running. Benchmark skipped.'
}

$gameFile = Join-Path $repoRoot 'game-dir.txt'
if (-not (Test-Path $gameFile)) { throw 'no game-dir.txt: run configure.cmd first' }
$gameDir = (Get-Content $gameFile -TotalCount 1).Trim()
$title = Join-Path $gameDir 'game_scarlett_master.exe'
if (-not (Test-Path $title)) { throw "no game at ${title}: run configure.cmd again" }

# Read options.ini identically to bin\launch.ps1
$ini = Join-Path $repoRoot 'options.ini'
$opt = @{
    mods = 'on'; perf_overlay = 'default'
    frame_rate = 'default'; card_budget = 'default'; stream_budget = 'default'; wave_lanes = 'default'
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
. (Join-Path $PSScriptRoot '..\bin\sanjake-engine.ps1')
$opt.store_owned = ''
foreach ($key in $storePacks.Keys) { $opt[$key] = 'off' }
foreach ($key in $engineSettings.Keys) { $opt[$key] = 'default' }
if (Test-Path $ini) {
    foreach ($line in Get-Content $ini) {
        $t = ($line -replace '[;#].*$', '').Trim()
        if (-not $t) { continue }
        $k, $v = $t -split '=', 2 | ForEach-Object { $_.Trim().ToLowerInvariant() }
        if ($null -ne $v -and $opt.ContainsKey($k)) { $opt[$k] = $v }
    }
}

if ($Tuning) {
    $opt['game_taa'] = 'auto'
    $opt['gpu_debug'] = 'off'
    $opt['pipeline_bg_threads'] = '1'
    if ($StreamBudget -le 0) { $StreamBudget = 2500 }
    if ($Workers -le 0)      { $Workers = 6 }
    if ($KeptMipsMb -le 0)   { $KeptMipsMb = 512 }
}
if ($GameTaa)       { $opt['game_taa'] = $GameTaa.ToLowerInvariant() }
if ($GpuDebug)      { $opt['gpu_debug'] = $GpuDebug.ToLowerInvariant() }
if ($FgHudless)     { $opt['fg_hudless'] = $FgHudless.ToLowerInvariant() }
if ($WaveLanes)     { $opt['wave_lanes'] = $WaveLanes.ToLowerInvariant() }
if ($StreamBudget -gt 0) { $opt['stream_budget'] = "$StreamBudget" }

if (-not $LogFile)    { $LogFile = Join-Path $repoRoot "logs\auto-$Tag.log" }
if (-not $CaptureDir) { $CaptureDir = Join-Path $repoRoot "captures\$Tag" }

$logParent = Split-Path -Parent $LogFile
New-Item -ItemType Directory -Force $logParent | Out-Null
if (-not $NoCapture) {
    New-Item -ItemType Directory -Force $CaptureDir | Out-Null
    Get-ChildItem -LiteralPath $CaptureDir -Filter '*.png' -ErrorAction SilentlyContinue | Remove-Item -Force -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath (Join-Path $CaptureDir 'now') -Force -ErrorAction SilentlyContinue
}

# Sync newer target\release\sanjake.exe -> bin\sanjake.exe
$builtExe = Join-Path $repoRoot 'target\release\sanjake.exe'
$binExe   = Join-Path $bin 'sanjake.exe'
if (-not $UseInstalled -and (Test-Path $builtExe) -and ((-not (Test-Path $binExe)) -or ((Get-Item $builtExe).LastWriteTimeUtc -gt (Get-Item $binExe).LastWriteTimeUtc))) {
    Copy-Item -LiteralPath $builtExe -Destination $binExe -Force
}

# Configure clean SANJAKE_* environment
Get-ChildItem env:SANJAKE_* -ErrorAction SilentlyContinue | ForEach-Object { Remove-Item "env:$($_.Name)" }
$env:SANJAKE_CACHE_DIR = Join-Path $env:LOCALAPPDATA 'sanjake\cache'
$env:SANJAKE_DATA_DIR  = Join-Path $env:LOCALAPPDATA 'sanjake\data'
$env:SANJAKE_DLSS_PATH = Join-Path $bin 'dlss'
$fsrDir = Join-Path $bin 'fsr'
if ($opt['fsr_version'] -eq 'modified') {
    $fsrModifiedDir = Join-Path $bin 'fsr-modified'
    if (Test-Path (Join-Path $fsrModifiedDir 'amd_fidelityfx_upscaler_dx12.dll')) { $fsrDir = $fsrModifiedDir }
}
$env:SANJAKE_FSR_PATH  = $fsrDir
New-Item -ItemType Directory -Force $env:SANJAKE_CACHE_DIR, $env:SANJAKE_DATA_DIR | Out-Null

if ($opt['frame_rate'] -ne 'default')        { $env:SANJAKE_FRAME_RATE = $opt['frame_rate'] }
if ($opt['wave_lanes'] -ne 'default')        { $env:SANJAKE_HOST_MAX_WAVE = $opt['wave_lanes'] }
if ($opt['darner_mouse'] -eq 'on')           { $env:SANJAKE_MNK = '1' }
if ($opt['fsr_fg_version'] -ne 'default')    { $env:SANJAKE_FSR_FG_VERSION = $opt['fsr_fg_version'] }
if ($opt['gpu_debug'] -eq 'on')              { $env:SANJAKE_D3D12_DRED = '1' }
if ($opt['pipeline_wait'] -ne 'full')        { $env:SANJAKE_PIPELINE_WAIT_MS = $opt['pipeline_wait'] }
if ($opt['cpu_cores'] -ne 'fast')            { $env:SANJAKE_CORES = $opt['cpu_cores'] }
if ($opt['compile_threads'] -ne 'default')   { $env:SANJAKE_PRELOAD_THREADS = $opt['compile_threads'] }
if ($opt['leave_out'] -ne 'none')            { $env:SANJAKE_LEAVE_OUT = $opt['leave_out'] }
if ($opt['fg_hudless'] -eq 'off')            { $env:SANJAKE_FG_HUDLESS = '0' }
if ($opt['heap_nonuniform'] -ne 'default')   { $env:SANJAKE_HEAP_NONUNIFORM = $opt['heap_nonuniform'] }
if ($opt['mesh_counts'] -eq 'exact')         { $env:SANJAKE_MESH_COUNTS = 'exact' }
if ($opt['no_live_quads'] -eq 'off')         { $env:SANJAKE_NO_LIVE_QUADS = '0' }
elseif ($opt['no_live_quads'] -ne 'default') { $env:SANJAKE_NO_LIVE_QUADS = $opt['no_live_quads'] }
if ($opt['amd_leave_out'] -ne 'default')     { $env:SANJAKE_LEAVE_OUT = $opt['amd_leave_out'] }
if ($opt['defer_discards'] -eq 'on')         { $env:SANJAKE_DEFER_DISCARDS = '1' }
$env:SANJAKE_PIPELINE_HOLD = $opt['pipeline_hold']
if ($opt['fg_proxy'] -eq 'on')               { $env:SANJAKE_FSR_FG_PROXY = '1' }
if ($opt['game_taa'] -eq 'keep')             { $env:SANJAKE_KEEP_GAME_TAA = '1' }
if ($opt['antilag2'] -eq 'on')               { $env:SANJAKE_ANTILAG2 = '1' }
if ($opt['antilag2'] -eq 'off')              { $env:SANJAKE_ANTILAG2 = '0' }
if ($opt['heap_first_lane'] -eq 'on')        { $env:SANJAKE_HEAP_FIRST_LANE = '1' }
if ($opt['heap_first_lane'] -eq 'off')       { $env:SANJAKE_HEAP_FIRST_LANE = '0' }
if ($opt['audio_gain'] -ne 'default')        { $env:SANJAKE_DSP_GAIN = $opt['audio_gain'] }
if ($opt['audio_reverb'] -eq 'off')          { $env:SANJAKE_DSP_CONVOLVE = '0' }
if ($opt['byte_views'] -eq 'off')            { $env:SANJAKE_BYTE_VIEWS = '0' }
if ($opt['shader_replace'] -eq 'off')        { $env:SANJAKE_SHADER_REPLACE = '0' }
if ($opt['subrender_workers'] -ne 'default') { $env:SANJAKE_SUBRENDER_WORKERS = $opt['subrender_workers'] }
if ($opt['kept_mips_mb'] -ne 'default')      { $env:SANJAKE_KEPT_MIPS_MB = $opt['kept_mips_mb'] }
if ($opt['pipeline_bg_threads'] -ne 'default') { $env:SANJAKE_PIPELINE_BACKGROUND_THREADS = $opt['pipeline_bg_threads'] }

if (-not $NoCapture)    { $env:SANJAKE_CAPTURE = $CaptureDir }
if ($CardTimes)         { $env:SANJAKE_CARD_TIMES = '1' }
Set-EngineOptions $opt
if ($opt['fsr_version'] -eq 'modified') { Remove-Item -Path Env:SANJAKE_FSR_VERSION -ErrorAction SilentlyContinue }
if ($opt.mods -eq 'off') { $env:SANJAKE_NO_MODS = '1' }
if ($opt.perf_overlay -in '0','small','1','full') { $env:SANJAKE_PERF_OVERLAY = $opt.perf_overlay }
if ($Workers -gt 0)     { $env:SANJAKE_SUBRENDER_WORKERS = "$Workers" }
if ($KeptMipsMb -gt 0)  { $env:SANJAKE_KEPT_MIPS_MB = "$KeptMipsMb" }
foreach ($ek in $ExtraEnv.Keys) {
    Set-Item -Path "env:$ek" -Value "$($ExtraEnv[$ek])"
}

# Win32 helper for reliable foreground focus + Enter press
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class SanjakeAutoInput {
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hWnd, int nCmdShow);
    [DllImport("user32.dll")] public static extern bool BringWindowToTop(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern IntPtr SetFocus(IntPtr hWnd);
    [DllImport("kernel32.dll")] public static extern uint GetCurrentThreadId();
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint pid);
    [DllImport("user32.dll")] public static extern bool AttachThreadInput(uint attach, uint attachTo, bool doAttach);
    [DllImport("user32.dll")] public static extern void keybd_event(byte bVk, byte bScan, uint dwFlags, UIntPtr dwExtraInfo);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr hWnd, uint msg, IntPtr wParam, IntPtr lParam);
    public static void PressEnter(IntPtr hwnd) {
        if (hwnd == IntPtr.Zero) return;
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
            // Foreground lock: a tap of Alt lets SetForegroundWindow through.
            keybd_event(0x12, 0, 0, UIntPtr.Zero);
            keybd_event(0x12, 0, 2, UIntPtr.Zero);
            ShowWindow(hwnd, 9);
            SetForegroundWindow(hwnd);
        }
        if (GetForegroundWindow() != hwnd) return;
        keybd_event(0x0D, 0x1C, 0, UIntPtr.Zero);
        System.Threading.Thread.Sleep(140);
        keybd_event(0x0D, 0x1C, 2, UIntPtr.Zero);
    }
}
"@

# Write config header to log
$cfgLines = [System.Collections.Generic.List[string]]::new()
$cfgLines.Add("=== SANJAKE AUTO CONFIG ($(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')) TAG=$Tag ===")
$cfgLines.Add("Console=series-s WorldHoldSeconds=$WorldHoldSeconds MaxSeconds=$MaxSeconds StreamBudget=$($opt['stream_budget']) GameTaa=$($opt['game_taa']) GpuDebug=$($opt['gpu_debug']) FgHudless=$($opt['fg_hudless']) CardTimes=$CardTimes Workers=$Workers KeptMipsMb=$KeptMipsMb")
Get-ChildItem env:SANJAKE_* | Sort-Object Name | ForEach-Object { $cfgLines.Add("$($_.Name)=$($_.Value)") }
$cfgLines.Add("=========================================")
Set-Content -LiteralPath $LogFile -Value $cfgLines -Encoding UTF8

$args_ = @('run', "`"$title`"", '--execute', '--console', 'series-s')
if ($opt['card_budget'] -notin @('', 'default')) {
    if ($opt['card_budget'] -notmatch '^[0-9]{1,10}$' -or [long]$opt['card_budget'] -lt 512 -or [long]$opt['card_budget'] -gt [uint32]::MaxValue) {
        throw 'card_budget must be default or an integer of at least 512 MB'
    }
    $args_ += @('--card-budget', $opt['card_budget'])
}
if ($opt['stream_budget'] -ne 'default') { $args_ += @('--stream-budget', $opt['stream_budget']) }
$args_ += @('--', '-skipToIIS')

$rawOut = "$LogFile.out"
$rawErr = "$LogFile.err"
Remove-Item -LiteralPath $rawOut, $rawErr -Force -ErrorAction SilentlyContinue

$started = [DateTime]::UtcNow
$proc = Start-Process -FilePath $binExe -ArgumentList $args_ -WorkingDirectory $repoRoot -PassThru `
    -RedirectStandardOutput $rawOut -RedirectStandardError $rawErr

$reason = 'TIMEOUT'
$inputReadyAt = $null
$worldAt = $null
$enterAttempts = 0
$lastEnterAt = [DateTime]::MinValue
$capMarks = if (-not $NoCapture) { @([math]::Max(10, $WorldHoldSeconds - 4), [math]::Max(12, $WorldHoldSeconds - 2)) }
$capDone = @{}
$pollCount = 0
$cpuSamples = [System.Collections.Generic.List[double]]::new()
$gpuSamples = [System.Collections.Generic.List[double]]::new()
$gpuComputeSamples = [System.Collections.Generic.List[double]]::new()
$gpuCopySamples = [System.Collections.Generic.List[double]]::new()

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

$ansiLive = [regex]'\x1b\[[0-9;]*m'
Start-Sleep -Seconds 4

while ($true) {
    $now = [DateTime]::UtcNow
    $elapsed = ($now - $started).TotalSeconds
    if ($proc.HasExited) {
        $reason = "EXITED($($proc.ExitCode))"
        break
    }
    if ($MaxSeconds -gt 0 -and $elapsed -ge $MaxSeconds) {
        $reason = 'TIMEOUT'
        break
    }

    $content = $ansiLive.Replace((Read-SharedText $rawOut) + "`n" + (Read-SharedText $rawErr), '')
    if ($content) {
        if ($content -match 'host GPU failure|device removed|0x887A0005|0x887A0006') {
            Start-Sleep -Seconds 1
            $reason = 'GPU_FAILURE'
            break
        }

        if (-not $inputReadyAt -and ($content -match 'the title gets its input|pipelines: the rest is made')) {
            $inputReadyAt = $now
        }

        if (-not $worldAt) {
            $matches = [regex]::Matches($content, '(\d+)\s+draws/frame')
            foreach ($m in $matches) {
                if ([int]$m.Groups[1].Value -ge 1500) {
                    $worldAt = $now
                    break
                }
            }
            # Wait 12s after input is ready (so title menu finishes fading in) before pressing Enter every 5s.
            if ($inputReadyAt -and -not $worldAt -and (($now - $inputReadyAt).TotalSeconds -ge 12.0) -and (($now - $lastEnterAt).TotalSeconds -ge 5.0) -and $enterAttempts -lt 15) {
                $proc.Refresh()
                if ($proc.MainWindowHandle -ne [IntPtr]::Zero) {
                    [SanjakeAutoInput]::PressEnter($proc.MainWindowHandle)
                    $enterAttempts++
                    $lastEnterAt = $now
                }
            }
        } else {
            $wSec = ($now - $worldAt).TotalSeconds
            foreach ($cm in $capMarks) {
                if (-not $capDone.ContainsKey($cm) -and $wSec -ge $cm) {
                    $capDone[$cm] = $true
                    try { Set-Content -LiteralPath (Join-Path $CaptureDir 'now') -Value "$cm" -ErrorAction SilentlyContinue } catch {}
                }
            }
            if ($wSec -ge $WorldHoldSeconds) {
                $reason = 'WORLD_OK'
                break
            }
        }
    }

    $pollCount++
    if ($worldAt -and ($pollCount % 3 -eq 0)) {
        try {
            $cpuVal = (Get-CimInstance Win32_PerfFormattedData_PerfOS_Processor -Filter "Name='_Total'" -ErrorAction Stop).PercentProcessorTime
            if ($null -ne $cpuVal) { $cpuSamples.Add([double]$cpuVal) }
        } catch {}
        try {
            $gpuAll = (Get-Counter '\GPU Engine(*)\Utilization Percentage' -ErrorAction Stop).CounterSamples
            $gpuSum     = ($gpuAll | Where-Object { $_.InstanceName -like '*engtype_3D*' }      | Measure-Object CookedValue -Sum).Sum
            $gpuCompSum = ($gpuAll | Where-Object { $_.InstanceName -like '*engtype_Compute*' } | Measure-Object CookedValue -Sum).Sum
            $gpuCopySum = ($gpuAll | Where-Object { $_.InstanceName -like '*engtype_Copy*' }    | Measure-Object CookedValue -Sum).Sum
            if ($null -ne $gpuSum)     { $gpuSamples.Add([double]$gpuSum) }
            if ($null -ne $gpuCompSum) { $gpuComputeSamples.Add([double]$gpuCompSum) }
            if ($null -ne $gpuCopySum) { $gpuCopySamples.Add([double]$gpuCopySum) }
        } catch {}
    }

    Start-Sleep -Seconds 2
}

$finished = [DateTime]::UtcNow
$worldSeconds = if ($worldAt) { ($finished - $worldAt).TotalSeconds } else { 0 }

# Close cleanly (WM_CLOSE first so SANJAKE_KEEP_DRAWN / warmed-index flush, then Force)
if (-not $proc.HasExited) {
    $null = $proc.CloseMainWindow()
    if (-not $proc.WaitForExit(6000)) {
        Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
        $null = $proc.WaitForExit(4000)
    }
}
Start-Sleep -Milliseconds 500

# Merge raw stdout/stderr into LogFile (stripping ANSI escape codes for clean parsing)
$ansi = [regex]'\x1b\[[0-9;]*m'
if (Test-Path $rawOut) {
    $outText = $ansi.Replace((Get-Content -LiteralPath $rawOut -Raw -ErrorAction SilentlyContinue), '')
    Add-Content -LiteralPath $LogFile -Value $outText -Encoding UTF8
    Remove-Item -LiteralPath $rawOut -Force -ErrorAction SilentlyContinue
}
if (Test-Path $rawErr) {
    $errText = $ansi.Replace((Get-Content -LiteralPath $rawErr -Raw -ErrorAction SilentlyContinue), '')
    if ($errText) { Add-Content -LiteralPath $LogFile -Value $errText -Encoding UTF8 }
    Remove-Item -LiteralPath $rawErr -Force -ErrorAction SilentlyContinue
}

$hwUtil = ''
if ($cpuSamples.Count -gt 0 -or $gpuSamples.Count -gt 0) {
    $cpuAvg  = if ($cpuSamples.Count -gt 0)        { [math]::Round(($cpuSamples | Measure-Object -Average).Average, 1) } else { 'n/a' }
    $gpuAvg  = if ($gpuSamples.Count -gt 0)        { [math]::Round(($gpuSamples | Measure-Object -Average).Average, 1) } else { 'n/a' }
    $compAvg = if ($gpuComputeSamples.Count -gt 0) { [math]::Round(($gpuComputeSamples | Measure-Object -Average).Average, 1) } else { 'n/a' }
    $copyAvg = if ($gpuCopySamples.Count -gt 0)    { [math]::Round(($gpuCopySamples | Measure-Object -Average).Average, 1) } else { 'n/a' }
    $hwUtil = "`r`nHW_UTIL: cpu_avg=$cpuAvg% gpu3d_avg=$gpuAvg% gpu_compute_avg=$compAvg% gpu_copy_avg=$copyAvg% samples=$([math]::Max($cpuSamples.Count, $gpuSamples.Count))"
}
$summary = "`r`nREASON=$reason ELAPSED=$([math]::Round(($finished - $started).TotalSeconds, 1))s WORLD_SECONDS=$([math]::Round($worldSeconds, 1)) ENTER_PRESSES=$enterAttempts$hwUtil"
Add-Content -LiteralPath $LogFile -Value $summary -Encoding UTF8
Write-Host "$summary LOG=$LogFile"
