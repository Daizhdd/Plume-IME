. "$PSScriptRoot\env.ps1"
New-Item -ItemType Directory -Force .cache, .cache\rime | Out-Null
function Get-SuyanResource([string]$File,[string]$Url,[string]$Hash) {
    if (!(Test-Path -LiteralPath $File)) {
        & curl.exe -fLsS --retry 3 --max-time 240 -o "$File.partial" $Url
        if ($LASTEXITCODE -or (Get-FileHash -LiteralPath "$File.partial").Hash -ne $Hash){throw "Invalid download $File"}
        Move-Item -LiteralPath "$File.partial" -Destination $File
    }
    if ((Get-FileHash -LiteralPath $File).Hash -ne $Hash){throw "Digest mismatch: $File"}
}
Get-SuyanResource .cache\rime-msvc.7z https://github.com/rime/librime/releases/download/1.18.0/rime-1.18.0-Windows-msvc-x64.7z A10F0ADABBE4AFF889CE9555F9EBEA9857D2CE565E25246EFE9C9D878D3CBAD7
Get-SuyanResource .cache\schema.zip https://codeload.github.com/iDvel/rime-ice/zip/31ab2d1b4d0b12e94ec7346d9994998c4b02ff25 8F9D9122D8546D3783D848F8E25F17ABD540C46E16B3AF7E2004FE721989BD4C
Get-SuyanResource .cache\inno.exe https://github.com/jrsoftware/issrc/releases/download/is-7_1_1/innosetup-7.1.1-x64.exe 8A5A6711C3766A6E5FB74F280BA0E3551E719CE94538D901FDBD1F8F9920B3F0
Get-SuyanResource .cache\librime-license.txt https://raw.githubusercontent.com/rime/librime/1.18.0/LICENSE F67D27A6D2D586FCFED4B4C886A83747095396A39B6641E18E855086BE2EC400
if (!(Test-Path .cache\rime\dist\lib\rime.dll)) {tar.exe -xf .cache\rime-msvc.7z -C .cache\rime;if($LASTEXITCODE){throw 'librime'}}
$schemaRoot = 'rime-ice-31ab2d1b4d0b12e94ec7346d9994998c4b02ff25'
$cache = (Resolve-Path .cache).Path
$schemaDir = Join-Path $cache $schemaRoot
$required = @('LICENSE', 'rime_ice.dict.yaml', 'melt_eng.dict.yaml', 'cn_dicts/8105.dict.yaml', 'en_dicts/en_ext.dict.yaml')
function Test-SchemaFiles([string]$Directory) {
    foreach ($file in $required) {
        if (!(Test-Path -LiteralPath (Join-Path $Directory $file) -PathType Leaf)) { return $false }
    }
    return $true
}
if (!(Test-Path -LiteralPath "$schemaDir/.complete" -PathType Leaf) -or !(Test-SchemaFiles $schemaDir)) {
    $stage = Join-Path $cache ("schema-stage-" + [guid]::NewGuid())
    try {
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        [IO.Compression.ZipFile]::ExtractToDirectory((Join-Path $cache 'schema.zip'), $stage, [Text.Encoding]::UTF8)
        $prepared = Join-Path $stage $schemaRoot
        if (!(Test-SchemaFiles $prepared)) { throw "Incomplete dictionary archive: expected $schemaRoot and dictionary files" }
        New-Item -Type File -Path "$prepared/.complete" | Out-Null
        if (Test-Path -LiteralPath $schemaDir) {
            [IO.Directory]::Move($schemaDir, (Join-Path $stage 'previous'))
        }
        [IO.Directory]::Move($prepared, $schemaDir)
    } finally {
        if (Test-Path -LiteralPath $stage) {
            Remove-Item -LiteralPath $stage -Recurse -Force
        }
    }
}
if (!(Test-Path .cache\inno\ISCC.exe)) {
    $proc=Start-Process -FilePath "$PWD\.cache\inno.exe" -WindowStyle Hidden -ArgumentList '/PORTABLE=1','/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART','/CURRENTUSER',('/DIR="'+$PWD.Path+'\.cache\inno"') -Wait -PassThru
    if ($proc.ExitCode){throw 'Inno Setup'}
}
