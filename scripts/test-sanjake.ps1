$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
Push-Location $repo
try {
    & (Join-Path $repo 'launcher\build.cmd') test
    if ($LASTEXITCODE -ne 0) { throw 'cargo test falhou' }
    $tokens = $null
    $errors = $null
    [void][System.Management.Automation.Language.Parser]::ParseFile((Join-Path $repo 'bin\launch.ps1'), [ref]$tokens, [ref]$errors)
    if ($errors.Count -gt 0) { throw ("bin\launch.ps1: " + $errors[0].Message) }
    node --check (Join-Path $repo 'launcher\ui\app.js')
    if ($LASTEXITCODE -ne 0) { throw 'app.js inválido' }
    node --check (Join-Path $repo 'launcher\ui\i18n.js')
    if ($LASTEXITCODE -ne 0) { throw 'i18n.js inválido' }
    'SANJAKE OK'
} finally {
    Pop-Location
}
