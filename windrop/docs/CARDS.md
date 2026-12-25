# Supported cards and adding new ones

[Grades and progress](https://Windrop.windrop.dev/cards/?lang=en) Â· [Card Lab](CARD-LAB.md)

English Â· [ç®€ä½ä¸­æ](CARDS.zh-CN.md) Â· [Back to README](../README.md)

## Supported hardware

Windrop talks to the Wi-Fi chip directly through modular backends (`CardCatalog` + `radio_backend.h`), one user-mode radio per card family:

- **Intel** 22000 / AX210 families and the experimental **BE200** (`Windrop-radio.exe`, ported from [ForbiddenItlwm](https://github.com/retropineaple/ForbiddenItlwm)'s `hal_iwx`): Concurrent or on demand (BE200: experimental Concurrent).
- **Realtek RTL8852CE** (`Windrop-radio-rtl.exe`, built from [winawdl](https://github.com/raph559/winawdl)/[devourer](https://github.com/raph559/devourer)): on demand.
- **Realtek RTL8922AE** ([`Windrop-radio-rtw89.exe`](RTL8922AE.md)): experimental, on demand only.
- **Realtek RTL8832CU** (USB, `Windrop-radio-rtl.exe --usb 2357:0150`, WinUSB binding): experimental, on demand only.
- **Realtek RTL8821CU** (USB, `0BDA:C820`, WLAN function `MI_02`, `Windrop-radio-rtl.exe --usb 0bda:c820`, WinUSB binding, 40 MHz HT MCS7/40 on 5 GHz / 20 MHz on 2.4 GHz, one spatial stream): experimental, on demand only. **Requires disabling the built-in `MI_00` Bluetooth and an external BLE adapter with the LE peripheral role.**
- **MediaTek MT7902 / MT7925 / MT7927** (`Windrop-radio-mt.exe`) and **MT7921 / MT7922** (`Windrop-radio-mtk.exe`), user-mode ports of Linux mt76: Concurrent (5 GHz) or on demand (MT7921 and MT7927: on demand only).

The table says which have been tested on real hardware. Cards outside it: see [Supporting a new card](#supporting-a-new-card).

**Full multi-vendor compatibility matrix (Intel / Realtek / MediaTek / Qualcomm): [docs/COMPATIBILITY.md](COMPATIBILITY.md)** Â· **Release history: [CHANGELOG.md](../CHANGELOG.md)** Â· **Driver architecture: [docs/HARDWARE.md](HARDWARE.md)**

**LAN-share-only exception:** Intel Dual Band Wireless-AC 3165 (`8086:3165`) can use Xiaomi HyperOS Share over Windows' native Wi-Fi driver without AirDrop/AWDL radio takeover. See [Xiaomi Share on AC 3165](XIAOMI-SHARE-3165.md).

Quick summary of currently active cards:

| Card | PCI IDs | Firmware / Backend | Status |
|---|---|---|---|
| **Intel Wi-Fi 6 AX201** 160 MHz (CNVi) | `8086:` `02F0` `06F0` `34F0` `3DF0` `4DF0` `43F0` `A0F0` | `Qu/QuZ-hr-b0-68` (`iwx`, Concurrent & On-Demand) | âœ **tested** (QuZ on `43F0`) |
| Intel Wireless-AC 9560 / 9462 / 9461 on Qu/QuZ (CNVi) | same IDs as AX201 | `Qu/QuZ-jf-b0-68` (`iwx`, Concurrent & On-Demand) | âœ works in a user report (9560, [#45](../../../issues/45)) |
| Intel Wi-Fi 6 AX200 (discrete) | `8086:2723` | `cc-a0-68` (`iwx`, Concurrent & On-Demand) | âœ two-way AirDrop in user reports ([#1](../../../issues/1), [#4](../../../issues/4)); 9â€25 MiB/s to an iPhone with A-MPDU ([#4](../../../issues/4)) |
| Intel Wi-Fi 6E AX210 (discrete) | `8086:2725` | `ty-a0-gf-a0-68` + PNVM (`iwx`, Concurrent & On-Demand) | âœ two-way AirDrop in user reports ([#14](../../../issues/14), [#18](../../../issues/18), [#11](../../../issues/11)) |
| Intel Wi-Fi 6E AX211 (CNVi, 12th gen+) | `8086:` `7AF0` `7A70` `51F0` `51F1` `54F0` `7F70` | `so-a0-gf-a0-68` + PNVM (`iwx`, Concurrent & On-Demand) | âœ two-way AirDrop in user reports ([#9](../../../issues/9), [#29](../../../issues/29)); iPhones list the PC since 0.1.31 ([#24](../../../issues/24)) |
| Intel Wi-Fi 6E AX411 / Killer AX1690 (CNVi) | same IDs as AX211 | `so-a0-gf4-a0-68` + PNVM (`iwx`, Concurrent & On-Demand) | âœ works in a user report ([#37](../../../issues/37)) |
| Intel Wi-Fi 6 AX203 / 9560 on So | same IDs as AX211 | `so-a0-hr/jf-b0-68` (`iwx`, Concurrent & On-Demand) | âš ï¸ untested |
| Intel Wi-Fi 6 AX201 (SoF/HR2) | `8086:7AF0` / `7A70`, `SUBSYS_00748086` | `so-a0-hr-b0-68` (`iwx`) | ðŸ§ª community-tested both ways (rare variant, not the common AX201); uses [20 MHz on channels 44 and 149](AX201-SOF.md#channel-149-20-mhz) automatically |
| **Intel Wi-Fi 6 AX203** on Arrow Lake (CNVi) | `8086:7740` | linux-firmware `bz-b0-hr-b0-100` + PNVM (`iwx` Bz/MLD path, Concurrent & On-Demand) | âœ tested on hardware: Mac â PC AirDrop both ways, Mac sees the PC as an AirDrop peer |
| **Realtek RTL8852CE** | `10EC:C852` | embedded (`devourer`, On-Demand only) | Gold Â· Two-way on-demand tests. |
| Intel Wi-Fi 6E AX211 on Meteor Lake (Ma, CNVi) | `8086:7E40` | linux-firmware `ma-b0-gf-a0-89` + PNVM (`iwx` AX210 transport + MLD path, Concurrent & On-Demand) | ðŸ§ª experimental, built in; AirDrop works both ways on one tested PC |
| **Realtek RTL8852BE** | `10EC:B852` `B85B` | embedded (`devourer`, On-Demand only) | ðŸ§ª experimental, built in; two-way AirDrop with an iPhone tested on one `10EC:B852` PC: about 32 MB/s from and 36â€40 MB/s to the iPhone |
| **Realtek RTL8822CE** | `10EC:C822` | embedded (`devourer`, On-Demand only) | ðŸ§ª experimental, built in; two-way AirDrop with an iPhone tested on one PC; no frame aggregation yet ([#462](../../../pull/462)) |
| **Realtek RTL8821CE** | `10EC:C821` | embedded (`devourer`, On-Demand only) | Silver Â· Two-way Mac transfer confirmed on 3.5.0 Stable. [#565](../../../issues/565) |
| **Realtek RTL8922AE** | `10EC:8922` | linux-firmware (`rtw89radio`, On-Demand only) | ðŸ§ª experimental, two-way AirDrop tested with an iPhone. See [hardware and benchmarks](RTL8922AE.md). |
| **Realtek RTL8832CU** (USB) | `2357:0150` (USB ID) | embedded (`devourer`, `Windrop-radio-rtl.exe --usb 2357:0150`, WinUSB takeover, On-Demand only) | Gold Â· TP-Link, 200 MB both ways. [#531](../../../issues/531) |
| Intel SnJ `2726`, QnJ `2720`, Ma `2729` | `8086:` | not shipped upstream | âŒ |
| **Intel Wi-Fi 7 BE200** (discrete) | `8086:272B` | gl-c0-fm-c0-100 Â· Concurrent (experimental) / On demand | Silver Â· Concurrent support and startup fixes merged; retest cross-channel operation. [#438](../../../pull/438) [#439](../../../pull/439) [#617](../../../issues/617) |
| Intel Wi-Fi 6E AX211 on Lunar Lake (CNVi) | `8086:A840`, subsystem `0090` `0094` `0098` `009C` | linux-firmware `bz-b0-gf-a0-100` + PNVM (`iwx` Bz/MLD path, Concurrent & On-Demand) | ðŸ§ª experimental, since v2.8.7 ([#383](../../../issues/383)) |
| **Intel Wi-Fi 7 BE201** (CNVi) | `8086:A840`; `8086:7740`, subsystem `00E0` `00E4` `00E8` `00EC` | linux-firmware `bz-b0-fm-c0-c107` (`iwx` Bz/MLD path, Concurrent (experimental) & On-Demand) | ðŸ§ª experimental, built in; AirDrop works both ways on one tested `A840` PC (`7740` BE201 added in [#347](../../../issues/347), same path, not yet run on `7740` hardware). On one `A840/00E48086` PC with c107 TX A-MPDU enabled by default, On-Demand TX reached 31.5 MiB/s to an iPhone Duo (HE80) and 15.9 MiB/s to a 2014 iMac (automatic VHT80 fallback). Cross-channel Concurrent (AP 36, AWDL 149) measured 12â€15.2 MiB/s TX and 10.2â€19.1 MiB/s RX. A Wi-Fi reconnect restarts the firmware and takes about 13 to 25 s ([docs/BE200.md](BE200.md)) |
| **Intel Wi-Fi 7 BE211** on Panther Lake (CNVi) | `8086:E440` | linux-firmware `sc-a0-wh-b0-c102` (`iwx` Bz/MLD path, Concurrent (experimental) & On-Demand) | ðŸ§ª experimental, built in; sending peaks at 24.6 MB/s, receiving 23.8 MB/s ([#477](../../../pull/477)) |
| Intel Wi-Fi 6E AX211 on Panther Lake (CNVi) | `8086:E440`, subsystem `0094` | linux-firmware `sc-a0-gf-a0-100` (`iwx` Bz/MLD path, Concurrent & On-Demand) | ðŸ§ª experimental, built in |
| Intel BE211 on Lunar Lake (Wi-Fi 7, CNVi, WH radio) | `8086:A840` | different firmware, not ported | âŒ |
| **MediaTek MT7902** | `14C3:7902` | linux-firmware `WIFI_RAM_CODE_MT7902_1` (`mt76` port, Concurrent (5 GHz Wi-Fi) & On-Demand) | âœ built in; AirDrop both ways (~15 MB/s receive, ~5 MB/s send) and Concurrent tested on hardware ([#34](../../../pull/34), [#47](../../../pull/47)) |
| **MediaTek MT7925** | `14C3:7925` | linux-firmware `WIFI_RAM_CODE_MT7925_1_1` (`mtradio --mt7925`, Concurrent (5 GHz Wi-Fi) & On-Demand) | âœ built in; two-way AirDrop (~37.5 MB/s send / 52.5 MB/s peak with HE80 + MTU 1500, ~27.5 MB/s receive) and 5 GHz Concurrent tested on hardware (`SUBSYS_60001A3B`, [docs/MT7925.md](MT7925.md)) |
| **MediaTek MT7927 / AMD RZ738** (Wi-Fi 7) | `14C3:7927` `14C3:6639` `14C3:0738` | linux-firmware `mediatek/mt7927/WIFI_*_MT6639*` (`mtradio --mt7927`, On-Demand only) | ðŸ§ª experimental, built in; two-way AirDrop with an iPhone works on one card, about 9 MB/s receive |
| **MediaTek MT7922 / AMD RZ616** | \`14C3:0616\` \`14C3:7922\` | linux-firmware \`WIFI_RAM_CODE_MT7922_1\` (\`mtkradio\`, 5 GHz Concurrent / On-Demand) | **Diamond**; 5 GHz Concurrent and two-way AirDrop verified ([#387](../../../pull/387), [MT7922.md](MT7922.md)) |
| **MediaTek MT7921 / AMD RZ608** | `14C3:7961` `14C3:0608` | linux-firmware `WIFI_RAM_CODE_MT7961_1` (`mtkradio`, On-Demand only) | Silver Â· 7961: 41 TX / 49 RX MB/s in #643. Concurrent #644 not merged. [#643](../../../pull/643) Â· [#644](../../../pull/644) |
| **MediaTek MT7920** | `14C3:7920` | linux-firmware `WIFI_RAM_CODE_MT7961_1a` (`mtkradio`, 5 GHz Concurrent / On-Demand) | Platinum Â· ðŸ§ª experimental, built in; two-way AirDrop on two Acer Nitro laptops, 5 GHz Concurrent on one of them ([#490](https://github.com/HEMA-SATYA-NIKHIL/Windrop/pull/490), [#505](https://github.com/HEMA-SATYA-NIKHIL/Windrop/pull/505)) |
| Other Realtek, MediaTek, Qualcomm, Broadcom | | | âŒ |

To check your card: *Device Manager â Network adapters*. On a PC without a supported Wi-Fi card, the installer refuses and lists each detected wireless card, its PCI/USB ID, why Windrop does not run on it, and how to run `installer/report.ps1`. On an untested card (including the built-in Realtek RTL8852CE backend), Windrop may fail to start the radio; if it does, the card stays usable: run **restore** ([One-click restore](SUPPORT.md)) and please report the log in an [issue](../../../issues).

Cards are recognized by their PCI ID. When yours is not, *Settings > Wi-Fi card* lets you pick the card and its model by hand (for hardware IDs the driver package lists). To add a new card family to Windrop, see [docs/ADDING-A-CARD.md](ADDING-A-CARD.md).

Not sure which card you have, or want another card supported? The [diagnostic report](SUPPORT.md#reporting-a-problem-the-diagnostic-report) works without Windrop installed: download [`installer/report.ps1`](../installer/report.ps1) and run `powershell -ExecutionPolicy Bypass -File report.ps1`. It lists every wireless card with its PCI ID, chip, driver and why Windrop does or does not run on it; please post it in an [issue](../../../issues). On an installed Windrop, `WindropService.exe --status` prints the matched card profile, capabilities and bound driver provider, and `WindropService.exe --selftest` runs offline catalog and radio-launch checks across all 34 active profiles without a card or administrator rights. Intel's radio logs one `backend â€¦` line at start and runs `iwx_selftest` on every build; the Realtek radio build runs its own offline unit tests (`block_ack_test`, `reorder_buffer_test`, `outgoing_session_test`, `dma_address_test`) on every build; `install.ps1 -SelfTest`, `restore.ps1 -SelfTest` and `report.ps1 -SelfTest` likewise run offline under Windows PowerShell 5.1 on every build. What other cards would take: [docs/HARDWARE.md](HARDWARE.md).

## Supporting a new card

No code is needed to register hardware or volunteer to test. Search existing threads first, then use the [new card template](https://github.com/HEMA-SATYA-NIKHIL/Windrop/issues/new?template=new_card.yml). Unscheduled requests may be archived and reopened with new evidence.

If you have the card and want to port it, pull requests are welcome:

- Use the [add-wifi-card skill](../.agents/skills/add-wifi-card/SKILL.md) for the adaptation and verification steps. [Get started in Codex, Claude Code, or another assistant](../README.md#adapt-your-wi-fi-card).
- **The architecture:** [docs/ADDING-A-CARD.md](ADDING-A-CARD.md).
- **A PR needs a diagnostic report from a real run:** AirDrop both ways, with speeds. Code that only compiles ships as experimental.


