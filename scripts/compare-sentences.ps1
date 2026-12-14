param(
    [Parameter(Mandatory=$true)][string]$Model,
    [string[]]$Corpus=@('docs\sentences.tsv','docs\sentences-extra.tsv')
)
# Compare on the exact same compiled tables. Do not load learned or private entries.
. "$PSScriptRoot\env.ps1"
$expected = $LyshenModelHash
if ((Get-FileHash -LiteralPath $Model).Hash -ne $expected) { throw 'Unrecognized model data' }
$stage = Join-Path "$PWD\.cache" 'sentence-comparison'
$utf = [Text.UTF8Encoding]::new($false)
$oldHome, $oldData = $env:SUYAN_HOME, $env:SUYAN_DATA
try {
    $env:SUYAN_DATA = "$stage\data"
    New-Item -ItemType Directory -Force "$stage\data\build" | Out-Null
    Copy-Item build\data\build\* "$stage\data\build" -Force
    $cases = Get-Content -LiteralPath $Corpus -Encoding utf8
    [IO.File]::WriteAllLines("$stage\cases.tsv", [string[]]$cases, $utf)
    $path = "$stage\data\build\suyan_readonly.schema.yaml"
    $template = (Get-Content -Encoding UTF8 -Raw $path).Replace("`r`n","`n")
    $basic = $template -replace '(?m)^grammar:\n(?:  [^\n]*\n)*',''
    $basic = $basic -replace '(?m)^  (?:contextual_suggestions|max_homophones):[^\n]*\n',''
    $target = "$stage\data\wanxiang-lts-zh-hans.gram"
    if (!(Test-Path $target) -or (Get-FileHash -LiteralPath $target).Hash -ne $expected) {
        Copy-Item -LiteralPath $Model -Destination $target -Force
    }
    function Invoke-SentenceComparison([string]$Label, [string]$Schema) {
        [IO.File]::WriteAllText($path, $Schema, $utf)
        $env:SUYAN_HOME = "$stage\profiles\$Label"
        $log = "$stage\$Label.tsv"
        $result = & .\build\verify.exe --bench "$stage\cases.tsv"
        [IO.File]::WriteAllLines($log, [string[]]$result, $utf)
        $result
        if ($LASTEXITCODE) { throw "Failed in $Label" }
    }
    'Baseline'
    Invoke-SentenceComparison 'baseline' $basic
    $grammar = Get-Content -Encoding utf8 -Raw resources\wanxiang.inc
    $enabled = $basic.Replace("translator:`n", "translator:`n  contextual_suggestions: false`n  max_homophones: 8`n")
    'With language model'
    Invoke-SentenceComparison 'wanxiang' ($enabled + "`n" + $grammar)
    $before = @(Get-Content -Encoding UTF8 "$stage\baseline.tsv" | Where-Object { $_.StartsWith("miss`t") } | ForEach-Object { $_.Split("`t")[1] })
    $after = @(Get-Content -Encoding UTF8 "$stage\wanxiang.tsv" | Where-Object { $_.StartsWith("miss`t") } | ForEach-Object { $_.Split("`t")[1] })
    "Fixed $(@($before | Where-Object { $_ -notin $after }).Count) / regressed $(@($after | Where-Object { $_ -notin $before }).Count)"
} finally {
    $env:SUYAN_HOME, $env:SUYAN_DATA = $oldHome, $oldData
}
