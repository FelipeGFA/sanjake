<#
  Makes a folder ready to play from a release build of this repository:

    <Out>\SANJAKE.exe                 SANJAKE.exe in the repo root (Tauri launcher)
    <Out>\WebView2Loader.dll          beside the launcher when the build provides it
    <Out>\SANJAKE.cmd / launcher.cmd  opens the launcher
    <Out>\configure.cmd, series-*.cmd  launcher helpers
    <Out>\bin\sanjake.exe             target\release\sanjake.exe (the compatibility layer)
    <Out>\bin\shader-replace\         target\shader-replace (compiled replacement shaders)
    <Out>\bin\launch.ps1, ...         launcher backend scripts and settings list
    <Out>\README.md, README.pt-BR.md, LICENSE, BUILD.txt
    <Out>\bin\D3D12\ , bin\fsr\ , bin\dlss\ , bin\sdl\   runtime DLLs (copied when present
                                                           or fetched with -FetchDeps)

  Usage:  cargo build --release -p sanjake
          launcher\build.cmd build
          powershell -ExecutionPolicy Bypass -File tools\package.ps1 -Out dist\SANJAKE -Version v0.1.1 -FetchDeps
#>
param(
    [Parameter(Mandatory = $true)][string]$Out,
    [string]$Version = '',
    [switch]$FetchDeps
)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$repo = Split-Path -Parent $PSScriptRoot

$exe = Join-Path $repo 'target\release\sanjake.exe'
if (-not (Test-Path -LiteralPath $exe)) { throw "no ${exe}: run 'cargo build --release -p sanjake' first" }

$launcher = Join-Path $repo 'SANJAKE.exe'
if (-not (Test-Path -LiteralPath $launcher)) {
    $candidate = Join-Path $repo 'launcher\src-tauri\target\release\sanjake-launcher.exe'
    if (Test-Path -LiteralPath $candidate) { $launcher = $candidate }
    else { throw "no ${launcher}: run 'launcher\build.cmd build' first" }
}

$replace = Join-Path $repo 'target\shader-replace'
if (-not (Test-Path -LiteralPath $replace) -or -not (Get-ChildItem -LiteralPath $replace -Filter '*.dxil' -ErrorAction SilentlyContinue)) {
    $replace = Join-Path $repo 'bin\shader-replace'
}
if (-not (Test-Path -LiteralPath $replace)) { throw "no replacement shaders in target\shader-replace or bin\shader-replace" }

if (-not $Version) {
    try { $Version = (& git -C $repo describe --tags --always --dirty 2>$null | Select-Object -First 1) } catch { }
    if (-not $Version) { $Version = 'dev' }
}
$commit = ''
try { $commit = (& git -C $repo rev-parse --short HEAD 2>$null | Select-Object -First 1) } catch { }

if (Test-Path -LiteralPath $Out) { Remove-Item -LiteralPath $Out -Recurse -Force }
$bin = Join-Path $Out 'bin'
New-Item -ItemType Directory -Force -Path $bin | Out-Null

function Copy-Necessary([string]$From, [string]$To) {
    if (-not (Test-Path -LiteralPath $From)) { throw "missing file: $From" }
    New-Item -ItemType Directory -Force -Path (Split-Path -Parent $To) | Out-Null
    Copy-Item -LiteralPath $From -Destination $To -Force
}

# Core binaries and backend scripts.
Copy-Necessary $exe (Join-Path $bin 'sanjake.exe')
Copy-Necessary $launcher (Join-Path $Out 'SANJAKE.exe')
$targetReplace = Join-Path $bin 'shader-replace'
if (Test-Path -LiteralPath $targetReplace) { Remove-Item -LiteralPath $targetReplace -Recurse -Force }
Copy-Item -LiteralPath $replace -Destination $targetReplace -Recurse

$loader = Join-Path $repo 'WebView2Loader.dll'
if (-not (Test-Path -LiteralPath $loader)) {
    $loader = Join-Path $repo 'launcher\src-tauri\target\release\WebView2Loader.dll'
}
if (Test-Path -LiteralPath $loader) {
    Copy-Necessary $loader (Join-Path $Out 'WebView2Loader.dll')
} else {
    Write-Warning 'WebView2Loader.dll not found; the MSVC launcher build may not need it'
}

foreach ($f in 'SANJAKE.cmd', 'launcher.cmd', 'configure.cmd', 'series-s.cmd', 'series-x.cmd', 'LICENSE', 'README.md', 'README.pt-BR.md', 'launcher\ui\costa.svg', 'docs\environment-variables.md') {
    Copy-Necessary (Join-Path $repo $f) (Join-Path $Out $f)
}
foreach ($f in 'configure.ps1', 'launch.ps1', 'sanjake-engine.ps1', 'sanjake-ps5-pro.psd1', 'sanjake-settings.txt') {
    Copy-Necessary (Join-Path $repo "bin\$f") (Join-Path $bin $f)
}
$scripts = Join-Path $repo 'scripts'
if (Test-Path -LiteralPath $scripts) {
    New-Item -ItemType Directory -Force -Path (Join-Path $Out 'scripts') | Out-Null
    Get-ChildItem -LiteralPath $scripts -Filter '*.ps1' -File | ForEach-Object {
        Copy-Item -LiteralPath $_.FullName -Destination (Join-Path $Out 'scripts') -Force
    }
    foreach ($f in 'suite.py', 'visual.py', 'LICENSE') {
        Copy-Necessary (Join-Path $scripts "virage\$f") (Join-Path $Out "scripts\virage\$f")
    }
    Copy-Item -LiteralPath (Join-Path $scripts 'virage\zones') -Destination (Join-Path $Out 'scripts\virage\zones') -Recurse
    Copy-Necessary (Join-Path $repo 'profile_sampler.ps1') (Join-Path $Out 'profile_sampler.ps1')
}

# Copy runtime DLLs already present in the working tree (local builds), then optionally fetch
# any that are missing from their official sources.
$repoBin = Join-Path $repo 'bin'
foreach ($sub in 'D3D12', 'fsr', 'dlss', 'dlss-310.5.3', 'dlss-3.7.20', 'xess', 'sdl', 'streamline') {
    $src = Join-Path $repoBin $sub
    if (Test-Path -LiteralPath $src -PathType Container) {
        $dst = Join-Path $bin $sub
        New-Item -ItemType Directory -Force -Path $dst | Out-Null
        Get-ChildItem -LiteralPath $src -File | Where-Object { $_.Extension -in '.dll', '.txt', '.json' } | ForEach-Object {
            Copy-Item -LiteralPath $_.FullName -Destination $dst -Force
        }
    }
}
if (Test-Path -LiteralPath (Join-Path $repoBin 'SDL3.dll')) {
    Copy-Item -LiteralPath (Join-Path $repoBin 'SDL3.dll') -Destination $bin -Force
}
if ($FetchDeps) {
    & (Join-Path $PSScriptRoot 'fetch-deps.ps1') -BinDir $bin
}

foreach ($sub in 'D3D12', 'fsr', 'dlss', 'xess', 'sdl') {
    $d = Join-Path $bin $sub
    if (-not (Test-Path -LiteralPath $d)) { New-Item -ItemType Directory -Force -Path $d | Out-Null }
}
$notes = @{
    'D3D12' = "Microsoft DirectX 12 Agility SDK 1.620.2: D3D12Core.dll and d3d12SDKLayers.dll`r`nfrom the NuGet package Microsoft.Direct3D.D3D12, build/native/bin/x64.`r`nRun tools\fetch-deps.ps1 if these files are missing.`r`n"
    'fsr' = "AMD FidelityFX SDK v2.4.0 signed DLLs (FSR upscaler and frame generation):`r`namd_fidelityfx_loader_dx12.dll, amd_fidelityfx_upscaler_dx12.dll, amd_fidelityfx_framegeneration_dx12.dll.`r`nRun tools\fetch-deps.ps1 if these files are missing.`r`n"
    'dlss' = "NVIDIA DLSS 310.9.16 DLLs (optional, NVIDIA RTX cards only):`r`nnvngx_dlss.dll, nvngx_dlssg.dll, nvngx_dlssd.dll.`r`nRun tools\fetch-deps.ps1 if these files are missing.`r`n"
    'xess' = "Intel XeSS SDK 3.0.2 frame generation DLLs (optional):`r`nlibxess_fg.dll, libxell.dll, LICENSE-XeSS.txt.`r`nRun tools\fetch-deps.ps1 or use the launcher's Support page (Obter) if these files are missing.`r`n"
    'sdl' = "SDL3 3.4.22 SDL3.dll (optional, controllers XInput does not see).`r`nRun tools\fetch-deps.ps1 if this file is missing.`r`n"
}
foreach ($sub in $notes.Keys) {
    Set-Content -LiteralPath (Join-Path (Join-Path $bin $sub) 'WHAT-GOES-HERE.txt') -Value $notes[$sub] -Encoding utf8
}

$build = @"
SANJAKE $Version
commit: $commit
built: $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')
"@
Set-Content -LiteralPath (Join-Path $Out 'BUILD.txt') -Value $build -Encoding utf8
$verText = $Version -replace '^[vV]', ''
Set-Content -LiteralPath (Join-Path $Out 'VERSION') -Value $verText -Encoding ascii
Write-Host "Ready: $Out"
