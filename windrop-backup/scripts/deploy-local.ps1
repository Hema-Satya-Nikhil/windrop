#Requires -RunAsAdministrator
# Development: puts a freshly built radio and service from build\stage into an
# installed Windrop and restarts the service. Logs to build\deploy.log.
param([string]$Target = "$env:ProgramFiles\Windrop")
$repo = Split-Path $PSScriptRoot -Parent
Start-Transcript "$repo\build\deploy.log" -Force | Out-Null
try {
  Stop-Service WindropService -Force -ErrorAction SilentlyContinue
  Get-Process Windrop-service-rs, WindropService, Windrop-radio, awdld -ErrorAction SilentlyContinue | Stop-Process -Force
  Start-Sleep 2
  Copy-Item "$repo\build\stage\radio\Windrop-radio.exe" "$Target\radio\" -Force
  Copy-Item "$repo\build\stage\Windrop-service-rs.exe" "$Target\" -Force
  if (Test-Path "$repo\build\stage\WindropService.exe") { Copy-Item "$repo\build\stage\WindropService.exe" "$Target\" -Force }
  # The client and the AirDrop engine too; the user's client is started again afterwards.
  Get-Process Windrop -ErrorAction SilentlyContinue | Stop-Process -Force
  Get-CimInstance Win32_Process -Filter "Name='Windrop-airdrop.exe'" | Where-Object { $_.ExecutablePath -like "$Target*" } |
    ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
  Start-Sleep 1
  Copy-Item "$repo\build\stage\Windrop.exe" "$Target\" -Force
  Copy-Item "$repo\build\stage\Windrop-airdrop.exe" "$Target\" -Force
  # The receiver's spare ports (8772-8779) beside 8771.
  Get-NetFirewallRule -DisplayName 'Windrop AirDrop receiver' -ErrorAction SilentlyContinue |
    Set-NetFirewallRule -LocalPort 8771-8779
  Set-Service WindropService -StartupType Automatic
  Start-Service WindropService
  Get-Item "$Target\radio\Windrop-radio.exe", "$Target\Windrop-service-rs.exe" | Select-Object Name, LastWriteTime
  'deployed'
} catch { $_ | Out-String }
Stop-Transcript | Out-Null


