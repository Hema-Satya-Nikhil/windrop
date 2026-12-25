---
name: adapter-review
description: æ°å¢žé€éå™¨ã€è®¾å¤åŒ¹éã€åºä»¶é€æ©ã€å·¥ä½œæ¨¡å¼ã€é©±åŠ¨äº¤è¿˜æˆå¼å®¹å£°æ˜Žå˜åŒæ¶ä½¿ç¨ã€
---
## è§¦åæ¡ä»¶
æ°å¢žé€éå™¨ã€è®¾å¤åŒ¹éã€åºä»¶é€æ©ã€å·¥ä½œæ¨¡å¼ã€é©±åŠ¨äº¤è¿˜æˆå¼å®¹å£°æ˜Žå˜åŒæ¶ä½¿ç¨ã€

## éç¹æä»¶
docs/ADDING-A-CARD.mdã€docs/COMPATIBILITY.mdã€.agents/skills/add-wifi-card/SKILL.mdã€rust/crates/Windrop-service/src/{card_catalog,radio_backends,radio_launch_dump,supervisor_handback}.rsã€driver/regproxy/winawdl_regproxy.infã€driver/winusb/Windrop_winusb.infã€å¯¹åºçš radio.jsonã€Windrop-core/src/firmware.rsã€installer/{install,report,restore}.ps1ã€

## æ£€æŸ¥æ­¥éª¤
1. å° PR çšå®Œæ´ VEN/DEV/SUBSYS/REV æˆ VID/PID/MI ä¸Žç®å½é€é¡¹å¯¹ç§ã€è®°å½è¿é»è®¾å¤å½ä¸­åªä¸ªåˆæ¯ï¼æåŠ¨ profile ä¸å¾å˜æˆæ€æœåŒåè®¾å¤çšé»˜è®¤æ¡£æ¡ˆã€
2. ä»Ž ChipKind è·Ÿåˆ°åºä»¶ã€å¯æ§è¡Œæä»¶åŒå¯åŠ¨åæ°ã€å¯¹ç§ blobs_for_vid_pidï¼ŒåŒºåˆ EMBEDDED_SETã€æŒéœ€ä¸è½½ä¸ŽæœªçŸ¥ IDã€æ ¸å¯¹å®žé™æžå»ºèšæœ¬åŒæåŒäº§ç©ï¼Realtek çš rtl è¡¥ä¸é¾ä¸Ž rtw89radio æ˜¯ä¸¤æ¡è·¯å¾ã€PCI ä¸Ž USB åˆå¼€æ£€æŸ¥ï¼åŒæ¶æ¯å¯¹è±æä¸Žä¸­æå¼å®¹è¡¨ï¼ŒåŒºåˆè¯éªŒåŒç¨³å®šæ¯æŒã€
3. è¿½è¸ªæŽ¥ç®¡å¤±è´¥ã€éƒ¨åˆåˆå§åŒã€éè¯è€å°½ã€é€€åºåŒç¡çœ æ¢å¤ã€æ ¸å¯¹äº¤è¿˜çšæ˜¯åŽŸè®¾å¤ä¸ŽåŽŸé©±åŠ¨ï¼Œå¶ä»ç½å¡ä»èƒ½ä½¿ç¨ã€
4. è¥æ¶åŠæ¯æŒè¡¨ï¼Œæ ¸å¯¹ä¿®æ¹ç¸å³çšæ­£åä¾ï¼šå¦ 14C3:0717 ä¸Žäºä½ DEV_07171ï¼Œæˆ USB 0BDA:C820 çš MI_02 ä¸Ž MI_00ã€æ¯è¾ƒ install/report çš Classify-WifiCard ä¸Žå®è£é¨ç¦ã€æ¢å¤å¦æŸ¥ Resolve-RestoreTargetDeviceï¼šå·²ç»å®šè®¾å¤ä¼˜åˆï¼Œåçœ $SupportedIntelIdsã€$KnownCatalogIdsã€$KnownUsbCatalogIds åŒ $VendorProfilesã€åªè¿½è¸ªæ¹åŠ¨çš ID åŒåˆ«åï¼Œä¸è¦æ±æ¢å¤ç®å½ä¸Žè¯Šæ­è¡¨é€è¡Œç¸åŒã€

## é£Žé™©åˆ¤æ­
è¯¯åŒ¹éã€é™è¯¯åºä»¶ã€ä¸èƒ½æ¢å¤åŽŸåŽé©±åŠ¨ä¼˜åˆäºŽæ€§èƒ½å·®å¼ã€åªçœåˆ°å¹¿æ­æˆæ¥å¿ ready ä¸èƒ½è¯æ˜ŽåŒåå¯ä¼ ã€

## å»ºè®®æµè¯
æŒæ¹åŠ¨é€æ©äºç«¯ plans_exact_minimal_blobs_per_cardã€parses_all_repo_radio_manifestsã€å¯¹åº radio ç¦»çº¿èªæ£€æˆå®è£å™¨èªæ£€ã€è¥å¯åŠ¨åæ°å˜åŒï¼ŒæŸ¥ build.yml çš pr-dotnet-parity æ˜¯å¦å®žé™æ¯è¾ƒäº C# ä¸Ž Rust çš --dump-radio-launchesï¼æ å³ C# ä¸è¦æ±åŒæ­¥ã€éœ€å®žæœºï¼šç®æ å¡åŠç¸é» ID å¯¹ç§ï¼ŒæŒéœ€åŒåã€æ¯æŒæ¶å¹¶åã€åæ¶ˆ/éå¯/ä¼çœ åŒäº¤è¿˜ï¼Œè®°å½åŽŸåŽé©±åŠ¨çŠ¶æ€ã€ä¸è¦èªåŠ¨æŽ¥ç®¡è®¾å¤ã€


