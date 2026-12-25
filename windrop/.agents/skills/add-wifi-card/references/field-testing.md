# Field testing with the Windrop adapter owner

Use this plan when the person changing Windrop source is not the person with the target Wi-Fi adapter. The owner's machine and working vendor driver are the test environment; a developer PC is not a substitute.

## Before installing a test build

- Agree on the exact test PC, adapter hardware ID, Windows build, requested mode, peer device, and test protocol.
- Capture a baseline diagnostic report before changing drivers or radio components.
- Confirm the Windrop restore entry point and the vendor-driver recovery route. Keep the restore package/log location available offline.
- Identify the exact commit SHA and build artifact. Verify the installer checksum. A build log or source commit is not an installer.

## One change per round

For each test build, write down the single behaviour expected to change and the log evidence that would prove it. Record the exact artifact version and SHA-256. Do not combine an adapter match, firmware change, radio tuning, and UI change in one test round unless the change cannot be isolated.

## Target-device sequence

1. Install only after the owner confirms the test machine and restore plan.
2. Start Windrop and wait for the diagnostic/UI state to show the selected radio ready.
3. Test peer discovery separately from transfer.
4. Send the same test file from this PC to the peer and confirm receipt on the peer.
5. Send a file in the reverse direction and confirm receipt on this PC.
6. Stop sharing or the transfer mode and verify Windows Wi-Fi and the vendor driver are restored as expected.
7. Repeat after a fresh restart; test sleep/wake when lifecycle behaviour is in scope.
8. Collect the diagnostic report and the matching log bundle for the test window.

For AirDrop throughput, follow windrop/docs/TESTING.md. Record failed/cancelled attempts as well as successful runs. For any other protocol, use its own supported peer and success criteria. Confirm the receiving endpoint and file integrity; sender-side completion alone is insufficient.

## Report and privacy

Return the test PC's exact adapter ID (without instance serials), Windrop version and commit, Windows build, mode, protocol, peer type, direction, discovery result, transfer result, restore result, and relevant timestamps. Redact SSIDs, BSSIDs, MAC/IP addresses, personal/device/peer names, user names, private paths, and sensitive file names. Share short relevant log windows, not unredacted full logs.

Mark build-only checks, one-way tests, and untested modes as such. Do not say a card or feature is supported until the owner confirms the required hardware path and directions.
