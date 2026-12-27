# The native binary set and release profile must match local packaging.
param([switch]$Wpf)
$ErrorActionPreference = 'Stop'
$repo = Split-Path $PSScriptRoot -Parent
$cargo = (Get-Command cargo -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source)
if (-not $cargo -and (Test-Path "$env:USERPROFILE\.cargo\bin\cargo.exe")) { $cargo = "$env:USERPROFILE\.cargo\bin\cargo.exe" }
if (-not $cargo) { throw 'cargo not found: Rust toolchain is required to build the Rust backend workspace' }

# Cargo.lock is excluded from this source tree. Resolve it once on a clean
# checkout, then keep the release build itself --locked so dependencies cannot
# drift between lock generation and compilation.
$lockFile = Join-Path $repo 'rust\Cargo.lock'
if (-not (Test-Path -LiteralPath $lockFile -PathType Leaf)) {
  Write-Host 'Cargo.lock is missing; generating the workspace lockfile before the locked build.'
  & $cargo generate-lockfile --manifest-path "$repo\rust\Cargo.toml"
  if ($LASTEXITCODE -ne 0) { throw "cargo generate-lockfile failed ($LASTEXITCODE)" }
}

# Tauri builds require the frontend. Ensure the embedded UI exists before Rust compiles.
if (-not $Wpf) {
  $uiDist = Join-Path $repo 'windrop\ui\dist\index.html'
  if (-not (Test-Path -LiteralPath $uiDist -PathType Leaf)) {
    throw "Embedded UI not built: $uiDist missing`n  Tauri (Windrop-desktop) requires this file as its frontendDist`n  Remediate: cd $repo\windrop\ui; npm ci --no-audit --no-fund; npm run build"
  }
}

Push-Location "$repo\rust"
try {
  $buildArgs = @('build','--release','--locked','--workspace')
  if ($wpf) { $buildArgs += @('--exclude','Windrop-desktop','--exclude','Windrop-plugin-host') }
  else {
    $buildArgs = @('build','--release','--locked','-p','Windrop-gpui','-p','Windrop-desktop','-p','Windrop-mcp','-p','Windrop-engine',
                   '-p','Windrop-plugin-host','-p','Windrop-huaweishare','-p','Windrop-flclash-shim')
  }
  & $cargo @buildArgs
  if ($LASTEXITCODE -ne 0) { throw 'Rust backend workspace build failed' }
} finally { Pop-Location }


