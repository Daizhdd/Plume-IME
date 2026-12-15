param(
    [ValidateRange(1,3600)][int]$Seconds = 30,
    [ValidateRange(1,100)][int]$Rounds = 3,
    [ValidatePattern('^\d+(,\d+)*$')][string]$Rates = '5,10,30,47,60,73,120,240,0',
    [switch]$Stress,
    [switch]$Soak
)
. "$PSScriptRoot\env.ps1"
if (Get-Process suyan-server -ErrorAction SilentlyContinue) { throw 'Close the running IME server before benchmarking.' }
if (-not ('Suyan.CandidateResources' -as [type])) {
    Add-Type -Name CandidateResources -Namespace Suyan -MemberDefinition @'
    [System.Runtime.InteropServices.DllImport("user32.dll")]
    public static extern uint GetGuiResources(System.IntPtr process, uint flags);
'@
}
cargo build --release --locked --bin suyan-server --bin candidate-bench --bin probe
if ($LASTEXITCODE) { throw 'Build failed' }
$dir = "$PWD\.cache\candidate-$(Get-Date -Format yyyyMMdd-HHmmss)"
New-Item -ItemType Directory $dir | Out-Null
Copy-Item target/release/suyan-server.exe,target/release/candidate-bench.exe,target/release/probe.exe,build/rime.dll $dir
Write-Host $dir
$oldHome,$oldData,$oldPerf = $env:SUYAN_HOME,$env:SUYAN_DATA,$env:SUYAN_PERF
$server=$null
$client=$null
try {
    $env:SUYAN_HOME="$dir\home"
    $env:SUYAN_DATA="$PWD\build\data"
    $env:SUYAN_PERF='1'
    $server=Start-Process "$dir\suyan-server.exe" -WindowStyle Hidden -PassThru -RedirectStandardError "$dir\render.log"
    for ($i=0; $i -lt 100; $i++) {
        if ($server.HasExited) { throw 'Server exited during startup' }
        Start-Sleep -Milliseconds 200
        & "$dir\probe.exe" --ping 2>$null
        if (!$LASTEXITCODE) { break }
    }
    if ($LASTEXITCODE) { throw 'Server not ready' }
    $benchArgs=@($Seconds,$Rounds,$Rates)
    if ($Soak) { $benchArgs+='soak' }
    $client=Start-Process "$dir\candidate-bench.exe" -ArgumentList $benchArgs -WindowStyle Hidden -PassThru -RedirectStandardOutput "$dir\input.log" -RedirectStandardError "$dir\client.err"
    $timer=[Diagnostics.Stopwatch]::StartNew()
    while (!$client.WaitForExit(500)) {
        $server.Refresh()
        $gdi=[Suyan.CandidateResources]::GetGuiResources($server.Handle,0)
        $user=[Suyan.CandidateResources]::GetGuiResources($server.Handle,1)
        "$($timer.ElapsedMilliseconds) $($server.TotalProcessorTime.Ticks) $($server.WorkingSet64) $($server.PrivateMemorySize64) $($server.HandleCount) $gdi $user" | Add-Content "$dir\resources.log" -Encoding ascii
    }
    if ($client.ExitCode) { Get-Content "$dir\client.err"; throw 'Candidate benchmark failed' }
    if ($Stress) {
        & "$dir\probe.exe" --stress | Tee-Object "$dir\stress.log"
        if ($LASTEXITCODE) { throw 'Stress failed' }
    }
} finally {
    if ($client -and !$client.HasExited) { $client.Kill() }
    if ($server -and !$server.HasExited) {
        & "$dir\probe.exe" --stop
        if (!$server.WaitForExit(5000)) { $server.Kill() }
    }
    $env:SUYAN_HOME,$env:SUYAN_DATA,$env:SUYAN_PERF=$oldHome,$oldData,$oldPerf
}
python "$PSScriptRoot\candidate-stats.py" $dir
if ($LASTEXITCODE) { throw 'Analysis failed' }
