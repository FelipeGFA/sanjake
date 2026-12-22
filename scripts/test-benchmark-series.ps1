$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'benchmark-series.ps1')
$attempts = @(
    [pscustomobject]@{ valid=$true; warmup=$true; averageFps=100 }
    [pscustomobject]@{ valid=$false; warmup=$false; averageFps=500; reason='CLOCK_STALLED' }
    [pscustomobject]@{ valid=$true; warmup=$false; averageFps=30; durationSeconds=30; over50=4 }
    [pscustomobject]@{ valid=$true; warmup=$false; averageFps=40; durationSeconds=60; over50=2 }
)
$r = Get-BenchSummary $attempts 3
if ($r.reason -ne 'INCOMPLETE' -or $r.series.valid -ne 2 -or $r.averageFps -ne 35 -or
    $r.series.fpsMad -ne 5 -or $r.series.over50PerMinute -ne 5) { throw 'Invalid aggregate' }
$r = Get-BenchSummary $attempts[0..1] 1
if ($r.series.valid -or $null -ne $r.averageFps) { throw 'Invalid runs scored' }
$r = Get-BenchSummary $attempts[2..3] 2
if ($r.reason -ne 'RUN_OK' -or (Get-BenchMedian @(20,2,10)) -ne 10) { throw 'Median or completion error' }
function Invoke-FixtureReplay {
    param($Mode,$Route,$Tag,$RunDir,$ReportFile,$Console,$Preset,$MaxSeconds)
    New-Item -ItemType Directory -Path $RunDir | Out-Null
    $fps = if ($Tag -like '*warmup') { 90 } else { 30 }
    @{ route=$Route; metricsSource='engine'; reason='RUN_OK'; averageFps=$fps; low1Fps=20; low01Fps=10
        frames=1800; durationSeconds=60; over50=4; over100=1; p95Ms=40; p99Ms=60 } |
        ConvertTo-Json | Set-Content -LiteralPath $ReportFile -Encoding UTF8
}
$repoRoot = Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString())
New-Item -ItemType Directory -Path $repoRoot | Out-Null
try {
    $RunDir = $repoRoot
    $Tag = 'fixture'
    $Route = 1
    $Warmup = $true
    $Runs = 2
    $gameExe = Join-Path $repoRoot 'sanjake.exe'
    $routeFile = Join-Path $repoRoot 'route-1.txt'
    $ReportFile = Join-Path $repoRoot 'report.json'
    'fixture' | Set-Content -LiteralPath $gameExe,$routeFile
    Invoke-BenchmarkSeries -Runner Invoke-FixtureReplay
    $data = Get-Content -LiteralPath $ReportFile -Raw | ConvertFrom-Json
    if ($data.averageFps -ne 30 -or $data.series.attempts.Count -ne 3 -or
        !(Test-Path (Join-Path $repoRoot 'report.txt'))) { throw 'Warmup or output error' }
    $compare = Join-Path $PSScriptRoot 'compare-benchmark-series.ps1'
    $diff = & $compare -Baseline $repoRoot -Control $repoRoot -Candidate $repoRoot
    if ($diff.Count -ne 2 -or $diff[1].averageFpsPct -ne 0) { throw 'Invalid comparison' }
    $data.inputs.'route-1.txt' = 'changed'
    $other = Join-Path $repoRoot 'other.json'
    $data | ConvertTo-Json -Depth 10 | Set-Content -LiteralPath $other -Encoding UTF8
    try { & $compare -Baseline $repoRoot -Candidate $other; throw 'Mismatch accepted' }
    catch { if ($_.Exception.Message -notlike 'Input mismatch*') { throw } }
} finally {
    if ((Split-Path $repoRoot -Parent) -eq [IO.Path]::GetTempPath().TrimEnd('\')) {
        Remove-Item -LiteralPath $repoRoot -Recurse -Force
    }
}
Write-Host 'Benchmark series tests passed'
