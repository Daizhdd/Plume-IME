. "$PSScriptRoot\env.ps1"
$env:SUYAN_HOME="$PWD\.cache\loadtest"
$env:SUYAN_DIAG='1'
if(Get-Process -Name suyan-server -ErrorAction SilentlyContinue){throw 'already running'}
$process=Start-Process "$PWD\build\suyan-server.exe" -WindowStyle Hidden -PassThru -RedirectStandardError "$PWD\.cache\stress-server.err"
try{
    & .\build\probe.exe --stress >.cache\stress.log 2>&1
    Get-Content .cache\stress.log -Tail 10
    $process.Refresh()
    $process |Select-Object WorkingSet64,PrivateMemorySize64,CPU
    if ($LASTEXITCODE){throw 'stress failed'}
}finally{
    if(!$process.HasExited){& .\build\probe.exe --stop;if(!$process.WaitForExit(4000)){$process.Kill()}}
}
