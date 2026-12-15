# Regenerate the Windows icon and window texture with PowerShell 7 on Windows.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$assets = Join-Path $PSScriptRoot ../assets
$sizes = 16,20,24,32,40,48,64,96,128,256
$frames = foreach ($size in $sizes) {
    $bmp = [Drawing.Bitmap]::new($size,$size)
    $g = [Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = 'AntiAlias'
    $g.ScaleTransform(($size/256),($size/256))
    function Fill-Shape($hex, $coords) {
        $brush = [Drawing.SolidBrush]::new([Drawing.ColorTranslator]::FromHtml("#$hex"))
        [Drawing.PointF[]]$points = for ($i=0; $i -lt $coords.Count; $i+=2) {
            [Drawing.PointF]::new($coords[$i],$coords[$i+1])
        }
        $g.FillPolygon($brush,$points)
        $brush.Dispose()
    }
    Fill-Shape 080A09 @(0,0,256,0,256,256,0,256)
    Fill-Shape 18472B @(42,44,123,44,115,89,34,89)
    Fill-Shape 1A9850 @(66,44,124,44,116,89,58,89)
    Fill-Shape 8DFF40 @(92,44,132,44,124,89,84,89)
    Fill-Shape 144229 @(12,106,110,106,102,150,4,150)
    Fill-Shape 12A651 @(38,106,119,106,111,150,30,150)
    Fill-Shape 8DFF40 @(73,106,119,106,111,150,65,150)
    Fill-Shape 144229 @(25,167,97,167,89,212,17,212)
    Fill-Shape 12A651 @(51,167,102,167,94,212,43,212)
    Fill-Shape 8DFF40 @(77,167,102,167,94,212,69,212)
    Fill-Shape FFFFFF @(119,44,243,44,235,89,111,89)
    Fill-Shape FFFFFF @(108,106,209,106,201,150,100,150)
    Fill-Shape FFFFFF @(97,167,221,167,213,212,89,212)
    $stream = [IO.MemoryStream]::new()
    $bmp.Save($stream,[Drawing.Imaging.ImageFormat]::Png)
    if ($size -eq 256) { [IO.File]::WriteAllBytes("$assets/icon.png",$stream.ToArray()) }
    ,$stream.ToArray()
    $stream.Dispose()
    $g.Dispose()
    $bmp.Dispose()
}
$writer = [IO.BinaryWriter]::new([IO.File]::Create("$assets/icon.ico"))
try {
    $writer.Write([uint16]0)
    $writer.Write([uint16]1)
    $writer.Write([uint16]$sizes.Count)
    $offset = 6 + 16*$sizes.Count
    for ($i=0; $i -lt $sizes.Count; $i++) {
        $writer.Write([byte]($sizes[$i]%256))
        $writer.Write([byte]($sizes[$i]%256))
        $writer.Write([uint16]0)
        $writer.Write([uint16]1)
        $writer.Write([uint16]32)
        $writer.Write([int]$frames[$i].Length)
        $writer.Write([int]$offset)
        $offset += $frames[$i].Length
    }
    foreach ($frame in $frames) { $writer.Write([byte[]]$frame) }
} finally { $writer.Dispose() }
