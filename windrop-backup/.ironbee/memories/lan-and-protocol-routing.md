---
paths:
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
- rust/crates/Windrop-core/src/networking.rs
- rust/crates/Windrop-core/src/xiaomi_*.rs
- rust/crates/Windrop-core/src/relay.rs
- rust/crates/Windrop-win-platform/src/ble/quickshare.rs
- scripts/test-*-interop.py
- scripts/test-rust-transports.py
categories:
- correctness
- editorial
---
core/src/transport.rs æŒè®¾ç½®é€æ©è¿ç¨ä¸Žäºä»¶åç¼€ã€MTA v2 åŒ mtav1 åˆå¼€ï¼Œä¸èƒ½å åŒä¸€ææœºçš BLE å¹¿æ­æŽ¨æ­å®žé™ä¼ è¾åè®®ï¼ˆ#608ã€#629ï¼ï¼#621 çš rxStage æ˜¯ v1 æŽ¥æ¶é˜¶æ®µã€å°ç±³ Lyraã€Quick Shareã€LocalSend éƒ½æœç¬ç« crateã€#601 æ˜¯ LocalSend çšç®å½å±çº§é®é¢˜ï¼æœ¬æœº 53317 è¢«å ç¨æ¶ï¼Œåç½®æŽ¥æ¶åŒåé€/åçŽ°ä¸åºä¸€æ¦è§ä½œä¸å¯ç¨ã€ç»Ÿä¸€ engine è·¯å¾æœ standalone åžé€€ï¼Huawei Share çš GPL-3.0-only crate ä¸Ž plugin-host æ˜¯ç¬ç«ç¨åºã€


