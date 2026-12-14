param([string]$Model)
. "$PSScriptRoot\env.ps1"
$ice = '.cache\rime-ice-31ab2d1b4d0b12e94ec7346d9994998c4b02ff25'
$dir = "$PWD\.cache\schema"
$out = "$PWD\build\data\build"
New-Item -ItemType Directory -Force $dir,$out,"$dir\cn_dicts","$dir\en_dicts",".cache\deploy" | Out-Null
Copy-Item -Path resources\*.yaml -Destination $dir
Copy-Item -Path "$ice\cn_dicts\*.yaml" -Destination "$dir\cn_dicts"
Copy-Item -Path "$ice\en_dicts\*.yaml" -Destination "$dir\en_dicts"
$utf = [Text.UTF8Encoding]::new($false)
$en = (Get-Content -Raw -Encoding UTF8 "$ice\melt_eng.dict.yaml").Replace('  - en_dicts/en_ext', "  - dev_tools`n  - dev_mixed`n  - en_dicts/en_ext")
[IO.File]::WriteAllText("$dir\melt_eng.dict.yaml",$en,$utf)
$d = (Get-Content -Raw -Encoding UTF8 "$ice\rime_ice.dict.yaml").Replace('  - cn_dicts/8105', "  - dev`n  - extra`n  - cn_dicts/8105")
[IO.File]::WriteAllText("$dir\rime_ice.dict.yaml",$d,$utf)
$template = (Get-Content -Raw -Encoding UTF8 resources\suyan.schema.yaml).Replace("`r`n","`n")
if ($Model) {
    $file = Join-Path "$PWD\build\data" 'wanxiang-lts-zh-hans.gram'
    if ((Get-FileHash -LiteralPath $Model).Hash -ne $LyshenModelHash) { throw 'Unrecognized model data' }
    if ((Resolve-Path -LiteralPath $Model).Path -ne $file) {
        Copy-Item -LiteralPath $Model -Destination $file -Force
    }
    $template = $template.Replace("`ntranslator:`n", "`ntranslator:`n  contextual_suggestions: false`n  max_homophones: 8`n")
    $template += "`n" + (Get-Content -Raw -Encoding UTF8 resources\wanxiang.inc)
    [IO.File]::WriteAllText("$dir\suyan.schema.yaml",$template,$utf)
}
# Bits match Settings::fuzzy_mask. Each prism reuses the same dictionary.
for ($mask=1; $mask -le 7; $mask++) {
    $id = if ($mask -eq 7) {'suyan_fuzzy'} else {"suyan_fuzzy_$mask"}
    $rules = @()
    if ($mask -band 1) {
        $rules += 'fuzz/^([zcs])h/$1/', 'fuzz/^([zcs])([^h])/$1h$2/'
    }
    if ($mask -band 2) {
        $rules += 'fuzz/ang$/an/', 'fuzz/an$/ang/', 'fuzz/eng$/en/', 'fuzz/en$/eng/', 'fuzz/ing$/in/', 'fuzz/in$/ing/'
    }
    if ($mask -band 4) { $rules += 'fuzz/^n/l/', 'fuzz/^l/n/' }
    $f=$template.Replace('schema_id: suyan',"schema_id: $id").Replace('prism: suyan',"prism: $id")
    $yaml = $f.Replace('# fuzzy-rules',('- '+($rules -join "`n    - ")))
    [IO.File]::WriteAllText("$dir\$id.schema.yaml",$yaml,$utf)
}
$env:Path="$PWD\.cache\rime\dist\lib;$env:Path"
& .cache\rime\dist\bin\rime_deployer.exe --build "$PWD\.cache\deploy" $dir $out
if ($LASTEXITCODE -or !(Test-Path "$out\suyan.prism.bin")) { throw 'Rime data build failed' }
Get-ChildItem $out


foreach ($schema in (Get-Content -Encoding UTF8 resources/default.yaml | Select-String '^  - schema: (.+)$')) {
    $id=$schema.Matches[0].Groups[1].Value
    if (!(Test-Path "$out\$id.prism.bin")) {throw "Missing compiled prism for $id"}
    if ($id -eq 'melt_eng') {continue}
    # Use identical spelling tables, without connecting a user dictionary.
    $yaml = Get-Content -Raw -Encoding UTF8 "$out\$id.schema.yaml"
    if (!$yaml.Contains('enable_user_dict: true') -or !$yaml.Contains("schema_id: $id")) { throw "Unexpected schema format: $id" }
    if ($yaml.Contains('wanxiang-lts-zh-hans') -ne [bool]$Model) {throw "Stale grammar settings in $id"}
    $readonly = $yaml.Replace('enable_user_dict: true','enable_user_dict: false').Replace("schema_id: $id","schema_id: ${id}_readonly")
    [IO.File]::WriteAllText("$out\${id}_readonly.schema.yaml",$readonly,$utf)
}