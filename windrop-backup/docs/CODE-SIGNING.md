# Code signing policy / ä»£ç ç­¾åæ¿ç­

Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).

Windrop çšä»£ç ç­¾åç± [SignPath.io](https://about.signpath.io/) åè´¹æä¾ï¼Œè¯ä¹¦ç± [SignPath Foundation](https://signpath.org/) ç­¾åã€

## English

**Current status:** release installers are signed with SignPath's test certificate, which Windows does not trust yet, so SmartScreen may still warn. Releases switch to the SignPath Foundation certificate once it has been issued. Windows will then show **SignPath Foundation** as the publisher.

### What is signed

The installer `Windrop-<version>-setup.exe` distributed via [GitHub Releases](https://github.com/HEMA-SATYA-NIKHIL/Windrop/releases) and the official website [Windrop.windrop.dev](https://Windrop.windrop.dev/en/) â€ the only official download channels. It is built from this repository by [GitHub Actions](../.github/workflows/build.yml), which submits it to SignPath. SignPath holds the private key for the installer's certificate; it is never in the repository or on a maintainer's computer.

During installation, Windrop also creates a certificate on your own PC for its small register-proxy driver and then deletes the private key. That certificate is separate from this policy; see the [user guide](USAGE.md).

### Team roles

- **Committers:** [@HEMA-SATYA-NIKHIL](https://github.com/HEMA-SATYA-NIKHIL), [@Futaoj](https://github.com/Futaoj)
- **Reviewer:** [@HEMA-SATYA-NIKHIL](https://github.com/HEMA-SATYA-NIKHIL). Pull requests from anyone else are reviewed before they are merged.
- **Approver:** [@HEMA-SATYA-NIKHIL](https://github.com/HEMA-SATYA-NIKHIL). Signing requests for the release certificate are approved by hand, one release at a time.

### Privacy policy

This program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it. Every connection it can make, including the update check that is on by default and can be turned off, is listed in the [privacy policy](PRIVACY.md). Bundled third-party components are listed in the [credits](CREDITS.md).

### Report a problem

If an installer has an invalid signature or seems to have been tampered with, do not run it, and [open an issue](https://github.com/HEMA-SATYA-NIKHIL/Windrop/issues).

## ä¸­æ

**ç®åçŠ¶æ€ï¼š** åå¸ƒçˆå®è£åŒç¨çšæ˜¯ SignPath çšæµè¯è¯ä¹¦ï¼ŒWindows è¿˜ä¸ä¿¡ä»»å®ƒï¼Œæ€ä»¥ SmartScreen ä»å¯èƒ½æç¤ºã€æ­£å¼è¯ä¹¦ç­¾ååŽï¼Œåå¸ƒçˆä¼šæ¹ç¨ SignPath Foundation çšè¯ä¹¦ï¼Œå±Šæ¶ Windows æ˜¾ç¤ºçšåå¸ƒè€æ˜¯ **SignPath Foundation**ã€

### ç­¾åçšåå®¹

[GitHub Releases](https://github.com/HEMA-SATYA-NIKHIL/Windrop/releases) ä¸Žå®˜æ¹ä¸»é¡µ [Windrop.windrop.dev](https://Windrop.windrop.dev/) æä¾çšå®è£åŒ `Windrop-<çˆæœ¬>-setup.exe`ï¼Œè¿™ä¸¤å¤ä¸ºä»æœçšå®˜æ¹ä¸è½½æ¸ éã€å®è£åŒç± [GitHub Actions](../.github/workflows/build.yml) ä»Žæœ¬ä»åºæžå»ºï¼Œåæäº¤ç»™ SignPath ç­¾åã€å®è£åŒè¯ä¹¦çšç§é¥ç± SignPath ä¿ç®¡ï¼Œä¸åœ¨ä»åºéŒï¼Œä¹Ÿä¸åœ¨ç»´æŠ¤è€çšçµèä¸Šã€

å®è£æ¶ï¼ŒWindrop è¿˜ä¼šåœ¨ä½ èªå·±çšçµèä¸ŠçŸæˆä¸€ä¸ªè¯ä¹¦ï¼Œç¨æ¥ç»™å°å°çšå¯å­˜å™¨ä»£çé©±åŠ¨ç­¾åï¼Œç¶åŽåˆ é™¤ç§é¥ã€å®ƒåŒæœ¬æ¿ç­éŒçšè¯ä¹¦æ å³ï¼Œè¯¦è§[ä½¿ç¨æŒå](USAGE.zh-CN.md)ã€

### å¢é˜Ÿåˆå·¥

- **æäº¤è€ï¼š** [@HEMA-SATYA-NIKHIL](https://github.com/HEMA-SATYA-NIKHIL)ã€[@Futaoj](https://github.com/Futaoj)
- **å®¡æ ¸è€ï¼š** [@HEMA-SATYA-NIKHIL](https://github.com/HEMA-SATYA-NIKHIL)ã€å¶ä»äººçš Pull Request éƒ½è¦åˆå®¡æ ¸ååˆå¹¶ã€
- **ç­¾åæ¹åè€ï¼š** [@HEMA-SATYA-NIKHIL](https://github.com/HEMA-SATYA-NIKHIL)ã€ä½¿ç¨æ­£å¼è¯ä¹¦çšç­¾åè¯·æ±ï¼Œæ¯ä¸ªçˆæœ¬éƒ½ç±äººå·¥æ¹åã€

### éšç§æ¿ç­

é™¤éžç¨æˆ·ï¼ˆæˆå®è£ã€æä½œå®ƒçšäººï¼æ˜Žç¡®è¦æ±ï¼ŒWindrop ä¸ä¼šæŠŠä»»ä½ä¿¡æ¯åé€åˆ°å¶ä»èç½ç³»ç»Ÿã€å®ƒå¯èƒ½å»ºç«çšæ€æœè¿žæŽ¥éƒ½åˆåœ¨[éšç§è¯´æ˜Ž](PRIVACY.md)éŒï¼ŒåŒæ¬é»˜è®¤å¼€å¯ã€å¯ä»¥å³é­çšæ´æ°æ£€æŸ¥ã€æåŒçšç¬¬ä¸æ¹ç»ä»¶è§[è´è°¢ä¸Žä»£ç æ¥æº](CREDITS.zh-CN.md)ã€

### æŠ¥åŠé®é¢˜

å¦æžœå®è£åŒçšç­¾åæ æˆï¼Œæˆè€çœèµ·æ¥è¢«æ¹åŠ¨è¿ï¼Œè¯·ä¸è¦è¿è¡Œï¼Œå¹¶[æäº¤ issue](https://github.com/HEMA-SATYA-NIKHIL/Windrop/issues)ã€


