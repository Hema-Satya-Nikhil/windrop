# ==============================================================================
# create-new-logo.ps1
# Create a new Windrop logo SVG and replace all references
# ==============================================================================
$ErrorActionPreference = "Continue"
$SRC = "F:\windrop\windrop"

# Create a simple Windrop logo SVG - just text + simple droplet shape
# The logo is 467x745 with text "WINDROP" + graphical mark below

# Option 1: Simple text-based SVG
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

# Write the new SVG
$svgPath = Join-Path $SRC "app/assets/windrop-mark.svg"
$svgPathFull = $svgPath
[System.IO.File]::WriteAllText($svgPathFull, $simpleSvg, [System.Text.Encoding]::UTF8)
Write-Host "Created: $svgPathFull" -ForegroundColor Green

# Now replace ALL references from cat-mark to windrop-mark across the project

# Patterns to replace (case insensitive for filenames)
$replacements = @(
    # XAML files - update source
    @{ pattern = 'cat-mark\.svg'; to = 'windrop-mark.svg' },
    # .cs files - update resource names and strings
    @{ pattern = 'cat-mark', to = 'windrop-mark', case = 'ignore' },
    # csproj - update embedded resource
    @{ pattern = 'cat-mark\.svg', to = 'windrop-mark.svg' },
    # Rust - update paths
    @{ pattern = 'cat-mark', to = 'windrop-mark', case = 'ignore' },
    # SVG filename in code
    @{ pattern = 'Windrop.Assets.cat-mark.svg', to = 'Windrop.Assets.windrop-mark.svg' },
)

# Collect all text files
$textExts = @('.cs', '.xaml', '.csproj', '.sln', '.rs', '.toml', '.json', '.svg', '.manifest')
$files = Get-ChildItem -Path $SRC -Recurse -File | Where-Object { $textExts -contains $_.Extension }

$updated = 0
foreach ($file in $files) {
    try {
        $content = Get-Content -Path $file.FullName -Raw -ErrorAction Stop
        $original = $content
        
        # Apply replacements
        foreach ($rep in $replacements) {
            if ($rep.key -eq $null -or $rep.key -eq '') { continue }
            if ($rep.case -eq 'ignore') {
                $content = [regex]::Replace($content, [regex]::Escape($rep.pattern), $rep.to, 'IgnoreCase')
            } else {
                $content = $content -replace [regex]::Escape($rep.pattern), $rep.to
            }
        }
        
        if ($content -ne $original) {
            Set-Content -Path $file.FullName -Value $content -Encoding UTF8 -ErrorAction Stop
            $updated++
            Write-Host "  UPDATED: $($file.FullName)" -ForegroundColor Green
        }
    } catch {}
}

Write-Host "`n=== LOGO REPLACEMENT COMPLETE ===" -ForegroundColor Cyan
Write-Host "Files updated: $updated" -ForegroundColor Green
