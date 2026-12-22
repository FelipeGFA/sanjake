# Compare completed series. A2 is an optional repeat of A to expose run-to-run noise.
param(
    [Parameter(Mandatory)][string]$Baseline,
    [Parameter(Mandatory)][string]$Candidate,
    [string]$Control
)
$ErrorActionPreference = 'Stop'
function Read-BenchSeries([string]$Path) {
    if (Test-Path -LiteralPath $Path -PathType Container) { $Path = Join-Path $Path 'report.json' }
    $r = Get-Content -LiteralPath $Path -Encoding UTF8 -Raw | ConvertFrom-Json
    if ($r.reason -ne 'RUN_OK' -or !$r.inputs.'sanjake.exe' -or !$r.inputs."route-$($r.route).txt" -or
        !$r.series.requested -or $r.series.valid -ne $r.series.requested) { throw "Incomplete series: $Path" }
    return $r
}
function Compare-BenchSeries($A, $B, $Role) {
    $aKeys = @($A.inputs.PSObject.Properties.Name)
    $bKeys = @($B.inputs.PSObject.Properties.Name)
    if (($A.route -ne $B.route) -or ($A.console -ne $B.console) -or ($A.series.requested -ne $B.series.requested) -or
        ($A.series.attempts[0].warmup -ne $B.series.attempts[0].warmup) -or
        (Compare-Object $aKeys $bKeys)) { throw 'Route, inputs, warmup or run count mismatch' }
    foreach ($k in $aKeys) {
        if ($k -eq 'sanjake.exe' -and $Role -eq 'B') { continue }
        if ($A.inputs.$k -ne $B.inputs.$k) { throw "Input mismatch: $k" }
    }
    $diff = [ordered]@{ role=$Role; baseline=$A.tag; compared=$B.tag }
    foreach ($k in 'averageFps','low1Fps','low01Fps','p95Ms','p99Ms') {
        if ($A.$k -gt 0 -and $B.$k -gt 0) {
            $diff[$k+'Pct'] = [Math]::Round(100.0 * ($B.$k - $A.$k) / $A.$k, 3)
        }
    }
    foreach ($k in 'over50PerMinute','over100PerMinute') {
        if ($null -ne $A.series.$k -and $null -ne $B.series.$k) {
            $diff[$k+'Delta'] = [Math]::Round(($B.series.$k - $A.series.$k), 3)
        }
    }
    [pscustomobject]$diff
}
$base = Read-BenchSeries $Baseline
if ($Control) { Compare-BenchSeries $base (Read-BenchSeries $Control) 'A2' }
Compare-BenchSeries $base (Read-BenchSeries $Candidate) 'B'
