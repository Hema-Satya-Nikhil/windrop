# Rewrite just the catMarkSvg → windropMarkSvg section of icons.ts
$ErrorActionPreference = "Stop"
$SRC = "F:\windrop\windrop"

# Read the file as array of lines
$lines = Get-Content -Path "$SRC/ui/src/components/icons.ts" -ErrorAction Stop

# Check file length
if ($lines.Count -ge 143) {
    # Replace lines 137-144 (1-based). PowerShell array is 0-based, so indices 136-143
    $newFunction = @"
/** The Windrop mark (app/assets/windrop-mark.svg) on its 32 x 32 grid. */
export function windropMarkSvg(size = 32): string {
  const inner =
    '<path fill="#111111" d="M 16.0,6.32 C 17.97,6.32 19.35,6.75 20.5,7.12 L 26.3,2.46 C 26.96,1.92 28.0,2.03 28.1,3.23 L 28.87,12.6 C 29.81,13.78 30.5,16.1 30.5,19.0 C 30.5,26.29 23.59,29.89 16.0,29.89 C 8.41,29.89 1.5,26.29 1.5,19.0 C 1.5,16.1 2.19,13.78 3.13,12.6 L 3.9,3.23 C 4.0,2.03 5.04,1.92 5.7,2.46 L 11.5,7.12 C 12.65,6.75 16.0,6.32 16.0,6.32 Z"/>' +
    '<circle cx="10.82" cy="18.56" r="1.75" fill="#FFFFFF"/>' +
    '<circle cx="21.18" cy="18.56" r="1.75" fill="#FFFFFF"/>';
  return wrap(inner, size, '0 0 32 32', 'nd-windrop-mark');
}
"@

    # Keep lines 1-136 (0-based: 0 to 135), replace 137-144 (0-based: 136 to 143), keep 145+ (0-based: 144+)
    $lines = $lines[0..135] + @($newFunction -split "`n") + $lines[144..($lines.Count-1)]
    Write-Host "Replaced lines 137-144 in icons.ts" -ForegroundColor Green
} else {
    Write-Host "File has $($lines.Count) lines, expected at least 143" -ForegroundColor Red
}

# Write back
Set-Content -Path "$SRC/ui/src/components/icons.ts" -Value $lines -Encoding UTF8 -ErrorAction Stop
Write-Host "Wrote updated icons.ts" -ForegroundColor Green
