# Compares harness logs by draw-count band and by every metric the logs carry:
# fps/ms per band, preparing/copies/GPU/copyback ms, dropped pipelines, present
# 95th/99th percentile medians and the HW_UTIL averages. Read-only.
# Usage: .\compare-metrics.ps1 -Logs logs\auto-a.log,logs\auto-b.log [-Bands 1500,2500,3500,4500,6000]
param(
    [Parameter(Mandatory = $true)][string[]]$Logs,
    [int[]]$Bands = @(1500, 2500, 3500, 4500, 6000),
    # Keeps only frames with fewer than this many pipelines still being made
    # (0 = keep all): a run that recompiles pipelines measures compilation too.
    [int]$MaxBeingMade = 0
)

function Read-Metrics($path) {
    $rows = @()
    $p95 = @()
    $p99 = @()
    $hw = $null
    foreach ($line in (Get-Content $path)) {
        $l = ($line -replace "`e\[[0-9;]*m", '')
        $m = [regex]::Match($l, '([\d.]+) fps, ([\d.]+) ms/frame \(([\d.]+) ms preparing: copies ([\d.]+) ms ([\d.]+) MB; ([\d.]+) ms on the GPU; ([\d.]+) ms copying back ([\d.]+) MB\), (\d+) draws/frame; dropped per frame: (\d+) without a host pipeline \((\d+) being made\)')
        if ($m.Success) {
            $rows += [pscustomobject]@{
                fps = [double]$m.Groups[1].Value; ms = [double]$m.Groups[2].Value
                preparing = [double]$m.Groups[3].Value; copies = [double]$m.Groups[4].Value
                copy_mb = [double]$m.Groups[5].Value; gpu = [double]$m.Groups[6].Value
                back = [double]$m.Groups[7].Value; back_mb = [double]$m.Groups[8].Value
                draws = [int]$m.Groups[9].Value; dropped = [int]$m.Groups[10].Value
                making = [int]$m.Groups[11].Value
            }
        }
        $p = [regex]::Match($l, 'times between presents over \d+ frames: .*95th percentile ([\d.]+), 99th ([\d.]+), longest')
        if ($p.Success) { $p95 += [double]$p.Groups[1].Value; $p99 += [double]$p.Groups[2].Value }
        $h = [regex]::Match($l, 'HW_UTIL: cpu_avg=([\d.]+)% gpu3d_avg=([\d.]+)% gpu_compute_avg=([\d.]+)% gpu_copy_avg=([\d.]+)%')
        if ($h.Success) {
            $hw = [pscustomobject]@{ cpu = [double]$h.Groups[1].Value; gpu3d = [double]$h.Groups[2].Value
                gpu_compute = [double]$h.Groups[3].Value; gpu_copy = [double]$h.Groups[4].Value }
        }
    }
    [pscustomobject]@{ rows = $rows; p95 = $p95; p99 = $p99; hw = $hw }
}

function Median($values) {
    $s = @($values | Sort-Object)
    if ($s.Count -eq 0) { return $null }
    if ($s.Count % 2) { return [math]::Round($s[[int]($s.Count / 2)], 2) }
    return [math]::Round(($s[$s.Count / 2 - 1] + $s[$s.Count / 2]) / 2, 2)
}

$data = @{}
foreach ($log in $Logs) {
    if (-not (Test-Path $log)) { throw "no log: $log" }
    $d = Read-Metrics $log
    if ($MaxBeingMade -gt 0) {
        $d.rows = @($d.rows | Where-Object { $_.making -lt $MaxBeingMade })
    }
    $data[$log] = $d
}

$head = 'band'.PadRight(12)
foreach ($log in $Logs) { $head += ' | ' + (Split-Path -Leaf $log).PadRight(30) }
Write-Output $head
for ($i = 0; $i -lt $Bands.Count - 1; $i++) {
    $lo = $Bands[$i]; $hi = $Bands[$i + 1]
    $row = ("$lo-$hi").PadRight(12)
    foreach ($log in $Logs) {
        $x = $data[$log].rows | Where-Object { $_.draws -ge $lo -and $_.draws -lt $hi -and $_.draws -gt 500 }
        $cell = if ($x) { "med $(Median $x.fps) fps ($(Median $x.ms) ms) n=$($x.Count)" } else { '-' }
        $row += ' | ' + $cell.PadRight(30)
    }
    Write-Output $row
}
$row = 'all (>500)'.PadRight(12)
foreach ($log in $Logs) {
    $x = $data[$log].rows | Where-Object { $_.draws -gt 500 }
    $cell = if ($x) { "med $(Median $x.fps) fps ($(Median $x.ms) ms) n=$($x.Count)" } else { '-' }
    $row += ' | ' + $cell.PadRight(30)
}
Write-Output $row

Write-Output ''
$mh = 'metric (median over frames >500 draws)'.PadRight(34); foreach ($log in $Logs) { $mh += ' | ' + (Split-Path -Leaf $log).PadRight(30) }; Write-Output $mh
foreach ($metric in @(
    @{ n = 'preparing ms'; f = { $d = $args[0]; $x = $d.rows | Where-Object { $_.draws -gt 500 }; Median $x.preparing } },
    @{ n = 'copies ms'; f = { $d = $args[0]; $x = $d.rows | Where-Object { $_.draws -gt 500 }; Median $x.copies } },
    @{ n = 'copies MB'; f = { $d = $args[0]; $x = $d.rows | Where-Object { $_.draws -gt 500 }; Median $x.copy_mb } },
    @{ n = 'GPU ms'; f = { $d = $args[0]; $x = $d.rows | Where-Object { $_.draws -gt 500 }; Median $x.gpu } },
    @{ n = 'copyback ms'; f = { $d = $args[0]; $x = $d.rows | Where-Object { $_.draws -gt 500 }; Median $x.back } },
    @{ n = 'dropped (median)'; f = { $d = $args[0]; $x = $d.rows | Where-Object { $_.draws -gt 500 }; Median $x.dropped } },
    @{ n = 'being made (median)'; f = { $d = $args[0]; $x = $d.rows | Where-Object { $_.draws -gt 500 }; Median $x.making } },
    @{ n = 'present p95 ms (median)'; f = { Median $args[0].p95 } },
    @{ n = 'present p99 ms (median)'; f = { Median $args[0].p99 } }
)) {
    $line = $metric.n.PadRight(34)
    foreach ($log in $Logs) { $v = & $metric.f $data[$log]; $line += ' | ' + ("$v").PadRight(30) }
    Write-Output $line
}
$line = 'HW cpu / gpu3d / copy %'.PadRight(34)
foreach ($log in $Logs) {
    $h = $data[$log].hw
    $v = if ($h) { "$($h.cpu) / $($h.gpu3d) / $($h.gpu_copy)" } else { '-' }
    $line += ' | ' + $v.PadRight(30)
}
Write-Output $line

