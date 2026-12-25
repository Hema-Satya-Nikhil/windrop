---
kind: check
paths:
- rust/crates/Windrop-airdrop/**
- rust/crates/Windrop-mta/**
- rust/crates/Windrop-mtav1/**
- rust/crates/Windrop-xiaomi/**
- rust/crates/Windrop-localsend/**
- rust/crates/Windrop-huaweishare/**
- rust/crates/Windrop-quickshare/**
- rust/crates/Windrop-transfer/**
- rust/crates/Windrop-engine/**
- rust/crates/Windrop-core/src/transport.rs
- rust/crates/Windrop-core/src/protocols.rs
- rust/crates/Windrop-core/src/transfers.rs
- rust/crates/Windrop-core/src/device_roster.rs
- rust/crates/Windrop-desktop/src/desktop/transfers.rs
- docs/rust-transport-rpc.md
- rust/crates/Windrop-core/src/airdrop_engine.rs
- rust/crates/Windrop-core/src/networking.rs
- rust/crates/Windrop-core/src/xiaomi_*.rs
- rust/crates/Windrop-core/src/relay.rs
- rust/crates/Windrop-core/src/receive_sort.rs
- rust/crates/Windrop-win-platform/src/ble/**
- rust/crates/Windrop-gpui/src/radio.rs
- scripts/test-*-interop.py
- scripts/test-rust-transports.py
- scripts/test-airdrop-loopback.py
- scripts/test-mdns-compat.py
- scripts/build-awdl.ps1
- scripts/patch-awdl.py
- scripts/run-awdl.ps1
- scripts/awdl/**
- rust/crates/Windrop-service/src/awdl_*.rs
- rust/crates/Windrop-service/src/passive_wake_gate.rs
- radiocommon/include/awdl*.h
- radiocommon/include/radio_*.h
- radiocommon/include/pipe_server.h
- radiocommon/include/rx*reorder.h
- radiocommon/include/coex_plan.h
- mtkradio/src/awdl*.h
- rtw89radio/src/*awdl*.h
- iwxradio/src/radio_main.cpp
- mtkradio/src/mtk_main.cpp
- mtradio/src/radio_mt_main.cpp
- rtw89radio/src/radio_rtw89_main.cpp
- sdk/protocol/**
- rust/crates/Windrop-contracts/src/service_protocol.rs
- rust/crates/Windrop-contracts/src/station_tap.rs
- rust/crates/Windrop-service/src/control_parser.rs
- rust/crates/Windrop-service/src/control_pipe.rs
categories:
- correctness
- security
---
å¯¹ç§æ§å¯¹ç«¯åŒæ°å¯¹ç«¯çšå®žé™æ¶ˆæ¯åºåˆï¼Œæ£€æŸ¥å­æ®µç±»åžã€é»˜è®¤å€¼ã€æœªçŸ¥å­æ®µã€åä½ã€åè®®çˆæœ¬ååã€ID/è¯·æ±åç¼€ã€è¶æ¶åŒåæ¶ˆã€å˜æ´åçŽ°ã€å¯è§æ€§æˆæŽ¥æ¶æ¶è¦æ ¸å¯¹èç³»äºº/å³é­ç­ç¥ã€åŽ»éåŠé™è¯¯å½å±žï¼ä¸å çœåˆ° BLE å¹¿æ­å°±æ­è¨€å·²è¿žæŽ¥æˆé€ä¸­äºåŒä¸€åè®®ã€æ£€æŸ¥æä»¶åã€ç®å½å±çº§ã€å¤§å°ã€è§£åŒé™é¢ã€éå¤æä»¶ä¸Žéƒ¨åˆå™å¥å¤çï¼Œä¸å¯è¶ŠåºæŽ¥æ¶ç®å½ã€


