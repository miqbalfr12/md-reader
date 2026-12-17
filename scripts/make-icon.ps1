param(
    [string]$SourcePng = ""
)

$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Drawing

$Root = Split-Path -Parent $PSScriptRoot
$IconsDir = Join-Path $Root "assets\icons"
New-Item -ItemType Directory -Force -Path $IconsDir | Out-Null

if ([string]::IsNullOrWhiteSpace($SourcePng)) {
    $SourcePng = Join-Path $IconsDir "app-source.png"
}
if (-not (Test-Path $SourcePng)) {
    throw "Source PNG not found: $SourcePng"
}

$OutIco = Join-Path $IconsDir "app.ico"
$OutRgba = Join-Path $IconsDir "window-icon.rgba"

$srcImg = [System.Drawing.Image]::FromFile((Resolve-Path $SourcePng).Path)

function Resize-IconBitmap([System.Drawing.Image]$Img, [int]$Size) {
    $bmp = New-Object System.Drawing.Bitmap($Size, $Size, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CompositingMode = [System.Drawing.Drawing2D.CompositingMode]::SourceCopy
    $g.CompositingQuality = [System.Drawing.Drawing2D.CompositingQuality]::HighQuality
    $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
    $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $g.Clear([System.Drawing.Color]::Transparent)
    $g.DrawImage($Img, 0, 0, $Size, $Size)
    $g.Dispose()
    return $bmp
}

function Get-PngBytes([System.Drawing.Bitmap]$Bmp) {
    $ms = New-Object System.IO.MemoryStream
    $Bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
    $bytes = $ms.ToArray()
    $ms.Dispose()
    return $bytes
}

function Write-RgbaBytes([System.Drawing.Bitmap]$Bmp, [string]$OutPath) {
    $w = $Bmp.Width
    $h = $Bmp.Height
    $rgba = New-Object byte[] ($w * $h * 4)
    $idx = 0
    for ($y = 0; $y -lt $h; $y++) {
        for ($x = 0; $x -lt $w; $x++) {
            $px = $Bmp.GetPixel($x, $y)
            $rgba[$idx] = $px.R
            $rgba[$idx + 1] = $px.G
            $rgba[$idx + 2] = $px.B
            $rgba[$idx + 3] = $px.A
            $idx += 4
        }
    }
    [System.IO.File]::WriteAllBytes($OutPath, $rgba)
}

try {
    $Sizes = @(16, 24, 32, 48, 64, 128, 256)
    $Images = @()
    foreach ($s in $Sizes) {
        $bmp = Resize-IconBitmap $srcImg $s
        if ($s -eq 64) {
            Write-RgbaBytes $bmp $OutRgba
        }
        $Images += ,@($s, (Get-PngBytes $bmp))
        $bmp.Dispose()
    }

    # Generate Sparse MSIX logo PNGs (including Windows 11 unplated taskbar targetsize variants)
    $MsixAssets = Join-Path $Root "shell-ext\package\Assets"
    New-Item -ItemType Directory -Force -Path $MsixAssets | Out-Null
    $LogoSpecs = @(
        @(50, "StoreLogo.png"),
        @(44, "Square44x44Logo.png"),
        @(150, "Square150x150Logo.png"),
        @(16, "Square44x44Logo.targetsize-16.png"),
        @(24, "Square44x44Logo.targetsize-24.png"),
        @(32, "Square44x44Logo.targetsize-32.png"),
        @(48, "Square44x44Logo.targetsize-48.png"),
        @(256, "Square44x44Logo.targetsize-256.png"),
        @(16, "Square44x44Logo.targetsize-16_altform-unplated.png"),
        @(24, "Square44x44Logo.targetsize-24_altform-unplated.png"),
        @(32, "Square44x44Logo.targetsize-32_altform-unplated.png"),
        @(48, "Square44x44Logo.targetsize-48_altform-unplated.png"),
        @(256, "Square44x44Logo.targetsize-256_altform-unplated.png")
    )
    foreach ($pair in $LogoSpecs) {
        $logoBmp = Resize-IconBitmap $srcImg $pair[0]
        $logoBmp.Save((Join-Path $MsixAssets $pair[1]), [System.Drawing.Imaging.ImageFormat]::Png)
        $logoBmp.Dispose()
    }

    $fs = [System.IO.File]::Create($OutIco)
    $bw = New-Object System.IO.BinaryWriter($fs)
    $bw.Write([uint16]0)
    $bw.Write([uint16]1)
    $bw.Write([uint16]$Images.Count)

    $offset = 6 + (16 * $Images.Count)
    foreach ($item in $Images) {
        $sz = $item[0]
        $bytes = $item[1]
        $dimByte = if ($sz -ge 256) { [byte]0 } else { [byte]$sz }
        $bw.Write($dimByte)
        $bw.Write($dimByte)
        $bw.Write([byte]0)
        $bw.Write([byte]0)
        $bw.Write([uint16]1)
        $bw.Write([uint16]32)
        $bw.Write([uint32]$bytes.Length)
        $bw.Write([uint32]$offset)
        $offset += $bytes.Length
    }
    foreach ($item in $Images) {
        $bw.Write([byte[]]$item[1])
    }
    $bw.Close()
    $fs.Close()
} finally {
    $srcImg.Dispose()
}

Write-Host "Generated $OutIco and $OutRgba from $SourcePng"
