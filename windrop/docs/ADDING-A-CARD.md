# Adding a Wi-Fi card

**Start here:** [Card Lab](CARD-LAB.md) · [Radio SDK](../sdk/radio/README.md) · [Examples](../examples/wifi-adapter/README.md)

Run `./dev.ps1 doctor` and `./dev.ps1 card` first. Identification does not need a driver change. The PCIe path below uses a register proxy; a USB radio uses its own WinUSB interface, not a BAR.

```
WindropService (Rust)                     user-mode radio daemon (C++)          kernel
┌──────────────────────────┐   spawn    ┌──────────────────────────┐  IOCTL  ┌────────────────────┐
│ CardCatalog  (which card)│ ─────────▶ │ radio daemon             │ ──────▶ │ driver/regproxy    │
│ radio_backends.rs        │            │  speaks winawdl's radio  │         │ (UMDF register     │
│  backend (how start)     │            │  pipe to awdld           │         │  proxy, largest BAR)│
└──────────────────────────┘            └──────────────────────────┘         └────────────────────┘
```

Everything above the daemon (awdld, the AirDrop engine, the client) is the
same for every card: the daemon speaks winawdl's radio pipe
(`\\.\pipe\winawdl-radio`, `radio_link.h`) and nothing else.

Follow the [add-wifi-card skill](../.agents/skills/add-wifi-card/SKILL.md) for
hardware identification, deciding whether to reuse or port a backend, and testing
the result. [Open it in your coding assistant](../README.md#adapt-your-wi-fi-card)
or follow the guide manually. The [wifi-card-adapter agent](../.claude/agents/wifi-card-adapter.md)
runs the same skill end to end in Claude Code.

## Today

The Rust service selects a profile and constructs the daemon launch in [radio_backends.rs](../rust/crates/Windrop-service/src/radio_backends.rs). The C# service remains a parity reference. Capability flags, firmware and bus-specific binding must agree; never force a card by marketed name.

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

## Checklist

### 1. A radio daemon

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

### 2. The service

1. [Rust catalog](../rust/crates/Windrop-service/src/card_catalog.rs): check classify_instance_id, manual_models and near-miss tests. Include subsystem, revision or USB interface restrictions. Inspect card.rs for hand-back and supervisor_launch.rs for startup.
2. [C# parity](../app/service/CardCatalog.cs): mirror applicable changes in the reference and compare both --dump-radio-launches outputs. Verify unrelated profiles are unchanged. CI runs verify-manifests and parity separately.
3. Check the [firmware plan](../rust/crates/Windrop-core/src/firmware.rs), the daemon manifest and scripts/driver-settings.ps1. A dynamic plugin is not a built-in card.

### 3. The register proxy

- `driver/regproxy/winawdl_regproxy.inf`: add `PCI\VEN_xxxx&DEV_yyyy`. Generic
  IDs rank below the vendor's driver, so this takes over nothing by itself.
  Windows binds a driver only to an ID its INF lists, so a card picked by hand
  also needs its ID here.
- `regproxy.c` maps the largest memory BAR of at least 8 KiB; raise
  `AdapterCapabilities.MinBarBytes` if the card needs more.

### 4. Installer and diagnostics

- `installer/install.ps1`: `$SupportedCardPattern` and `$WifiChips`
  (its `-SelfTest` runs in the build);
- `installer/report.ps1` and `installer/restore.ps1`: the same tables
  (their self-tests fail when they drift apart);
- `installer/install.ps1`, `uninstall.ps1`, `restore.ps1`: the daemon's process
  name in the lists of processes they stop;
- `scripts/build-installer.ps1`: build the daemon into `build\stage\radio\`,
  and copy its licence to `licenses\`.

### 5. Checks and evidence

Run `./dev.ps1 sync` and review the generated diff. Then run `./dev.ps1 test` and the relevant backend build. A clean offline run is not an AirDrop field test. Follow the [test plan](../.agents/skills/add-wifi-card/references/field-testing.md). When the evidence changes, update [cards.json](cards.json), regenerate with `python scripts/card_docs.py --write`, and check the [compatibility matrix](COMPATIBILITY.md).
