# Radio bring-up

Use this reference when a Windrop adapter needs new radio code, firmware integration, a backend change, or diagnosis of a failure before the radio becomes ready. Follow windrop/docs/ADDING-A-CARD.md, windrop/docs/CARD-LAB.md, and the device's pinned upstream driver/firmware source.

## Preserve the backend contract

Windrop's Rust service selects the adapter profile and launches the radio backend. Begin with rust/crates/windrop-service/src/card_catalog.rs, radio_backends.rs, supervisor_launch.rs, and supervisor.rs. Confirm the bus and transport before choosing a path: PCI register proxy and USB WinUSB are distinct. Keep vendor-specific firmware, calibration, board restrictions, and launch arguments scoped to the exact verified hardware.

Do not add capabilities just because a daemon compiles. Advertise Concurrent Wi-Fi, aggregation, fast-send, HE/VHT behaviour, or experimental controls only when the backend implements and has evidence for them. Do not add firmware blobs to the repository; use the pinned dependency workflow, hash checks, license information, and existing packaging conventions.

## Bring-up stages and evidence

Track each stage separately:
1. Windows device enumeration and exact profile match.
2. Driver/proxy hand-off and resource mapping (for PCI only).
3. Firmware, NVM/board data and calibration load.
4. Firmware initialization and radio state transition.
5. A stable ready indication on the selected channel.
6. AWDL/peer frame exchange and discovery.
7. Application-level request and data transfer.
8. Stop, driver hand-back, Windows Wi-Fi recovery, and subsequent restart.

Use the matching Windrop diagnostic report and service log. Record the first failing stage, timestamp, backend, profile, and exact error/event. A missing later event means that stage is not evidenced; it does not automatically establish why it did not happen. Distinguish a firmware-alive message from radio-ready, AWDL receive from peer discovery, and peer discovery from a successful transfer.

## Instrumentation and lifecycle

Instrument the first failing transition. Logs should identify the backend, stage, operation, and meaningful error or timed-out condition without exposing private identifiers or secrets. For hardware register polling, include the register/command and last observed value where appropriate. Avoid unbounded retries, busy loops, and silent fallbacks.

The service must retain a bounded start/stop lifecycle. Stop the radio cleanly where the backend contract requires it, close pipes and handles, wait for the process according to its stop policy, and return the adapter to Windows. Preserve existing supervisor watchdog and recovery behaviour. Test failed-start recovery and repeated start/stop, not just the happy path.

## Verification

Run relevant Rust tests and the Windrop verification workflow. On the target card, with the owner and a safe restore path, verify readiness, discovery, both transfer directions, Wi-Fi behaviour for the requested mode, stop/hand-back, and recovery after restart or sleep/wake. Keep a compile result separate from hardware evidence.
