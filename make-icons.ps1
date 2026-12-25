# ==============================================================================
# make-icons.ps1
# Generate Windrop icon variants from the new logo
# - windrop.ico (app icon, multi-size: 16, 24, 32, 48, 64, 128, 256)
# - windrop.png (256x256 app logo)
# - logo150.png (150x150 store logo)
# - tray-background.png, tray-receiving.png, tray-waiting.png (32x32 tray icons)
# ==============================================================================
$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Drawing

$logoPath = "F:\windrop\windrop\app\assets\windrop-logo-full.png"
$assetsDir = "F:\windrop\windrop\app\assets"

Write-Host "=== WINDROP ICON GENERATION ===" -ForegroundColor Cyan

$img = [System.Drawing.Image]::FromFile($logoPath)
Write-Host "Source logo: $($img.Width) x $($img.Height)" -ForegroundColor Green

# --- Step 1: Crop to the logo MARK only (W + droplet + devices), exclude the text ---
# The text "WINDROP" occupies the bottom ~30% of the image.
# The mark occupies the top ~62%.
$cropHeight = [int]($img.Height * 0.62)
$srcRect = New-Object System.Drawing.Rectangle(0, 0, $img.Width, $cropHeight)

$mark = New-Object System.Drawing.Bitmap($img.Width, $cropHeight)
$g = [System.Drawing.Graphics]::FromImage($mark)
$g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
$g.DrawImage($img, (New-Object System.Drawing.Rectangle(0, 0, $img.Width, $cropHeight)), $srcRect, [System.Drawing.GraphicsUnit]::Pixel)
$g.Dispose()

# --- Step 2: Trim to a centered square (icons must be square) ---
# Find the square crop centered horizontally
$side = [Math]::Min($mark.Width, $mark.Height)
$xOff = [int](($mark.Width - $side) / 2)
$yOff = 0
$sqRect = New-Object System.Drawing.Rectangle($xOff, $yOff, $side, $side)

$square = New-Object System.Drawing.Bitmap($side, $side)
$g = [System.Drawing.Graphics]::FromImage($square)
$g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
$g.DrawImage($mark, (New-Object System.Drawing.Rectangle(0, 0, $side, $side)), $sqRect, [System.Drawing.GraphicsUnit]::Pixel)
$g.Dispose()

function Save-Resized {
    param($src, $path, $size)
    $bmp = New-Object System.Drawing.Bitmap($size, $size)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
    $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $g.CompositingQuality = [System.Drawing.Drawing2D.CompositingQuality]::HighQuality
    $g.DrawImage($src, 0, 0, $size, $size)
    $g.Dispose()
    $bmp.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
    $bmp.Dispose()
    Write-Host "  SAVED: $path (${size}x${size})" -ForegroundColor Green
}

# --- Step 3: Save the square logo variants ---
Save-Resized $square (Join-Path $assetsDir "windrop.png") 256
Save-Resized $square (Join-Path $assetsDir "logo150.png") 150

# --- Step 4: Tray icons (32x32) ---
Save-Resized $square (Join-Path $assetsDir "tray-background.png") 32
Save-Resized $square (Join-Path $assetsDir "tray-receiving.png") 32
Save-Resized $square (Join-Path $assetsDir "tray-waiting.png") 32

# --- Step 5: Create multi-size ICO ---
# ICO format: directory of PNG-compressed entries (Vista+ supports PNG inside ICO)
function New-Ico {
    param($src, $path, $sizes)
    $ms = New-Object System.IO.MemoryStream
    $bw = New-Object System.IO.BinaryWriter($ms)

    # ICONDIR header
    $bw.Write([uint16]0)              # reserved
    $bw.Write([uint16]1)              # type = icon
    $bw.Write([uint16]$sizes.Count)   # image count

    $offset = 6 + (16 * $sizes.Count)
    $images = @()

    foreach ($size in $sizes) {
        $bmp = New-Object System.Drawing.Bitmap($size, $size)
        $g = [System.Drawing.Graphics]::FromImage($bmp)
        $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
        $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
        $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
        $g.CompositingQuality = [System.Drawing.Drawing2D.CompositingQuality]::HighQuality
        $g.DrawImage($src, 0, 0, $size, $size)
        $g.Dispose()

        $pngMs = New-Object System.IO.MemoryStream
        $bmp.Save($pngMs, [System.Drawing.Imaging.ImageFormat]::Png)
        $pngBytes = $pngMs.ToArray()
        $pngMs.Dispose()
        $bmp.Dispose()

        # ICONDIRENTRY
        $w = if ($size -ge 256) { 0 } else { $size }
        $h = if ($size -ge 256) { 0 } else { $size }
        $bw.Write([byte]$w)               # width
        $bw.Write([byte]$h)               # height
        $bw.Write([byte]0)                # colors
        $bw.Write([byte]0)                # reserved
        $bw.Write([uint16]1)              # planes
        $bw.Write([uint16]32)             # bit count
        $bw.Write([uint32]$pngBytes.Length) # bytes
        $bw.Write([uint32]$offset)        # offset

        $images += ,$pngBytes
        $offset += $pngBytes.Length
    }

    foreach ($pngBytes in $images) {
        $bw.Write($pngBytes)
    }

    $bw.Flush()
    [System.IO.File]::WriteAllBytes($path, $ms.ToArray())
    $bw.Dispose()
    $ms.Dispose()
    Write-Host "  SAVED: $path (multi-size ICO: $($sizes -join ', '))" -ForegroundColor Green
}

New-Ico $square (Join-Path $assetsDir "windrop.ico") @(16, 24, 32, 48, 64, 128, 256)

# --- Step 6: Also save the full logo with text for About screens ---
$fullPng = New-Object System.Drawing.Bitmap(512, 341)
$g = [System.Drawing.Graphics]::FromImage($fullPng)
$g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
$g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
$g.CompositingQuality = [System.Drawing.Drawing2D.CompositingQuality]::HighQuality
$g.Clear([System.Drawing.Color]::Transparent)
$ratio = [Math]::Min(512.0 / $img.Width, 341.0 / $img.Height)
$newW = [int]($img.Width * $ratio)
$newH = [int]($img.Height * $ratio)
$offX = [int]((512 - $newW) / 2)
$offY = [int]((341 - $newH) / 2)
$g.DrawImage($img, $offX, $offY, $newW, $newH)
$g.Dispose()
$fullPng.Save((Join-Path $assetsDir "windrop-about.png"), [System.Drawing.Imaging.ImageFormat]::Png)
$fullPng.Dispose()
Write-Host "  SAVED: windrop-about.png (512x341 with text)" -ForegroundColor Green

$square.Dispose()
$mark.Dispose()
$img.Dispose()

Write-Host "`n=== ICON GENERATION COMPLETE ===" -ForegroundColor Cyan
Get-ChildItem $assetsDir | Select-Object Name, Length
