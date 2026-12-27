# Design: Running AWDL on an Intel AX201 with a Windows user-space driver

> **Note**: These are the original low-level design notes from porting the Intel AX201 to a Windows user-space driver. The register proxy, user-space DMA, and firmware boot flow remain the foundation of `iwxradio/` today. The project has since expanded to multi-vendor Intel / MediaTek / Realtek cards plus a full Rust + GPUI client/engine stack; for the latest panoramic architecture see [ARCHITECTURE.md](ARCHITECTURE.md).

## 1. Why the pieces fit together

AirDrop has four layers: Wi-Fi frame transmit/receive, the AWDL protocol, BLE wake-up, and the AirDrop protocol (mDNS + HTTPS).

- **winawdl** has already implemented the top three layers on Windows (awdld = a Windows port of OWL; `airdrop/` is a transmit/receive engine derived from omdrop, plus the App). It talks to the bottom layer through a single named pipe `\\.\pipe\winawdl-radio` (`radio_link.h`): received frames are passed up with a radiotap header, frames to be sent are passed down with a radiotap header, plus three control messages: "set channel / set local address / set BSSID filter".
- winawdl's bottom layer is `winawdl_radio.exe`, which drives the RTL8852CE via devourer (a Realtek user-space driver).
- **ForbiddenItlwm** proved that Intel 22000-series firmware can act as an AWDL transceiver: a MAC context of type `IWX_FW_MAC_TYPE_LISTENER`, with the node address set to the AWDL address and promiscuous filtering enabled; plus a monitor station and a transmit queue attached. This way, unicast frames sent to us by the iPhone get ACKed by the firmware according to hardware timing. winawdl spent enormous effort solving ACKs alone on Realtek.

So as long as we write a `winawdl_radio.exe` that speaks the same pipe protocol and drives the Intel card underneath, the two sides snap together.

## 2. Components

| Path | Contents | Origin |
|---|---|---|
| `driver/regproxy/` | UMDF 2 user-space driver: maps the card's BARs, batch-reads/writes registers per IOCTL; replays pre-registered "stop DMA" writes when the handle is closed | winawdl, with only the PCI ID and BAR lower bound changed |
| `iwxradio/src/proxy.*` | Register proxy client | Written new |
| `iwxradio/src/dma.*` | Uses `AllocateUserPhysicalPages2` to grab locked 2 MiB physical blocks and slice them into DMA buffers; physical addresses are used directly as bus addresses | Rewritten from devourer's Windows backend |
| `iwxradio/src/fw.*` | iwlwifi TLV firmware parsing | Follows itlwm's `iwx_read_firmware` |
| `iwxradio/src/iwx.*` | User-space Intel driver | Ported from itlwm/ForbiddenItlwm's `ItlIwx.cpp` |
| `iwxradio/src/radio_main.cpp` | Pipe server + device thread | Written new, protocol compatible with winawdl |
| `iwxradio/third_party/iwx/if_iwxreg.h` | Firmware interface structs and register definitions | Copied verbatim from ForbiddenItlwm (BSD/GPLv2 dual license) |

## 3. Boot flow of the user-space Intel driver

Named after itlwm's functions, for easy cross-reading:

1. `identify`: read `CSR_HW_REV` and pick the firmware by Qu B0 / Qu C0 / QuZ (itlwm's attach logic). The local AX201 is `8086:43F0`, subsystem `4070`.
2. `alloc_rings`: grab 6 × 2 MiB physical blocks at once (12 MiB) and carve out the context info, RX free/used lists and status word, 512 × 4 KiB RX buffers, the command queue (32 TFDs), and the data queue (256 TFDs + 4 KiB payload per slot). The 22000 series uses 64-bit addresses throughout, so no low memory below 4 GiB is needed — this is more relaxed than Realtek.
3. `start_hw`: `iwx_prepare_card_hw` → clear the persistence bit → soft reset → force power gating for integrated (CNVi) parts → another soft reset → `iwx_apm_init`. ASPM in PCI config space is out of reach (UMDF has no config-space access), so only the L0s bits in the BARs are set — same conclusion as winawdl. Interrupts are set to MSI mode (`UREG_CHICK`), then **all interrupts are masked** and every event is handled by polling.
4. `load_firmware`: copy the LMAC/UMAC/paging segments into DMA memory, fill in the context info, write `CSR_CTXT_INFO_BA`, set LTR, and write `UREG_CPU_INIT_RUN` so the card fetches the firmware itself. Then poll `CSR_INT` for the ALIVE bit: by this point the firmware has already configured the receive engine, so immediately hand it free buffers (`RFH_Q0_FRBDCB_WIDX_TRG = 8`, the same step as in itlwm's interrupt handler), then wait for the ALIVE notification from the RX ring.
5. `run_init_sequence`: `INIT_EXTENDED_CFG(NVM)` → `NVM_ACCESS_COMPLETE` → wait for `INIT_COMPLETE` → `NVM_GET_INFO` (antennas, LAR) → `TX_ANT_CONFIGURATION` → `BT_CONFIG(WIFI)` → `SOC_CONFIGURATION` (Qu's slow-latency crystal: 12000, LTR delay 2500) → `DQA_ENABLE` → `POWER_TABLE` (power save off) → `MCC_UPDATE` (country code).
6. `start_monitor`: `PHY_CONTEXT(ADD)` → `MAC_CONTEXT(ADD, LISTENER)` → `BINDING(ADD)` → `ADD_STA(monitor)` → `SCD_QUEUE_CFG` (TVQM, queue number assigned by the firmware). That is, itlwm's `iwx_auth` monitor branch plus ForbiddenItlwm's listener configuration.

## 4. Transmit and receive

- **Receive**: the card writes received data into RX buffers and then writes progress into the status word (`closed_rb_num`). Both live in our DMA memory, so polling for packets requires **no register access at all** — `FRBDCB_WIDX_TRG` is written once only after finishing a batch. Each buffer may contain multiple packets, parsed in order at 64-byte alignment; each MPDU has the Intel descriptor and header stripped, is padded, then gets a winawdl-format radiotap header prepended (flags + dBm) and is handed to the upper layer.
- **Transmit**: in `TX_CMD` (gen2 format) use a fixed rate (`TX_FLAGS_CMD_RATE`), disable encryption, copy the 802.11 header into the command, put the payload in a separate TB; after updating the byte-count table, write `HBUS_TARG_WRPTR`. The SSN in the completion notification determines which slot gets reclaimed. When the upper layer doesn't provide a rate: unicast data frames use `--data-rate` (default 24 Mb/s), everything else uses 6 Mb/s OFDM.
- Register access costs about 30 µs each time (measured by winawdl), and each transmitted frame needs only 1.

## 5. Safety

- While the card is handed to the proxy driver, the official Intel driver is unloaded and Windows has no Wi-Fi. `take-card.ps1` checks whether any other network connection remains and refuses to run if there is none.
- The risks of user-space DMA are the same as in winawdl: an administrator process can make the card write arbitrary physical memory. There are three layers of protection here: on normal exit, `stop()` first stops the RX DMA, then stops bus mastering, then resets; before firmware load, "stop bus mastering + soft reset" is pre-registered with the proxy driver, so if the process is killed the kernel closes the handle and the driver replays those two steps; finally, the DMA pool is released only after the reset.
- The proxy driver uses a dedicated host process (the INF's `UmdfHostProcessSharing = ProcessSharingDisabled`), so a crash in another UMDF driver won't drag it down (#346). When its own host crashes, the Intel radio first waits up to 10 seconds for Windows to restart the driver, reopens it, stops DMA, then exits and releases the memory pages.
- Cases not covered: the driver fails to come back after a host crash, or the radio is force-killed at the same time; sleeping / hibernating mid-transmit/receive.

## 6. Known risks, in the order you'll hit them

1. **Firmware fails to boot**: Intel firmware is fetched by the card itself according to the context info, and has never been tried on AWE memory. On failure, the SecBoot status and the UMAC/LMAC PC are printed.
2. **MAC type**: ForbiddenItlwm on macOS runs a listener coexisting with a connected STA (coex mode). Here there is no STA, only the listener; if nobody ACKs the frames from the iPhone (high retransmission rate), try `--mac-type ibss` or `sta` — ForbiddenItlwm's BA experiments used both.
3. **5 GHz transmission**: in the world domain (`ZZ`), 5 GHz channels are generally passive, and the firmware may refuse to transmit. Verify first on channel 6, then try 149 / 44 with something like `--country CN`.
4. **Block Ack**: this version does not respond when the iPhone sends ADDBA; it will fall back to per-frame transmission — slow but usable. Later we can set up a firmware BA session with the peer, following ForbiddenItlwm's stage 4.
5. **App**: winawdl's App hard-codes the Realtek hardware ID and driver name, so for now it is launched by script; modifying the App requires installing the .NET 10 SDK and recompiling.

## 7. Survey of Windows Intel drivers (2026-11-16)

The local AX201's stock driver is Netwtw10 24.40.0.4 (`oem344.inf`). `netsh wlan show wirelesscapabilities` reports:

| Capability | Result |
|---|---|
| Network monitor mode | Not supported |
| Promiscuous Mode | Not supported |
| IBSS | Not supported |
| Wi-Fi Direct Device / GO / Client | Supported |
| 2×2 spatial streams | Supported |

The driver package contains only the closed-source `Netwtw10.sys`, the packed firmware `Netwfw10.dat` (10–55 MB, containing multiple firmwares), and the IHV extension `IntelIHVRouter10.dll` used by Intel's own tools. Through the public WDI/NDIS interfaces you can neither receive nor transmit the raw vendor action frames AWDL needs, nor control channel residency per AWDL's 16-slot schedule; Wi-Fi Direct is a different protocol altogether. So AWDL has to be done by our own driver. To keep the network available, station mode is also implemented by our driver (the "simultaneous" mode in section 2), consistent with how ForbiddenItlwm on macOS lets the system station coexist with the AWDL listener.