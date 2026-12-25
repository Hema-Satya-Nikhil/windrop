# ==============================================================================
# replace-logo.ps1
# Replace all cat-mark.svg references with windrop-mark.svg
# ==============================================================================
$ErrorActionPreference = "Continue"
$SRC = "F:\windrop\windrop"

# Step 1: Write the new Windrop logo SVG
$simpleSvg = @'
<?xml version="1.0" encoding="UTF-8"?>
<svg width="64" height="64" viewBox="0 0 64 64" xmlns="http://www.w3.org/2000/svg">
  <!-- Windrop text -->
  <text x="0" y="40" font-family="Verdana, Arial, sans-serif" font-size="32" fill="#FFFFFF" font-weight="bold" text-anchor="middle">W</text>
  <!-- Simple droplet -->
  <circle cx="32" cy="52" r="10" fill="#FFFFFF"/>
  <line x1="24" y1="58" x2="40" y2="58" stroke="#FFFFFF" stroke-width="2"/>
  <polygon points="28,64 36,64 32,58" fill="#FFFFFF"/>
</svg>
'@

$svgPath = Join-Path $SRC "app/assets/windrop-mark.svg"
[System.IO.File]::WriteAllText($svgPath, $simpleSvg, [System.Text.Encoding]::UTF8)
Write-Host "Created: $svgPath" -ForegroundColor Green

# Step 2: New embedded resource name
$newResource = "Windrop.Assets.windrop-mark.svg"

# Step 3: Collect all files that need updating
$textExts = @('.cs', '.xaml', '.csproj', '.sln', '.svg')
$files = Get-ChildItem -Path $SRC -Recurse -File | Where-Object { $textExts -contains $_.Extension }

# Step 4: Define old and new patterns
$oldPatterns = @(
    "cat-mark.svg",
    "cat-mark",
    "Windrop.Assets.cat-mark.svg"
)

$newPattern = "windrop-mark.svg"

$count = 0
foreach ($file in $files) {
    try {
        $content = Get-Content -Path $file.FullName -Raw -ErrorAction Stop
        $original = $content
        
        # Replace old patterns with new
        foreach ($old in $oldPatterns) {
            $content = $content -replace [regex]::Escape($old), $newPattern
        }
        
        # Also replace resource name string specifically
        $content = $content -replace 'Windrop\.Assets\.cat-mark\.svg', 'Windrop.Assets.windrop-mark.svg'
        
        if ($content -ne $original) {
            Set-Content -Path $file.FullName -Value $content -Encoding UTF8 -ErrorAction Stop
            $count++
            Write-Host "  UPDATED: $($file.FullName)" -ForegroundColor Green
        }
    } catch {}
}

Write-Host "`n=== LOGO REPLACEMENT COMPLETE ===" -ForegroundColor Cyan
Write-Host "Files updated: $count" -ForegroundColor Green
