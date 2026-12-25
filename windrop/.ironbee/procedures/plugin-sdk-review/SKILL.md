---
name: plugin-sdk-review
description: manifestã€ååºã€æ¨¡åå®è£ä¸Žæ´æ°ã€æ²™ç®±ã€å®¿ä¸»æƒé™ã€æä»¶åŠ¨ä½œã€NPP æˆ SDK å˜åŒæ¶ä½¿ç¨ã€
---
## è§¦åæ¡ä»¶
manifestã€ååºã€æ¨¡åå®è£ä¸Žæ´æ°ã€æ²™ç®±ã€å®¿ä¸»æƒé™ã€æä»¶åŠ¨ä½œã€NPP æˆ SDK å˜åŒæ¶ä½¿ç¨ã€

## éç¹æä»¶
docs/PLUGINS.mdã€sdk/protocol/npp-user-v3.schema.jsonã€sdk/protocol/npp-radio-v1.schema.jsonã€sdk/plugin-dotnet/ã€sdk/plugin-python/ã€Windrop-contracts/src/plugin_manifest.rsã€Windrop-core/src/{plugin_host,plugin_installer,store}.rsã€Windrop-win-platform/src/sandbox.rsã€Windrop-service/src/radio_plugin_host.rsã€

## æ£€æŸ¥æ­¥éª¤
1. ç¡®å®šæ™®é€šæ¨¡åæˆ radio æ¨¡åï¼Œæ ¸å¯¹ apiã€IDã€çˆæœ¬ã€æœ€ä½Žå®¢æˆ·ç«¯è¦æ±åŠæ¶ˆæ¯ç±»åžã€æ™®é€šæä»¶å¯¹ç§ Rustã€.NETã€Python å®žé™æ¶ˆè´¹è·¯å¾ï¼radio.json åˆ™å¯¹ç§ radio_manifest.rs çš entry/hardware åŒåŽå² exe/adapters ä¸¤ç§å¸ƒå±€ã€ä¿ç™æ§çˆé»˜è®¤å€¼åŠæç»æœªçŸ¥åŠ¨ä½œçšè¡Œä¸ºã€
2. ä»Žç´¢å¼æ¥æºã€ç­¾åã€åŒæ˜è¦ã€è§£åŒè·¯å¾åˆ°å¯åŠ¨è¿ç¨é€æ®µæ£€æŸ¥ï¼å¯¹æ°å¢žåŠ¨ä½œåˆåºå£°æ˜Žæƒé™ã€å®žé™ç¨æˆ·æŽˆæƒåŒåŠ¨ä½œæ§è¡Œåæ ¡éªŒï¼ŒéªŒè¯æ¤æƒåŠåçº§ã€æ¶åŠ ANCS æ¶æ²¿ Windrop-desktop/src/desktop/store_shared.rs çšæŽˆæƒè®°å½ã€plugin_manifest.rs çš ancs_authorizedã€Windrop-plugin-host/src/main.rs è¿½åˆ° Windrop-win-platform/src/ble/plugin.rs çš allow_ancs æ£€æŸ¥ã€åˆåˆ«æ£€æŸ¥æ æŽˆæƒã€æ§çˆæœ¬ã€æ¤æƒã€ä» Bluetooth åŒæœæˆæŽˆæƒï¼æŽˆæƒä¸è¯æ˜Ž iPhone å·²éå¯¹ã€
3. ç¡®è®¤å®¿ä¸»å´©æºƒã€åœç¨åŒå¸è½½åŽå¥æŸã€ä¸´æ¶æŽˆæƒã€æä»¶ã€é¡µé¢ã€é€šçŸ¥è®¢é˜åæœå½å±žï¼ä¸èƒ½ä¸ºäºåä¸ªæä»¶åœæ å³çšæœåŠ¡ã€
4. ä¿®æ¹ radio äºä»¶æ¶ï¼Œæ ¸å¯¹ service/src/control_parser.rs çš NPP-Radio JSON-Lines åŒæ§ææœ¬ä¸¤æ¡è·¯å¾ï¼ç¨ parses_npp_radio_v1_json_events åŒ parses_legacy_plain_text_lines åˆåˆ«éªŒè¯ï¼Œä¸æ··ç¨æ™®é€šæä»¶çš API çˆæœ¬ã€
5. GPUI çš live.rs ä¼šè½½å¥ Windrop-desktop ä¸çš plugins_shared.rs åŒ store_shared.rsã€æ¶åŠ UI åŠ¨ä½œæ¶æ ¸å¯¹ Windrop-gpui/src/live/plugin_tests.rs çš bar_menu_dialog_rpc ä¸Žå®žé™å®¿ä¸»åˆæ´¾ï¼fake_spec åŒ Probe èƒ½è¯æ˜Žæ¶ˆæ¯è·¯ç±ï¼Œä¸è¯æ˜Ž AppContainer æŽˆæƒæˆçœŸå®žè®¾å¤è®¿é®ã€

## é£Žé™©åˆ¤æ­
è·¨æ²™ç®±è¯»åã€è¶Šæƒã€æœªæŽˆæƒé€šçŸ¥è®¿é®ã€æ§å®¢æˆ·ç«¯ä¸å¯åŠ è½½é¡»ç»™åºå·ä½æ¡ä»¶ã€æºèªç¬¬ä¸æ¹å¹¶éžç¼ºé™·æœ¬èº«ã€

## å»ºè®®æµè¯
æŒéœ€æ£€æŸ¥ ancs_requires_bluetooth_and_explicit_version_grantã€å®¿ä¸»æµè¯ã€pr-dotnet-parity ä¸­çš .NET SDK ç¨ä¾ä¸Ž sdk/plugin-python/test_sdk.pyï¼è¦çæ§åè®®ã€ç¼ºæŽˆæƒã€çˆæœ¬å˜åŒã€æŸååŒã€åžæ»šã€å¸è½½éè£åŒæç»åŽéè¯ã€èç™åŒ AirDrop å±å­˜éœ€å®žæœºã€


