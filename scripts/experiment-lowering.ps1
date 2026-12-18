# Offline lowering-experiment harness: runs the shader translator over the
# game's shaders once per variant (one set of env vars each), then reports,
# for a target program, what changed and whether ANY other program changed
# outcome (a change must be local).
#
#   .\experiment-lowering.ps1 -Variants @(
#       @{ name = 'baseline'; env = @{} },
#       @{ name = 'join-off'; env = @{ SANJAKE_JOIN_EDGES = '0' } })
#
#   .\experiment-lowering.ps1 -AnalyzeOnly -Files logs\translate-before.txt,logs\translate-after.txt -Target 39f0e9aeb156a61c
#
# The full translate takes minutes a variant; --jobs uses every core.
param(
    [string]$Game = 'C:\GTA6',
    [string]$Target = '',
    [hashtable[]]$Variants = @(),
    [switch]$AnalyzeOnly,
    [string[]]$Files = @(),
    [int]$Jobs = 8,
    [switch]$Validate
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$exe = Join-Path $repo 'bin\sanjake.exe'

function Normalize($line) {
    ($line -replace "\x1b\[[0-9;]*m", '').Trim()
}

# Per file: failure categories with counts, and the target's own lines.
function Analyze($path) {
    $lines = Get-Content $path | ForEach-Object { Normalize $_ }
    $categories = [ordered]@{}
    $targetLines = @()
    foreach ($l in $lines) {
        $m = [regex]::Match($l, '^\s*(\d+)\s+(.+?)\s+\(e\.g\.')
        if ($m.Success) {
            $categories[$m.Groups[2].Value] = [int]$m.Groups[1].Value
            continue
        }
        if ($Target -and $l -match $Target) {
            # Keep the program's notes, without the per-run address prefix.
            $targetLines += ($l -replace '^.*?(?=#)', '')
        }
    }
    [pscustomobject]@{ Path = $path; Categories = $categories; Target = $targetLines }
}

if (-not $AnalyzeOnly) {
    if ($Variants.Count -eq 0) { throw 'give -Variants, or -AnalyzeOnly with -Files' }
    $Files = @()
    foreach ($variant in $Variants) {
        $saved = @{}
        foreach ($k in $variant.env.Keys) {
            $saved[$k] = [Environment]::GetEnvironmentVariable($k, 'Process')
            Set-Item -Path "env:$k" -Value $variant.env[$k]
        }
        try {
            $out = Join-Path $repo "logs\translate-$($variant.name).txt"
            Write-Host "translate [$($variant.name)] -> $out"
            # sanjake.exe logs to stderr: not an error for us.
            $ErrorActionPreference = 'Continue'
            $validateArg = if ($Validate) { @('--validate') } else { @() };
            & $exe translate $Game --list @validateArg --jobs $Jobs 2>&1 | Set-Content $out -Encoding utf8
            $ErrorActionPreference = 'Stop'
            $Files += $out
        } finally {
            foreach ($k in $saved.Keys) {
                if ($null -eq $saved[$k]) { Remove-Item "env:$k" -ErrorAction SilentlyContinue }
                else { Set-Item -Path "env:$k" -Value $saved[$k] }
            }
        }
    }
}

if ($Files.Count -eq 0) { throw 'nothing to analyze' }
$analyzed = $Files | ForEach-Object { Analyze $_ }
$first = $analyzed[0]

Write-Output ''
Write-Output ("{0,-24} {1,-12} {2}" -f 'file', 'failures', 'target lines')
foreach ($a in $analyzed) {
    $failures = ($a.Categories.Values | Measure-Object -Sum).Sum
    $name = [IO.Path]::GetFileNameWithoutExtension($a.Path)
    $delta = ''
    if ($a -ne $first) {
        $baseFailures = ($first.Categories.Values | Measure-Object -Sum).Sum
        if ($failures -ne $baseFailures) { $delta += " FAILURES $baseFailures -> $failures" }
        foreach ($k in $a.Categories.Keys) {
            if (-not $first.Categories.Contains($k) -or $first.Categories[$k] -ne $a.Categories[$k]) {
                $delta += " [$k]"
            }
        }
        if ($Target) {
            $before = $first.Target -join ' | '
            $after = $a.Target -join ' | '
            if ($before -ne $after) { $delta += ' TARGET CHANGED' } else { $delta += ' target same' }
        }
    }
    Write-Output ("{0,-24} {1,-12} {2}{3}" -f $name, $failures, $a.Target.Count, $delta)
}

if ($Target -and $analyzed.Count -gt 1) {
    Write-Output ''
    Write-Output "target $Target as the first file has it:"
    $first.Target | ForEach-Object { "  $_" }
}
