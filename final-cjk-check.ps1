# Final CJK check
$ErrorActionPreference = "Continue"
$SRC = "F:\windrop\windrop"
$cjkPattern = '[\u2E80-\u2EFF\u2F00-\u2FDF\u3040-\u309F\u30A0-\u30FF\u3100-\u312F\u3130-\u318F\u3190-\u319F\u31A0-\u31BF\u31C0-\u31EF\u31F0-\u31FF\u3200-\u32FF\u3300-\u33FF\u3400-\u4DBF\u4DC0-\u4DFF\u4E00-\u9FFF\uF900-\uFAFF\uAC00-\uD7AF\uFF00-\uFFEF\u3000-\u303F]'

$textExts = @('.cs', '.xaml', '.csproj', '.sln', '.rs', '.toml', '.json', '.iss', '.ps1', '.py',
              '.md', '.txt', '.html', '.css', '.ts', '.tsx', '.xml', '.inf', '.cfg', '.ini',
              '.svg', '.yml', '.yaml', '.config', '.resx', '.manifest', '.cpp', '.h', '.c',
              '.hpp', '.cc', '.rc', '.def', '.sql', '.mjs', '.ts', '.patch', '.log',
              '.nekotheme', '.cmd', '.lock')

$files = Get-ChildItem -Path $SRC -Recurse -File | Where-Object { $textExts -contains $_.Extension }

$found = 0
foreach ($file in $files) {
    try {
        $content = Get-Content -Path $file.FullName -Raw -ErrorAction Stop
        if ($content -match $cjkPattern) {
            Write-Host "  CJK FOUND: $($file.FullName)" -ForegroundColor Yellow
            $found++
        }
    } catch {}
}

if ($found -eq 0) {
    Write-Host "=== NO CJK CHARACTERS FOUND - ALL CLEAN ===" -ForegroundColor Green
} else {
    Write-Host "=== $found FILES STILL CONTAIN CJK CHARACTERS ===" -ForegroundColor Yellow
}
