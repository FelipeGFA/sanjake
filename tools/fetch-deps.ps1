# Downloads the runtime DLLs SANJAKE needs from their official sources into a bin folder,
# checking every file against its pinned SHA-256 (the same files and hashes the Clancy
# launcher's deps.rs uses). Files already present with the right hash are kept.
param([string]$BinDir = '')

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$repo = Split-Path -Parent $PSScriptRoot
if (-not $BinDir) { $BinDir = Join-Path $repo 'bin' }
New-Item -ItemType Directory -Force -Path $BinDir | Out-Null

$temp = Join-Path ([IO.Path]::GetTempPath()) ('sanjake-deps-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force -Path $temp | Out-Null
try {
    function Get-Sha([string]$Path) {
        (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToUpperInvariant()
    }
    function Save-Checked([string]$Url, [string]$To, [string]$Sha, [string]$Label) {
        if (Test-Path -LiteralPath $To) {
            if ((Get-Sha $To) -eq $Sha) { Write-Host "${Label}: already present"; return }
            Remove-Item -LiteralPath $To -Force
        }
        New-Item -ItemType Directory -Force -Path (Split-Path -Parent $To) | Out-Null
        $part = "$To.part"
        try {
            Invoke-WebRequest -Uri $Url -OutFile $part -UseBasicParsing
            if ((Get-Sha $part) -ne $Sha) { throw "SHA-256 mismatch for $Label" }
            Move-Item -LiteralPath $part -Destination $To -Force
        } finally {
            if (Test-Path -LiteralPath $part) { Remove-Item -LiteralPath $part -Force -ErrorAction SilentlyContinue }
        }
        Write-Host "${Label}: installed"
    }
    function Expand-Checked([string]$Name, [string]$Url, [string]$Sha, [string[]]$Members) {
        $pkg = Join-Path $temp $Name
        Invoke-WebRequest -Uri $Url -OutFile $pkg -UseBasicParsing
        if ((Get-Sha $pkg) -ne $Sha) { throw "SHA-256 mismatch for $Name" }
        $dir = Join-Path $temp ($Name + '.d')
        if (Test-Path -LiteralPath $dir) { Remove-Item -LiteralPath $dir -Recurse -Force }
        Expand-Archive -LiteralPath $pkg -DestinationPath $dir -Force
        foreach ($m in $Members) {
            if (-not (Test-Path -LiteralPath (Join-Path $dir $m))) { throw "$m is not in $Name" }
        }
        return $dir
    }

    # DirectX 12 Agility SDK 1.620.2 (Microsoft redistributable, NuGet package).
    $d3d = Join-Path $BinDir 'D3D12'
    New-Item -ItemType Directory -Force -Path $d3d | Out-Null
    if (-not ((Test-Path (Join-Path $d3d 'D3D12Core.dll')) -and ((Get-Sha (Join-Path $d3d 'D3D12Core.dll')) -eq '70A6D47D335B4A15180544C01A35B84474522A369DC582D85FE057313A3AEAA0'))) {
        $dir = Expand-Checked 'Microsoft.Direct3D.D3D12.1.620.2.zip' `
            'https://www.nuget.org/api/v2/package/Microsoft.Direct3D.D3D12/1.620.2' `
            '70489669C2BBEAF318B62D72B0AC3E753D521387BFC848C9763791C4E920BFCC' `
            @('build/native/bin/x64/D3D12Core.dll', 'build/native/bin/x64/d3d12SDKLayers.dll')
        Copy-Item -LiteralPath (Join-Path $dir 'build/native/bin/x64/D3D12Core.dll') -Destination $d3d -Force
        Copy-Item -LiteralPath (Join-Path $dir 'build/native/bin/x64/d3d12SDKLayers.dll') -Destination $d3d -Force
        if ((Get-Sha (Join-Path $d3d 'D3D12Core.dll')) -ne '70A6D47D335B4A15180544C01A35B84474522A369DC582D85FE057313A3AEAA0') { throw 'D3D12Core.dll SHA-256 mismatch' }
        if ((Get-Sha (Join-Path $d3d 'd3d12SDKLayers.dll')) -ne '3140822F550003D322B0A0681E0C40AF7364C561296A1D7EEB96B3258C9CD32D') { throw 'd3d12SDKLayers.dll SHA-256 mismatch' }
        Write-Host 'Agility SDK: installed'
    } else {
        Write-Host 'Agility SDK: already present'
    }

    # AMD FidelityFX SDK v2.4.0 signed DLLs (FSR upscaling / frame generation).
    $fsr = Join-Path $BinDir 'fsr'
    $fsrBase = 'https://raw.githubusercontent.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/v2.4.0/Kits/FidelityFX/signedbin/'
    Save-Checked "${fsrBase}amd_fidelityfx_loader_dx12.dll" (Join-Path $fsr 'amd_fidelityfx_loader_dx12.dll') 'E2191D3C0828BE45EB8AFFD4E3EC0378F2293ADC345B772A7170EDCF3B021ECB' 'FSR loader'
    Save-Checked "${fsrBase}amd_fidelityfx_upscaler_dx12.dll" (Join-Path $fsr 'amd_fidelityfx_upscaler_dx12.dll') 'AAD4FCCCCB29084A655F9A4F9F613BD22C8C03FB4A0F8840148CC6543B4CCACE' 'FSR upscaler'
    Save-Checked "${fsrBase}amd_fidelityfx_framegeneration_dx12.dll" (Join-Path $fsr 'amd_fidelityfx_framegeneration_dx12.dll') 'E6843252F58B0341A0D80F6A20BC0D840643EE95BC48C22CAC08745344577BB6' 'FSR frame generation'

    # NVIDIA DLSS 310.9.16 (upscaling, frame generation and ray reconstruction).
    $dlss = Join-Path $BinDir 'dlss'
    $dlssBase = 'https://raw.githubusercontent.com/NVIDIA/DLSS/v310.9.16/lib/Windows_x86_64/rel/'
    Save-Checked "${dlssBase}nvngx_dlss.dll" (Join-Path $dlss 'nvngx_dlss.dll') 'D00B5B0AB29C3CA101B70C3A5ECB3A01B7EF33766A3383A28A18623083E6123E' 'DLSS'
    Save-Checked "${dlssBase}nvngx_dlssg.dll" (Join-Path $dlss 'nvngx_dlssg.dll') '8D59D49B36410DD6B62FEF2503A5871D347415BD85D943FA0848563A95DD50C7' 'DLSS frame generation'
    Save-Checked "${dlssBase}nvngx_dlssd.dll" (Join-Path $dlss 'nvngx_dlssd.dll') 'B49435AE346F227FEAFE7BBE937D88277EA0EE7323975EC06488F377FDB46CEE' 'DLSS ray reconstruction'

    # Intel XeSS 3.0.2 frame generation (SDK zip, 77 MB; only two DLLs and Intel's licence kept).
    $xess = Join-Path $BinDir 'xess'
    New-Item -ItemType Directory -Force -Path $xess | Out-Null
    if (-not ((Test-Path (Join-Path $xess 'libxess_fg.dll')) -and ((Get-Sha (Join-Path $xess 'libxess_fg.dll')) -eq 'EC5E0C65E075570C6EDE72618BB666D0BE0C2E10B2EA9762C0FE8CB8E375AB27') -and (Test-Path (Join-Path $xess 'libxell.dll')) -and ((Get-Sha (Join-Path $xess 'libxell.dll')) -eq 'D2030DCD694FDA8F2EC7E044B13E6DB8F0B56D4BA9113A5EFAD334E3F3DED8C7'))) {
        $dir = Expand-Checked 'XeSS_SDK_3.0.2.zip' `
            'https://github.com/intel/xess/releases/download/v3.0.2/XeSS_SDK_3.0.2.zip' `
            '88B8A373F30E33F3558A77A93E634F11B8132FC3047EA1A8EDEEAD32B8471990' `
            @('bin/libxess_fg.dll', 'bin/libxell.dll', 'LICENSE.txt')
        Copy-Item -LiteralPath (Join-Path $dir 'bin/libxess_fg.dll') -Destination $xess -Force
        Copy-Item -LiteralPath (Join-Path $dir 'bin/libxell.dll') -Destination $xess -Force
        Copy-Item -LiteralPath (Join-Path $dir 'LICENSE.txt') -Destination (Join-Path $xess 'LICENSE-XeSS.txt') -Force
        if ((Get-Sha (Join-Path $xess 'libxess_fg.dll')) -ne 'EC5E0C65E075570C6EDE72618BB666D0BE0C2E10B2EA9762C0FE8CB8E375AB27') { throw 'libxess_fg.dll SHA-256 mismatch' }
        if ((Get-Sha (Join-Path $xess 'libxell.dll')) -ne 'D2030DCD694FDA8F2EC7E044B13E6DB8F0B56D4BA9113A5EFAD334E3F3DED8C7') { throw 'libxell.dll SHA-256 mismatch' }
        Write-Host 'XeSS: installed'
    } else {
        Write-Host 'XeSS: already present'
    }

    # SDL3 3.4.22, for controllers XInput does not see (Switch Pro, 8BitDo and others).
    $sdl = Join-Path $BinDir 'sdl'
    if (Test-Path -LiteralPath $sdl -PathType Leaf) { Remove-Item -LiteralPath $sdl -Force }
    New-Item -ItemType Directory -Force -Path $sdl | Out-Null
    if (-not ((Test-Path (Join-Path $sdl 'SDL3.dll')) -and ((Get-Sha (Join-Path $sdl 'SDL3.dll')) -eq '6CFFCF8ABEA2D0368AC7685E1E9BDF02A4F8D02BC33F623801F5898DE70C9AA1'))) {
        $dir = Expand-Checked 'SDL3-3.4.22-win32-x64.zip' `
            'https://github.com/libsdl-org/SDL/releases/download/release-3.4.22/SDL3-3.4.22-win32-x64.zip' `
            '274A51D063F1E66DC4A529AF80E52E5F9DE382BE3F045B84F0560D76B277F417' `
            @('SDL3.dll', 'LICENSE.txt')
        Copy-Item -LiteralPath (Join-Path $dir 'SDL3.dll') -Destination $sdl -Force
        Copy-Item -LiteralPath (Join-Path $dir 'LICENSE.txt') -Destination (Join-Path $sdl 'LICENSE.txt') -Force
        if ((Get-Sha (Join-Path $sdl 'SDL3.dll')) -ne '6CFFCF8ABEA2D0368AC7685E1E9BDF02A4F8D02BC33F623801F5898DE70C9AA1') { throw 'SDL3.dll SHA-256 mismatch' }
        Write-Host 'SDL3: installed'
    } else {
        Write-Host 'SDL3: already present'
    }
} finally {
    if (Test-Path -LiteralPath $temp) { Remove-Item -LiteralPath $temp -Recurse -Force -ErrorAction SilentlyContinue }
}
