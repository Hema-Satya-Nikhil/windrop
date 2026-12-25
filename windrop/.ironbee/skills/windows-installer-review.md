---
from: .ironbee/procedures/windows-installer-review/SKILL.md
paths:
- driver/**
- installer/**
- scripts/build-installer.ps1
- scripts/build-rust-client.ps1
- scripts/driver-settings.ps1
- scripts/package-driver.ps1
- scripts/take-card.ps1
- scripts/give-card.ps1
- rtw89radio/scripts/**
- rust/crates/Windrop-service/src/control_pipe.rs
- rust/crates/Windrop-service/src/supervisor_handback.rs
- rust/crates/Windrop-service/src/supervisor_windows.rs
- rust/crates/Windrop-service/src/wlan_backup.rs
- rust/crates/Windrop-win-platform/src/uac.rs
- rust/crates/Windrop-win-platform/src/firewall.rs
- rust/crates/Windrop-win-shell/src/shell_reg.rs
- rust/crates/Windrop-desktop/src/desktop/launch_update.rs
- app/shellext/**
- .github/workflows/report-test.yml
- .github/report-fixture/**
---


