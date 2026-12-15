param([switch]$SkipData, [string]$Model, [switch]$OfficialRime)
. "$PSScriptRoot\env.ps1"
# Temporary fork-only validation. Do not merge into the candidate branch.
$desktopQa = $env:GITHUB_ACTIONS -ceq 'true' -and $env:RUNNER_ENVIRONMENT -ceq 'github-hosted' -and
    $env:GITHUB_REPOSITORY -ieq 'Daizhdd/Plume-IME' -and $env:GITHUB_REF_TYPE -ceq 'branch' -and
    $env:GITHUB_REF_NAME -ceq 'qa/windows-desktop-smoke-77674d4'
function Invoke-DesktopQa([string]$Phase) {
    $argsList = '-NoLogo -NoProfile -NonInteractive -STA -File "{0}\qa-desktop.ps1" -Phase {1}' -f $PSScriptRoot,$Phase
    $child = Start-Process "$PSHOME\pwsh.exe" -ArgumentList $argsList -NoNewWindow -PassThru
    if (!$child.WaitForExit(45000)) { $child.Kill($true); throw "Timeout: $Phase" }
    if ($child.ExitCode) { throw "Failed: $Phase" }
}
if ($desktopQa) { Invoke-DesktopQa Preflight }
& "$PSScriptRoot\dependencies.ps1"
if (!$OfficialRime) {
    & "$PSScriptRoot\build-librime.ps1" -PatchSet AB
}
if (!$SkipData -or !(Test-Path build\data\build\suyan.prism.bin)){ & "$PSScriptRoot\data.ps1" -Model $Model }
if (!(Test-Path build\data\build\melt_eng.table.bin)){throw 'Missing English dictionary'}
if (!(Test-Path build\data\build\suyan_fuzzy_6_readonly.schema.yaml)){throw 'Rebuild the dictionaries with scripts/data.ps1'}
$withModel = (Get-Content build\data\build\suyan.schema.yaml -Raw -Encoding utf8).Contains('wanxiang-lts-zh-hans')
if ($Model -and !$withModel) {throw 'Rebuild data with -Model and without -SkipData'}
if ($withModel -and (Get-FileHash build\data\wanxiang-lts-zh-hans.gram).Hash -ne $LyshenModelHash) {throw 'Model digest mismatch'}
& "$PSScriptRoot\icons.ps1"
cargo build --release --locked
if($LASTEXITCODE){throw 'Build x64'}
cargo build --release --locked -p suyan-tsf --target i686-pc-windows-msvc
if($LASTEXITCODE){throw 'Build x86'}
New-Item -ItemType Directory -Force build\notices,dist | Out-Null
$rimeDist = if (!$OfficialRime -and (Test-Path .cache\rime-patched\dist\lib\rime.dll)) { '.cache\rime-patched\dist' } else { '.cache\rime\dist' }
Copy-Item target\release\suyan-*.exe,target\release\verify.exe,target\release\probe.exe,target\release\suyan_tsf.dll,"$rimeDist\lib\rime.dll","$rimeDist\bin\rime_dict_manager.exe" build -Force
Copy-Item target\i686-pc-windows-msvc\release\suyan_tsf.dll build\suyan_tsf32.dll -Force
Copy-Item .cache\rime-ice-31ab2d1b4d0b12e94ec7346d9994998c4b02ff25\LICENSE build\notices\rime-ice.txt -Force
Copy-Item .cache\librime-license.txt,NOTICE.md,resources\notices\*.txt build\notices -Force
& "$PSScriptRoot\test-candidates.ps1"
if ($desktopQa) { Invoke-DesktopQa Smoke }
$version = (cargo metadata --no-deps --format-version 1 --locked | ConvertFrom-Json).packages |
    Where-Object name -eq 'suyan' | Select-Object -ExpandProperty version
if ($version -notmatch '^\d+\.\d+\.\d+$') { throw 'Invalid release version' }
$defines = @("/DVersion=$version")
if ($withModel) { $defines += '/DWithModel' }
& .cache\inno\ISCC.exe /Qp @defines installer\Suyan.iss
if ($LASTEXITCODE){throw 'Installer build'}
Get-FileHash dist\Plume-IME-Setup.exe | Format-List
