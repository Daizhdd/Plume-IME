# Build inputs and output integrity are separate: never bless old files under a new key.
function Get-LibrimeKey([string[]]$Files, [string[]]$Context) {
    $parts = @($Context) + @(foreach ($file in $Files) {
        (Get-FileHash -LiteralPath $file -Algorithm SHA256 -ErrorAction Stop).Hash
    })
    $sha = [Security.Cryptography.SHA256]::Create()
    try {
        $bytes = [Text.Encoding]::UTF8.GetBytes(($parts -join [char]0))
        [BitConverter]::ToString($sha.ComputeHash($bytes)).Replace('-', '')
    } finally { $sha.Dispose() }
}

function Get-LibrimeOutputs([string]$Dist) {
    $files = @('lib/rime.dll', 'lib/rime.lib', 'bin/rime_deployer.exe', 'bin/rime_dict_manager.exe',
        'include/rime_api.h', 'include/rime_api_deprecated.h', 'include/rime_api_stdbool.h')
    $paths = @()
    foreach ($file in $files) {
        $path = Join-Path $Dist $file
        if (!(Test-Path -LiteralPath $path -PathType Leaf) -or !(Get-Item -LiteralPath $path).Length) { return }
        $paths += $path
    }
    Get-LibrimeKey $paths $files
}

function Test-LibrimeCache([string]$Dist, [string]$Key) {
    $marker = Join-Path $Dist 'build-key.txt'
    if (!(Test-Path -LiteralPath $marker -PathType Leaf)) { return $false }
    $outputs = Get-LibrimeOutputs $Dist
    $outputs -and [IO.File]::ReadAllText($marker) -ceq "$Key`n$outputs`n"
}

function Set-LibrimeCache([string]$Dist, [string]$Key) {
    $outputs = Get-LibrimeOutputs $Dist
    if (!$outputs) { throw 'Incomplete librime build' }
    $marker = Join-Path $Dist 'build-key.txt'
    [IO.File]::WriteAllText($marker, "$Key`n$outputs`n", [Text.UTF8Encoding]::new($false))
}
