# Loaded by run-benchmark.ps1 after resolving the replay route and output paths.
function Get-BenchMedian($Values) {
    $sorted = @($Values | Where-Object { $null -ne $_ } | Sort-Object { [double]$_ })
    if (!$sorted.Count) { return }
    $mid = $sorted.Count -shr 1
    if ($sorted.Count % 2) { return $sorted[$mid] }
    return [Math]::Round(([double]$sorted[$mid-1] + $sorted[$mid]) / 2, 4)
}

function Get-BenchSummary($Attempts, $Requested) {
    $good = @($Attempts | Where-Object { $_.valid -and !$_.warmup })
    $series = [ordered]@{ requested=$Requested; valid=$good.Count; attempts=$Attempts }
    $result = [ordered]@{ reason='INCOMPLETE'; series=$series }
    if (!$good.Count) { return $result }
    if ($good.Count -eq $Requested) { $result.reason = 'RUN_OK' }
    $range = $good | Measure-Object averageFps -Minimum -Maximum
    $series.minFps = $range.Minimum
    $series.maxFps = $range.Maximum
    foreach ($key in 'averageFps','low1Fps','low01Fps','medianMs','p95Ms','p99Ms','worstMs','frames','durationSeconds') {
        $result[$key] = Get-BenchMedian ($good | ForEach-Object { $_.$key })
    }
    $series.fpsMad = Get-BenchMedian ($good | ForEach-Object { [Math]::Abs($_.averageFps - $result.averageFps) })
    foreach ($key in 'over33','over50','over100') {
        $series[$key+'PerMinute'] = Get-BenchMedian ($good | ForEach-Object {
            if ($null -ne $_.$key) { 60.0 * $_.$key / $_.durationSeconds }
        })
    }
    foreach ($key in 'memory','gpu') {
        $samples = @($good | ForEach-Object { $_.$key } | Where-Object { $_.samples -gt 0 })
        if ($samples.Count) {
            $result[$key] = @{}
            foreach ($field in $samples[0].PSObject.Properties.Name) {
                $result[$key][$field] = Get-BenchMedian ($samples | ForEach-Object { $_.$field })
            }
        }
    }
    return $result
}

function Get-BenchInputs {
    $built = Join-Path $repoRoot 'target\release\sanjake.exe'
    $exe = $gameExe
    if ((Test-Path $built) -and (!(Test-Path $exe) -or (Get-Item $built).LastWriteTimeUtc -gt (Get-Item $exe).LastWriteTimeUtc)) {
        $exe = $built
    }
    $inputs = [ordered]@{}
    foreach ($path in $exe,$routeFile,(Join-Path $repoRoot 'options.ini'),(Join-Path $repoRoot 'launcher.ini'),(Join-Path $repoRoot 'launcher-ui.ini')) {
        if (Test-Path -LiteralPath $path) { $inputs[(Split-Path $path -Leaf)] = (Get-FileHash -LiteralPath $path).Hash }
    }
    return $inputs
}

function Invoke-BenchmarkSeries([string]$Runner) {
    $inputs = Get-BenchInputs
    $lock = $inputs | ConvertTo-Json -Compress
    $attempts = @()
    $start = [DateTime]::UtcNow
    $first = if ($Warmup) { 0 } else { 1 }
    for ($i = $first; $i -le $Runs; $i++) {
        $label = if ($i -eq 0) { 'warmup' } else { 'run-{0:D2}' -f $i }
        $folder = Join-Path $RunDir $label
        $file = Join-Path $folder 'report.json'
        if (Test-Path -LiteralPath $folder) { throw "Existing benchmark folder: $folder" }
        $row = [pscustomobject]@{ reason='INPUT_CHANGED' }
        if ((Get-BenchInputs | ConvertTo-Json -Compress) -ceq $lock) {
            try {
                & $Runner -Mode replay -Route $Route -Tag "$Tag-$label" -RunDir $folder -ReportFile $file -Console $Console -Preset $Preset -MaxSeconds $MaxSeconds
                $row = Get-Content -LiteralPath $file -Raw -Encoding UTF8 | ConvertFrom-Json
                if ((Get-BenchInputs | ConvertTo-Json -Compress) -cne $lock) { $row.reason = 'INPUT_CHANGED' }
            } catch {
                $row = [pscustomobject]@{ reason='LAUNCH_FAILED'; error=$_.Exception.Message }
            }
        }
        $valid = $row.reason -eq 'RUN_OK' -and $row.metricsSource -eq 'engine' -and $row.route -eq $Route -and
            $row.frames -gt 0 -and $row.durationSeconds -gt 0 -and $row.averageFps -gt 0 -and $row.low1Fps -gt 0 -and $row.low01Fps -gt 0
        if (!$valid -and $row.reason -eq 'RUN_OK') { $row.reason = 'NO_FRAMES' }
        $row | Add-Member -NotePropertyMembers @{ index=$i; warmup=($i -eq 0); valid=$valid }
        $attempts += $row
        $report = Get-BenchSummary $attempts $Runs
        $report += @{ mode='replay'; route=$Route; routeFile=$routeFile; routeSaved=$true; console=$Console; preset=$Preset; tag=$Tag; inputs=$inputs
            startedUtc=$start.ToString('o'); finishedUtc=[DateTime]::UtcNow.ToString('o') }
        [IO.File]::WriteAllText($ReportFile, ($report | ConvertTo-Json -Depth 10), (New-Object System.Text.UTF8Encoding($false)))
        $attempts | Select-Object index,warmup,valid,reason,averageFps,low1Fps,low01Fps,p95Ms,p99Ms,worstMs,over33,over50,over100,durationSeconds,frames |
            Export-Csv -LiteralPath (Join-Path $RunDir 'series.csv') -NoTypeInformation -Encoding UTF8
        $summary = @(
            "SANJAKE benchmark - $Tag - route $Route - $($report.reason)"
            "Valid runs: $($report.series.valid)/$Runs"
            "Median FPS: $($report.averageFps)   1% low: $($report.low1Fps)   0.1% low: $($report.low01Fps)"
            "P95: $($report.p95Ms) ms   P99: $($report.p99Ms) ms   MAD: $($report.series.fpsMad) FPS"
            ($attempts | Format-Table index,warmup,valid,reason,averageFps,low1Fps,low01Fps,p99Ms | Out-String -Width 160)
        )
        $summary | Set-Content -LiteralPath (Join-Path $RunDir 'report.txt') -Encoding UTF8
        if (!$valid -and ($i -eq 0 -or $row.reason -notin 'CLOCK_STALLED','NO_FRAMES')) { break }
    }
    Write-Host "Series $($report.reason) $($report.series.valid)/$Runs - $ReportFile"
}
