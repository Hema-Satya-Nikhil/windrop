# Network Card Adaptation Workbench · Card Lab

[Card grades and progress](https://Windrop.windrop.dev/cards/) · [English workflow](../.agents/skills/add-wifi-card/SKILL.md) · [Radio SDK](../sdk/radio/README.md) · [Restore Wi-Fi](SUPPORT.md)

**Assess first; do not install drivers.** Use PowerShell from the repository root; those who already have the complete ID only need Python 3.10+. Find the hardware ID in Device Manager → Network adapters → Properties → Details → the first line of Hardware Ids. It is not the device instance path; keep SUBSYS, REV, and MI, and do not append the serial number.

```powershell
.\dev.ps1 doctor
.\dev.ps1 card                         # physical network adapters on this machine, possibly including Ethernet
.\dev.ps1 card 'PCI\VEN_8086&DEV_4D40&SUBSYS_00948086'
.\dev.ps1 handoff 'PCI\VEN_8086&DEV_4D40&SUBSYS_00948086'
```

Without PowerShell you can use `python scripts/card_lab.py card '…'` and `python scripts/card_lab.py check`. It reads the currently checked-out version offline, does not connect to the phone, and does not update drivers. Clients with the newer MCP installed can use `diagnose → card_identify → card_plan`; remote contributors call `card_assess` with the given ID. Do not treat the dev machine as the test machine. Check the output against the version.

## Understanding the results

| Result | What to do now |
|---|---|
| listed | The catalog contains this ID; that does not mean this board has been tested. First check the service's card selection, radio, and firmware. |
| need-board / interface-mismatch | Complete the subsystem or pick the correct USB interface. Do not force-fit a similar model. |
| LAN-only | LAN only; the card is not taken over. |
| L1 / L2 | Verified same-chip alias / board-variant differences. Compare against upstream and add positive and negative examples. |
| L3 / L4 / L5 | New chip in the same family / bus or firmware interface changes / new backend. First confirm the scope and the materials. |
| research | Evidence is missing; register it or gather more information first. Do not guess a grade for an unknown ID based on the vendor. |

This is **development difficulty**, unrelated to the website's measured support grades such as Diamond and Platinum. You can also contribute with hardware only: [Register hardware or join testing](https://github.com/HEMA-SATYA-NIKHIL/Windrop/issues/new?template=new_card.yml). First search for the same hardware ID; if a record already exists, continue in the original thread. Unscheduled requests may be archived, and can continue once new evidence is obtained.

## Start with the smallest change

[Four examples](../examples/wifi-adapter/README.md) · [Technical path](ADDING-A-CARD.md). First run `dev.ps1 check` and `dev.ps1 test`, then compile only the target backend:

```powershell
.\dev.ps1 setup intel     # run only when dependencies are missing: downloads project dependencies online, does not install system tools
.\dev.ps1 build intel     # builds only the selected radio, does not install
.\dev.ps1 status .\run.log
```

| Target | Backend |
|---|---|
| intel | iwxradio |
| mt | mtradio · MT7902 / 7925 / 7927 |
| mtk | mtkradio · MT7920 / 7921 / 7922 |
| rtl | devourer |
| rtw89 | rtw89radio |

Native builds require MSVC x64, Windows SDK, CMake, and Ninja. setup reuses fetch-deps: rtw89 pulls only its own dependencies, while the other targets share the full dependency download; doctor does not install software. The full Rust service and launch-parameter comparison is verified by CI — no need to compile the client locally. PR checks do not produce installers; contact a maintainer to get a test build for a specific commit.

## Development, layout, and verification

1. First confirm the bus, device ID, board model, firmware API, and upstream evidence. The Rust service entry point is `rust/crates/Windrop-service/src/card_catalog.rs`, then check card.rs, radio_backends.rs, and supervisor_launch.rs. The C# catalog is kept for reference. Do not change count assertions just to pass self-tests.
2. After revising the corresponding radio.json, INF, and installer match entries, run `dev.ps1 sync`. It only updates the MCP index, the report's static table, and the restore Intel/USB list. Review the diff: recovery tables, services, subsystems, scripts, and firmware matches for other vendors still require manual verification. Then run `check` and `test`. Tests do not touch the hardware.
3. When changing a grade, edit `docs/cards.json`, attach the merge record or reproducible two-way real-world test results, run `python scripts/card_docs.py --write` to update the nine READMEs and the Chinese/English Wiki, and re-check the website sync. Peak speed does not stand in for average speed over the whole run, and a leaderboard entry for a combined model is not split out to individual cards.
4. Without the owner's confirmation, do not take over a network card that is currently online. Prepare the OEM driver and the [fallback entry](SUPPORT.md) first, and record a baseline. Use status only for a service.log exported from the same run; a field that was not observed does not mean failure.
5. Ask whether the peer is another Windrop machine or a phone. Use MCP's test_begin and radio_test_status to watch the local side, then compare with test_results; open a file on each side. After on-demand mode ends, confirm that Windows Wi-Fi is restored before doing a sleep/wake test. Local decoding alone does not count as a successful over-the-air transfer.
6. Run handoff or MCP card_handoff, stating the version, build hash, first failure, what was tested and what remains untested; sanitize it and hand it to the next person. Reporting or retesting does not require submitting code. Do not tick boxes for items you have not tested.


