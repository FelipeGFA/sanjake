# Compares harness logs by draw-count band: fps and ms/frame per band, and
# the present percentiles where the log has them. Usage:
#   .\compare-fps.ps1 -Logs logs\auto-a.log,logs\auto-b.log [-Bands 1500,2500,3500,4500,6000]
# Reads only; prints one column per log.
param(
    [Parameter(Mandatory = $true)][string[]]$Logs,
    [int[]]$Bands = @(1500, 2500, 3500, 4500, 6000)
)

function Read-Fps($path) {
    Get-Content $path | Select-String -Pattern '(\d+(\.\d+)?) fps, ' | ForEach-Object {
        $l = ($_.Line -replace "`e\[[0-9;]*m", '')
        $m = [regex]::Match($l, '([\d.]+) fps, ([\d.]+) ms/frame.*?(\d+) draws/frame')
        if ($m.Success) {
            [pscustomobject]@{
                fps   = [double]$m.Groups[1].Value
                ms    = [double]$m.Groups[2].Value
                draws = [int]$m.Groups[3].Value
            }
        }
    }
}

function Median($values) {
    $s = @($values | Sort-Object)
    if ($s.Count -eq 0) { return '-' }
    if ($s.Count % 2) { return [math]::Round($s[[int]($s.Count / 2)], 1) }
    return [math]::Round(($s[$s.Count / 2 - 1] + $s[$s.Count / 2]) / 2, 1)
}

$data = @{}
foreach ($log in $Logs) {
    if (-not (Test-Path $log)) { throw "no log: $log" }
    $data[$log] = Read-Fps $log
}

$head = 'band'.PadRight(12)
foreach ($log in $Logs) { $head += ' | ' + (Split-Path -Leaf $log).PadRight(28) }
Write-Output $head
for ($i = 0; $i -lt $Bands.Count - 1; $i++) {
    $lo = $Bands[$i]; $hi = $Bands[$i + 1]
    $row = ("$lo-$hi").PadRight(12)
    foreach ($log in $Logs) {
        $x = $data[$log] | Where-Object { $_.draws -ge $lo -and $_.draws -lt $hi -and $_.draws -gt 500 }
        $cell = if ($x) { "med $(Median $x.fps) fps ($(Median $x.ms) ms) n=$($x.Count)" } else { '-' }
        $row += ' | ' + $cell.PadRight(28)
    }
    Write-Output $row
}
$row = 'all (>500)'.PadRight(12)
foreach ($log in $Logs) {
    $x = $data[$log] | Where-Object { $_.draws -gt 500 }
    $cell = if ($x) { "med $(Median $x.fps) fps ($(Median $x.ms) ms) n=$($x.Count)" } else { '-' }
    $row += ' | ' + $cell.PadRight(28)
}
Write-Output $row
