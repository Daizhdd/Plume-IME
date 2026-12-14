param([string]$Folder)
$ErrorActionPreference="Stop"
if(!$Folder){$Folder=Join-Path (Split-Path -Parent $PSScriptRoot) build}
Add-Type -IgnoreWarnings -Path "$PSScriptRoot\class-test.cs"
$dll=if([Environment]::Is64BitProcess){'suyan_tsf.dll'}else{'suyan_tsf32.dll'}
[SuyanClassTest]::Check((Join-Path $Folder $dll))

