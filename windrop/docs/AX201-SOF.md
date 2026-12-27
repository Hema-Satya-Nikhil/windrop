# AX201 SoF/HR2 · `8086:7AF0 / SUBSYS_00748086`

This machine's `hw_rev=0x430` corresponds to a SoF MAC, and `rf_id=0x0010a100` corresponds to an HR2 radio. It shares a PCI ID with some AX211 cards, but it does not use the AX211's GF firmware and PNVM, and it is not the QuZ AX201 from the demo video. The existing installer, register proxy, and `iwlwifi-so-a0-hr-b0-68.ucode` can already bring it up; there is no need to manually select the card model.

**Adaptation and bidirectional transfer test version: v2.5.3 local build.** v2.5.2 is the pre-adaptation official reference build, and also the source of the AWDL daemon and firmware used across the isolation tests.

**Firmware source:** Using the [ForbiddenItlwm pinned version](https://github.com/retropineaple/ForbiddenItlwm/blob/96ff71e0211789239f6fbf6b64ac8e7fd22b41aa/itlwm/firmware/iwlwifi-so-a0-hr-b0-68.ucode), commit `96ff71e0211789239f6fbf6b64ac8e7fd22b41aa`. The SHA-256 of `iwlwifi-so-a0-hr-b0-68.ucode` is `1550c08c54ae779ae3d3a6d5e99a4239af2ef99c8404463a0869cd242a806ba0`, matching both the installed copy on this machine and the build directory. This HR firmware does not require loading a PNVM separately; the PNVM `?` in the general diagnostics report is not a startup failure, and it also cannot be counted as this item having passed real testing.

**Verified scope:** With [channel 149 at 20 MHz](#channel-149-20-mhz), no Wi-Fi station, and wired networking, one large file was successfully transferred in each direction with an iPhone. In the [networking mode comparison](#mode-tests), with the router on channel 13, the PC completed a large file send to the iPhone twice while Wi-Fi internet connectivity was maintained; there was also one earlier upload stall, cause undetermined. In on-demand mode, the PC can send and hands the card back after going idle; the desktop client's quick hand-back after transfer completion has a reproducible failure.

## Pre-adaptation real-machine baseline (Windows)

| Condition | Observation |
|---|---|
| Channel 6 / 20 MHz | Saw two AWDL peers and received 408 action frames; one sampling of 571 frames submitted, 571 frames completed. Peer identities not confirmed. |
| Auto-switched to channel 149 / 80 MHz | After reboot, briefly received 1 action frame, then discovered a device count of 0; multiple consecutive samplings all showed 133 frames submitted, 7 frames completed. Local firmware marks the channel as active. |
| Old version's attempt on channel 149 / 20 MHz | The test process lacked `SeLockMemoryPrivilege` and did not enter listening. Cannot be counted as either a successful or a failed wireless test. |

## Isolated real-machine comparison (2026-12-01)

Using a standalone radio running as `LocalSystem` and the v2.5.2 AWDL daemon, each round lasted about 35 seconds; country code `CN`, channel 149, A-MPDU, and Bluetooth coexistence parameters identical, with no wireless network connected. The official installer package's SHA-256 matches the release page, and the extracted firmware and AWDL binary match this machine's v2.5.2. The radio was restarted each round, and the counts below do not accumulate across rounds.

| Radio version and bandwidth | TX counts from the last sampling | AWDL observations |
|---|---|---|
| v2.5.2 / 80 MHz | 136 submitted, 10 completed, then stalled | 0 peers |
| v2.5.3 local build (LTR fix) / 80 MHz | 137 submitted, 11 completed, then stalled | 0 peers; TX ring occupancy 126/128, 11 reclaimed |
| v2.5.2 / 20 MHz | 879 submitted, 879 completed | Received 63 action frames, discovered 1 peer |
| v2.5.3 local build (LTR fix) / 20 MHz, two rounds | 880/880, 867/867 | Received 62 and 65 action frames respectively, 1 peer discovered each |

The new build's logs confirm that `SOC_CONFIGURATION v2, LTR flags 0x00000004` is in effect, but TX still stalls at 80 MHz; both the old and new builds can keep transmitting at 20 MHz. So this set of tests shows the failure is related to the bandwidth condition, and **it cannot be attributed to the LTR field, nor can the peer count alone confirm that the discovered device is an iPhone**. After the comparison ended, the original service was restored; afterwards 20 MHz was explicitly enabled on the installed build, and the bidirectional large-file tests below were carried out. Long-term stability has not yet been verified.

## Large file send (2026-12-01)

On one Windows 11 PC, using the v2.5.3 local build, Concurrent mode, channel 149 / 20 MHz, A-MPDU on, HE80 off; the PC connected via wired network, and Windrop not connected to Wi-Fi. A regular file of 288,557,936 bytes (275.19 MiB) was sent to the iPhone. In one test:

| Stage | Time |
|---|---|
| Request initiated | 23:17:56.919 |
| Receiver accepted, transmission started | 23:17:59.477 |
| Upload success response received, sender marked `sent` | 23:18:33.735 |

From transmission start to receiver response was about 34.26 seconds, which by the original file size is about **8.03 MiB/s (8.42 MB/s)**, excluding the time waiting for acceptance. The AirDrop receiver returned HTTP 200 to `/Upload`; the save location or file hash was not independently checked on the iPhone. The wireless logs show a few failed frames, so this cannot be claimed as zero retries or zero packet loss. Only one PC-to-iPhone large-file send was performed; back-to-back sends and long-term stability were not tested.

## Large file receive (2026-12-01)

Using the same local build, channel 149 / 20 MHz, A-MPDU on, HE80 off; the PC used the wired network and Windrop was not connected to Wi-Fi. The iPhone sent the Windows x64 User Installer of VS Code 1.148.0 to the PC; the PC began receiving at 23:30:48.858 and finished saving at 23:31:28.895. The received file was 288,557,936 bytes (275.19 MiB), matching the size declared at the start; it took about **40.04 seconds**, averaging about **6.87 MiB/s (7.21 MB/s)**.

The received file's Microsoft digital signature is valid, and its SHA-256 matches the [official Microsoft metadata](https://update.code.visualstudio.com/api/versions/1.148.0/win32-x64-user/stable) for this version. The hash of the original file on the sender side was not directly compared. This direction has only one successful large-file record; it does not mean continuous transfer or long-term stability has been verified.

## Other AWDL channels (2026-12-01)

With the same local build and firmware, the radio and AWDL daemon were run standalone, each round about 30 seconds; country code `CN`, A-MPDU on, Wi-Fi not connected, and no files sent. The radio was restarted each round, and counts do not accumulate across rounds.

| Condition | TX counts from the last sampling | AWDL observations |
|---|---|---|
| 6 / 20 MHz | 1,084 submitted, 1,074 completed, 10 failed | Received 292 action frames; 2 AWDL peers, identities not confirmed |
| 44 / 20 MHz | 303 submitted, 303 completed, 0 failed | 0 AWDL peers, 0 action frames |
| 44 / 80 MHz | 129 submitted, 3 completed, then stalled | 0 AWDL peers; TX ring occupancy 126/128 |

Both channel-44 rounds started in a passive state; after about 19 seconds, beacons from channel 36 in the same 80 MHz segment were heard, and the radio then allowed transmission. Once it was cleared, the TX completion count for 44 / 20 MHz kept growing, while 44 / 80 MHz again filled the TX queue; so the 80 MHz TX stall does not only occur on channel 149. These are AWDL frame TX/RX comparisons, **not file-speed tests**; no iPhone was discovered on channel 44, and this cannot be used to claim that it does not support that channel. The channel-6 peer broadcast preferred channel 149; after testing, the original service was restored to 149 / 20 MHz, and the client again discovered a device with iPhone in its name.

<a id="mode-tests"></a>

## Wi-Fi coexistence and on-demand takeover (2026-12-02)

Using the v2.5.3 local adapted build installed at the time, without replacing it with the later build that tightened subsystem matching. Both rounds sent the same 288,557,936-byte file from the Windows client to the same iPhone; AWDL at 149 / 20 MHz in both, HE80 off, wired network kept. Times are Beijing time.

| Mode and actual state | PC → iPhone | Conclusions that cannot be drawn from this |
|---|---|---|
| While connected to Wi-Fi: during transfer the station was on channel 13, AWDL on 149 | At 00:27:32.583 the phone accepted; the engine's last upload progress was 78 bytes, then about 30 seconds later it reported `stalled`, and the client recorded it as a failure | The station had earlier associated on channel 161, but this transfer was not measured on 161. It cannot be claimed that all routers, channels, or the reverse direction fail. |
| On-demand takeover: the native Intel driver was seen first, then the user-space proxy took over; no Wi-Fi station during transfer | Transmission started at 00:31:00.118, marked `sent` at 00:31:33.744. By the original file size: **33.63 seconds, 8.18 MiB/s**, excluding time waiting for acceptance | One successful send does not mean the automatic hand-back succeeded, and the hash was not independently checked on the phone. |

During the concurrent upload, IPv6 gateway probes bound to the Wi-Fi interface received replies 5 times in a row; public TCP 443 probes bound to that interface did not succeed, so only router reachability is confirmed — successful internet access over Wi-Fi was not proven. The radio's TX completion count rose from 2,269 to 3,065; the existing evidence does not look like the TX ring stopped being reclaimed as in the 80 MHz comparison, and this test cannot determine the cause of the upload stall.

In on-demand mode, the system showed `radio=off` with `Netwtw14` (Intel native driver), then automatically woke up and entered listening with `WUDFRd` (the user-space proxy). Although "quick hand-back after transfer" was enabled during the test, the expected 5-second quick hand-back did not happen. At 00:35:27 the service logged `stopping: idle`, about **3 min 53 s** after the send completed; at 00:35:28 the driver binding returned, and `radio=off`, `Netwtw14`, and PnP `OK` were then observed. So what actually passed is the **idle hand-back**, not the quick hand-back; native Wi-Fi showed as disconnected at the time, so automatic router reconnection cannot be counted as successful. The two rounds above do not yet have corresponding iPhone → PC results.

### Retest of failed items

- **Concurrent networking:** Under both the original setting and with "time-share in the Apple way" temporarily enabled, 5 GHz channel 161 showed the station associated but no usable IPv4 DHCP gateway, and no file transfer completed on 161. It then fell back to channel 13. At 00:45:41.798, when the upload reached about 42.5 MiB, the PC logged `broken`; the owner reported that the iPhone's AirDrop had automatically switched off at that moment. This round is recorded as a receiver-side interruption, not as evidence of card instability. This is a different transfer from the 00:28:02.605 one that reported `stalled` at 78 bytes; the latter's cause remains undetermined.
- **Two successful concurrent sends:** From 00:46:12.103 to 00:47:09.457, 275.19 MiB took **57.35 seconds (4.80 MiB/s)**. At that point the radio clearly logged that the time-sharing policy was not in effect. After turning the time-sharing switch off, the same channel combination completed the transfer again (00:48:02.163 to 00:49:34.204, **92.04 seconds, 2.99 MiB/s**). During both uploads, 13 and 27 public TCP/443 probes bound to the station interface all succeeded; the wired network was not unplugged. The results show Wi-Fi and AirDrop can be used at the same time, but the speed difference cannot be attributed to time-sharing, and long-term stability is also unverified.
- **Quick hand-back:** From 00:40:49.481 to 00:41:27.058, the original desktop client again completed the same file successfully in on-demand mode (**37.58 seconds, 7.32 MiB/s**). Quick hand-back was enabled, but 15 seconds after the transfer completed the radio was still running. With no transfer in progress, `transfer-done` was sent on its own; about 6 seconds later the service logged `stopping: transfer done (quick release)`, and about 7 seconds later the Intel native driver was confirmed to have taken the card back. Then `transfer-done` and `touch` were sent consecutively in the client's order, and after waiting 11 seconds it still had not been handed back; afterwards only `transfer-done` was sent, and within about 7 seconds `radio=off`, the Intel native driver, and PnP `OK` were restored. This matches the client's code order of sending `TransferDone()` first and then `Touch()` after the transfer completes; the latter clears the quick-hand-back timer that was just set. This round did not modify the client, and the reverse-direction transfers of these two modes were not tested.

## Changes and verification method

- Linux's [`iwl_so_trans_cfg`](https://github.com/torvalds/linux/blob/v6.6/drivers/net/wireless/intel/iwlwifi/cfg/ax210.c) specifies a 200 µs LTR latency for this transport layer. [`iwl_set_soc_latency`](https://github.com/torvalds/linux/blob/v6.6/drivers/net/wireless/intel/iwlwifi/fw/init.c) encodes the enumeration value `1` into the mask `0x0c`, so the command field should be `0x04`, not the zero obtained from `1 & 0x0c`. This change only corrects that value for the v2 command of the device, subsystem, and radio combination above. It was checked against the firmware command table; this does not amount to proof that it is the cause of the TX stall.
- Using this build's service and radio, keep the default bandwidth first. `WindropService.exe --status` should show `AX201 (SoF/HR2)`; the service log should show `SoF/HR2: SOC_CONFIGURATION v2, LTR flags 0x00000004`. If the AWDL TX queue fills up, the radio logs the actual channel, bandwidth, queue occupancy, and reclaim count the first time it happens; a single queue-full does not mean a sustained TX stall.

### Channel 149: 20 MHz

Since v2.6.6, once this variant is recognized, the fix is **enabled automatically**; no settings need to be changed. It **does not change the channel**; it only lowers the bandwidth to 20 MHz when this variant's user-space radio has already selected channel 149, and ensures that neither the radio nor AWDL enables HE80. To restore 80 MHz for comparison: stop the service, set `"Ax201SofChannel149Test20MHz": false` in `%ProgramData%
ekodrop\service.json`, then start the service; delete the entry and restart to restore automatic enabling.

Later versions likewise use 20 MHz automatically on channel 44: in the comparison above, 44 / 80 MHz also stalls TX (#478). The same radio family's `8086:7A70` (`SUBSYS_00748086`) behaves inconsistently across laptop models: starting with v3.1.4, when not explicitly set, `8086:7A70` starts at 80 MHz first (preserving 80 MHz compatibility and speed on some models), and only when a 5 GHz TX stall is actually detected does it automatically switch and save 20 MHz (`Ax201SofChannel149Test20MHz` can still force an override).

When doing a bandwidth comparison, first turn off high-throughput mode, and keep the country code, channel, and networking mode unchanged. In the logs, check for `listening on channel 149 at 20 MHz` or the default `80 MHz`; observe each round for at least 30 seconds, and only compare changes in `rx:`, `tx:`, and `peers` within the same round. Do not grant lock-page privileges to ordinary accounts.