# Windrop â€” Build & Run Instructions

**Project:** Windrop  
**Version:** 3.6.7  
**Author:** HEMA SATYA NIKHIL  
**License:** GPL-2.0-only  
**Platform:** Windows 10 2004+ / Windows 11 x64  
**Root:** `F:\windrop\windrop`

---

## Overview

Windrop is a native Windows file transfer application that brings Apple AirDrop (AWDL) to your PC using the built-in Wi-Fi card â€” no USB dongle, no disabling Secure Boot, no Mac required. It also supports OPPO Share, Xiaomi Share, Google Quick Share, Huawei Share, LocalSend, and rule-based cross-ecosystem relay.

The entire UI is English-only. All credits belong to **HEMA SATYA NIKHIL**. All third-party credentials and secrets have been stripped. The underlying transfer logic is unchanged from the proven Windrop codebase.

---

## Architecture (Unchanged Logic)

| Layer | Component | Language | Role |
|-------|-----------|----------|------|
| Desktop Frontend | `Windrop.exe` | C# / WPF (.NET 8) | GPU-rendered UI, Fluent materials, Radar/List/Grid views, tray |
| Unified Engine & Service | `Windrop-engine.exe` | Rust | Single binary launching AirDrop, OPPO/Xiaomi/Quick Share, LocalSend, MTA |
| User-Mode Radio Layer | 5 C/C++ backends | C/C++ | Intel / MediaTek / Realtek / Qualcomm radio control |
| System Service | `Windrop.Service.exe` | C# (.NET Worker) | Wi-Fi card supervisor, radio launch, hand-back, recovery |

**Logic is 100% preserved.** Only branding, language, credits, and visual styling were changed.

---

## Prerequisites

### For C# Client & Service (Visual Studio)
- **Visual Studio 2022 17.8+** with .NET Desktop Development workload
- **.NET 8.0 Runtime** / SDK
- Windows 10 SDK (10.0.19041.0)

### For Rust Engine (Cloud CI Only â€” per project policy)
- Do **NOT** run `cargo build` locally (uses 12+ GB SSD)
- All Rust compilation must run via GitHub Actions:
  ```
  gh workflow run verify.yml --ref <branch>
  gh workflow run build.yml --ref <branch>
  ```

---

## Build Steps

### 1. C# Client (Windrop.exe)

Open `F:\windrop\windrop\app\Windrop.sln` in Visual Studio 2022.

**Solution contains:**
- `Windrop.csproj` â€” Main desktop client (WPF, net8.0-windows10.0.19041)
- `Windrop.Service.csproj` â€” Background Windows service
- `Windrop.Contracts.csproj` â€” Shared contracts
- `Windrop.Core.csproj` â€” Core library
- `Windrop.PluginHost.csproj` â€” AppContainer sandboxed plugin host
- `Windrop.PluginSdk.csproj` â€” .NET plugin SDK

**Build:**
1. Open `Windrop.sln`
2. Select **Release | Any CPU**
3. Build â†’ **Build Solution**

Output: `app\client\bin\Release\net8.0-windows10.0.19041.0\win-x64\Windrop.exe`

### 2. Rust Engine (Cloud CI)

Per CLAUDE.md policy, all Rust builds run on GitHub Actions:

```powershell
# From the windrop directory
gh workflow run verify.yml --ref main
gh workflow run build.yml --ref main
```

This compiles all 28 Rust crates and produces `Windrop-engine.exe` plus protocol applets.

### 3. Installer (Inno Setup)

```powershell
# Build the installer
powershell -ExecutionPolicy Bypass -File "F:\windrop\windrop\scripts\build-installer.ps1"
```

Output: `installer\Windrop-3.6.7-setup.exe` (~19 MB)

---

## Run Instructions

### Development Run (C# Client only)

```powershell
cd "F:\windrop\windrop\app\client"
dotnet run -c Release -f net8.0-windows10.0.19041.0
```

Or run the built executable directly:

```powershell
"F:\windrop\windrop\app\client\bin\Release\net8.0-windows10.0.19041.0\win-x64\Windrop.exe"
```

### Full Application (Client + Engine + Service)

1. Build the C# client in Visual Studio (Release)
2. Build the Rust engine via GitHub Actions
3. Run the installer: `installer\Windrop-3.6.7-setup.exe`
4. Launch Windrop from the Start menu or system tray
5. Click the purple cat icon in the tray â†’ **Allow Receiving**
6. On your iPhone, set AirDrop to **Everyone for 10 Minutes**

---

## Supported Wi-Fi Cards

| Tier | Vendors | Example Cards |
|------|---------|---------------|
| Diamond | Intel, MediaTek | AX201, AX211, MT7922, MT7925 |
| Platinum | Intel, MediaTek | AX210, AX411, MT7902, MT7920 |
| Gold | Realtek | RTL8852CE, RTL8922AE, RTL8832CU (USB) |
| Silver | Intel, MediaTek, Realtek | BE200, MT7921, RTL8852BE, RTL8821CE |
| Bronze | Intel, Realtek, Qualcomm | AC 9560, RTL8822CE, WCN7850 |

**Concurrent mode** (Wi-Fi + AirDrop simultaneously) is supported on Intel AX201/AX210/AX211, MediaTek MT7922/MT7925/MT7902/MT7920.

---

## UI Screens (Redesigned)

| Screen | Description |
|--------|-------------|
| **Main Window** | Radar view, nearby devices, file staging, recent transfers, save folder |
| **Send Window** | Choose files, pick target device, send with progress |
| **Settings** | General, Network, Accounts (Apple ID), MTA/LocalSend, Plugins, Store, Hardware |
| **Tray** | Quick controls: Allow Receiving, Auto-Accept, Mode (Concurrent/On-Demand/Off) |

All screens are English-only, modern Fluent design with drop shadows, rounded corners, accent colors, and mica/acrylic backdrops.

---

## Project Credits

- **Created by:** HEMA SATYA NIKHIL
- **Project:** Windrop
- **License:** GPL-2.0-only
- **Original codebase:** Forked from Windrop (GPL-2.0-only), fully rebranded
- **All third-party credentials:** Stripped and redacted
- **All Chinese localization:** Removed, English-only

---

## Files of Note

| File | Purpose |
|------|---------|
| `app/client/Windrop.csproj` | Main client project (.NET 8 WPF) |
| `app/client/MainWindow.xaml` | Main window UI (modern redesign) |
| `app/client/SendWindow.xaml` | Send files UI (modern redesign) |
| `app/client/SettingsWindow.xaml` | Settings UI (modern redesign) |
| `app/client/Styles.xaml` | Fluent design system styles |
| `app/client/Theme.cs` | Theme engine (mica, acrylic, dark/light) |
| `app/service/Windrop.Service.csproj` | Windows service project |
| `rust/Cargo.toml` | Rust workspace (28 crates) |
| `rust/crates/Windrop-engine/src/main.rs` | Unified engine entry point |
| `installer/Windrop.iss` | Inno Setup installer script |
| `transform-windrop.ps1` | Rebranding script (Windrop â†’ Windrop) |
| `strip-cjk.ps1` | CJK character removal script |
| `replace-locale.ps1` | Localization â†’ English replacement script |

---

## Troubleshooting

| Issue | Solution |
|-------|----------|
| SmartScreen blocks installer | Click "More info â†’ Run anyway" (test certificate) |
| Wi-Fi not working after install | Start menu â†’ "Windrop - restore Windows Wi-Fi" |
| No devices found | Enable Bluetooth, set phone AirDrop to "Everyone for 10 Minutes" |
| Build fails locally (Rust) | Use GitHub Actions â€” local Rust builds are prohibited by policy |
| `.json` locale files missing | English-only â€” all localization keys replaced with inline English text |

---

## Support

Report bugs via the in-app **Report Bug** button or contact: HEMA SATYA NIKHIL

