# ==============================================================================
# ultimate-cleanup.ps1
# Ultimate final cleanup: catch all remaining references
# ==============================================================================
$ErrorActionPreference = "Continue"
$SRC = "F:\windrop\windrop"

$textExts = @('.cs', '.xaml', '.csproj', '.sln', '.rs', '.toml', '.json', '.iss', '.ps1', '.py',
              '.md', '.txt', '.html', '.css', '.ts', '.tsx', '.xml', '.inf', '.cfg', '.ini',
              '.svg', '.yml', '.yaml', '.config', '.resx', '.manifest', '.cpp', '.h', '.c',
              '.hpp', '.cc', '.rc', '.def', '.sql', '.mjs', '.ts', '.patch', '.log',
              '.nekotheme', '.cmd', '.lock')

$files = Get-ChildItem -Path $SRC -Recurse -File | Where-Object { $textExts -contains $_.Extension }

# Order matters: most specific patterns first
$replacements = @(
    @('nekodrop.studiozhe.com', 'windrop.dev'),
    @('studiozhe.com', 'windrop.dev'),
    @('Windrop-studiozhe', 'windrop'),
    @('studiozhe', 'windrop'),
    @('zheznanohana', 'HEMA-SATYA-NIKHIL'),
    @('NekoDrop', 'Windrop'),
    @('NEKODROP', 'WINDROP'),
    @('nekodrop', 'windrop'),
    @('Nekodrop', 'Windrop'),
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

Write-Host "`n=== ULTIMATE CLEANUP COMPLETE ===" -ForegroundColor Cyan
Write-Host "Files updated: $count" -ForegroundColor Green
