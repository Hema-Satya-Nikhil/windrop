---
kind: check
paths:
- '**/Cargo.toml'
- '**/Cargo.lock'
- '**/package*.json'
- '**/*.csproj'
- scripts/fetch-deps.ps1
- scripts/build*.ps1
- '**/CMakeLists.txt'
- '**/third_party/**'
- LICENSE
- docs/CREDITS*.md
- .github/workflows/**
- '**/build.rs'
- scripts/*-wheels.txt
- scripts/patches/**
- scripts/toolchain.ps1
- rust/crates/Windrop-core/src/firmware.rs
categories:
- correctness
- security
---
å¯¹æ°å¢žç´æŽ¥ä¾èµã€æžå»ºèšæœ¬ã€å¤éƒ¨æºç æˆäºŒè¿åˆ¶æ£€æŸ¥å¿è¦æ€§ã€æ¥æºã€çˆæœ¬åºå®šã€éæä»¶ã€ç¹æ€§ã€ç®æ å¹³å°ä¸Žå®žé™åˆåè¾¹çŒã€æ ¸å¯¹ SPDXã€ç½²åä¸Žè®¸å¯è¯æä»¶ã€GPL-2.0-only ä¸»å·¥ä½œåŒºåŠç¬ç«ç»ä»¶ä¹é´çšè¾¹çŒã€æŒåºç¼ºå°ä¾æ®çšé¾æŽ¥æˆååˆåå˜åŒï¼Œä¸èªè¡Œä½œæ³å¾å®šè®ºã€ä¾èµåçº§ä¸­åªæŠ¥åŠä¸Žå®žé™å˜æ´ç¸å³çšåžå½æˆå¯æ ¸æŸ¥çšä¾åºé¾é£Žé™©ã€
å·¥ä½œæµå˜æ´éœ€æ ¸å¯¹è§¦åæ¥æºã€æ§è¡Œçšä»£ç ä¸Ž token æƒé™ï¼Œä¸èƒ½è®©ä¸åä¿¡ä»»çš PR æŽ¥è§¦åå¸ƒå­æ®ã€


