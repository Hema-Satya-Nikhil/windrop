# Windrop: Windows Client & Service Design

## 3.3.4+ Official Release (Rust + GPUI)

The installer entry point is `Windrop.exe`, produced by `rust/crates/Windrop-gpui`, which uses `Windrop-core` and `Windrop-desktop` through a shared controller. GPUI renders the unified sidebar window natively with Windows Fluent materials (Mica / Mica Alt / Acrylic / solid color); `Windrop-win-shell` handles the native tray, hotkeys, notifications, and drag-and-drop; the unified engine `Windrop-engine.exe` runs `WindropService` and the five built-in protocols, while Huawei Share (`Windrop-huaweishare.exe`) and the third-party plugin host (`Windrop-plugin-host.exe`) run independently. The early Tauri / WebView2 experimental branches are deprecated and are no longer installation or build dependencies. The earlier process and design notes below still apply to the service pipeline and interaction principles; the parts referring to the legacy WPF version are kept only for historical comparison.

### Official Release vs. Rollback Builds

On a Windows host with the build dependencies, run one of the following commands. Both paths share the service and protocol processes, but not the client or the staging directories.

| Purpose | Command (PowerShell) | Staging directory | Artifact |
|---|---|---|---|
| Official / preview build, default | `.\scripts\build-installer.ps1 -ClientBackend rust` | `build\stage` | `Windrop-<version>-setup.exe` |
| Historical rollback (legacy WPF) | `.\scripts\build-installer.ps1 -ClientBackend wpf` | `build\stage-wpf` | `rollback-wpf-<version>-setup.exe` |

The rollback build requires the .NET 8 SDK and the legacy client sources in `app/`, and does not depend on WebView2. Both installers use the same app ID and cannot be installed side by side. The mainline release and preview workflows build the GPUI package (about 19 MB) by default; if you need the rollback, you can also download `v3.2.0` directly from Releases.

### Run from Source (Windows, Rust + GPUI)

```powershell
cargo build --manifest-path rust/Cargo.toml --workspace --bins --locked
.\rust\target\debug\Windrop.exe --background
```

A normal launch opens the main window; passing file paths opens the to-send list. `--snapshot DIR --lang zh --light` runs the isolated offline demo and does not connect to the system service. Desktop settings conversion, system operations, and protocol routing live in `rust/crates/Windrop-desktop/` and `rust/crates/Windrop-gpui/`. The parts below that refer to the legacy WPF version are for behavioral comparison only.

Goal: use AirDrop like a built-in Windows feature. Install once, and no more UAC prompts afterwards; Wi-Fi keeps working normally for everyday browsing; incoming files arrive via system notifications, and outgoing files go through the Explorer right-click menu.

## 1. Process Structure

```
┌───────────── User Session ─────────────┐        ┌──────────── Session 0 (SYSTEM) ────────────┐
│ Windrop.exe (Rust tray client)         │ Pipe   │ WindropService (Windows service)           │
│ · Tray icon, send window, settings     │◄──────►│ · NIC ownership: Intel driver ⇄ proxy driver│
│ · System notifications (accept/reject) │\\.\pipe│ · Start/stop Windrop-radio / awdld / engine │
│ · Right-click "Send with Windrop" menu │\Windrop│ · Channel/country-code policy (6 → 44/149) │
│ · Bluetooth advert listener (wake)     │        │ · Transfers, progress, received files      │
└────────────────────────────────────────┘        └────────────────────────────────────────────┘
```

- The service runs as LocalSystem: locked memory pages (DMA), driver switching, creating Wintun/TAP adapters, and reading Wi-Fi profiles no longer require UAC.
- The client needs no administrator rights, starts with user logon (`HKCU\...\Run`), can only connect to the local pipe, and the pipe ACL only allows the interactive user and SYSTEM.

## 2. Relationship Between Networking and AirDrop (three modes, selectable in settings)

| Mode | Behavior | Cost |
|---|---|---|
| **Simultaneous** (default, when supported) | A user-mode driver opens two MAC contexts at once: one BSS_STA connected to your router, one LISTENER doing AWDL; the firmware time-shares channels (same as ForbiddenItlwm's coex mode). The network Windows sees is a TAP Ethernet adapter; DHCP/ARP is handled by the system itself | Only WPA2-PSK / open networks are supported; WPA3 and enterprise networks fall back to "on-demand" |
| On-demand | Normally the NIC browses the internet under the Intel driver; when your phone opens AirDrop (Bluetooth advert) or you click "Send", the service takes over the NIC and hands it back automatically when the transfer finishes | Internet drops for tens of seconds during the transfer |
| Off | An already-connected MT7925 keeps its station TAP; only awdld is stopped. In other cases the NIC is handed back to Windows | — |

The connection parameters for "Simultaneous" mode (SSID, BSSID, channel, password) are read by the service from Windows' current connection and profile via the WLAN API before it takes over the NIC; the user does not need to re-enter them.

## 3. UI (following the Windows 11 design specifications)

- **Tray icon**: state is shown through icon changes (idle / discoverable / transferring). Left-click opens the send window; right-click menu:
  - Open Windrop
  - Receive: Off / Contacts only (since 2.1.0; requires turning on the experimental switch in Settings → Apple ID and having an Apple ID identity) / Everyone for 10 minutes
  - Settings… / Quit
- **Send window**: Mica background, system accent color, follows the light/dark theme, rounded corners. The top half shows nearby devices, the bottom half shows the files to send (drag-and-drop supported). Click a device to start the transfer; progress is displayed on the device card.
- **Receive**: system notification (Toast) with the title "iPhone wants to send 2 photos" and the buttons "Accept / Reject". Clicking a button activates the client through the `Windrop:` protocol (the standard approach for packaged apps; no COM activator needed). After completion, another notification "Saved to Downloads\Windrop" is sent; clicking it opens the folder.
- **Explorer**:
  - Right-click menu "Send with Windrop": preferably provided through the MSIX sparse package `Windrop.shell` (`IExplorerCommand`, with multi-select support), unifying the Windows 11 primary menu and the Windows 10/11 classic menu entries; only when the sparse package is unavailable or registration fails does it fall back to writing the traditional registry keys (`HKCU\Software\Classes\*\shell\Windrop` and `Directory\shell\Windrop`), avoiding duplicate entries in the classic menu.
  - "Send to → Windrop" shortcut; both entries open the send window with the files attached.
- **Settings**: device name, save location, networking mode, start with Windows, and the list of always-accepted devices.

## 4. Packaging

- `Windrop-setup.exe` (Inno Setup, per-machine installation): copies files, signs and installs the proxy driver package (without taking over the NIC automatically), installs and starts the service, adds firewall rules (`fe80::/64` only), creates Start menu shortcuts (with AUMID, required for system notifications), and registers the right-click menu and the `Windrop:` protocol.
- Uninstall performs the reverse: restores the NIC driver, and removes the service, firewall rules, and certificate trust.
- The protocol engines (AirDrop, OPPO Share, Xiaomi Share, Quick Share, LocalSend) and the system service have all been rewritten in Rust and merged into `Windrop-engine.exe`; the installer no longer bundles Python or .NET runtimes. Wi-Fi firmware is downloaded on demand at install time based on the detected NIC and verified with SHA-256, trimming the installer to about 19 MB.

## 5. Pipe Protocol (JSON lines)

Client → Service: `status`, `set_mode`, `discoverable`, `send {files, device}`, `answer {id, accept}`, `wake`.
Service → Client: `state`, `devices`, `request {id, sender, files}`, `progress {id, done, total}`, `finished {id, ok, path}`.