---
name: release-review
description: æ¹çˆæœ¬å·ã€CHANGELOG åå¸ƒæ®µã€æåŒã€åå¸ƒå·¥ä½œæµã€åˆåæˆåçº§é€»è¾æ¶ä½¿ç¨ã€
---
## è§¦åæ¡ä»¶
ä»æ§è¡Œæœ¬æ¬¡å·®å¼æ¶åŠçšæ­¥éª¤ã€åç¬æ¹ä¾èµã€ç¿»è¯ã€åŠŸèƒ½æˆéžåå¸ƒæ¥å¿ï¼Œä¸æ®æ­¤è¦æ±åçˆã€çˆæœ¬æ ¸éªŒè¦è¯»åéæä»¶ï¼Œä½ä¸èƒ½ä»å éæä»¶å˜åŒè¦æ±æ°çˆæœ¬ã€

## éç¹æä»¶
CLAUDE.mdã€.github/workflows/{verify,build,release,report-test,gitee-sync}.ymlã€installer/Windrop.issã€CHANGELOG.mdã€scripts/build-installer.ps1ã€scripts/export-gitee.pyã€Windrop-core/src/updater.rsã€Windrop-desktop/src/desktop/launch_update.rsã€

## æ£€æŸ¥æ­¥éª¤
1. æ¹çˆæœ¬æˆåå¸ƒæµç¨æ¶ï¼Œä»¥ AppVersion ä¸ºåŸºåï¼Œæ¯å¯¹ core/src/platform_hooks.rsã€cli/src/lib.rs èªæ£€ã€desktop/tauri.conf.jsonã€mcp/Cargo.toml ä¸Ž rust/Cargo.lock çš Windrop-mcp åŒã€æ ¸å¯¹ CHANGELOG æ é¢˜èƒ½è¢«åå¸ƒèšæœ¬è¯»åä¸æ¸ éç¬¦åˆæå¾ã€
2. å¯¹ç§ PRã€mainã€tagã€workflow_call åŒæåŠ¨è§¦åçš pathsã€ifã€needsã€æƒé™åŠ artifact åç§°ï¼æ£€æŸ¥è·³è¿çšä½œä¸šä¸èƒ½è¢«å½æˆé€šè¿ï¼Œæ¥èª fork çšä»£ç ä¸èƒ½æŽ¥è§¦åå¸ƒå­æ®ã€
3. æ ¸å¯¹çˆæœ¬æœªéå¤åå¸ƒï¼Œæžå»ºã€ç­¾åçŠ¶æ€åŒåå¸ƒå¯¹è±¡ç¸åŒï¼Œé¢åå¸ƒä¸æ¿ä»£ Latestã€æ£€æŸ¥å®è£å™¨ payload ä»¥åŠéœåƒå¯¼åºçº¦æŸï¼éœåƒå¤±è´¥åŒ GitHub åå¸ƒå¤±è´¥åˆåˆ«è¯´æ˜Žã€
4. æ²¿ scripts/build-installer.ps1 å¯¹ç§æšå­˜ç®å½åŒæœ€ç»ˆåˆåç©ï¼šåŒºåˆä¸­é´ CLI ä¸Žæœ€ç»ˆ Windrop-engine.exe cli verify-manifestsï¼Œæ ¸å®žéå½åæˆ shim åŽå®žé™æ§è¡ŒçšäºŒè¿åˆ¶ï¼Œè€ŒéžåªæŸ¥æºæä»¶åŒåã€
5. æ´æ°å™¨å˜æ´åˆåˆ«è·Ÿè¸ª GitHub API ä¸Ž Atom/HTML åžé€€ï¼Œæ ¸å¯¹èç¨¿ã€prereleaseã€æ°å­çˆæœ¬ã€å®è£åŒæ¥æºåŒæ˜è¦ï¼Œæ£€æŸ¥æ ¡éªŒå¤±è´¥ä¸ä¼šè¿å¥ launch_updateã€åŒºåˆ release.yml æŒæ é¢˜å½ååŒå®¢æˆ·ç«¯æŒçˆæœ¬ã€æ¸ éç­é€ã€

## é£Žé™©åˆ¤æ­
è¯¯è§¦åæ­£å¼åå¸ƒã€åå¸ƒé™è¯¯æäº¤ã€åçº§é™çº§ã€ä¸¢å¤±å¿éœ€äºŒè¿åˆ¶æˆæƒé™æ©å¤§ä¼˜åˆã€å®¡æŸ¥æœ¬èº«ä¸èƒ½è¿è¡Œåå¸ƒæˆæ´æ¹åˆæ¯ä¿æŠ¤ã€

## å»ºè®®æµè¯
æŒæ¹åŠ¨é€æ©äºç«¯ version-and-changelogã€installer æˆ updater.rs çš parse_releases_filters_channel_and_requires_digest ç­æµè¯ã€å¯¹æ¢æœäº§ç©æ ¸éªŒ tag SHAã€Release å±žæ€§åŒæ˜è¦ï¼ä¸æŽ¨æµè¯ tagã€


