param([Parameter(Mandatory)][version]$Current, [int]$SettingsId, [switch]$CheckOnly)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$repo = 'lss1314dks/Plume-IME'
$title = '轻羽输入法 · 检查更新'
# SHA-256 of the DER signing certificate(s), provisioned with a trusted installation.
# Never learn pins from release metadata. See docs/release-checks.md for rotation.
$publisherPins = @()

function Show-Notice($Message, $Buttons = 'OK') {
    $default = if ($Buttons -eq 'YesNo') { 'Button2' } else { 'Button1' }
    $icon = if ($Buttons -eq 'YesNo' -and !$publisherPins.Count) { 'Warning' } else { 'Information' }
    [System.Windows.Forms.MessageBox]::Show($Message, $title, $Buttons,
        $icon, $default, 'DefaultDesktopOnly')
}

function Assert-PlumePublisher($Signature, [string[]]$Pins, $Info, [version]$Expected) {
    # Transitional builds still require explicit consent, and never accept a broken signature.
    if (!$Pins.Count -and $Signature.Status -eq 'NotSigned') { return }
    if ($Signature.Status -ne 'Valid' -or $Signature.SignatureType -ne 'Authenticode' -or
        !$Signature.SignerCertificate) {
        throw '安装包签名无效或缺失，已取消安装。'
    }
    if (!$Pins.Count) { return }
    foreach ($pin in $Pins) {
        if ($pin -notmatch '\A[0-9a-fA-F]{64}\z') { throw '本机发布者证书指纹配置错误，已取消安装。' }
    }
    $sha = [Security.Cryptography.SHA256]::Create()
    try {
        $digest = $sha.ComputeHash($Signature.SignerCertificate.RawData)
        $fingerprint = [BitConverter]::ToString($digest).Replace('-', '')
    } finally { $sha.Dispose() }
    if ($fingerprint -notin $Pins) { throw '安装包发布者与本机信任的证书不匹配，已取消安装。' }
    if ($Info.ProductName -cne '轻羽输入法' -or $Info.FileMajorPart -ne $Expected.Major -or
        $Info.FileMinorPart -ne $Expected.Minor -or $Info.FileBuildPart -ne $Expected.Build -or
        $Info.FilePrivatePart -ne 0) {
        throw '签名安装包的产品或版本不匹配，已取消安装。'
    }
}

function Assert-PlumeInstaller([string]$Path, [version]$Expected) {
    $signature = Get-AuthenticodeSignature -LiteralPath $Path -ErrorAction Stop
    $info = if ($publisherPins.Count) { [Diagnostics.FileVersionInfo]::GetVersionInfo($Path) }
    Assert-PlumePublisher $signature $publisherPins $info $Expected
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
$file = $dir = $lock = $null
$gate = [Threading.Mutex]::new($false, 'Local\PlumeIME.Update')
try {
    try { if (!$gate.WaitOne(0)) { Show-Notice '正在检查或安装更新，请稍候。'; return } }
    catch [Threading.AbandonedMutexException] {}
    $update = Get-PlumeRelease
    if (!$update) { Show-Notice "当前版本 $Current，暂无更新。"; return }
    $trust = if ($publisherPins.Count) {
        '将验证 SHA-256、发布者证书、产品和版本。'
    } else {
        '本机尚未固定发布者证书。仅凭 GitHub 的 SHA-256 无法确认发布者身份，安装包可能未签名。若不确定，请选择“否”。'
    }
    if ((Show-Notice "发现正式版 $($update.Version)，当前版本 $Current。`n$trust`n下载并校验后将关闭设置，启动安装向导。安装完成会重启输入法服务。`n`n请先保存编辑内容并关闭试打窗口。现在更新吗？" YesNo) -ne 'Yes') { return }

    $dir = Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString())
    New-Item -ItemType Directory -Path $dir | Out-Null
    $file = Join-Path $dir 'Plume-IME-Setup.exe'
    & "$env:SystemRoot\System32\curl.exe" --fail --location --proto '=https' --max-time 600 --output $file $update.Url
    if ($LASTEXITCODE -ne 0) { throw '下载失败，请检查网络后重试。' }
    # Keep the same file read-only through verification, settings shutdown and launch.
    $lock = [IO.File]::Open($file, 'Open', 'Read', 'Read')
    if ((Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash -ne $update.Hash) {
        throw '安装包校验失败，已取消安装。'
    }
    Assert-PlumeInstaller $file $update.Version
    $settings = Get-Process -Id $SettingsId -ErrorAction SilentlyContinue
    if ($settings -and $settings.Path -eq (Join-Path $PSScriptRoot 'plume-settings.exe')) {
        if (!$settings.CloseMainWindow() -or !$settings.WaitForExit(5000)) {
            throw '设置窗口仍在使用，请完成当前操作后重试。'
        }
    }
    $installer = Start-Process -FilePath $file -ArgumentList '/NORESTART' -PassThru
    $lock.Dispose()
    $lock = $null
    $installer.WaitForExit()
    if ($installer.ExitCode -notin 0,2,5) { throw "安装未完成，退出码 $($installer.ExitCode)。" }
} catch {
    Show-Notice "$($_.Exception.Message)`n请勿运行校验失败的文件。版本信息：https://github.com/$repo/releases/latest"
} finally {
    if ($lock) { $lock.Dispose() }
    if ($file) { Remove-Item -LiteralPath $file -Force -ErrorAction SilentlyContinue }
    if ($dir) { Remove-Item -LiteralPath $dir -ErrorAction SilentlyContinue }
    $gate.Dispose()
}
