# Starts the game with the program in this folder, in its window, and waits for it to end. Started by
# series-x.cmd (the game sees an Xbox Series X) and series-s.cmd (which passes -SeriesS); both hand on
# -Intro, which keeps the game's intro video.
#
# The game's folder is read from game-dir.txt (configure.cmd writes it), the frame-rate cap and the
# stream budget from options.ini, both in the package's folder, at each launch. The shader cache, the
# game's saves and settings, and the log stay there too: cache\, data\, logs\play.log (written anew at
# each launch).
param(
    [switch]$Intro,
    [switch]$SeriesS,
    [switch]$ReportStart,
    [ValidateSet('', 'record', 'replay')][string]$BenchMode = '',
    [int]$BenchSeconds = -1,
    [int]$BenchRoute = 0,
    [string]$BenchLog = '',
    [string]$FrameTimes = ''
)
$ErrorActionPreference = 'Stop'
$bin = $PSScriptRoot
$here = Split-Path -Parent $bin

$gameFile = Join-Path $here 'game-dir.txt'
if (-not (Test-Path -LiteralPath $gameFile)) { throw 'no game-dir.txt: run configure.cmd first' }
$gameDir = (Get-Content -LiteralPath $gameFile -Encoding UTF8 -TotalCount 1).Trim()
$title = Join-Path $gameDir 'game_scarlett_master.exe'
if (-not (Test-Path -LiteralPath $title -PathType Leaf)) { throw "no game at ${title}: run configure.cmd again" }

# options.ini: `key = value` lines, `;` starts a comment. A key left out keeps the value below.
$ini = Join-Path $here 'options.ini'
$opt = @{ card_times = 'off'; mods = 'on'; perf_overlay = 'small'; frame_rate = 'default'; card_budget = 'default'; stream_budget = 'default'; wave_lanes = 'default'; darner_mouse = 'default'; fsr_fg_version = 'default'; gpu_debug = 'on'; mesh_counts = 'default'; heap_first_lane = 'default'; audio_gain = 'default'; audio_reverb = 'on'; byte_views = 'default'; shader_replace = 'on' ; pipeline_wait = 'full'; cpu_cores = 'fast'; compile_threads = 'default'; leave_out = 'none'; fg_hudless = 'off'; heap_nonuniform = 'default'; no_live_quads = 'default'; amd_leave_out = 'default'; defer_discards = 'off'; pipeline_hold = 'drawn'; fg_proxy = 'off'; antilag2 = 'menu'; xess_fg = '2'; game_taa = 'auto'; subrender_workers = 'default'; kept_mips_mb = 'default'; pipeline_bg_threads = 'default' }
. (Join-Path $PSScriptRoot 'sanjake-engine.ps1')
$opt.skip_intro = 'on'
$opt.store_owned = ''
$opt.window_mode = 'default'
$opt.monitor = 'primary'
$opt.screen_size = 'on'
$opt.display_size = ''
$opt.fg_backend = 'default'
$opt.dlss_version = 'newest'
$opt.amd_texture_distance = 'off'
$opt.audio_lock = 'auto'
$opt.weather_fix = 'off'
$opt.priority = 'on'
$opt.mmcss = 'on'
$opt.pipelines_all = 'off'
$opt.sdl_pads = 'off'
$opt.upscaler_scale = 'default'
foreach ($key in $storePacks.Keys) { $opt[$key] = 'off' }
foreach ($key in $engineSettings.Keys) { $opt[$key] = 'default' }

# Preferências do launcher (launcher-ui.ini): variáveis extras e pastas de dados/cache.
$prefsFile = Join-Path $here 'launcher-ui.ini'
$prefs = @{ extra = ''; data_dir = ''; cache_dir = '' }
if (Test-Path -LiteralPath $prefsFile) {
    foreach ($line in Get-Content -LiteralPath $prefsFile -Encoding UTF8) {
        $t = $line.Trim()
        if (-not $t -or $t.StartsWith(';') -or $t.StartsWith('#')) { continue }
        $k, $v = $t -split '=', 2 | ForEach-Object { $_.Trim() }
        $k = $k.ToLowerInvariant()
        if ($null -ne $v -and $prefs.ContainsKey($k)) { $prefs[$k] = $v }
    }
}
if (Test-Path -LiteralPath $ini) {
    foreach ($line in Get-Content -LiteralPath $ini -Encoding UTF8) {
        $t = ($line -replace '[;#].*$', '').Trim()
        if (-not $t) { continue }
        $k, $v = $t -split '=', 2 | ForEach-Object { $_.Trim().ToLowerInvariant() }
        # The launcher persists this disabled, unsupported feature.
        if ($k -eq 'rt_omm' -and $v -eq 'off') { continue }
        if ($null -eq $v -or -not $opt.ContainsKey($k)) { throw "${ini}: not an option: $line" }
        $opt[$k] = $v
    }
}
if ($opt.skip_intro -notin 'on','off') { throw "Invalid skip_intro in $ini" }
if ($opt.card_times -notin 'on','off' -or $opt.mods -notin 'on','off' -or $opt.perf_overlay -notin '0','small','1','full') {
    throw "Invalid card_times, mods or perf_overlay in $ini"
}
if ($opt['frame_rate'] -ne 'default' -and ($opt['frame_rate'] -notmatch '^\d+$' -or [int]$opt['frame_rate'] -lt 15 -or [int]$opt['frame_rate'] -gt 240)) {
    throw "${ini}: frame_rate is default or a number from 15 to 240, not $($opt['frame_rate'])"
}
if ($opt['window_mode'] -notin 'default', 'borderless', 'fullscreen', 'windowed') {
    throw "${ini}: window_mode is default, borderless, fullscreen or windowed, not $($opt['window_mode'])"
}
if (-not $opt['monitor'] -or $opt['monitor'] -match '[\r\n]') { throw "${ini}: monitor inválido" }
if ($opt['screen_size'] -notin 'on', 'off') { throw "${ini}: screen_size is on or off, not $($opt['screen_size'])" }
if ($opt['display_size'] -and $opt['display_size'] -notmatch '^\d+x\d+$') { throw "${ini}: display_size inválido: $($opt['display_size'])" }
if ($opt['fg_backend'] -notin 'default', 'ngx', 'streamline') { throw "${ini}: fg_backend inválido: $($opt['fg_backend'])" }
if ($opt['dlss_version'] -notin 'newest', '310.5.3', '3.7.20') { throw "${ini}: dlss_version inválido: $($opt['dlss_version'])" }
if ($opt['amd_texture_distance'] -notin 'on', 'off') { throw "${ini}: amd_texture_distance inválido" }
if ($opt['audio_lock'] -notin 'auto', 'on', 'off') { throw "${ini}: audio_lock inválido" }
if ($opt['weather_fix'] -notin 'on', 'off') { throw "${ini}: weather_fix inválido" }
if ($opt['priority'] -notin 'on', 'off') { throw "${ini}: priority inválido" }
if ($opt['mmcss'] -notin 'on', 'off') { throw "${ini}: mmcss inválido" }
if ($opt['pipelines_all'] -notin 'on', 'off') { throw "${ini}: pipelines_all inválido" }
if ($opt['sdl_pads'] -notin 'on', 'off') { throw "${ini}: sdl_pads inválido" }
if ($opt['upscaler_scale'] -ne 'default') {
    $scale = 0.0
    if (-not [double]::TryParse($opt['upscaler_scale'], [Globalization.NumberStyles]::Float, [Globalization.CultureInfo]::InvariantCulture, [ref]$scale) -or $scale -lt 0.33 -or $scale -gt 1.0) {
        throw "${ini}: upscaler_scale inválido: $($opt['upscaler_scale'])"
    }
}
if ($opt['stream_budget'] -notmatch '^(default|[1-9][0-9]{0,6})$') {
    throw "${ini}: stream_budget is default or a number of MB (as 2000), not $($opt['stream_budget'])"
}
if ($opt['wave_lanes'] -notin 'default', '32', '64') {
    throw "${ini}: wave_lanes is default, 32 or 64, not $($opt['wave_lanes'])"
}
if ($opt['darner_mouse'] -notin 'default', 'off', 'on') {
    throw "${ini}: darner_mouse is default, off or on, not $($opt['darner_mouse'])"
}
if ($opt['fsr_fg_version'] -notin 'default', '3.1', '4.0') {
    throw "${ini}: fsr_fg_version is default, 3.1 or 4.0, not $($opt['fsr_fg_version'])"
}
if ($opt['gpu_debug'] -notin 'off', 'on') {
    throw "${ini}: gpu_debug is off or on, not $($opt['gpu_debug'])"
}
if ($opt['pipeline_wait'] -notmatch '^(full|[1-9][0-9]?)$') {
    throw "${ini}: pipeline_wait is full or a number of milliseconds (as 8), not $($opt['pipeline_wait'])"
}
if ($opt['cpu_cores'] -notin 'fast', 'free', 'title') {
    throw "${ini}: cpu_cores is fast, free or title, not $($opt['cpu_cores'])"
}
if ($opt['compile_threads'] -notmatch '^(default|low|medium|high|max|[1-9]|[12][0-9]|3[0-2])$') {
    throw "${ini}: compile_threads is default, max or a number from 1 to 32, not $($opt['compile_threads'])"
}
if ($opt['leave_out'] -notmatch '^(none|[0-9a-f]{16}(,[0-9a-f]{16})*)$') {
    throw "${ini}: leave_out is none or shader hashes of 16 hex digits separated by commas, not $($opt['leave_out'])"
}
if ($opt['fg_hudless'] -notin 'off', 'on') {
    throw "${ini}: fg_hudless is off or on, not $($opt['fg_hudless'])"
}
if ($opt['heap_nonuniform'] -notmatch '^(default|off|on|(default,)?[0-9a-f]{16}(,[0-9a-f]{16})*)$') {
    throw "${ini}: heap_nonuniform is default, on, off or shader hashes of 16 hex digits separated by commas, not $($opt['heap_nonuniform'])"
}
if ($opt['no_live_quads'] -notmatch '^(default|off|all|[0-9a-f]{16}(,[0-9a-f]{16})*)$') {
    throw "${ini}: no_live_quads is default, off, all or shader hashes of 16 hex digits separated by commas, not $($opt['no_live_quads'])"
}
if ($opt['amd_leave_out'] -notmatch '^(default|off|on|((default|on),)?[0-9a-f]{16}(,[0-9a-f]{16})*)$') {
    throw "${ini}: amd_leave_out is default, off, on or shader hashes of 16 hex digits separated by commas, not $($opt['amd_leave_out'])"
}
if ($opt['pipeline_hold'] -notin 'all', 'drawn') {
    throw "${ini}: pipeline_hold is all or drawn, not $($opt['pipeline_hold'])"
}
if ($opt['fg_proxy'] -notin 'off', 'on') {
    throw "${ini}: fg_proxy is off or on, not $($opt['fg_proxy'])"
}
if ($opt['game_taa'] -notin 'auto', 'keep') {
    throw "${ini}: game_taa is auto or keep, not $($opt['game_taa'])"
}
if ($opt['xess_fg'] -notin 'off', '2', '3', '4') {
    throw "${ini}: xess_fg is off, 2, 3 or 4, not $($opt['xess_fg'])"
}
if ($opt['antilag2'] -notin 'menu', 'off', 'on') {
    throw "${ini}: antilag2 is menu, off or on, not $($opt['antilag2'])"
}
if ($opt['defer_discards'] -notin 'off', 'on') {
    throw "${ini}: defer_discards is off or on, not $($opt['defer_discards'])"
}
if ($opt['mesh_counts'] -notin 'default', 'exact') {
    throw "${ini}: mesh_counts is default or exact, not $($opt['mesh_counts'])"
}
if ($opt['heap_first_lane'] -notin 'default', 'on', 'off') {
    throw "${ini}: heap_first_lane is default, on or off, not $($opt['heap_first_lane'])"
}
if ($opt['audio_gain'] -notmatch '^(default|[0-4](\.[0-9]+)?)$') {
    throw "${ini}: audio_gain is default or a number from 0 to 4 (as 0.5), not $($opt['audio_gain'])"
}
if ($opt['audio_reverb'] -notin 'on', 'off') {
    throw "${ini}: audio_reverb is on or off, not $($opt['audio_reverb'])"
}
if ($opt['byte_views'] -notin 'default', 'off') {
    throw "${ini}: byte_views is default or off, not $($opt['byte_views'])"
}
if ($opt['shader_replace'] -notin 'on', 'off') {
    throw "${ini}: shader_replace is on or off, not $($opt['shader_replace'])"
}
if ($opt['subrender_workers'] -notmatch '^(default|[1-9]|1[0-6])$') {
    throw "${ini}: subrender_workers is default or 1..16, not $($opt['subrender_workers'])"
}
if ($opt['kept_mips_mb'] -notmatch '^(default|[1-9][0-9]{1,5})$') {
    throw "${ini}: kept_mips_mb is default or a number of MB (as 512), not $($opt['kept_mips_mb'])"
}
if ($opt['pipeline_bg_threads'] -notmatch '^(default|[1-9]|[12][0-9]|3[0-2])$') {
    throw "${ini}: pipeline_bg_threads is default or 1..32, not $($opt['pipeline_bg_threads'])"
}

# Intel XeSS frame generation: Intel's own SDK release, fetched once into bin\xess when xess_fg asks for it
# (pinned and checked against its SHA-256; not shipped: Intel's licence, and 77 MB). Only its two DLLs and the licence.
$XessUrl = 'https://github.com/intel/xess/releases/download/v3.0.2/XeSS_SDK_3.0.2.zip'
$XessSha = '88B8A373F30E33F3558A77A93E634F11B8132FC3047EA1A8EDEEAD32B8471990'
function Get-Xess {
    $dir = Join-Path $bin 'xess'
    if ((Test-Path (Join-Path $dir 'libxess_fg.dll')) -and (Test-Path (Join-Path $dir 'libxell.dll'))) { return $true }
    $tmp = Join-Path $env:TEMP "sanjake-xess-$(Get-Random)"
    try {
        New-Item -ItemType Directory -Force $tmp, $dir | Out-Null
        $zip = Join-Path $tmp 'xess.zip'
        Write-Host "Intel XeSS: downloading Intel's SDK once (77 MB) from github.com/intel/xess ..."
        [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
        $ProgressPreference = 'SilentlyContinue'
        Invoke-WebRequest $XessUrl -OutFile $zip -UseBasicParsing -TimeoutSec 900
        if ((Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash -ne $XessSha) { throw 'the download is not Intel''s file (hash mismatch)' }
        Expand-Archive -LiteralPath $zip -DestinationPath (Join-Path $tmp 'x')
        foreach ($f in 'libxess_fg.dll', 'libxell.dll') { Copy-Item -LiteralPath (Join-Path $tmp "x\bin\$f") $dir -Force }
        Copy-Item -LiteralPath (Join-Path $tmp 'x\LICENSE.txt') (Join-Path $dir 'LICENSE-XeSS.txt') -Force
        $true
    } catch {
        Write-Host "Intel XeSS: not downloaded ($($_.Exception.Message)); this run uses the frame generation of F10."
        $false
    } finally { if (Test-Path -LiteralPath $tmp) { Remove-Item -LiteralPath $tmp -Recurse -Force -ErrorAction SilentlyContinue } }
}
$xess = $opt['xess_fg'] -ne 'off' -and (Get-Xess)

# Only these switches: none taken over from the shell this is started in.
$benchTrackKeep = $env:SANJAKE_BENCH_TRACK
$benchSceneKeep = $env:SANJAKE_BENCH_SCENE
Get-ChildItem env:SANJAKE_* | ForEach-Object { Remove-Item "env:$($_.Name)" }
if ($BenchMode -eq 'replay') {
    if ($benchTrackKeep) { $env:SANJAKE_BENCH_TRACK = $benchTrackKeep }
    if ($benchSceneKeep) { $env:SANJAKE_BENCH_SCENE = $benchSceneKeep }
}
# Keep cache and data outside the source repository (required by sanjake-core policy).
$env:SANJAKE_CACHE_DIR = if ($prefs.cache_dir) { $prefs.cache_dir } else { Join-Path $env:LOCALAPPDATA 'sanjake\cache' }
$env:SANJAKE_DATA_DIR = if ($prefs.data_dir) { $prefs.data_dir } else { Join-Path $env:LOCALAPPDATA 'sanjake\data' }
if ($opt['frame_rate'] -ne 'default') { $env:SANJAKE_FRAME_RATE = $opt['frame_rate'] }
$env:SANJAKE_DLSS_PATH = Join-Path $bin 'dlss'
if ($opt['dlss_version'] -ne 'newest') {
    $olderDlss = Join-Path $bin ("dlss-" + $opt['dlss_version'])
    if (Test-Path (Join-Path $olderDlss 'nvngx_dlss.dll')) { $env:SANJAKE_DLSS_PATH = $olderDlss }
}
$fsrDir = Join-Path $bin 'fsr'
if ($opt['fsr_version'] -eq 'modified') {
    $fsrModifiedDir = Join-Path $bin 'fsr-modified'
    if (-not (Test-Path (Join-Path $fsrModifiedDir 'amd_fidelityfx_upscaler_dx12.dll'))) {
        throw "fsr_version = modified, mas o FSR modificado não está instalado em bin\fsr-modified (baixe pelo launcher)"
    }
    $fsrDir = $fsrModifiedDir
}
$env:SANJAKE_FSR_PATH = $fsrDir
if ($opt['window_mode'] -ne 'default') { $env:SANJAKE_DISPLAY_MODE = $opt['window_mode'] }
if ($opt['display_size']) { $env:SANJAKE_DISPLAY_SIZE = $opt['display_size'] }
if ($opt['fg_backend'] -ne 'default') { $env:SANJAKE_FG_BACKEND = $opt['fg_backend'] }
if ($opt['upscaler_scale'] -ne 'default') { $env:SANJAKE_UPSCALER_SCALE = $opt['upscaler_scale'] }
if ($opt['audio_lock'] -eq 'on') { $env:SANJAKE_AUDIO_LOCK = '1' }
elseif ($opt['audio_lock'] -eq 'off') { $env:SANJAKE_AUDIO_LOCK = '0' }
if ($opt['priority'] -eq 'off') { $env:SANJAKE_PRIORITY_BOOST = 'allow' }
if ($opt['mmcss'] -eq 'on') { $env:SANJAKE_MMCSS_RELAY = '1' }
if ($opt['sdl_pads'] -eq 'on') {
    if (Test-Path (Join-Path $bin 'SDL3.dll')) { $env:SANJAKE_SDL_PATH = $bin }
    elseif (Test-Path (Join-Path $bin 'sdl\SDL3.dll')) { $env:SANJAKE_SDL_PATH = Join-Path $bin 'sdl' }
}
if ($opt['wave_lanes'] -ne 'default') { $env:SANJAKE_HOST_MAX_WAVE = $opt['wave_lanes'] }
if ($opt['darner_mouse'] -eq 'on') { $env:SANJAKE_MNK = '1' }
if ($opt['fsr_fg_version'] -ne 'default') { $env:SANJAKE_FSR_FG_VERSION = $opt['fsr_fg_version'] }
if ($opt['gpu_debug'] -eq 'on') { $env:SANJAKE_D3D12_DRED = '1' }
if ($opt['pipeline_wait'] -ne 'full') { $env:SANJAKE_PIPELINE_WAIT_MS = $opt['pipeline_wait'] }
if ($opt['cpu_cores'] -ne 'fast') { $env:SANJAKE_CORES = $opt['cpu_cores'] }
if ($opt['compile_threads'] -ne 'default') { $env:SANJAKE_PRELOAD_THREADS = $opt['compile_threads'] }
if ($opt['leave_out'] -ne 'none') { $env:SANJAKE_LEAVE_OUT = $opt['leave_out'] }
if ($opt['fg_hudless'] -eq 'off') { $env:SANJAKE_FG_HUDLESS = '0' }
if ($opt['heap_nonuniform'] -ne 'default') { $env:SANJAKE_HEAP_NONUNIFORM = $opt['heap_nonuniform'] }
if ($opt['mesh_counts'] -eq 'exact') { $env:SANJAKE_MESH_COUNTS = 'exact' }
if ($opt['no_live_quads'] -eq 'off') { $env:SANJAKE_NO_LIVE_QUADS = '0' }
elseif ($opt['no_live_quads'] -ne 'default') { $env:SANJAKE_NO_LIVE_QUADS = $opt['no_live_quads'] }
if ($opt['amd_leave_out'] -ne 'default') { $env:SANJAKE_LEAVE_OUT = $opt['amd_leave_out'] }
if ($opt['defer_discards'] -eq 'on') { $env:SANJAKE_DEFER_DISCARDS = '1' }
$env:SANJAKE_PIPELINE_HOLD = if ($opt['pipelines_all'] -eq 'on') { 'all' } else { $opt['pipeline_hold'] }
if ($opt['fg_proxy'] -eq 'on') { $env:SANJAKE_FSR_FG_PROXY = '1' }
if ($xess) { $env:SANJAKE_XESS_FG = $opt['xess_fg']; $env:SANJAKE_XESS_PATH = Join-Path $bin 'xess' }
if ($opt['game_taa'] -eq 'keep') { $env:SANJAKE_KEEP_GAME_TAA = '1' }
if ($opt['antilag2'] -eq 'on') { $env:SANJAKE_ANTILAG2 = '1' }
if ($opt['antilag2'] -eq 'off') { $env:SANJAKE_ANTILAG2 = '0' }
if ($opt['heap_first_lane'] -eq 'on') { $env:SANJAKE_HEAP_FIRST_LANE = '1' }
if ($opt['heap_first_lane'] -eq 'off') { $env:SANJAKE_HEAP_FIRST_LANE = '0' }
if ($opt['audio_gain'] -ne 'default') { $env:SANJAKE_DSP_GAIN = $opt['audio_gain'] }
if ($opt['audio_reverb'] -eq 'off') { $env:SANJAKE_DSP_CONVOLVE = '0' }
if ($opt['byte_views'] -eq 'off') { $env:SANJAKE_BYTE_VIEWS = '0' }
if ($opt['shader_replace'] -eq 'off') { $env:SANJAKE_SHADER_REPLACE = '0' }
if ($opt['subrender_workers'] -ne 'default') { $env:SANJAKE_SUBRENDER_WORKERS = $opt['subrender_workers'] }
if ($opt['kept_mips_mb'] -ne 'default') { $env:SANJAKE_KEPT_MIPS_MB = $opt['kept_mips_mb'] }
if ($opt['pipeline_bg_threads'] -ne 'default') { $env:SANJAKE_PIPELINE_BACKGROUND_THREADS = $opt['pipeline_bg_threads'] }
$env:SANJAKE_NO_SPEED_DROP = '1'
$env:SANJAKE_STREAM_PRESSURE = '1'
$env:SANJAKE_DEFER_LISTS = '0'
$env:SANJAKE_HEAP_GAP = '4096'
$env:SANJAKE_COPY_MEMO = '1'
$env:SANJAKE_TEXTURE_AT_CACHE = '1'
$env:SANJAKE_PERF_OVERLAY = $opt.perf_overlay
if ($opt.card_times -eq 'on') { $env:SANJAKE_CARD_TIMES = '1' }
Set-EngineOptions $opt
if ($opt['fsr_version'] -eq 'modified') { Remove-Item -Path Env:SANJAKE_FSR_VERSION -ErrorAction SilentlyContinue }
if ($opt.mods -eq 'off') { $env:SANJAKE_NO_MODS = '1' }
if ($opt['weather_fix'] -eq 'on') { $env:SANJAKE_WEATHER_FIX = '1' }
foreach ($piece in ([string]$prefs.extra).Split(';')) {
    $item = $piece.Trim()
    if (-not $item) { continue }
    $name, $value = $item -split '=', 2 | ForEach-Object { $_.Trim() }
    if ($null -eq $value) { throw "launcher-ui.ini: variável extra inválida: $item" }
    $name = $name.ToUpperInvariant()
    if ($name -notmatch '^SANJAKE_[A-Z0-9_]+$') { throw "launcher-ui.ini: variável extra inválida: $item" }
    Set-Item -Path ("env:" + $name) -Value $value
}
if ($BenchMode -eq 'record') {
    if ($BenchSeconds -lt 0) { $BenchSeconds = 0 }
    $env:SANJAKE_BENCH_AUTO_RECORD = '1'
    $env:SANJAKE_BENCH_RECORD_SECONDS = "$BenchSeconds"
} elseif ($BenchMode -eq 'replay') {
    if ($BenchRoute -lt 1) { throw 'benchmark: rota inválida para reproduzir' }
    $env:SANJAKE_BENCH_RUNS = '1'
    $env:SANJAKE_BENCH_ROUTE = "$BenchRoute"
}
if ($BenchMode -and -not $env:SANJAKE_LOG) { $env:SANJAKE_LOG = 'info' }
if ($FrameTimes) {
    $parent = Split-Path -Parent $FrameTimes
    if ($parent) { New-Item -ItemType Directory -Force $parent | Out-Null }
    $env:RUST_FRAME_TIMES = $FrameTimes
}

$logs = Join-Path $here 'logs'
New-Item -ItemType Directory -Force $env:SANJAKE_CACHE_DIR, $env:SANJAKE_DATA_DIR, $logs | Out-Null
$log = Join-Path $logs 'play.log'
if ($BenchMode -and $BenchLog) { $log = $BenchLog }

# logs\system.log: the hardware and Windows of this PC, for bug reports (no user or machine names).
try {
    $gpu = Get-CimInstance Win32_VideoController | Where-Object { $_.Name -notmatch 'Basic|Virtual|Remote' }
    $cpu = (Get-CimInstance Win32_Processor | Select-Object -First 1).Name
    $os = Get-CimInstance Win32_OperatingSystem
    $sys = @(
        "graphics: " + (($gpu | ForEach-Object { "$($_.Name) (driver $($_.DriverVersion))" }) -join '; ')
        "cpu:      $cpu"
        ("ram:      {0:N1} GB, commit limit (RAM + page file) {1:N1} GB" -f ($os.TotalVisibleMemorySize / 1MB), ($os.TotalVirtualMemorySize / 1MB))
        "windows:  $($os.Caption) $($os.Version) (build $($os.BuildNumber))"
        "console:  Xbox Series $(if ($SeriesS) { 'S' } else { 'X' })"
        "options:  " + (($opt.Keys | Sort-Object | ForEach-Object { "$_=$($opt[$_])" }) -join ' ')
    )
    Set-Content -Path (Join-Path $logs 'system.log') -Value $sys -Encoding utf8
} catch { }
Set-Location $here
$args_ = @('run', "`"$title`"", '--execute')
if ($SeriesS) { $args_ += @('--console', 'series-s') }
if ($opt['card_budget'] -notin @('', 'default')) {
    if ($opt['card_budget'] -notmatch '^[0-9]{1,10}$' -or [long]$opt['card_budget'] -lt 512 -or [long]$opt['card_budget'] -gt [uint32]::MaxValue) {
        throw 'card_budget must be default or an integer of at least 512 MB'
    }
    $args_ += @('--card-budget', $opt['card_budget'])
}
if ($opt['stream_budget'] -ne 'default') { $args_ += @('--stream-budget', $opt['stream_budget']) }
$args_ += '--'
if (-not $Intro -and $opt.skip_intro -eq 'on') { $args_ += '-skipToIIS' }
Write-Host "game: $title, as an Xbox Series $(if ($SeriesS) { 'S' } else { 'X' })"
Write-Host "options.ini: frame rate $($opt['frame_rate']) (default: the game's settings, F10 or the launcher), stream budget $($opt['stream_budget'])"
Write-Host "log:  $log"
# If a newer cargo release build exists in target\release\sanjake.exe, sync it into bin\sanjake.exe automatically.
$builtExe = Join-Path $here 'target\release\sanjake.exe'
$binExe = Join-Path $bin 'sanjake.exe'
if ((Test-Path $builtExe) -and ((-not (Test-Path $binExe)) -or ((Get-Item $builtExe).LastWriteTimeUtc -gt (Get-Item $binExe).LastWriteTimeUtc))) {
    Copy-Item -LiteralPath $builtExe -Destination $binExe -Force
}
$p = Start-Process -FilePath $binExe -ArgumentList $args_ -NoNewWindow -PassThru `
    -RedirectStandardOutput $log -RedirectStandardError "$log.err"
$null = $p.Handle
if ($ReportStart -and -not $p.WaitForExit(1000)) {
    [Console]::Error.WriteLine('SANJAKE_STARTED')
}
$p.WaitForExit()
Get-Content "$log.err" | Add-Content $log
Remove-Item -LiteralPath "$log.err"
Write-Host "exit $($p.ExitCode)"
exit $p.ExitCode
