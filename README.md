<p align="center">
  <img src="windrop/app/assets/windrop-logo-full.png" alt="Windrop logo" width="320">
</p>

<h1 align="center">Windrop</h1>

<p align="center">
  <strong>Bring nearby sharing together on Windows.</strong><br>
  Native AirDrop support for compatible Windows PCs, plus LocalSend, Google Quick Share, OPPO Share, Xiaomi Share, Huawei Share and cross-ecosystem relay.
</p>

<p align="center">
  <a href="https://github.com/Hema-Satya-Nikhil/windrop/releases"><img alt="GitHub Releases" src="https://img.shields.io/github/v/release/Hema-Satya-Nikhil/windrop?include_prereleases&label=release"></a>
  <a href="https://github.com/Hema-Satya-Nikhil/windrop/actions/workflows/windrop-installer.yml"><img alt="Installer workflow" src="https://img.shields.io/github/actions/workflow/status/Hema-Satya-Nikhil/windrop/windrop-installer.yml?branch=master&label=Windows%20installer%20CI"></a>
  <a href="windrop/LICENSE"><img alt="License" src="https://img.shields.io/badge/license-GPL--2.0-blue.svg"></a>
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%2010%20%2F%2011-0078D6?logo=windows&logoColor=white">
</p>

<p align="center">
  <a href="https://github.com/Hema-Satya-Nikhil/windrop/releases">Download</a> ·
  <a href="https://Windrop.windrop.dev/en/">Website</a> ·
  <a href="windrop/docs/USAGE.md">User guide</a> ·
  <a href="windrop/docs/COMPATIBILITY.md">Wi-Fi compatibility</a> ·
  <a href="windrop/docs/ARCHITECTURE.md">Architecture</a> ·
  <a href="windrop/CHANGELOG.md">Changelog</a>
</p>

---

## What is Windrop?

**Windrop is a native Windows nearby-sharing application.** It brings Apple AirDrop-style sending and receiving to compatible Windows PCs and puts several other nearby-sharing ecosystems in one desktop app.

With a supported Wi-Fi adapter and working Bluetooth, your Windows PC can appear in the AirDrop device picker on an iPhone, iPad or Mac. You can also use Windrop with supported Android and Windows sharing tools, move files between protocol ecosystems using relay rules, and manage the Wi-Fi adapter from Windrop when its selected operating mode requires it.

Windrop is not just a file-copy window. It combines:

- a native Windows desktop client and system-tray experience;
- device discovery, file sending, receiving and transfer status;
- protocol engines for different nearby-sharing ecosystems;
- a background Windows service that supervises radio and network components;
- Wi-Fi adapter management with Concurrent and On-Demand modes; and
- optional modules, plugins and cross-ecosystem relay.

> [!IMPORTANT]
> **Hardware compatibility matters.** AirDrop support depends on the exact Wi-Fi adapter, chipset variant, firmware and operating mode. Not every Windows PC or Wi-Fi card supports every Windrop feature. Check the [supported-card and compatibility guide](windrop/docs/COMPATIBILITY.md) before installing or changing adapter settings.

> [!NOTE]
> The current public release is **v3.6.7 Preview**. Preview releases can include experimental hardware support. Read the release notes and compatibility status before using experimental adapters for important transfers.

## What you can do with Windrop

### 1. Share with Apple devices using AirDrop

- Make a compatible Windows PC discoverable from the AirDrop picker on iPhone, iPad and Mac.
- Send files from Windows to nearby Apple devices and receive files on Windows.
- Use Bluetooth Low Energy for discovery and wake-up, with Apple's Wireless Direct Link (AWDL) data path.
- Choose who can send to your PC: **Receiving Off**, **Contacts Only** or **Everyone**.
- Review incoming requests and accept or decline them from Windows notifications.

Contacts Only requires a configured Apple identity. For a first discovery test, set AirDrop on the iPhone to **Everyone for 10 Minutes** and set Windrop receiving to **Everyone**.

### 2. Use multiple sharing ecosystems

Windrop includes protocol integrations for:

| Sharing system | Typical devices / ecosystem |
|---|---|
| **Apple AirDrop** | iPhone, iPad and Mac |
| **LocalSend v2** | Windows, Android, Linux, macOS and other LocalSend clients |
| **Google Quick Share** | Compatible Android and Windows Quick Share devices |
| **OPPO Share** | Supported OPPO, OnePlus and realme devices |
| **Xiaomi Share** | Supported Xiaomi / HyperOS devices |
| **Huawei Share** | Supported Huawei / HarmonyOS devices |

Some integrations are optional modules and may be disabled on a fresh installation. Enable the modules you need under **Settings → Plugins**. Availability and behaviour depend on the other device, its software version, the local network and the Windrop module's support status. Consult the compatibility notes and release notes for experimental features.

### 3. Send files from the places you already work

You do not have to open the main window for every transfer. Depending on the item and Windows version, you can:

- right-click files in File Explorer and choose **Send with Windrop**;
- use the Windows Share sheet;
- drag files onto the Windrop window or a nearby-device card;
- drop files onto the floating drag-to-send window;
- paste files, URLs or text with **Ctrl+V** in the main window; or
- select files in Explorer and use the default global shortcut **Win+Shift+D**.

Choose a nearby device and the available protocol route, then review the transfer result. A suggested route does not send anything by itself; you still choose the destination and start the transfer.

### 4. Receive files with control

- Set receiving to Off, Contacts Only or Everyone.
- Accept or decline incoming transfers from Windows notifications.
- Choose the receive folder; the default location is <code>Downloads\Windrop</code>.
- Optionally sort received files into folders by type.
- Configure auto-accept behaviour in **Settings → Network & receiving**.
- View transfer progress and results in the app.

### 5. Relay between ecosystems

Windrop can apply user-configured, rule-based relay between supported protocol endpoints. This is useful when the sender and recipient use different sharing systems. Relay is not an unrestricted automatic broadcast: configure the rules, review the selected endpoints and check each transfer's result.

### 6. Manage Wi-Fi with the right operating mode

Windrop has two broad operating modes, selected according to the adapter's capabilities:

| Mode | How it works | What to expect |
|---|---|---|
| **Concurrent** | On supported adapters, Windrop runs the Wi-Fi connection and AWDL side by side through its radio and virtual-network components. | You can keep internet connectivity while using AirDrop. The normal Windows Wi-Fi indicator may disappear while Windrop owns the adapter; manage the connection from Windrop's **Wi-Fi** panel. |
| **On-Demand** | Windows keeps its normal Wi-Fi driver and connection until Windrop needs the adapter for an AirDrop operation. Windrop then takes the adapter and hands it back afterwards. | Windows Wi-Fi is normally left alone between transfers. The connection may pause during adapter hand-off. |

Windrop can show nearby networks, connect to saved Windows profiles, handle hidden networks and open captive-portal sign-in pages where supported. The mode available to you is determined by the exact adapter and network configuration.

## Screenshots

<p align="center">
  <img src="windrop/docs/screenshots/gpui-home-en.png" alt="Windrop home screen showing nearby devices and transfers" width="760">
  <br>
  <em>Home — nearby devices, discovery and transfer activity.</em>
</p>

<p align="center">
  <img src="windrop/docs/screenshots/gpui-settings-en.jpg" alt="Windrop settings screen" width="760">
  <br>
  <em>Settings — configure the app, receiving behaviour, appearance and optional modules.</em>
</p>

## Install Windrop

### Before you install

Check these requirements first:

- **Operating system:** 64-bit Windows 10 version 2004 (build 19041) or later, or Windows 11.
- **Wi-Fi:** an adapter and exact hardware variant listed in the [compatibility guide](windrop/docs/COMPATIBILITY.md) for the feature you want to use.
- **Bluetooth:** enabled and working for reliable Apple-device discovery and wake-up.
- **Internet:** needed during some first-time installations because Windrop downloads only the firmware required by the detected adapter and verifies it.
- **Permissions:** the installer needs administrator approval to install and configure Windows system components.

If your adapter is not supported for AirDrop, some LAN-sharing modules may still be usable over your normal Windows Wi-Fi or Ethernet connection. Do not assume an unsupported card can use AirDrop.

### Download

1. Open the [Windrop GitHub Releases page](https://github.com/Hema-Satya-Nikhil/windrop/releases).
2. Select the release you want. The current v3.6.7 build is labelled **Preview / Pre-release**.
3. Download the Windows installer named <code>Windrop-&lt;version&gt;-setup.exe</code>.
4. Download the accompanying SHA-256 checksum file and verify the installer before running it.
5. Run the installer and approve the Windows administrator prompt.

Only download Windrop from this GitHub repository or the [official Windrop website](https://Windrop.windrop.dev/en/). Avoid third-party mirrors and executable links posted by unknown accounts.

> [!WARNING]
> Windrop installs more than a normal desktop shortcut: depending on your adapter and chosen features, setup can install a Windows service, virtual network adapter, firewall rules and Wi-Fi support components. Read the [installation guide](windrop/docs/wiki/Installation-en.md) and [code-signing policy](windrop/docs/CODE-SIGNING.md) first. Windows SmartScreen may show a warning while the release uses a test signing certificate; verify that the installer came from an official source and check its published checksum before deciding whether to continue.

### First launch

1. Open Windrop from the Start menu or click its system-tray icon.
2. Confirm that the top status shows the app is ready.
3. Set **Receiving** to Everyone for an initial test, or Contacts Only after configuring an Apple identity.
4. Open **Settings → Plugins** and enable the sharing modules you want to use. A fresh installation may start with AirDrop and the radar view enabled while other integrations remain optional.
5. If you are using Concurrent mode, manage the Wi-Fi connection from Windrop's **Wi-Fi** panel rather than the normal Windows Wi-Fi flyout while Windrop owns the adapter.

## How to use it

### Receive a file from an iPhone

1. Open Windrop and set receiving to **Everyone** for the initial test.
2. On the iPhone, open Control Center → AirDrop and choose **Everyone for 10 Minutes**.
3. Open Photos or Files, tap **Share → AirDrop**, and select your Windows PC.
4. Accept the incoming request from the Windows notification.
5. Find the received file in <code>Downloads\Windrop</code> unless you changed the receive folder.

For everyday use, switch back to Contacts Only or your preferred receiving setting after testing.

### Send a file from Windows to an iPhone or another device

1. Make sure Windrop is open and the destination device is discoverable.
2. Select the files in File Explorer.
3. Right-click and select **Send with Windrop**, or open Windrop and drag the files onto the destination device.
4. Select the intended protocol / route if more than one is available.
5. Start the transfer and watch its progress and final result in Windrop.

### Enable LocalSend, Quick Share or another module

1. Open **Settings → Plugins**.
2. Enable the module for the ecosystem you want to use.
3. Make sure the receiving device has the corresponding sharing feature or app enabled.
4. Keep both devices reachable on the local network when that protocol requires LAN connectivity.
5. Return to Windrop and select the destination / route.

The exact steps differ by sharing ecosystem. See the [sending and receiving guide](windrop/docs/wiki/Sending-and-Receiving-en.md) for more detailed examples.

## Wi-Fi compatibility and safety

Windrop's AirDrop radio support is hardware-specific. A product name alone is not enough to confirm support: subsystem IDs, firmware, Bluetooth configuration and adapter revisions can change the result.

Before enabling adapter takeover:

- look up your exact adapter in [Wi-Fi Card Compatibility](windrop/docs/COMPATIBILITY.md);
- distinguish tested support from experimental or planned support;
- keep Bluetooth enabled for discovery;
- read the mode notes for your card; and
- make sure you know how to restore Windows Wi-Fi.

The installer adds a Start-menu shortcut named **Windrop - restore Windows Wi-Fi** for the hand-back / recovery path. Use it when you need to return the adapter to Windows. Uninstalling Windrop also runs its cleanup and adapter-restoration steps; see [Uninstall and restore Wi-Fi](windrop/docs/wiki/Uninstall-and-Restore-Wi-Fi-en.md).

## Troubleshooting

| Problem | What to check |
|---|---|
| The PC does not appear in the iPhone AirDrop list | Turn Bluetooth on, set iPhone AirDrop to Everyone for 10 Minutes for testing, enable Windrop receiving, and confirm that your exact Wi-Fi adapter is supported. |
| The Windows Wi-Fi icon disappears | This can be expected while a supported adapter is in Concurrent mode. Use Windrop's Wi-Fi panel while Windrop owns the adapter. |
| A sharing option is missing | Open Settings → Plugins and enable the relevant module. Some modules are optional and some hardware / protocol combinations are experimental. |
| A transfer does not start or remains unconfirmed | Check that the destination is still online, review the selected protocol route and inspect the transfer result. Do not assume an unconfirmed transfer was delivered. |
| Wi-Fi does not return to Windows | Use the **Windrop - restore Windows Wi-Fi** Start-menu shortcut and consult the recovery guide. |
| Installation or driver setup fails | Generate a diagnostic report from the Start menu and review the installation log before retrying. |

For more help, read the [FAQ and troubleshooting guide](windrop/docs/wiki/FAQ-and-Troubleshooting-en.md) or [open an issue](https://github.com/Hema-Satya-Nikhil/windrop/issues). Include your Windows version, exact adapter model / hardware ID, Windrop version and a diagnostic report where appropriate. Do not post passwords, private keys or other secrets.

## How Windrop is built

Windrop is a native Windows application composed of several cooperating parts:

- **Desktop client:** Rust and GPUI provide the native interface, device list, settings, tray and transfer experience.
- **Protocol engines:** Rust components implement discovery, handshakes and file transfers for the supported sharing systems.
- **Windows service:** WindropService manages adapter ownership, Wi-Fi operations and supervision of background components.
- **Radio backends:** vendor- and chipset-specific components communicate with supported Wi-Fi hardware.
- **Virtual networking:** AWDL and LAN paths use the network interfaces required by the selected mode.
- **Modules and plugins:** optional integrations can be enabled or disabled from the app.

For the technical design, see [Architecture](windrop/docs/ARCHITECTURE.md).

## Build from source

The application source and build scripts live in the <code>windrop/</code> directory inside this repository. A Windows build environment is required for the complete installer.

Typical prerequisites include Windows 10 / 11 x64, Visual Studio C++ Build Tools (MSVC), the stable Rust MSVC toolchain, Node.js, Python 3, PowerShell and Inno Setup 6. The dependency-fetch script prepares pinned third-party components used by the Windows build.

From the repository root, open PowerShell:

<pre><code>cd windrop
.\scripts\fetch-deps.ps1
.\scripts\build-installer.ps1 -ClientBackend rust</code></pre>

Useful focused checks from the <code>windrop/</code> directory:

<pre><code>cargo check --manifest-path rust\Cargo.toml --locked --workspace
cargo test --manifest-path rust\Cargo.toml --locked --workspace

cd ui
npm ci
npm run typecheck
npm run build</code></pre>

The complete installer is Windows-specific. Follow the repository's GitHub Actions workflows for the supported CI build and release process.

## Project maintainer

**Hema Satya Nikhil** is the creator and maintainer of Windrop. He is a Computer Science undergraduate at **Srinivasa Institute of Engineering and Technology**, interested in Windows development, systems programming, networking and building practical software.

<p align="center">
  <a href="https://github.com/Hema-Satya-Nikhil">GitHub</a> ·
  <a href="https://in.linkedin.com/in/hema-satya-nikhil-964313320">LinkedIn</a> ·
  <a href="https://hema-satya-nikhil-portfolio.vercel.app">Portfolio</a> ·
  <a href="https://www.instagram.com/nikhilainavalli.tech/">Instagram · @nikhilainavalli.tech</a>
</p>

For project questions, bug reports and feature requests, use [GitHub Issues](https://github.com/Hema-Satya-Nikhil/windrop/issues).

## Project history, credits and license

Windrop is a rebranded and actively maintained continuation of the NekoDrop-based codebase. The repository includes upstream and third-party components; their notices and licenses must be preserved when redistributing. The main Windrop code is licensed under **GNU GPL-2.0-only**. Some separately built components have their own license terms; review the relevant component files before reuse.

This project is independent and is not affiliated with or endorsed by Apple, Google, Microsoft, OPPO, OnePlus, realme, Xiaomi or Huawei. Product and protocol names are used only to describe interoperability.

---

<p align="center">
  <strong>Windrop — nearby sharing, brought together on Windows.</strong><br>
  <sub>Built and maintained by Hema Satya Nikhil.</sub>
</p>
