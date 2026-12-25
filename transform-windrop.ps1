# ==============================================================================
# transform-windrop.ps1
# NekoDrop -> Windrop rebranding, credential stripping, Chinese removal
# Run from: F:\windrop
# Target:   F:\windrop\windrop
# ==============================================================================
$ErrorActionPreference = "Continue"

$SRC = "F:\windrop\windrop"
Write-Host "=== WINDROP TRANSFORM START ===" -ForegroundColor Cyan
Write-Host "Working in: $SRC" -ForegroundColor Cyan

# ------------------------------------------------------------------------------
# 1. RENAME FILES AND FOLDERS (deepest first)
# ------------------------------------------------------------------------------
Write-Host "`n[1/6] Renaming files and folders (nekodrop -> windrop)..." -ForegroundColor Yellow

$allItems = Get-ChildItem -Path $SRC -Recurse -Force | Sort-Object { $_.FullName.Length } -Descending

foreach ($item in $allItems) {
    $newName = $item.Name -replace '(?i)nekodrop', 'windrop'
    $newName = $newName -replace '(?i)NekoDrop', 'Windrop'
    $newName = $newName -replace '(?i)NEKODROP', 'WINDROP'

    if ($newName -ne $item.Name) {
        $newPath = Join-Path $item.Parent.FullName $newName
        try {
            Rename-Item -Path $item.FullName -NewName $newName -ErrorAction Stop
            Write-Host "  RENAMED: $($item.Name) -> $newName" -ForegroundColor Green
        } catch {
            Write-Warning "  FAILED to rename $($item.FullName): $_"
        }
    }
}

# ------------------------------------------------------------------------------
# 2. REPLACE TEXT CONTENT INSIDE FILES
# ------------------------------------------------------------------------------
Write-Host "`n[2/6] Replacing text content inside files..." -ForegroundColor Yellow

$textExts = @('.cs', '.xaml', '.csproj', '.sln', '.rs', '.toml', '.json', '.iss', '.ps1', '.py',
              '.md', '.txt', '.html', '.css', '.ts', '.tsx', '.xml', '.inf', '.cfg', '.ini',
              '.svg', '.yml', '.yaml', '.config', '.resx')

$files = Get-ChildItem -Path $SRC -Recurse -File | Where-Object { $textExts -contains $_.Extension }

# Replacement pairs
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

$replaceCount = 0
foreach ($file in $files) {
    try {
        $content = Get-Content -Path $file.FullName -Raw -ErrorAction Stop
        $original = $content
        foreach ($pair in $replacements) {
            $content = $content -replace [regex]::Escape($pair[0]), $pair[1]
        }
        if ($content -ne $original) {
            Set-Content -Path $file.FullName -Value $content -Encoding UTF8 -ErrorAction Stop
            $replaceCount++
            Write-Host "  UPDATED: $($file.FullName)" -ForegroundColor Green
        }
    } catch {}
}
Write-Host "Total files updated: $replaceCount" -ForegroundColor Green

# ------------------------------------------------------------------------------
# 3. REMOVE CHINESE LOCALIZATION
# ------------------------------------------------------------------------------
Write-Host "`n[3/6] Removing Chinese localization..." -ForegroundColor Yellow

$zhFolders = Get-ChildItem -Path $SRC -Recurse -Directory | Where-Object {
    $_.Name -match 'zh-Hans|zh-Hant|zh-CN|zh-TW'
}
foreach ($folder in $zhFolders) {
    Remove-Item -Path $folder.FullName -Recurse -Force -ErrorAction SilentlyContinue
    Write-Host "  REMOVED folder: $($folder.FullName)" -ForegroundColor Green
}

$zhFiles = Get-ChildItem -Path $SRC -Recurse -File | Where-Object {
    $_.Name -match 'zh-Hans|zh-Hant|zh-CN|zh-TW|\.zh\.'
}
foreach ($f in $zhFiles) {
    Remove-Item -Path $f.FullName -Force -ErrorAction SilentlyContinue
    Write-Host "  REMOVED file: $($f.FullName)" -ForegroundColor Green
}

# ------------------------------------------------------------------------------
# 4. CREDENTIAL / SECRET STRIPPING
# ------------------------------------------------------------------------------
Write-Host "`n[4/6] Scanning and stripping credentials/secrets..." -ForegroundColor Yellow

$secretPatterns = @(
    '(?i)(api[_-]?key|apikey)\s*[:=]\s*["'']?[A-Za-z0-9_\-]{16,}["'']?',
    '(?i)(secret|token|password|passwd)\s*[:=]\s*["'']?[A-Za-z0-9_\-!@#$%^&*]{8,}["'']?',
    '(?i)(github[_-]?token|pat|access[_-]?token)\s*[:=]\s*["'']?[A-Za-z0-9_\-]{20,}["'']?',
    '(?i)-----BEGIN [A-Z ]+PRIVATE KEY-----',
    '(?i)ssh-rsa\s+[A-Za-z0-9+/]{100,}',
    '(?i)ghp_[A-Za-z0-9]{36,}',
    '(?i)glpat-[A-Za-z0-9\-]{20,}'
)

$secretFiles = @()
foreach ($file in $files) {
    try {
        $content = Get-Content -Path $file.FullName -Raw -ErrorAction Stop
        $modified = $false
        foreach ($pat in $secretPatterns) {
            if ($content -match $pat) {
                $content = [regex]::Replace($content, $pat, '${1} = "REDACTED_FOR_WINDPROPUBLIC"')
                $modified = $true
            }
        }
        if ($modified) {
            Set-Content -Path $file.FullName -Value $content -Encoding UTF8 -ErrorAction Stop
            $secretFiles += $file.FullName
            Write-Host "  SANITIZED: $($file.FullName)" -ForegroundColor Green
        }
    } catch {}
}
Write-Host "Files sanitized: $($secretFiles.Count)" -ForegroundColor Green

# ------------------------------------------------------------------------------
# 5. UPDATE CREDITS / AUTHOR / LICENSE HEADERS
# ------------------------------------------------------------------------------
Write-Host "`n[5/6] Updating credits to HEMA SATYA NIKHIL..." -ForegroundColor Yellow

$spdxReplacement = "// SPDX-License-Identifier: GPL-2.0-only`n// Copyright (c) 2026 HEMA SATYA NIKHIL`n// Windrop - Native File Transfer for Windows`n// All rights reserved."

foreach ($file in $files) {
    try {
        $content = Get-Content -Path $file.FullName -Raw -ErrorAction Stop
        $original = $content
        $content = $content -replace '// SPDX-License-Identifier: GPL-2\.0-only', $spdxReplacement
        if ($content -ne $original) {
            Set-Content -Path $file.FullName -Value $content -Encoding UTF8 -ErrorAction Stop
            Write-Host "  CREDITS UPDATED: $($file.FullName)" -ForegroundColor Green
        }
    } catch {}
}

# ------------------------------------------------------------------------------
# 6. RENAME KEY MANIFEST FILES
# ------------------------------------------------------------------------------
Write-Host "`n[6/6] Renaming key manifest files..." -ForegroundColor Yellow

$oldSln = Join-Path $SRC 'NekoDrop.sln'
$newSln = Join-Path $SRC 'Windrop.sln'
if (Test-Path $oldSln) { Rename-Item $oldSln $newSln -Force }

$oldIss = Join-Path $SRC 'installer\nekodrop.iss'
$newIss = Join-Path $SRC 'installer\windrop.iss'
if (Test-Path $oldIss) { Rename-Item $oldIss $newIss -Force }

$oldCsproj = Join-Path $SRC 'app\client\NekoDrop.csproj'
$newCsproj = Join-Path $SRC 'app\client\Windrop.csproj'
if (Test-Path $oldCsproj) { Rename-Item $oldCsproj $newCsproj -Force }

$oldServiceCsproj = Join-Path $SRC 'app\service\NekoDrop.Service.csproj'
$newServiceCsproj = Join-Path $SRC 'app\service\Windrop.Service.csproj'
if (Test-Path $oldServiceCsproj) { Rename-Item $oldServiceCsproj $newServiceCsproj -Force }

Write-Host "`n=== WINDROP TRANSFORM COMPLETE ===" -ForegroundColor Cyan
Write-Host "Project is now at: $SRC" -ForegroundColor Cyan
Write-Host "Next: Apply UI redesign files and run build commands." -ForegroundColor Cyan
