# Modes: Concurrent vs On demand

[ç®€ä½ä¸­æ](Modes-Concurrent-vs-On-Demand) Â· English

This is the most confusing part of Windrop, and the answer to "why did my Wi-Fi icon disappear?" and "why does my internet drop while sharing?".

## One fact first

**A Wi-Fi card can be controlled by only one driver at a time.** Either the vendor's Windows driver (Intel / MediaTek / Realtek) or Windrop. To run AirDrop, Windrop has to borrow the card from the vendor's driver.

The modes differ only in **how long it's borrowed, and whether you stay online meanwhile**.

## The three options

Switch them in the tray menu â **Wi-Fi and AirDrop**, or in the unified window's left sidebar â **Settings â Network â Wi-Fi and AirDrop mode**:

| Option (as shown in the app) | Usually called | Who holds the card day to day | Internet | AirDrop |
|---|---|---|---|---|
| **Wi-Fi and AirDrop together (recommended)** | Concurrent | Windrop, all the time | Through Windrop's own Wi-Fi connection, via the virtual adapter named **Windrop** | Always available |
| **Take the card when sharing** | On demand | The vendor's Windows driver | Normal; **drops while the card is taken** | Only while in use |
| **Pause AirDrop** | Off | The vendor's Windows driver | Normal | Off; not visible to devices nearby |

## Concurrent mode (recommended)

Windrop drives the card itself and runs two "virtual interfaces" on it: one for AirDrop (AWDL), and one that joins your router like any computer. Windows reaches the internet through a virtual "wired" adapter named **Windrop**.

**Upside**: AirDrop is always ready, iPhones always see you, and you stay online.

**What you'll notice (all expected)**:

- **The taskbar Wi-Fi icon disappears**, WLAN vanishes from Windows Settings, and the network icon shows as wired. To change networks, open a web sign-in page, or manage saved Wi-Fi networks, click the **Wi-Fi** button at the bottom of the left sidebar (opens right inside the window) or use tray â **Wi-Fiâ€¦** ([#157](https://github.com/HEMA-SATYA-NIKHIL/Windrop/issues/157)).
- **After boot, you're online only once Windrop has started.** The card belongs to Windrop from boot on, so Windows has no card of its own ([#159](https://github.com/HEMA-SATYA-NIKHIL/Windrop/issues/159)).
- **Mobile hotspot won't start.** Windrop doesn't support hotspot (AP) mode; switch to On demand or Pause when you need a hotspot ([#156](https://github.com/HEMA-SATYA-NIKHIL/Windrop/issues/156)).
- **Some apps or games can't sign in or don't show a QR code.** A few apps insist on a Windows wireless adapter, and in Concurrent mode there's only Windrop's wired-type adapter. Switch to On demand for those apps ([#33](https://github.com/HEMA-SATYA-NIKHIL/Windrop/issues/33)).
- **Proxy tools in TUN mode (such as FlClash / mihomo)** may need their outbound interface pointed at `Windrop`. Enable the built-in **Clash TUN switching** plugin in **Settings â Plugins** to switch it automatically between Concurrent mode and native Windows Wi-Fi (including automatic reconnect after sleep/resume; see the [FAQ](FAQ-and-Troubleshooting-en)).
- **Internet is somewhat slower than with the vendor driver.** The card time-shares between your router and AirDrop. Fine for everyday use, but speed tests won't hit the maximum.

**Your router still sees the PC's own MAC address**: Settings â Network â "Keep this PC's MAC address in Concurrent mode" is on by default, so DHCP reservations and MAC filters still apply. A static IPv4 address you set for Wi-Fi in Windows is used too.

![The unified Windrop window: Wi-Fi and About live at the bottom of the left sidebar](https://raw.githubusercontent.com/HEMA-SATYA-NIKHIL/Windrop/main/docs/screenshots/gpui-home.png)

### Which networks Concurrent mode can join

| Network type | Concurrent |
|---|---|
| Open, WPA/WPA2-Personal | âœ |
| WPA2/WPA3 mixed | âœ (joined with WPA2) |
| Hidden networks | âœ |
| Networks with a web sign-in page (campus, hotel, airport) | âœ Click **Open sign-in page** in the bottom-left **Wi-Fi** view |
| WPA3-Personal only, Enhanced Open (OWE) | ðŸ§ª Experimental, not well tested |
| Enterprise 802.1X (eduroam, PEAP, â€¦) | âŒ Not yet; falls back to On demand ([#158](https://github.com/HEMA-SATYA-NIKHIL/Windrop/issues/158)) |
| WEP, TKIP only, WPA/WPA2 mixed with TKIP for broadcasts | âŒ Not supported; Windrop says why and runs on demand. Set the router to "WPA2-PSK (AES)", then choose Concurrent again in the tray menu |

### Why some cards join only 5 GHz

MediaTek **MT7902**, **MT7925 / RZ717**, **MT7922 / RZ616** (Diamond tier, verified up to 47.8 MB/s send / 41.5 MB/s receive in Concurrent mode), and **MT7920** (5 GHz Concurrent verified in [#505](https://github.com/HEMA-SATYA-NIKHIL/Windrop/pull/505)) can **only join a router's 5 GHz band** in Concurrent mode (see [Supported cards](Supported-Cards-en)). If your Wi-Fi is 2.4 GHz only, Concurrent can't connect; Windrop falls back to On demand and tells you why ([#162](https://github.com/HEMA-SATYA-NIKHIL/Windrop/issues/162)). Turn on the router's 5 GHz band, or use On demand. Intel cards don't have this limit.

### Cards without Concurrent mode

- **MediaTek MT7921 / RZ608 and MT7927 / RZ738**: On demand only.
- **All Realtek PCIe cards** (RTL8852CE, RTL8852BE, RTL8822CE, RTL8821CE, RTL8922AE, RTL8922AE-VS): On demand only.
- **Supported Realtek USB adapters** (**RTL8832CU** Gold, **RTL8821CU** / **RTL8811CU** Silver): On demand only via WinUSB, handed back to the vendor driver after each transfer.

If you choose Concurrent on any of these cards, Windrop still runs on demand and shows "Running on demand". That's not a fault.

[Intel BE200](https://github.com/HEMA-SATYA-NIKHIL/Windrop/pull/439), **BE201** (`A840` / `7740` FM) and Panther Lake **BE211** (`8086:E440`) support experimental Concurrent mode; on BE201, large files from an iPhone can stall in Concurrent, so switch to On demand to receive those.

> **LAN-share-only cards (such as Intel AC 3165, `v3.3.5+`)**: These adapters do not support AirDrop. Windrop leaves Windows' original Wi-Fi driver untouched and lets you use LAN sharing protocols (like Xiaomi Share and LocalSend) over your existing Windows Wi-Fi connection.

## On-demand mode

Day to day the card stays with the vendor's Windows driver, and internet works exactly as if Windrop weren't installed. Windrop borrows the card only when:

- you send something from the PC (or click **Start looking** on the radar);
- you open the Windrop window or expand the floating drop window;
- an iPhone nearby opens the AirDrop share sheet: the PC hears its **Bluetooth** advertisement and takes the card so the iPhone can see you.

While the card is borrowed, **Windows loses Wi-Fi** and the taskbar Wi-Fi icon disappears for a while. After the transfer, once idle, the card goes back to Windows and Windows reconnects to the Wi-Fi it was on before ([#473](https://github.com/HEMA-SATYA-NIKHIL/Windrop/issues/473)). Static IPv4 settings are kept. Enterprise / campus (802.1X) sign-ins are kept too since v2.7.12, though you may have to enter yours once more after updating ([#334](https://github.com/HEMA-SATYA-NIKHIL/Windrop/issues/334)). Quitting Windrop from the tray also gives the card back.

**Two settings you can tune** (Settings â Network):

- **On-demand idle timeout**: 15 / 30 / 60 / 90 seconds, default 90. How long to wait without a transfer, once AirDrop is ready, before giving the card back.
- **Release Wi-Fi card right after transfer (On demand)**: gives the card back about 5 seconds after a transfer (and ignores passive Bluetooth wake-ups for 15 seconds).

**Downside**: your connection drops every time you share, and iPhones see the PC only after it has taken the card, a few seconds later.

## Which should I pick?

| Your situation | Suggestion |
|---|---|
| Card supports Concurrent, you mostly use Wi-Fi, you AirDrop often | **Wi-Fi and AirDrop together** |
| You need a hotspot, enterprise / campus 802.1X, or an app that wants a wireless adapter | **Take the card when sharing** |
| You rarely AirDrop and want the vendor driver's full Wi-Fi speed | **Take the card when sharing** |
| Card is MT7921, MT7927 or Realtek (PCIe or USB) | On demand only; either choice runs the same |
| PC is on Ethernet | Concurrent is fine; Ethernet isn't affected. You can also disconnect Windrop's Wi-Fi in the bottom-left **Wi-Fi** view for faster AirDrop |
| You don't want to be visible for now | **Pause AirDrop** |

Switching modes restarts AirDrop for a few seconds and briefly interrupts your connection. Choosing the mode you're already in doesn't restart anything.


