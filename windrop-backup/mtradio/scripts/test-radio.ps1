#Requires -RunAsAdministrator
# Hardware rounds for the radio daemon. -Quick: one short listen on channel 6.
param([switch]$Quick, [switch]$Tx, [switch]$Kinds)
$runs = if ($Kinds) { @('Windrop-radio-mt.exe|6 --test-kinds 20') } elseif ($Tx) { @('Windrop-radio-mt.exe|44 --test-tx 4') } elseif ($Quick) { @('Windrop-radio-mt.exe|6 --test-rx 6') } else { @(
  'Windrop-radio-mt.exe|6 --test-rx 8',
  'Windrop-radio-mt.exe|149 --test-rx 12',
  'Windrop-radio-mt.exe|44 --test-rx 12',
  'Windrop-radio-mt.exe|6 --test-tx 5') }
# An installed Windrop owns the card: stop its service for the test, start it again after.
$svc = Get-Service WindropService -ErrorAction SilentlyContinue
if ($svc -and $svc.Status -eq 'Running') { Stop-Service WindropService -Force; Start-Sleep 3 }
try { & (Join-Path $PSScriptRoot 'smoke-test.ps1') -Step id -Runs $runs }
finally { if ($svc) { Start-Service WindropService } }


