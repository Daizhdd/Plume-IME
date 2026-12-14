# Compare the exact raster frames that go into the Windows resources.
. "$PSScriptRoot\env.ps1"
Add-Type -AssemblyName System.Drawing
New-Item -ItemType Directory -Path docs -Force | Out-Null
function Read-SuyanFrame([string]$name, [int]$size) {
    $data = [IO.File]::ReadAllBytes("$PWD\resources\icons\$name.ico")
    $count = [BitConverter]::ToUInt16($data,4)
    for ($i=0; $i -lt $count; $i++) {
        $pos = 6 + 16*$i
        if ($data[$pos] -ne ($size % 256)) { continue }
        $len = [BitConverter]::ToInt32($data,$pos+8)
        $start = [BitConverter]::ToInt32($data,$pos+12)
        $stream = [IO.MemoryStream]::new($data,$start,$len,$false)
        try {
            $img=[Drawing.Bitmap]::new($stream)
            if ($img.Width -ne $size -or $img.Height -ne $size) { throw "Bad $name $size" }
            try { return $img.Clone() } finally { $img.Dispose() }
        } finally { $stream.Dispose() }
    }
    throw "Missing $name $size"
}
$sheet = [Drawing.Bitmap]::new(772,224)
$g = [Drawing.Graphics]::FromImage($sheet)
try {
    foreach ($dark in $false,$true) {
        $y = if ($dark) {112} else {0}
        $suffix = if ($dark) {'-dark'} else {''}
        $base = if ($dark) {'#202327'} else {'#F3F6F9'}
        $bg = [Drawing.SolidBrush]::new([Drawing.ColorTranslator]::FromHtml($base))
        $g.FillRectangle($bg,0,$y,772,112)
        $bg.Dispose()
        $x=32
        foreach ($size in 64,32,24,20,16) {
            foreach ($item in 'suyan',"zh$suffix","en$suffix") {
                $img=Read-SuyanFrame $item $size
                $g.DrawImageUnscaled($img,$x,($y+56-$size/2))
                $img.Dispose()
                $x += $size+10
            }
            $x+=25
        }
    }
    $sheet.Save("$PWD\docs\icons-0.1.2.png",[Drawing.Imaging.ImageFormat]::Png)
} finally { $g.Dispose();$sheet.Dispose() }
foreach ($name in 'suyan','zh','en','zh-dark','en-dark') {
    foreach ($n in 16,20,24,28,32,36,40,48,64,128,256) {
        $img=Read-SuyanFrame $name $n
        if ($img.GetPixel(0,0).A -ne 0) {throw "$name has opaque corners"}
        if ($name -eq 'suyan' -and $n -eq 256) { $img.Save("$PWD\docs\suyan.png",[Drawing.Imaging.ImageFormat]::Png) }
        $img.Dispose()
    }
}
Write-Output 'Checked 55 transparent icon frames.'
