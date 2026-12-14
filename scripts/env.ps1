$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
foreach ($name in 'RUSTUP_HOME','CARGO_HOME') {
    $path = [Environment]::GetEnvironmentVariable($name,'User')
    if ($path -and ![Environment]::GetEnvironmentVariable($name)) {
        [Environment]::SetEnvironmentVariable($name,$path,'Process')
    }
}
if ($env:CARGO_HOME) { $env:Path = "$env:CARGO_HOME\bin;$env:Path" }
$env:CARGO_BUILD_JOBS = '4'
# Pinned amzxyz/rime-wanxiang-data LTS asset 850507589. The upstream LTS URL is mutable.
$LyshenModelHash = '9DEE9F9135E46DD953CFD4D233D566D839F2447738503D6047211B2313EF8BF6'
$rc=Get-ChildItem -Path "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\rc.exe" -ErrorAction SilentlyContinue | Sort-Object FullName -Descending | Select-Object -First 1
if ($rc) { $env:SUYAN_RC=$rc.FullName }
