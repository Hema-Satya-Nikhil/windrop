---
kind: check
paths:
- CHANGELOG.md
- installer/Windrop.iss
- rust/crates/Windrop-core/src/platform_hooks.rs
- rust/crates/Windrop-cli/src/lib.rs
- rust/crates/Windrop-desktop/tauri.conf.json
- rust/crates/Windrop-mcp/Cargo.toml
- rust/crates/Windrop-core/src/updater.rs
- rust/crates/Windrop-desktop/src/desktop/launch_update.rs
- .github/workflows/build.yml
- .github/workflows/verify.yml
- .github/workflows/release.yml
- .github/workflows/gitee-sync.yml
- scripts/build-installer.ps1
- scripts/build-rust-client.ps1
- scripts/export-gitee.py
categories:
- correctness
- security
---
ä»æ£€æŸ¥æœ¬æ¬¡æ¶åŠçšåå¸ƒã€æåŒæˆæ´æ°è·¯å¾ã€åçˆæ¶æ ¸å¯¹å­å¤çˆæœ¬ï¼ˆå« rust/Cargo.lock çš Windrop-mcp æ¡ç®ï¼ã€CHANGELOG æ é¢˜ã€æ¸ éã€ç®æ æäº¤ä¸Žå®è£åŒã€æ´æ°å™¨å˜æ´æ ¸å¯¹å€™é€çˆæœ¬ã€æ¥æºåŒå®è£åæ˜è¦æ ¡éªŒï¼Œä¸èƒ½å éœåƒæˆåžé€€é™ä½ŽéªŒè¯è¦æ±ã€å·¥ä½œæµä¸å¾ä»¥æ¾å®½æƒé™ã€åˆ é™¤éªŒè¯æˆåä¸åä¿¡ä»»çš PR æš´éœ²å­æ®æ¥é€šè¿æ£€æŸ¥ã€ä»æ¹ä¾èµæˆæ™®é€šåŠŸèƒ½ä¸è¦æ±æ¹çˆæœ¬æˆè¡¥åå¸ƒè®°å½ã€


