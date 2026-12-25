---
kind: check
paths:
- rust/**
- ui/src/**
- sdk/**
- plugins/**
- installer/**
- app/shellext/**
- scripts/build*.ps1
- scripts/stage-*.ps1
- scripts/prepare-appleid-plus.py
- scripts/patch-appleid.py
- scripts/pack-plugin.ps1
- '*/radio.json'
- radiocommon/include/radio_*.h
- .github/workflows/build.yml
- .github/workflows/release.yml
categories:
- correctness
---
æŒå®žé™åå¸ƒè·¯å¾æ£€æŸ¥ UIã€ä¼ è¾ã€æœåŠ¡ã€radio ä¸Žæä»¶éšç¦»ã€æŠ¥åŠä¼šä½¿æ™®é€šå®¢æˆ·ç«¯ä¾èµç®¡çå˜æƒé™ã€æœåŠ¡ä¾èµæ¡Œé¢ä¼šè¯ã€åé™æä»¶ç»å¼€å®¿ä¸»æˆåè®®äºç¸æåž®çšè€¦åˆã€é»˜è®¤æ ¸å¿ƒä¸Žå®è£åŒä¸å¾éæ°ä¾èµ Python è¿è¡Œæ¶ï¼åŒºåˆæžå»º/æµè¯èšæœ¬ã€ç¬ç« SDK ç¤ºä¾ä¸Žå®žé™æåŒæä»¶ã€æ£€æŸ¥ scripts/build-installer.ps1 çš payload é¨ç¦ã€æ å³å¤§è§æ¨¡éæžåªæœåœ¨æ··å¥è¡Œä¸ºå˜åŒã€ç ´åå¼å®¹æˆé®è½å³é®ä¿®å¤æ¶ææåºæåˆå»ºè®®ã€

