# Fix author in all theme files
$themeDir = "F:\windrop\windrop\app\client\Themes"
$themes = Get-ChildItem -Path $themeDir -Filter "*.nekotheme" -File
foreach ($t in $themes) {
    $content = Get-Content -Path $t.FullName -Raw
    $content = $content -replace '"author": "nekodrop"', '"author": "HEMA SATYA NIKHIL"'
    Set-Content -Path $t.FullName -Value $content -Encoding UTF8
    Write-Host "  UPDATED: $($t.Name)" -ForegroundColor Green
}
Write-Host "Done: $($themes.Count) theme files updated" -ForegroundColor Green
