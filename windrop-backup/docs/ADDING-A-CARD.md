# Adding a Wi-Fi card / é€éæ°ç½å¡

**Start here / åˆä»Žè¿™éŒå¼€å§ï¼š** [Card Lab Â· ç½å¡é¢æ£€ã€ååŽç«¯æžå»ºåŒå®žæµæŽ¥åŠ](CARD-LAB.md) Â· [Radio SDK](../sdk/radio/README.md) Â· [Examples / åä¸ªç»ƒä¹ ](../examples/wifi-adapter/README.md)

Run `./dev.ps1 doctor` and `./dev.ps1 card` first. Identification does not need a driver change. The PCIe path below uses a register proxy; a USB radio uses its own WinUSB interface, not a BAR.
åˆåšåªè¯»è¯ä¼°ã€PCIe ä½¿ç¨å¯å­˜å™¨ä»£çï¼USB æŒæŽ¥å£åŒ¹é WinUSBï¼Œä¸ä½¿ç¨ PCI BARã€

```
WindropService (Rust)                     user-mode radio daemon (C++)          kernel
âŒâ€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â   spawn    âŒâ€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â  IOCTL  âŒâ€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â
â CardCatalog  (which card)â â€â€â€â€â€â€â€â€â€â¶ â radio daemon             â â€â€â€â€â€â€â¶ â driver/regproxy    â
â radio_backends.rs        â            â  speaks winawdl's radio  â         â (UMDF register     â
â  backend (how start)     â            â  pipe to awdld           â         â  proxy, largest BAR)â
ââ€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â˜            ââ€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â˜         ââ€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â€â˜
```

Everything above the daemon (awdld, the AirDrop engine, the client) is the
same for every card: the daemon speaks winawdl's radio pipe
(`\\.\pipe\winawdl-radio`, `radio_link.h`) and nothing else.

radio å®ˆæŠ¤è¿ç¨ä¹ä¸Šçšéƒ¨åˆï¼ˆawdldã€AirDrop å¼æŽã€å®¢æˆ·ç«¯ï¼å¯¹æ€æœç½å¡éƒ½ä¸€æ ·ï¼šå®ˆæŠ¤è¿ç¨åªéœ€è¦å®žçŽ° winawdl çš radio ç®¡éåè®®ã€

Follow the [add-wifi-card skill](../.agents/skills/add-wifi-card/SKILL.md) for
hardware identification, deciding whether to reuse or port a backend, and testing
the result. [Open it in your coding assistant](../README.md#adapt-your-wi-fi-card)
or follow the guide manually. The [wifi-card-adapter agent](../.claude/agents/wifi-card-adapter.md)
runs the same skill end to end in Claude Code.

é€šè¿ [add-wifi-card æŠ€èƒ½](../.agents/skills/add-wifi-card/SKILL.md)è¯åˆ«ç¡¬ä»¶ã€åˆ¤æ­æ˜¯å¤ç¨è¿˜æ˜¯ç§»æ¤åŽç«¯ï¼Œå¹¶éªŒè¯é€éç»æžœã€å¯ä»¥[åœ¨ç¼ç¨åŠ©æä¸­ä½¿ç¨](readme/README.zh-CN.md#èªåŠ©é€éç½å¡)ï¼Œä¹Ÿå¯ä»¥ç´æŽ¥æŒææ¡£æä½œã€[wifi-card-adapter agent](../.claude/agents/wifi-card-adapter.md) ä¼šåœ¨ Claude Code éŒæŒåŒä¸€ä¸ªæŠ€èƒ½ä»Žå¤´åšåˆ°å°¾ã€

## Today / çŽ°çŠ¶

The Rust service selects a profile and constructs the daemon launch in [radio_backends.rs](../rust/crates/Windrop-service/src/radio_backends.rs). The C# service remains a parity reference. Capability flags, firmware and bus-specific binding must agree; never force a card by marketed name.

å½åæœåŠ¡ä»¥ Rust ä¸ºåï¼ŒC# ç¨äºŽä¸€è´æ€§éªŒè¯ã€æ¯ä¸ªåŽç«¯åªå£°æ˜Žå®žé™æ¯æŒçšèƒ½åŠã€ä¸è¡¨æ˜¯è·¯å¾ç´¢å¼ï¼åžå·ã€ç¡¬ä»¶ ID åŒå®žæµç­çº§è§[ç½å¡ç®å½](https://Windrop.windrop.dev/cards/)ã€

| Vendor backend | Chip (`ChipKind`) | Daemon | Cards | Station |
|---|---|---|---|---|
| Intel | `Iwx` | `Windrop-radio.exe` (`iwxradio/`) | Intel 22000 / AX210 / Bz families | yes |
| MediaTek | `Mt7902` | `Windrop-radio-mt.exe` (`mtradio/`) | MT7902 | 5 GHz |
| MediaTek | `Mt7925` | `Windrop-radio-mt.exe --mt7925` | MT7925, RZ717 | 5 GHz |
| MediaTek | `Mt792x` | `Windrop-radio-mtk.exe` (`mtkradio/`) | MT7922 / MT7921 / MT7920 | 5 GHz (MT7921 on demand) |
| Realtek | `Rtl8852` | `Windrop-radio-rtl.exe` (winawdl / devourer) | RTL8852CE, RTL8852BE | no: on demand |
| Realtek | `Rtl8821` | `Windrop-radio-rtl.exe` (winawdl / devourer) | RTL8821CE | no: on demand, 1T1R |
| Realtek | `Rtw89` | `Windrop-radio-rtw89.exe` (`rtw89radio/`) | RTL8922AE / VS | no: on demand |
| MediaTek | MT7927 | mtradio | MT7927 / RZ738 | on demand |
| Realtek | USB / PCIe | devourer | RTL8832CU / 8821CU / 8811CU / 8822CE | on demand |

## Checklist / æ­¥éª¤

### 1. A radio daemon / radio å®ˆæŠ¤è¿ç¨

Either an existing project that already speaks the radio pipe (winawdl's
radio did, so RTL8852CE needed no C++ in this repo), or a new backend inside
`iwxradio/`:

- implement the device calls and declare what it can do in
  `static constexpr RadioCapabilities kCapabilities` (`radiocommon/include/radio_backend.h`);
  every `supports_*` bit defaults to "cannot";
- `radio::check_backend_contract<Dev>()` (a `static_assert` in `radio_main.cpp`)
  fails the build if a declared capability lacks its calls;
- offline tests go in `iwxradio/tests/` (run by `iwx_selftest` in CI).

Unknown options make winawdl's daemon exit with status 2: the service passes a
daemon only what its vendor backend's `BuildArgs` returns.

è¦ä¹ˆå¤ç¨å·²ç»å®žçŽ° radio ç®¡éåè®®çšçŽ°æˆé¡¹ç®ï¼ˆRTL8852CE å°±æ˜¯ç´æŽ¥ç¨ winawdl çš radioï¼Œæœ¬ä»åºæ²¡å™ä¸€è¡Œ C++ï¼ï¼Œè¦ä¹ˆåœ¨ `iwxradio/` éŒå®žçŽ°ä¸€ä¸ªæ°åŽç«¯ï¼šå®žçŽ°è®¾å¤è°ƒç¨ï¼Œåœ¨ `kCapabilities` éŒå£°æ˜Žèƒ½åŠï¼`check_backend_contract` ä¼šåœ¨ç¼è¯æœŸæ£€æŸ¥å£°æ˜Žçšèƒ½åŠæœæ²¡æœå¯¹åºçšå®žçŽ°ã€

### 2. The service / æœåŠ¡

1. [Rust catalog](../rust/crates/Windrop-service/src/card_catalog.rs): check classify_instance_id, manual_models and near-miss tests. Include subsystem, revision or USB interface restrictions. Inspect card.rs for hand-back and supervisor_launch.rs for startup.
2. [C# parity](../app/service/CardCatalog.cs): mirror applicable changes in the reference and compare both --dump-radio-launches outputs. Verify unrelated profiles are unchanged. CI runs verify-manifests and parity separately.
3. Check the [firmware plan](../rust/crates/Windrop-core/src/firmware.rs), the daemon manifest and scripts/driver-settings.ps1. A dynamic plugin is not a built-in card.
4. ä¿®æ¹é¡ºåºï¼šRust æœåŠ¡ç®å½ä¸Žæ¿åžé™åˆ¶ â C# å¯¹ç§ â åŽç«¯ã€åºä»¶ä¸Žç­¾åé©±åŠ¨å£°æ˜Ž â å®è£ã€è¯Šæ­ã€æ¢å¤ â ç¦»çº¿æµè¯ä¸ŽçœŸæœºã€ä¸è¦ä¸ºé€éä¸€åæ¿å¼€æ¾æ´ä¸ªè®¾å¤ç³»åˆã€

### 3. The register proxy / å¯å­˜å™¨ä»£çé©±åŠ¨

- `driver/regproxy/winawdl_regproxy.inf`: add `PCI\VEN_xxxx&DEV_yyyy`. Generic
  IDs rank below the vendor's driver, so this takes over nothing by itself.
  Windows binds a driver only to an ID its INF lists, so a card picked by hand
  also needs its ID here.
- `regproxy.c` maps the largest memory BAR of at least 8 KiB; raise
  `AdapterCapabilities.MinBarBytes` if the card needs more.

åœ¨ INF éŒåŠ ä¸Šç¡¬ä»¶ IDï¼ˆé€šç¨ ID çšä¼˜åˆçº§ä½ŽäºŽåŽåé©±åŠ¨ï¼ŒåŠ ä¸ŠåŽ»ä¸ä¼šæŠ¢ä»»ä½ç½å¡ï¼ã€Windows åªä¼šæŠŠé©±åŠ¨ç»åˆ° INF éŒåˆåºçš ID ä¸Šï¼Œæ€ä»¥æåŠ¨é€æ©çšç½å¡ä¹Ÿå¿é¡»åœ¨è¿™éŒã€

### 4. Installer and diagnostics / å®è£å™¨åŒè¯Šæ­æŠ¥åŠ

- `installer/install.ps1`: `$SupportedCardPattern` and `$WifiChips`
  (its `-SelfTest` runs in the build);
- `installer/report.ps1` and `installer/restore.ps1`: the same tables
  (their self-tests fail when they drift apart);
- `installer/install.ps1`, `uninstall.ps1`, `restore.ps1`: the daemon's process
  name in the lists of processes they stop;
- `scripts/build-installer.ps1`: build the daemon into `build\stage\radio\`,
  and copy its licence to `licenses\`.

### 5. Checks and evidence / èªæ£€åŒè¯æ®

Run `./dev.ps1 sync` and review the generated diff. Then run `./dev.ps1 test` and the relevant backend build. A clean offline run is not an AirDrop field test. Follow the [test plan](../.agents/skills/add-wifi-card/references/field-testing.md). When the evidence changes, update [cards.json](cards.json), regenerate with `python scripts/card_docs.py --write`, and check the [compatibility matrix](COMPATIBILITY.md).

ä»æœå®žæœºä¹Ÿå¯[ç™»è®°ä¸ºæµè¯è€](https://github.com/HEMA-SATYA-NIKHIL/Windrop/issues/new?template=new_card.yml)ã€ä¸»çº¿ã€ç¤¾åŒºåˆæ¯ã€æœªé€éè®¾å¤åˆå¼€è®°å½ã€ä¸æŠŠæœªåˆå¹¶ PR çšèƒ½åŠç®æˆå·²åå¸ƒåŠŸèƒ½ã€


