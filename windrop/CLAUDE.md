# Notes for Claude

## åˆèªå·±æƒ³åŠžæ³ï¼Œåæ¾äºº / Find your own way before asking the user

æ™è®­ï¼ˆ2026-12-12ï¼Œå v3.0.0-alpha åŒ v3.0.1ï¼ï¼šä¼šè¯æŽ¨ tag è¢«æï¼ˆ403ï¼åŽï¼Œæˆè¿žç€å¥½å æ¬¡è®©ç»´æŠ¤è€æåŠ¨æŽ¨ tagã€åˆ  tagã€éæ tagã€å¶å®žåˆå¹¶ PR ä¸€ç´èƒ½æˆåŠŸï¼Œå®Œå¨å¯ä»¥è®© GitHub Actions åŽ»æ tagï¼Œè€Œæˆç´åˆ°ç»´æŠ¤è€è¯´ã€Œèªå·±æƒ³åŠžæ³ã€æåŽ»æ¾è¿™æ¡è·¯ã€

- ä¸€æ­¥è¢«ææ¶ï¼Œåˆåˆåºèªå·±è¿˜èƒ½èµ°çšè·¯ï¼ˆåˆå¹¶ PRã€è®©å·¥ä½œæµä»£åŠ³ã€æ¢ä¸€ä¸ªæœæƒé™çšæŽ¥å£ï¼ï¼Œä¸€æ¡ä¸€æ¡è¯è¿ï¼Œå®žåœ¨èµ°ä¸é€šææ¾äººã€
- ä¸è¦æŠŠã€Œè¯·ä½ æ¥æ§è¡Œè¿™æ¡å½ä»¤ã€å½æˆé»˜è®¤æ­¥éª¤ã€æ¯è®©ç»´æŠ¤è€åŠ¨ä¸€æ¬¡æï¼Œéƒ½è¦åˆæƒ³æ¸æ¥šï¼šè¿™ä¸€æ­¥æˆçœŸçšåšä¸äºåï¼Ÿ
- çœŸè¦æ¾äººæ¶ï¼Œä¸€æ¬¡è¯´æ¸å©ä¸çšå¨éƒ¨æ­¥éª¤ï¼Œä¸è¦è®©äººæ¥åžè·ã€

## äºç«¯éªŒè¯ï¼Œç¦æ­¢åœ¨ç»´æŠ¤è€æœ¬æœºç¼è¯ Rust / Cloud Verification Only (No Local Rust Builds)

- **ä¸è¦åœ¨æœ¬åœ°è¿è¡Œ `cargo build` / `cargo test` / `cargo check`**ï¼ˆæœ¬åœ° `rust/target` åŠ¨è¾å ç¨ 12+ GB ç¡¬ç˜å¹¶é«˜è´Ÿè½½è¯»å™ SSDï¼ã€
- æ€æœç¼è¯ã€åæµã€èªæ£€ã€çˆæœ¬ä¸€è´æ€§æ ¡éªŒå¨éƒ¨èµ° **GitHub Actions äºç«¯å·¥ä½œæµ**ï¼š
  - æŽ¨åˆæ¯å¼€ PRï¼šèªåŠ¨è§¦å `build.yml`ï¼ˆå¨é `rust-and-sdk` + `rtw89` + `rtl-usb`ï¼Œå·²å¯ç¨ `Swatinem/rust-cache`ï¼ã€`verify.yml`ï¼ˆçˆæœ¬ä¸Ž CHANGELOG æ ¡éªŒï¼ä¸Ž `report-test.yml`ã€
  - ä»»æåˆæ¯æŒéœ€éªŒè¯ï¼šç´æŽ¥è¿è¡Œ `gh workflow run verify.yml --ref <branch>`ï¼ˆæ¯æŒ `-f crates="Windrop-mtav1 Windrop-localsend"` å¿«é€Ÿå®šååæµï¼Œä¸å¡«åˆ™è·å¨é workspace + engine/service/CLI selftestï¼ï¼å¦éœ€åœ¨åˆå¹¶åéªŒè¯å®Œæ´å®è£åŒæžå»ºï¼Œå¯è§¦å `gh workflow run build.yml --ref <branch>`ã€
  - æŽ¨ `main` åŽ `verify.yml` ä¼šèªåŠ¨è·å¸¦ç¼å­˜çš Rust workspace æµè¯ä¸Žèªæ£€ã€

## åçˆ / Releasing

- åˆè¿ main å°±ä¼šåçˆï¼ˆ`.github/workflows/release.yml`ï¼ï¼š`installer/Windrop.iss` éŒçš `AppVersion` è¿˜æ²¡æœå¯¹åºçš tagï¼Œå¹¶ä¸ `CHANGELOG.md` éŒæœ `## v<çˆæœ¬> (...)` è¿™ä¸€èŠæ¶ï¼Œå·¥ä½œæµä¼šåˆåš 10 ç§çˆæœ¬ä¸€è´æ€§å¿«æ£€ï¼ŒåèªåŠ¨æžå»ºã€æ tagã€åå¸ƒã€ä¸éœ€è¦ä»»ä½äººæŽ¨ tagã€
- åçˆæ­¥éª¤ï¼šåŒæ­¥æ´æ°ä»¥ä¸ 6 å¤çˆæœ¬å·å¹¶å™ `CHANGELOG.md` æ¡ç®ï¼Œç´æŽ¥èµ°äºç«¯ CI éªŒè¯ä¸Žåå¸ƒï¼š
  - `installer/Windrop.iss`ï¼ˆ`#define AppVersion`ï¼
  - `rust/crates/Windrop-core/src/platform_hooks.rs`ï¼ˆ`APP_VERSION`ï¼
  - `rust/crates/Windrop-cli/src/lib.rs`ï¼ˆ`cmd_selftest` éŒçš `APP_VERSION` æ­è¨€ï¼
  - `rust/crates/Windrop-desktop/tauri.conf.json`ï¼ˆ`version`ï¼
  - `rust/crates/Windrop-mcp/Cargo.toml` ä¸Ž `rust/Cargo.lock`ï¼ˆ`Windrop-mcp` çˆæœ¬ï¼
- çˆæœ¬ç±»åžç± CHANGELOG å°æ é¢˜æ¬å·éŒçšæå­å³å®šï¼š`Stable` åæ­£å¼çˆï¼`Alpha`ã€`Beta` åæµè¯çˆï¼Œåºç¨åæ´æ°ä¸æŽ¨é€ï¼å¶ä»å™æ³å `Preview` é¢è§ˆçˆï¼Œé¢è§ˆç¨æˆ·ä¼šæ¶åˆ°æ´æ°ã€å¸¦ `-alpha` è¿™ç±»åŽç¼€çšçˆæœ¬å·ï¼Œæ´æ°å™¨ä¸€å¾ä¸æŽ¨é€ã€
- åå¸ƒåŽåªä¿ç™æœ€æ° 5 ä¸ªéžç¨³å®šçˆ releaseï¼ç¨³å®šçˆåŒæ€æœ tag éƒ½ä¿ç™ã€


