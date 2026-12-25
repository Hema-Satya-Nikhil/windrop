# ==============================================================================
# replace-locale.ps1
# Replace {local:T key} markup in XAML files with English text from en.json
# Preserves all element names, event handlers, and logic
# Run from: F:\windrop
# ==============================================================================
$ErrorActionPreference = "Continue"
$SRC = "F:\windrop\windrop"
$localeFile = Join-Path $SRC "app\client\Locales\en.json"

Write-Host "=== LOCALE REPLACEMENT ===" -ForegroundColor Cyan

# Load English locale
$json = Get-Content -Path $localeFile -Raw -ErrorAction Stop
$locale = $json | ConvertFrom-Json

# Build a dictionary of key -> value
$map = @{}
foreach ($prop in $locale.PSObject.Properties) {
    $map[$prop.Name] = $prop.Value
}
Write-Host "Loaded $($map.Count) locale entries" -ForegroundColor Green

# Find all XAML files
$xamlFiles = Get-ChildItem -Path $SRC -Recurse -Filter "*.xaml" -File
Write-Host "Found $($xamlFiles.Count) XAML files" -ForegroundColor Green

$replaced = 0
$filesUpdated = 0

foreach ($file in $xamlFiles) {
    try {
        $content = Get-Content -Path $file.FullName -Raw -ErrorAction Stop
        $original = $content
        
        # Replace {local:T key} patterns
        $content = [regex]::Replace($content, '{local:T\s+([^}]+)}', {
            param($match)
            $key = $match.Groups[1].Value
            if ($map.ContainsKey($key)) {
                $replaced++
                $map[$key]
            } else {
                $match.Value  # leave unknown keys as-is
            }
        })
        
        # Also handle {local:T key} with format args like {local:T key, arg}
        # These are less common but let's handle simple cases
        
        if ($content -ne $original) {
            Set-Content -Path $file.FullName -Value $content -Encoding UTF8 -ErrorAction Stop
            $filesUpdated++
        }
    } catch {
        Write-Warning "Failed to process $($file.FullName): $_"
    }
}

Write-Host "`n=== LOCALE REPLACEMENT COMPLETE ===" -ForegroundColor Cyan
Write-Host "Strings replaced: $replaced" -ForegroundColor Green
Write-Host "Files updated: $filesUpdated" -ForegroundColor Green
