param([switch]$Uninstall)
$ErrorActionPreference='Stop'
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public class SuyanProfile {
  [DllImport("input.dll", CharSet=CharSet.Unicode,ExactSpelling=true)]
  public static extern bool InstallLayoutOrTip(string tip, uint flags);
}
"@
$profileKey='HKCU:\Control Panel\International\User Profile'
$default=(Get-ItemProperty $profileKey).InputMethodOverride
$tip='0804:{31B6E4A0-D18B-4BE2-B733-5184EE1D1023}{172278D3-0255-4478-83F5-4784389D1FD4}'
$ok=[SuyanProfile]::InstallLayoutOrTip("0x$tip", [uint32]$Uninstall.IsPresent)
if (!$ok){throw 'Windows failed to update the Plume IME language profile'}
"Original default retained: $($default -eq (Get-ItemProperty $profileKey).InputMethodOverride)"
(Get-Item "$profileKey\zh-Hans-CN").GetValueNames() | Where-Object {$_ -like '0804:*'}
