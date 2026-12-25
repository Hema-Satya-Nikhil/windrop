---
name: fix-Windrop
description: Diagnose and repair Windrop Windows file-transfer, radio, discovery, installation, and restore problems using the supplied diagnostic report, logs, and current source.
---

# Diagnose and fix Windrop

Treat each report as evidence from one specific attempt. Start with the last confirmed successful stage and find the first event that proves the next stage failed. Do not infer that a remote device saw, accepted, or received a transfer from local discovery alone.

## Read the right evidence

Use the current repository documentation as the reference:
- windrop/docs/SUPPORT.md for restore, diagnostics, and recovery.
- windrop/docs/wiki/Diagnostics-and-Feedback.md for report collection and issue submission.
- windrop/docs/wiki/FAQ-and-Troubleshooting.md for known user-facing symptoms.
- windrop/docs/ARCHITECTURE.md and windrop/docs/CLIENT.md for subsystem boundaries.
- windrop/docs/TESTING.md for repeatable throughput measurements.

Read the complete supplied Windrop-report-*.md and the matching Windrop-logs-*.txt when available. Record the Windrop version, Windows build, adapter and driver, operating mode, protocol, direction, receiver type, and timestamps needed for this incident. Match log windows by timestamp; do not combine unrelated attempts or let an old summary error override a later successful attempt. Preserve redaction placeholders and do not repeat private addresses, MACs, SSIDs, usernames, peer names, or file names in the response.

## Locate the failing stage

Classify the evidence in this order, adapting to the selected protocol:
1. Install, service startup, device selection, and driver handoff.
2. Firmware/board data load and radio initialization.
3. Radio reports ready and remains ready on the selected channel.
4. Bluetooth/AWDL discovery and peer visibility.
5. Send request, receiver approval, and connection establishment.
6. Data transfer, completion, persistence, and receiver-side confirmation.
7. Stop/restore path and Windows Wi-Fi hand-back.

Separate AirDrop from LocalSend, Quick Share, Xiaomi Share, Huawei Share, and other protocol paths. A successful service start is not proof that the radio is ready. A local peer entry is not proof that the other device discovered this PC. A local sent/completed event is not proof of receiver-side integrity unless the peer or hash confirms it.

## Trace into the current Windrop source

Work from the repository's windrop directory. Start with:
- rust/crates/windrop-service/src/card_catalog.rs for PCI/USB matching and profile capabilities.
- rust/crates/windrop-service/src/radio_backends.rs and supervisor_launch.rs for backend selection and launch arguments.
- rust/crates/windrop-service/src/supervisor.rs and its supervisor_* modules for lifecycle, readiness, and hand-back.
- rust/crates/windrop-engine/ for transfer-engine protocol behaviour.
- rust/crates/windrop-mtav1/ and the relevant protocol crate for framing and parsing.
- scripts/, installer/, tests/, and windrop/docs/ for packaging, diagnostics, recovery, and documented contracts.

Search for the exact stable log phrase or event that appears in the supplied report, then inspect the code that emits it and the state transition immediately before and after it. Confirm that the code in the checked-out commit matches the reported Windrop version before calling it a regression.

## Repair and verify

Fix the narrowest proven defect. Add a regression test for the failing input/state and a neighbouring success case. Preserve existing adapter matches, supported protocol behaviour, driver restore, user data, and security boundaries. Do not weaken validation or remove a feature to hide an unrelated build failure.

Run the applicable offline checks documented by windrop/docs/TESTING.md and the repository verification scripts. Record each exact command and result. Use GitHub Actions for the Windows/MSVC build where the local environment cannot reproduce it. A green source test is not a Windows installer build. A successful installer build is not a two-device transfer test.

Never install or bind a driver, alter the active Wi-Fi adapter, change firewall/network configuration, or interrupt the user's connection without explicit authorization for that device and operation. Do not claim a transfer, restore, or hardware test succeeded unless its result is present in the evidence.

## Response

State the failing stage, the first supporting log event and timestamp, the likely cause (confirmed or still unconfirmed), the source change, exact checks run, and the one next verification step. Mark untested hardware and directions as unverified.
