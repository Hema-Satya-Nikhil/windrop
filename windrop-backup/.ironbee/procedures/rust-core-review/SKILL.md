---
name: rust-core-review
description: Rust æ ¸å¿ƒã€è¿ç¨çç®¡ã€å¼æ­¥åæ¶ˆã€FFIã€å¬å±ç±»åžã€æŒä¹åŒæˆä¾èµåçŸå˜åŒæ¶ä½¿ç¨ã€
---
## è§¦åæ¡ä»¶
Rust æ ¸å¿ƒã€è¿ç¨çç®¡ã€å¼æ­¥åæ¶ˆã€FFIã€å¬å±ç±»åžã€æŒä¹åŒæˆä¾èµåçŸå˜åŒæ¶ä½¿ç¨ã€

## éç¹æä»¶
rust/Cargo.tomlã€rust/Cargo.lockã€rust/crates/Windrop-{core,contracts,transfer,engine,service}/ã€service/src/{supervisor,supervisor_watchdog,supervisor_mock}.rsã€

## æ£€æŸ¥æ­¥éª¤
1. ä»Žå¥å£æŸ¥åˆ°çœŸå®žæ¶ˆè´¹è€ï¼Œåˆåºæ°å¢žä¾èµæ¹åã€feature ä¸Žå¹³å°æ¡ä»¶ã€æ ¸å¯¹åŒåäºŒè¿åˆ¶æˆ applet åˆæ´¾ï¼Œé¿åä»æ¹æ§å®žçŽ°ã€æ£€æŸ¥é»˜è®¤å€¼åŒæ§éç½®è¯»å™ã€æœªçŸ¥å­æ®µä¿ç™ã€
2. é€ä¸ª awaitã€çº¿ç¨åžè°ƒåŒéè¾¹çŒè¿½è¸ªæŒæœå¯¹è±¡ï¼æ¾åºå¯å®žçŽ°çšæ­»éé¡ºåºã€åé€ç«¯å µå¡žæˆæ§ generation åžå™æ°ä¼šè¯çšè·¯å¾ã€æ£€æŸ¥é˜Ÿåˆæ»¡ã€å¯¹ç«¯å³é­åŒéå¯ã€
3. æ ¸å¯¹ unsafe åæã€é¿åº¦åŒæ€æœæƒã€Win32 è¿åžå€¼ã€æŒæˆåŠŸã€é™è¯¯ã€åæ¶ˆã€panic æ£€æŸ¥æžæžã€ä¸´æ¶æä»¶åŠå¥æŸï¼Œæ ¸å¯¹ service/src/card.rs çš catch_unwind å¯¹ rust/Cargo.toml ä¸­ release panic ç­ç¥çšä¾èµï¼ä¸èƒ½æŠŠ panic å½ä½œå¯è·¨ FFI çšé™è¯¯è¿åžã€
4. æœåŠ¡å˜æ´æŒ supervisor_mock.rs é€æ©æœ€æŽ¥è¿çšè¯æ®ï¼šretry_and_cancelã€sleep_and_wakeã€clean_handback_code10_restarts_device æˆ control_contractã€æ²¿ supervisor_handback.rs è¿½è¸ª epoch æ¹å˜æ¶æ§ä»»åŠ¡èƒ½å¦å½±åæ°ä¼šè¯ï¼mock ä¸è¯æ˜Žå®žé™é©±åŠ¨å·²æ¢å¤ã€
5. æ¶åŠå®¢æˆ·ç«¯è¿žæŽ¥æ¶ï¼Œå¯¹ç§ core/src/service_link.rs çš connect_default ä¸Ž observe_defaultã€è¿½è¸ªæ­çº¿éŠæ¾ã€éè¿žæ¶éæ°åé€ hold-radio ä¸Žé€€åºæ¶åºï¼Œæ£€æŸ¥ supervisor.rs çš on_client_disconnect å¦ä½éŠæ¾æŒæœçŠ¶æ€ã€å¯¹åºåžå½ç¨ä¾åœ¨ supervisor_mock.rsï¼šhold_radio_blocks_ondemand_wake_until_released_or_disconnectedã€

## é£Žé™©åˆ¤æ­
éœ€è¦å·ä½å¹¶åäº¤é™æˆè¾å¥ææŠ¥åŠï¼åŒºåˆæµè¯ unwrap åŒçŸäº§å¯è§¦åå´©æºƒã€æ°æ®ä¸¢å¤±ã€èµæºæ ä¸ŠçŒã€æœåŠ¡ä¸å¯æ¢å¤ä¼˜åˆã€

## å»ºè®®æµè¯
å»ºè®® Actions verify.yml çš crates å®šåæµè¯ï¼ŒåæŸ¥æ¶åŠçš workspace ä¸Ž release selftestï¼ç¨ mock æ¨¡æŸæ¢è¯»ã€é˜Ÿåˆæ»¡ã€æ­çº¿åŠéè¿žï¼Œä¸åœ¨ç»´æŠ¤è€æœ¬æœºç¼è¯ã€


