---
name: add-wifi-card
description: Assess an unlisted PCI or USB Wi-Fi adapter for Windrop, determine whether an existing radio backend can support it, and plan a safe staged implementation and hardware hand-off.
---

# Add or adapt a Wi-Fi card for Windrop

This skill applies only to the current Windrop source tree. Do not use exported or archived source snapshots as the implementation reference. Follow the Windrop-specific design and safety rules in windrop/docs/ADDING-A-CARD.md and windrop/docs/CARD-LAB.md. Those documents are the detailed technical source of truth; this skill gives the staged workflow.

## Stage 1: identify, without changing the driver

Collect the full hardware ID from Device Manager. For PCI retain VEN, DEV, SUBSYS, and REV when present. For USB retain VID, PID, interface suffix, and revision when available. Also record Windows build, adapter model, current vendor driver/provider and version, laptop or board model, and requested mode (On-Demand or Concurrent). Do not request instance serials or publish private identifiers.

From the windrop checkout, use PowerShell commands .\dev.ps1 doctor and .\dev.ps1 card. For a supplied remote ID use .\dev.ps1 card followed by the card-lab assessment path; use .\dev.ps1 handoff only to prepare the evidence hand-off. The MCP sequence is diagnose, card_identify for the local computer or card_assess for a supplied ID, then card_plan. A remote contributor's PC must not be replaced with the developer's machine.

## Stage 2: decide from evidence

Inspect:
- rust/crates/windrop-service/src/card_catalog.rs for exact PCI/USB IDs, board/subsystem matching, and capabilities.
- rust/crates/windrop-service/src/radio_backends.rs and supervisor_launch.rs for backend and launch planning.
- the relevant driver, daemon, firmware manifest, INF, installer, restore, and diagnostic paths.
- windrop/docs/COMPATIBILITY.md, windrop/docs/ADDING-A-CARD.md, and windrop/docs/CARD-LAB.md.

Classify the work as an existing verified profile, a narrower board-specific match, a known-family extension, a new firmware/API path, a new transport/backend, or not yet feasible. Similar marketing names or a shared vendor/device ID do not prove the same board, RF module, firmware API, calibration, or transport. State the evidence and unknowns. If evidence is missing, produce an offline plan rather than guessing.

## Stage 3: implement the narrowest path

Keep PCI and USB handling distinct. A PCI register-proxy path and a USB WinUSB path are not interchangeable. Match subsystem and revision where the evidence is board-specific. Keep profile capabilities no broader than verified behaviour. Preserve every existing card's launch plan unless a specific regression test justifies a change. Keep the Rust catalog, backend, installer/INF, restore and diagnostics consistent.

Do not add firmware binaries to Git. Pin externally fetched dependencies and verify their hashes and licenses as described by the repository build scripts. Do not widen a hardware match based only on a successful compile.

## Stage 4: checks and hardware evidence

Run the checks in windrop/docs/ADDING-A-CARD.md and windrop/docs/CARD-LAB.md, including .\dev.ps1 check and .\dev.ps1 test where applicable. Build only the selected backend when required. Use GitHub Actions for the Windows/MSVC workspace build and record the exact commit SHA and workflow result.

A compile or catalog self-test is not a hardware test. Before marking a profile supported, test on the exact adapter and board with the owner: radio readiness, peer discovery, transfer in both directions, mode-specific Wi-Fi behaviour, stop, restore, and recovery after sleep/wake as applicable. Keep untested capabilities disabled and describe them as experimental or unverified.

## Deliverable

Return the exact hardware ID, board and driver details, classification, nearest existing backend, supporting source/upstream evidence, files changed, test commands and results, remaining unknowns, and a numbered owner-run test plan. Do not claim the card works until the relevant hardware tests are confirmed.
