# No IME registration, input injection, screenshots, or persistent artifacts.
param([Parameter(Mandatory)][ValidateSet('Preflight','Smoke')][string]$Phase)
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -cne 'true' -or $env:RUNNER_ENVIRONMENT -cne 'github-hosted' -or
    $env:GITHUB_REPOSITORY -ine 'Daizhdd/Plume-IME' -or $env:GITHUB_REF_TYPE -cne 'branch' -or
    $env:GITHUB_REF_NAME -cne 'qa/windows-desktop-smoke-77674d4') { throw 'Only for hosted fork QA' }
Set-Location (Split-Path -Parent $PSScriptRoot)
Add-Type -Path "$PSScriptRoot\capture.cs"
Add-Type -Name Desktop -Namespace Qa -MemberDefinition @'
    [DllImport("user32.dll")] public static extern IntPtr OpenInputDesktop(uint flags, bool inherit, uint access);
    [DllImport("user32.dll")] public static extern bool CloseDesktop(IntPtr desktop);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hwnd);
'@

if ($Phase -eq 'Preflight') {
    $session = (Get-Process -Id $PID).SessionId
    $desktop = [Qa.Desktop]::OpenInputDesktop(0,$false,1)
    $inputDesktop = $desktop -ne [IntPtr]::Zero
    if ($inputDesktop) { [void][Qa.Desktop]::CloseDesktop($desktop) }
    $terminal = [bool](Get-Command wt.exe,WindowsTerminal.exe -ErrorAction SilentlyContinue)
    $idea = [bool](Get-Command idea64.exe -ErrorAction SilentlyContinue) -or (Test-Path "$env:ProgramFiles\JetBrains\*\bin\idea64.exe")
    Write-Host "Capabilities: session=$session interactive=$([Environment]::UserInteractive) inputDesktop=$inputDesktop TerminalOnPath=$terminal IntelliJOnPathOrProgramFiles=$idea"
    Write-Host 'NOT TESTED: installed TSF input, 11-minute idle, JetBrains, Windows Terminal and per-monitor DPI.'
    if (!$session -or !$inputDesktop -or ![Environment]::UserInteractive) {
        Write-Warning 'No accessible interactive desktop; not attempting RichEdit focus.'
        return
    }
    $form = $null
    try {
        Add-Type -AssemblyName System.Windows.Forms
        $form = [Windows.Forms.Form]::new()
        $box = [Windows.Forms.RichTextBox]::new()
        $form.Controls.Add($box)
        $form.Show()
        $form.Activate()
        [void]$box.Focus()
        [Windows.Forms.Application]::DoEvents()
        $focused = $box.Focused -and ([SuyanCapture]::GetForegroundWindow() -eq $form.Handle)
        $zh = [Windows.Forms.InputLanguage]::InstalledInputLanguages.Culture.Name -contains 'zh-CN'
        Write-Host "RichEdit foreground focus=$focused zh-CN input language=$zh (capability only)"
    } catch {
        Write-Warning "RichEdit capability NOT VERIFIED: $($_.Exception.GetType().Name)"
    } finally { if ($form) { $form.Dispose() } }
    return
}

foreach ($shell in "$PSHOME\pwsh.exe", "$env:SystemRoot\SysWOW64\WindowsPowerShell\v1.0\powershell.exe") {
    & $shell -NoLogo -NoProfile -NonInteractive -File "$PSScriptRoot\check-dll.ps1"
    if ($LASTEXITCODE) { throw "TSF class creation failed in $shell" }
}

if (Get-Process suyan-server -ErrorAction SilentlyContinue) { throw 'Refusing to touch an existing server' }
$dir = New-Item -ItemType Directory -Path ".cache/desktop-$([guid]::NewGuid())"
$env:SUYAN_HOME = $dir.FullName
$env:SUYAN_DATA = Join-Path $PWD 'build/data'
$env:SUYAN_PERF = '1'
$server = $probe = $null
try {
    $server = Start-Process .\build\suyan-server.exe -PassThru -RedirectStandardError "$dir\render.log"
    & .\build\probe.exe --check-expired-session
    if ($LASTEXITCODE) { throw "No successful expired-session recovery. Server exited=$($server.HasExited)" }
    $probe = Start-Process .\build\probe.exe -ArgumentList '--show' -WindowStyle Hidden -PassThru -RedirectStandardOutput "$dir\probe.log"
    $visible = $false
    while (!$probe.WaitForExit(100)) {
        $hwnd = [SuyanCapture]::Window($server.Id)
        if ($hwnd -ne [IntPtr]::Zero -and [Qa.Desktop]::IsWindowVisible($hwnd)) {
            if ([SuyanCapture]::GetForegroundWindow() -eq $hwnd) { throw 'Popup took focus' }
            $visible = $true
        }
    }
    if ($probe.ExitCode) { throw 'Candidate selection, language or key assertions failed' }
    & .\build\probe.exe --stop
    if ($LASTEXITCODE -or !$server.WaitForExit(5000) -or $server.ExitCode) { throw 'Server shutdown failed' }
    $rendered = Select-String -Path "$dir\render.log" -Pattern '^perf render \d+ \d+' -Quiet
    Write-Host "Real IPC/selection passed; visible popup HWND=$visible, GPUI render event=$rendered"
    if (!$visible -or !$rendered) { throw 'Popup visibility or rendering not verified' }
} finally {
    foreach ($proc in $probe,$server) {
        if ($proc -and !$proc.HasExited) { $proc.Kill($true); [void]$proc.WaitForExit(3000) }
    }
    Remove-Item -LiteralPath $dir.FullName -Recurse -Force
}
