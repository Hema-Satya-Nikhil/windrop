# ==============================================================================
# strip-cjk.ps1
# Remove all CJK (Chinese/Japanese/Korean) characters from all text files
# Run from: F:\windrop
# Target:   F:\windrop\windrop
# ==============================================================================
$ErrorActionPreference = "Continue"
$SRC = "F:\windrop\windrop"

$textExts = @('.cs', '.xaml', '.csproj', '.sln', '.rs', '.toml', '.json', '.iss', '.ps1', '.py',
              '.md', '.txt', '.html', '.css', '.ts', '.tsx', '.xml', '.inf', '.cfg', '.ini',
              '.svg', '.yml', '.yaml', '.config', '.resx', '.resources', '.cshtml', '.csproj')

# CJK Unicode ranges: Chinese, Japanese, Korean
$cjkPattern = '[\u2E80-\u2EFF\u2F00-\u2FDF\u3040-\u309F\u30A0-\u30FF\u3100-\u312F\u3130-\u318F\u3190-\u319F\u31A0-\u31BF\u31C0-\u31EF\u31F0-\u31FF\u3200-\u32FF\u3300-\u33FF\u3400-\u4DBF\u4DC0-\u4DFF\u4E00-\u9FFF\uF900-\uFAFF\uAC00-\uD7AF\uFF00-\uFFEF\u3000-\u303F\u2010-\u2027\u2030-\u205F]'

$files = Get-ChildItem -Path $SRC -Recurse -File | Where-Object { $textExts -contains $_.Extension }

$stripped = 0
$totalCjk = 0
foreach ($file in $files) {
    try {
        $content = Get-Content -Path $file.FullName -Raw -ErrorAction Stop
        $original = $content
        # Remove all CJK characters
        $content = [regex]::Replace($content, $cjkPattern, '')
        # Clean up multiple newlines left behind
        $content = [regex]::Replace($content, '\n{3,}', "`n`n")
        # Clean up lines that are now just whitespace
        $lines = $content -split "`n" | ForEach-Object { $_.TrimEnd() }
        $content = $lines -join "`n"
        if ($content -ne $original) {
            Set-Content -Path $file.FullName -Value $content -Encoding UTF8 -ErrorAction Stop
            $stripped++
            # Count removed CJK chars
            $removed = ($original.Length - $content.Length)
            $totalCjk += $removed
            Write-Host "  STRIPPED: $($file.FullName) (removed ~$removed chars)" -ForegroundColor Green
        }
    } catch {}
}

Write-Host "`n=== CJK STRIP COMPLETE ===" -ForegroundColor Cyan
Write-Host "Files stripped: $stripped" -ForegroundColor Green
Write-Host "Approx CJK chars removed: $totalCjk" -ForegroundColor Green
