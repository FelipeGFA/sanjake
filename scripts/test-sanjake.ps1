$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
Push-Location $repo
try {
    & (Join-Path $repo 'launcher\build.cmd') test
    if ($LASTEXITCODE -ne 0) { throw 'cargo test falhou' }
    $tokens = $null
    $errors = $null
    foreach ($ps in @('bin\launch.ps1', 'scripts\run-benchmark.ps1', 'scripts\benchmark-report.ps1', 'profile_sampler.ps1')) {
        $errors = $null
        [void][System.Management.Automation.Language.Parser]::ParseFile((Join-Path $repo $ps), [ref]$tokens, [ref]$errors)
        if ($errors.Count -gt 0) { throw ("${ps}: " + $errors[0].Message) }
    }
    & (Join-Path $repo 'scripts\test-benchmark-series.ps1')
    node --check (Join-Path $repo 'launcher\ui\app.js')
    if ($LASTEXITCODE -ne 0) { throw 'app.js inválido' }
    node --check (Join-Path $repo 'launcher\ui\i18n.js')
    if ($LASTEXITCODE -ne 0) { throw 'i18n.js inválido' }
    $ver = (Get-Content (Join-Path $repo 'VERSION') -TotalCount 1).Trim()
    python (Join-Path $repo 'tools\release_notes.py') --tag "v$ver" --check
    if ($LASTEXITCODE -ne 0) { throw 'notas da versão atual ausentes em CHANGELOG.md/CHANGELOG.pt-BR.md' }
    'SANJAKE OK'
} finally {
    Pop-Location
}
