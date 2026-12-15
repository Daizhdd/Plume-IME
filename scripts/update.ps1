param([Parameter(Mandatory)][version]$Current, [int]$SettingsId, [switch]$CheckOnly)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$repo = 'lss1314dks/Plume-IME'
$title = '轻羽输入法 · 检查更新'
function Show-Notice($Message, $Buttons = 'OK') {
    [System.Windows.Forms.MessageBox]::Show($Message, $title, $Buttons,
        'Information', 'Button1', 'DefaultDesktopOnly')
}

function Get-PlumeRelease {
    $release = Invoke-RestMethod "https://api.github.com/repos/$repo/releases/latest" -TimeoutSec 20 -UserAgent 'Plume-IME'
    if ($release.draft -or $release.prerelease -or $release.tag_name -cnotmatch '^v([0-9]+\.[0-9]+\.[0-9]+)$') {
        throw '正式版标签格式错误。'
    }
    $version = [version]$Matches[1]
    if ($version -le $Current) { return }
    $name = 'Plume-IME-Setup.exe'
    $url = "https://github.com/$repo/releases/download/$($release.tag_name)/$name"
    $assets = @($release.assets | Where-Object { $_.name -ceq $name })
    if ($assets.Count -ne 1 -or $assets[0].browser_download_url -cne $url -or
        $assets[0].digest -notmatch '^sha256:([a-fA-F0-9]{64})$') {
        throw '正式版缺少有效的安装包或 SHA-256 校验值。'
    }
    [pscustomobject]@{ Version=$version; Url=$url; Hash=$Matches[1] }
}

[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
if ($CheckOnly) { Get-PlumeRelease; return }
Add-Type -AssemblyName System.Windows.Forms
$gate = [Threading.Mutex]::new($false, 'Local\PlumeIME.Update')
try {
    try { if (!$gate.WaitOne(0)) { Show-Notice '正在检查或安装更新，请稍候。'; return } }
    catch [Threading.AbandonedMutexException] {}
    $update = Get-PlumeRelease
    if (!$update) { Show-Notice "当前版本 $Current，暂无更新。"; return }
    if ((Show-Notice "发现正式版 $($update.Version)，当前版本 $Current。`n下载并校验后将关闭设置，启动安装向导。安装完成会重启输入法服务。`n`n请先保存编辑内容并关闭试打窗口。现在更新吗？" YesNo) -ne 'Yes') { return }

    $dir = Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString())
    New-Item -ItemType Directory -Path $dir | Out-Null
    $file = Join-Path $dir 'Plume-IME-Setup.exe'
    & "$env:SystemRoot\System32\curl.exe" --fail --location --proto '=https' --max-time 600 --output $file $update.Url
    if ($LASTEXITCODE -ne 0) { throw '下载失败，请检查网络后重试。' }
    if ((Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash -ne $update.Hash) {
        throw '安装包校验失败，已取消安装。'
    }
    $settings = Get-Process -Id $SettingsId -ErrorAction SilentlyContinue
    if ($settings -and $settings.Path -eq (Join-Path $PSScriptRoot 'plume-settings.exe')) {
        if (!$settings.CloseMainWindow() -or !$settings.WaitForExit(5000)) {
            throw '设置窗口仍在使用，请完成当前操作后重试。'
        }
    }
    $installer = Start-Process -FilePath $file -ArgumentList '/NORESTART' -PassThru
    $installer.WaitForExit()
    if ($installer.ExitCode -notin 0,2,5) { throw "安装未完成，退出码 $($installer.ExitCode)。" }
} catch {
    Show-Notice "$($_.Exception.Message)`n可手动下载 https://github.com/$repo/releases/latest"
} finally {
    if ($file) { Remove-Item -LiteralPath $file -Force -ErrorAction SilentlyContinue }
    if ($dir) { Remove-Item -LiteralPath $dir -ErrorAction SilentlyContinue }
    $gate.Dispose()
}
