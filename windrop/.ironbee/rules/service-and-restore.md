---
kind: check
paths:
- rust/crates/Windrop-service/**
- rust/crates/Windrop-contracts/src/service_protocol.rs
- rust/crates/Windrop-contracts/src/pipe_trust.rs
- rust/crates/Windrop-contracts/src/station_tap.rs
- rust/crates/Windrop-core/src/service_link.rs
- rust/crates/Windrop-core/src/runtime.rs
- rust/crates/Windrop-flclash-link/src/station_monitor.rs
- rust/crates/Windrop-gpui/src/live/experiments.rs
- rust/crates/Windrop-core/src/plugin_installer.rs
- rust/crates/Windrop-core/src/store.rs
- rust/crates/Windrop-win-platform/src/uac.rs
- rust/crates/Windrop-win-platform/src/firewall.rs
- rust/crates/Windrop-win-platform/src/hooks.rs
- rust/crates/Windrop-win-shell/src/shell_reg.rs
- rust/crates/Windrop-desktop/src/desktop/launch_update.rs
- app/shellext/**
- driver/**
- installer/**
- scripts/build-installer.ps1
- scripts/build-rust-client.ps1
- scripts/driver-settings.ps1
- scripts/package-driver.ps1
- scripts/take-card.ps1
- scripts/give-card.ps1
- rtw89radio/scripts/**
categories:
- correctness
- security
---
æ ¸å¯¹ named pipe ä¸¤ç«¯èº«ä»½ã€DACLã€å½ä»¤æŽˆæƒã€é¿åº¦åŒè·¯å¾ã€å¯¹ç§ control_pipeã€service_protocol åŒ ServiceLinkï¼Œæ£€æŸ¥åªè¯»è§å¯Ÿã€éè¿žã€é€€åºåŒå®¢æˆ·ç«¯æ­å¼€å¯¹ hold-radio æ€æœè€çšå½±åï¼Œä¸è®©è¿æœŸä¼šè¯æ¢å¤å·²åæ¶ˆçšæä½œã€
å¯¹æ¶åŠçšå®è£ã€åçº§ã€æŽ¥ç®¡ã€å¤±è´¥åžæ»šã€ä¼çœ æˆå¸è½½è·¯å¾ï¼Œæ£€æŸ¥ç®¡çå˜æä½œæ˜¯å¦ä½œç¨äºŽé¢æœŸæœåŠ¡ã€å¯æ§è¡Œæä»¶åŒè®¾å¤ã€åŒºåˆå·²ç»å®šè®¾å¤ä¸Žç®å½åžé€€ï¼ä¸èƒ½åªå  ID å·²çŸ¥å°±æ¹åŠ¨å¦ä¸€å¼ å¡ã€éªŒè¯äº¤è¿˜åŽŸé©±åŠ¨ã€TAPã€é˜²ç«å¢™ã€å¼€æœºé¡¹åŒç¨æˆ·æ°æ®çšæ¸çè¾¹çŒã€æ¢å¤å¤±è´¥å¿é¡»å¯è§ã€å¯éè¯ï¼Œä¸èƒ½æåæ è®°æˆåŠŸã€


