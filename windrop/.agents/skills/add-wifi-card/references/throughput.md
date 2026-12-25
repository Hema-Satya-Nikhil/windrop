# Windrop radio and transfer throughput

Use windrop/docs/TESTING.md as the canonical throughput method. These notes supplement it for adapter and radio work. A claimed speed must come from repeatable measurements on the stated hardware, peer, protocol, direction, mode, and test conditions.

## Make runs comparable

Change one variable at a time. Record the exact Windrop version/commit, Windows build, adapter and driver, sender/receiver type, protocol, direction, operating mode, station channel, AirDrop channel, and enabled aggregation/coexistence features. Use the same test file and total size. Run at least two or three valid repetitions and report the spread, not only the best result.

For AirDrop, keep the receiver unlocked with its AirDrop sheet available. Let the radio settle after startup, mode changes, channel movement, or Wi-Fi reconnect. Do not treat a peer-disappeared failure, receiver approval delay, or startup interval as data-transfer throughput.

## Measure the data phase

Measure from the first sending/data event to the final sent/completed data event. Keep request/approval time separate. Record archive total bytes and payload bytes separately where available. State whether the reported rate uses MiB/s (1024-based) or decimal MB/s. Keep failed and cancelled runs in the report, but do not average them as successful throughput samples.

For MCP measurements, test_begin opens a measurement window and test_results returns local observations. compare_runs is useful only when the input samples are complete, successful, and genuinely comparable. Check the other endpoint independently. A local observation is not proof of remote receipt or data integrity.

## Inspect the limiting stage

Use the relevant service/radio and engine log window:
- radio readiness and channel stability;
- aggregate/A-MPDU counters, sent/acknowledged counts, largest aggregate, rate code and gate/hold counters where emitted;
- retransmissions, stalled queues, peer changes, and channel/coexistence events;
- sender/receiver application timing and storage or receive-window constraints.

Separate air-interface limits from supply limits, scheduling/coexistence, receiver storage, application processing, TCP, and discovery/approval time. Do not change radio code for a supply-limited transfer. Verify any proposed optimisation by repeating the same baseline and candidate conditions.

## Report

Include the environment, exact condition, file/archive size, direction, all run timings and rates, success/failure state, relevant counter/log excerpts, and anything that changed between runs. Redact SSIDs, BSSIDs, MAC/IP addresses, peer/device names, local user paths, and file names before sharing logs. Do not promise or invent an expected speed.
