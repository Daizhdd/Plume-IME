# Offline policy tests by default. Optional signed-file preflight never launches the installer.
param([string]$Installer, [version]$ExpectedVersion)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\librime-cache.ps1"
function Assert-Rejected([scriptblock]$Action, [string]$Case) {
    try { & $Action } catch { return }
    throw "Expected rejection: $Case"
}

function Test-UpdatePolicy {
    # Import the actual updater via its metadata-only entry point.
    $asset = @{
        name = 'Plume-IME-Setup.exe'
        browser_download_url = 'https://github.com/lss1314dks/Plume-IME/releases/download/v1.2.3/Plume-IME-Setup.exe'
        digest = 'sha256:' + ('a' * 64)
    }
    function Invoke-RestMethod { @{ tag_name = 'v1.2.3'; assets = @($asset) } }
    $result = . "$PSScriptRoot\update.ps1" -Current 1.2.2 -CheckOnly
    if ($result.Version -ne [version]'1.2.3' -or $result.Hash -ne ('a' * 64)) { throw 'Bad metadata' }
    if ($Installer -or $ExpectedVersion) {
        if (!$Installer -or !$ExpectedVersion -or !$publisherPins.Count) {
            throw 'Signed preflight needs -Installer, -ExpectedVersion and a provisioned publisher pin.'
        }
        Assert-PlumeInstaller (Resolve-Path -LiteralPath $Installer).Path $ExpectedVersion
        Write-Output 'Signed installer preflight passed.'
    }
    $asset.digest = 'sha256:bad'
    Assert-Rejected { Get-PlumeRelease } 'missing SHA-256'

    # Synthetic signer bytes "abc"; expected SHA-256 from the standard test vector.
    $pin = 'ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad'
    $other = '0' * 64
    $sig = @{ Status = [System.Management.Automation.SignatureStatus]::Valid
              SignatureType = [System.Management.Automation.SignatureType]::Authenticode
              SignerCertificate = @{ RawData = [byte[]](97,98,99) } }
    $info = @{ ProductName = '轻羽输入法'; FileMajorPart = 1; FileMinorPart = 2; FileBuildPart = 3; FilePrivatePart = 0 }
    $version = [version]'1.2.3'
    Assert-PlumePublisher $sig @($pin) $info $version
    Assert-PlumePublisher $sig @($other, $pin) $info $version
    Assert-PlumePublisher @{ Status = [System.Management.Automation.SignatureStatus]::NotSigned } @() $null $version
    Assert-Rejected { Assert-PlumePublisher $sig @($other) $info $version } 'unknown signer'
    Assert-Rejected { Assert-PlumePublisher $sig @($pin,'') $info $version } 'malformed configuration'
    Assert-Rejected { Assert-PlumePublisher $sig @($pin) $info 1.2.4 } 'signed wrong version'
    $info.ProductName = 'Other'
    Assert-Rejected { Assert-PlumePublisher $sig @($pin) $info $version } 'signed wrong product'
    $info.ProductName = '轻羽输入法'
    $sig.SignatureType = 'Catalog'
    Assert-Rejected { Assert-PlumePublisher $sig @($pin) $info $version } 'catalog only'
    $sig.SignatureType = 'Authenticode'
    foreach ($status in 'NotSigned','HashMismatch','NotTrusted','UnknownError') {
        $sig.Status = $status
        Assert-Rejected { Assert-PlumePublisher $sig @($pin) $info $version } $status
    }
    Assert-Rejected { Assert-PlumePublisher $sig @() $info $version } 'invalid signature in transitional mode'
}

function Test-CachePolicy {
    $dist = Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString())
    try {
        foreach ($dir in 'lib','bin','include') {
            [void][IO.Directory]::CreateDirectory((Join-Path $dist $dir))
        }
        $files = foreach ($name in 'recipe','patch','compiler') {
            $path = Join-Path $dist $name
            [IO.File]::WriteAllText($path, $name)
            $path
        }
        $context = @('AB', 'SDK=1')
        $key = Get-LibrimeKey $files $context
        $artifacts = @('lib/rime.dll','lib/rime.lib','bin/rime_deployer.exe','bin/rime_dict_manager.exe',
            'include/rime_api.h','include/rime_api_deprecated.h','include/rime_api_stdbool.h')
        foreach ($file in $artifacts) { [IO.File]::WriteAllText((Join-Path $dist $file), $file) }
        [IO.File]::WriteAllText((Join-Path $dist 'patchset.txt'), 'AB')
        if (Test-LibrimeCache $dist $key) { throw 'Accepted legacy cache' }
        Set-LibrimeCache $dist $key
        if (!(Test-LibrimeCache $dist (Get-LibrimeKey $files $context))) { throw 'Expected cache hit' }
        if (Test-LibrimeCache $dist (Get-LibrimeKey $files @('AB','SDK=2'))) { throw 'Ignored SDK change' }
        if (Test-LibrimeCache $dist (Get-LibrimeKey $files @('B','SDK=1'))) { throw 'Ignored patch selection' }
        foreach ($file in $files) {
            $original = [IO.File]::ReadAllText($file)
            [IO.File]::WriteAllText($file, 'changed')
            if (Test-LibrimeCache $dist (Get-LibrimeKey $files $context)) { throw "Ignored input: $file" }
            [IO.File]::WriteAllText($file, $original)
        }
        foreach ($file in $artifacts) {
            $path = Join-Path $dist $file
            [IO.File]::WriteAllText($path, 'corrupt')
            if (Test-LibrimeCache $dist $key) { throw "Reused corrupt $file" }
            [IO.File]::Delete($path)
            if (Test-LibrimeCache $dist $key) { throw "Reused missing $file" }
            Assert-Rejected { Set-LibrimeCache $dist $key } "incomplete output: $file"
            [IO.File]::WriteAllText($path, $file)
        }
    } finally {
        if (Test-Path -LiteralPath $dist) { Remove-Item -Recurse -Force -LiteralPath $dist }
    }
}

Test-UpdatePolicy
Test-CachePolicy
Write-Output 'Release policy tests passed.'
