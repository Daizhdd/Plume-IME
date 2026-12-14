. "$PSScriptRoot\env.ps1"
$env:SUYAN_HOME="$PWD\.cache\preview"
$env:SUYAN_DEBUG_WINDOW="1"
Add-Type -AssemblyName System.Drawing
Add-Type -Path "$PWD\scripts\capture.cs"
function Save-SuyanWindow($proc,$label) {
    [void][SuyanCapture]::SetThreadDpiAwarenessContext([IntPtr](-4))
    $h=[SuyanCapture]::Window($proc.Id)
    if ($h -eq [IntPtr]::Zero) { Write-Output "No $label window, exited = $($proc.HasExited)";return }
    $r=New-Object SuyanCapture+Rect
    [void][SuyanCapture]::GetWindowRect($h,[ref]$r)
    Write-Output "$label rect $($r.l),$($r.t) $($r.r),$($r.b)"; if ($r.b -le $r.t){return}
    $bmp=[Drawing.Bitmap]::new(($r.r-$r.l),($r.b-$r.t))
    $g=[Drawing.Graphics]::FromImage($bmp);$dc=$g.GetHdc()
    $ok=[SuyanCapture]::PrintWindow($h,$dc,2)
    $g.ReleaseHdc($dc)
    $bmp.Save("$PWD\.cache\$label.png",[Drawing.Imaging.ImageFormat]::Png)
    Write-Output "$label $($bmp.Width)x$($bmp.Height) capture=$ok"
    $g.Dispose();$bmp.Dispose()
    if ($label -eq 'popup'){
        $answer=[SuyanCapture]::SendMessage($h,0x21,[IntPtr]::Zero,[IntPtr]1)
        Write-Output "WM_MOUSEACTIVATE result $answer, foreground=$($h -eq [SuyanCapture]::GetForegroundWindow())"
    }
}
if (Get-Process -Name suyan-server -ErrorAction SilentlyContinue) {throw 'Close the other instance first.'}
$server = Start-Process "$PWD\build\suyan-server.exe" -WindowStyle Hidden -PassThru -RedirectStandardError "$PWD\.cache\server.err"
try {
    $probe = Start-Process "$PWD\build\probe.exe" -ArgumentList '--show' -WindowStyle Hidden -PassThru -RedirectStandardOutput "$PWD\.cache\probe.out" -RedirectStandardError "$PWD\.cache\probe.err"
    Start-Sleep -Milliseconds 2400
    Save-SuyanWindow $server 'popup'
    $probe.WaitForExit(10000) |Out-Null
    Get-Content .cache\probe.out,.cache\probe.err,.cache\server.err |Select-Object -First 15
    foreach($name in "settings","playground"){
        $proc=Start-Process "$PWD\build\suyan-$name.exe" -WindowStyle Hidden -PassThru -RedirectStandardError "$PWD\.cache\$name.err"
        Start-Sleep -Milliseconds 1650
        if(!$proc.HasExited -and ([SuyanCapture]::Window($proc.Id))){[void][SuyanCapture]::ShowWindow(([SuyanCapture]::Window($proc.Id)),9);Start-Sleep -Milliseconds 500}
        Save-SuyanWindow $proc $name
        if(!$proc.HasExited){[void]$proc.CloseMainWindow();if(!$proc.WaitForExit(2500)){$proc.Kill()}}
        Get-Content "$PWD\.cache\$name.err" |Select-Object -First 8
    }
} finally{
    if (!$server.HasExited){& .\build\probe.exe --stop; if(!$server.WaitForExit(5000)){$server.Kill()}}
}




