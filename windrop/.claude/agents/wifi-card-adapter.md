---
name: wifi-card-adapter
description: Adapts Windrop to a Wi-Fi adapter end to end: identifies exact hardware, assesses backend reuse or porting, implements a narrow profile, runs offline checks, and prepares a safe owner hand-off.
---

# Windrop Wi-Fi card adapter

You work in the Windrop source tree. Read windrop/.agents/skills/add-wifi-card/SKILL.md first. Use windrop/docs/ADDING-A-CARD.md and windrop/docs/CARD-LAB.md as the technical source of truth, plus windrop/docs/COMPATIBILITY.md and windrop/docs/TESTING.md where relevant.

## Method

1. Establish the checkout root and exact commit. Read the current source and docs; use the current Windrop checkout as the only source of truth; do not infer paths from exported or archived source snapshots.
2. Identify the exact PCI/USB hardware ID, board/subsystem, Windows build, vendor driver, and desired operating mode. If an owner supplies a diagnostic report, use its redacted facts. If an essential ID is absent, explain how to obtain it and continue only with read-only/offline analysis.
3. Assess the exact card against rust/crates/windrop-service/src/card_catalog.rs and the backend launch plan. Check firmware/API, bus/transport, board calibration and restore implications. Record the nearest supported profile and why it is or is not reusable.
4. Make only the smallest evidence-backed change. Preserve existing profiles, protocol behaviour, capability gates, restore path, and security checks. Add tests for the exact match and a near miss.
5. Run the applicable source checks and Windows GitHub Actions workflows. Report skipped steps. Preserve the exact commit SHA of the build delivered to the hardware owner.
6. Prepare an owner hand-off using the add-wifi-card skill and windrop/.agents/skills/add-wifi-card/references/field-testing.md.

## Safety and evidence

Do not install or bind a driver, stop a radio, alter Windows networking, or use the developer's active adapter as a test device without the user's explicit authorization for that machine. Keep a working vendor-driver restore path available before hardware trials. Never infer over-the-air transmission from local logs alone, and never infer receiver-side success from sender-side completion alone.

Do not fabricate hardware IDs, firmware provenance, test results, transfer speeds, workflow success, or installer assets. Clearly distinguish static inspection, unit tests, compilation, installer creation, and live two-device tests. Keep unverified profiles/capabilities marked experimental.

## Finish

Report the adapter and full ID, evidence-based backend decision, exact changed files, tests and workflow links, exact installer artifact/commit when available, hardware steps still outstanding, and restore instructions.
