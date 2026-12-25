# ==============================================================================
# final-fix.ps1
# Final pass: rename NekoDrop->Windrop and replace locale markup in restored XAML
# ==============================================================================
$ErrorActionPreference = "Continue"
$SRC = "F:\windrop\windrop"

# 1. Replace NekoDrop -> Windrop in all text files
$textExts = @('.cs', '.xaml', '.csproj', '.sln', '.rs', '.toml', '.json', '.iss', '.ps1', '.py',
              '.md', '.txt', '.html', '.css', '.ts', '.tsx', '.xml', '.inf', '.cfg', '.ini',
              '.svg', '.yml', '.yaml', '.config', '.resx', '.manifest')

$files = Get-ChildItem -Path $SRC -Recurse -File | Where-Object { $textExts -contains $_.Extension }

$replacements = @(
    @('NekoDrop', 'Windrop'),
    @('NEKODROP', 'WINDROP'),
    @('nekodrop', 'windrop'),
    @('Nekodrop', 'Windrop'),
    @('zheznanohana', 'HEMA-SATYA-NIKHIL'),
    @('zheznanohana/nekodrop', 'HEMA-SATYA-NIKHIL/windrop'),
    @('studiozhe.com', 'windrop.dev'),
    @('nekodrop.studiozhe.com', 'windrop.dev'),
    @('AirDrop for Windows', 'Windrop - Native File Transfer for Windows')
)

$count = 0
foreach ($file in $files) {
    try {
        $content = Get-Content -Path $file.FullName -Raw -ErrorAction Stop
        $original = $content
        foreach ($pair in $replacements) {
            $content = $content -replace [regex]::Escape($pair[0]), $pair[1]
        }
        if ($content -ne $original) {
            Set-Content -Path $file.FullName -Value $content -Encoding UTF8 -ErrorAction Stop
            $count++
            Write-Host "  UPDATED: $($file.FullName)" -ForegroundColor Green
        }
    } catch {}
}
Write-Host "Files updated in final pass: $count" -ForegroundColor Green

# 2. Replace {local:T key} with English in XAML files
$localeFile = Join-Path $SRC "app\client\Locales\en.json"
$json = Get-Content -Path $localeFile -Raw -ErrorAction Stop
$locale = $json | ConvertFrom-Json
$map = @{}
foreach ($prop in $locale.PSObject.Properties) { $map[$prop.Name] = $prop.Value }

$xamlFiles = Get-ChildItem -Path $SRC -Recurse -Filter "*.xaml" -File
$xcount = 0
foreach ($file in $xamlFiles) {
    try {
        $content = Get-Content -Path $file.FullName -Raw -ErrorAction Stop
        $original = $content
        $content = [regex]::Replace($content, '{local:T\s+([^}]+)}', {
            param($match)
            $key = $match.Groups[1].Value
            if ($map.ContainsKey($key)) { $map[$key] } else { $match.Value }
        })
        if ($content -ne $original) {
            Set-Content -Path $file.FullName -Value $content -Encoding UTF8 -ErrorAction Stop
            $xcount++
        }
    } catch {}
}
Write-Host "XAML files updated in final pass: $xcount" -ForegroundColor Green

Write-Host "`n=== FINAL FIX COMPLETE ===" -ForegroundColor Cyan
