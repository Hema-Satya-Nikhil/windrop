# ==============================================================================
# final-cleanup.ps1
# Final comprehensive cleanup: replace all remaining NekoDrop references
# ==============================================================================
$ErrorActionPreference = "Continue"
$SRC = "F:\windrop\windrop"

$textExts = @('.cs', '.xaml', '.csproj', '.sln', '.rs', '.toml', '.json', '.iss', '.ps1', '.py',
              '.md', '.txt', '.html', '.css', '.ts', '.tsx', '.xml', '.inf', '.cfg', '.ini',
              '.svg', '.yml', '.yaml', '.config', '.resx', '.manifest', '.cpp', '.h', '.c',
              '.hpp', '.cc', '.rc', '.def', '.sql', '.mjs', '.ts', '.patch', '.log',
              '.nekotheme', '.cmd')

$files = Get-ChildItem -Path $SRC -Recurse -File | Where-Object { $textExts -contains $_.Extension }

$replacements = @(
    @('NekoDrop', 'Windrop'),
    @('NEKODROP', 'WINDROP'),
    @('nekodrop', 'windrop'),
    @('Nekodrop', 'Windrop'),
    @('zheznanohana', 'HEMA-SATYA-NIKHIL'),
    @('zheznanohana/nekodrop', 'HEMA-SATYA-NIKHIL/windrop'),
    @('studiozhe.com', 'windrop.dev'),
    @('nekodrop.studiozhe.com', 'windrop.dev')
)

$count = 0
$skipped = 0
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
    } catch {
        $skipped++
    }
}

Write-Host "`n=== FINAL CLEANUP COMPLETE ===" -ForegroundColor Cyan
Write-Host "Files updated: $count" -ForegroundColor Green
Write-Host "Files skipped (locked/binary): $skipped" -ForegroundColor Yellow
