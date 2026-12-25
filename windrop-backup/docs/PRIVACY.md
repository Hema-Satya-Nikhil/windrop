# Privacy / éšç§è¯´æ˜Ž

**Windrop does not automatically upload diagnostics.** It does not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it. The connections it can make are listed below.

**Windrop ä¸ä¼šèªåŠ¨ä¸Šä¼ è¯Šæ­æ°æ®ã€** é™¤éžç¨æˆ·ï¼ˆæˆå®è£ã€æä½œå®ƒçšäººï¼æ˜Žç¡®è¦æ±ï¼Œå®ƒä¸ä¼šæŠŠä»»ä½ä¿¡æ¯åé€åˆ°å¶ä»èç½ç³»ç»Ÿã€å®ƒå¯èƒ½å»ºç«çšæ€æœè¿žæŽ¥å¨éƒ¨åˆåœ¨ä¸é¢ã€

## Bug åé¦ˆ / Bug reports
ä»åœ¨åé¦ˆçªå£ç¹å»ç¡®è®¤æäº¤æ¶ï¼Œæè¿°ã€é€å¡«èç³»é®ç®±ã€å¿ä¼ çšç»æžåŒè¯Šæ­ï¼ˆåŒæ¬è®¾å¤åŒé©±åŠ¨ã€ä¼ è¾äºä»¶ã€é™è¯¯åˆç±»ï¼åŒé€å®šçšæˆªå¾æä¼šé€šè¿ HTTPS åé€åˆ°å®˜ç½ Cloudflare æœåŠ¡ï¼ˆWindrop.windrop.devï¼å¼±ç½å¤ç¨ windrop.pages.devï¼ï¼Œä¾ GitHub ç™½ååç»´æŠ¤è€ä½¿ç¨ã€æäº¤åè¯·é¢è§ˆæ¥å¿å¹¶é®æŒ¡ææŸåå®¹ã€åé¦ˆç³»ç»Ÿä¸è°ƒç¨ AI æ¨¡åžã€D1 åé¦ˆæœæˆæœŸ 90 å¤©ï¼Œç§æœ R2 æˆªå¾ 30 å¤©ï¼è¿æœŸåŽåœæ­¢æä¾è®¿é®ï¼ŒæŒè¯·æ±æ¸çæ°æ®åºã€è¯·ç§ä¸ä¿å­˜æŸ¥è¯¢é¾æŽ¥ï¼ŒæŒæœäººå¯æŸ¥çŠ¶æ€åŒå¬å¼€åžå¤ã€ç®¡çè€å¯å¯¼åºå¯æœ¬ï¼Œå¯¼åºä¸åæœåŠ¡ç«¯è¿æœŸæŽ§åˆ¶ã€

Only explicit submission sends your text, optional email, required structured diagnostics (hardware, drivers, transfer events and error categories) and selected images over HTTPS to our Cloudflare service (Windrop.windrop.dev, secondary origin windrop.pages.dev) for allowlisted maintainers. Inspect logs and hide sensitive details first. The feedback service does not use AI. Reports expire in 90 days and private images in 30; expired records are inaccessible and database cleanup runs on requests. Keep the receipt private: its holder can see status and public replies. Maintainer exports are outside server retention controls.

## English

| What | When | Where it goes | What is sent |
|---|---|---|---|
| AirDrop | You turn on receiving, or send a file | Apple devices next to you, over Wi-Fi (AWDL) and Bluetooth | What AirDrop needs: your device name, and the files/links you choose to send |
| OPPO Share | Only when you turn it on in Settings | OPPO / OnePlus / realme phones on your own Wi-Fi network | Your device name, and the files you choose to send |
| Xiaomi Share | Only when you turn it on in Settings | Xiaomi / HyperOS devices on your own network (plus Xiaomi account authentication only if you choose QR account login for native Lyra sharing) | Your device name and files; account login communicates with Xiaomi auth endpoints only when you explicitly scan to sign in |
| Google Quick Share | Only when you turn it on in Settings | Android Quick Share devices on your own network (mDNS + LAN / BLE) | Your device name, pairing confirmation, and the files/links you choose to send |
| Huawei Share (experimental) | Only when you turn it on in Settings | Huawei / HarmonyOS devices on your own network (CoAP + LAN) | Your device name and the files you choose to send |
| LocalSend v2 | Only when you turn it on in Settings | Devices running LocalSend on your own network (UDP multicast 224.0.0.167 and HTTPS on port 53317) | Your device name, and the files/links you choose to send |
| On-demand Wi-Fi firmware (`v3.3+`) | During installation, only if the firmware for your detected Wi-Fi card is not already cached locally | Official release / firmware download mirrors verified against SHA-256 checksums | A normal HTTPS download of the firmware file for your card; no personal data |
| Update check | On by default; turn off in *About & Updates â Update settings* | GitHub (`api.github.com`, `github.com`), or configured update mirrors when GitHub is unreachable | A normal HTTPS request for the release list; installers are verified by GitHub SHA-256; no personal data |
| Module store | Only when you open *Settings â Store*, open *Settings â Plugins* with third-party modules installed (to check for updates), install/update a module, or add a source | GitHub (`raw.githubusercontent.com`, `github.com`, `api.github.com` for sources you add), or update mirrors when GitHub does not answer | Requests for the signed module catalog and packages you install; no personal data. **Submit to the store** only opens a GitHub page in your browser |
| Third-party modules | Only modules you install | What the module itself contacts. It runs in a Windows sandbox (AppContainer): no network unless its permissions grant local network or internet, and no files beyond its own folder, the save folder (if it receives files), folders you pick for it, and files you send with it. With permission it can also read clipboard text, use Bluetooth/Wi-Fi, and talk to local programs | Decided by the module; Windrop displays its permissions and ports before installing |
| Contacts Only with Apple ID & Apple ID Plus | Only when you sign in with your Apple ID (or enable the optional Apple ID Plus security-key module) | Apple (`gsa.apple.com` and related Apple sign-in services); Apple's iCloud for Windows component is downloaded once from `apple.com` | Your Apple ID credentials go to Apple only, just as in Apple's own apps. Credentials and certificates stay on this PC |
| Link previews | When you receive a web link (`.url` / `.webloc`) by AirDrop | The site in that link (for example YouTube or Bilibili / `b23.tv`) | A size-bounded HTTPS request for the page's title and thumbnail |
| Wi-Fi web sign-in | You click **Open sign-in page** in the Wi-Fi panel | Your browser opens `http://www.msftconnecttest.com/redirect` | An HTTP request from your browser that the network can redirect to its sign-in page |
| DNS check | Concurrent mode, only when DNS servers other than the router's are set on the Windrop adapter or were set before | Those DNS servers and the router's | A DNS lookup of `www.msftconnecttest.com`, the name Windows itself uses to test connectivity |
| Wi-Fi | Concurrent mode | The Wi-Fi network you choose | Normal network traffic |

The **diagnostic report** (*About & Updates â Generate diagnostic report* or Start menu â *Windrop - diagnostic report*) is generated locally on your PC and never uploaded by Windrop. It replaces SSIDs, MAC and IP addresses, and user/computer names with placeholders; you decide whether to share it.

Logs stay on your PC (`C:\ProgramData\Windrop`, `%LocalAppData%\Windrop`). Uninstalling removes Windrop and restores Windows' own Wi-Fi driver.

## ä¸­æ

| åå®¹ | ä»€ä¹ˆæ¶å€™ | åå¾€åªéŒ | åé€ä»€ä¹ˆ |
|---|---|---|---|
| AirDrop | ä½ æå¼€æŽ¥æ¶æˆåé€æä»¶æ¶ | èº«è¾¹çšè¹æžœè®¾å¤ï¼ˆWi-Fi AWDL åŒèç™ï¼ | AirDrop å¿éœ€çšä¿¡æ¯ï¼šè®¾å¤åï¼Œä»¥åŠä½ é€æ©åé€çšæä»¶æˆé¾æŽ¥ |
| OPPO äºä¼  | åªåœ¨ä½ åœ¨è®¾ç½®éŒæå¼€åŽ | åŒä¸€ Wi-Fi ä¸çš OPPO / ä¸€åŠ  / çœŸæˆææœº | è®¾å¤åï¼Œä»¥åŠä½ é€æ©åé€çšæä»¶ |
| å°ç±³äºä¼  | åªåœ¨ä½ åœ¨è®¾ç½®éŒæå¼€åŽ | åŒä¸€å±€åŸŸç½åçšå°ç±³ / æ¾Žæ¹ƒ OS è®¾å¤ï¼ˆä»å½ä½ ä¸»åŠ¨æ«ç ç™»å½å°ç±³è´¦å·å¯ç¨åŽŸçŸ Lyra äºä¼ æ¶è®¿é®å°ç±³è®¤è¯æŽ¥å£ï¼ | è®¾å¤åä¸Žæä»¶ï¼è´¦å·ç™»å½ä»åœ¨ä½ ä¸»åŠ¨æ«ç æŽˆæƒæ¶ä¸Žå°ç±³è®¤è¯æœåŠ¡ç«¯é€šä¿¡ |
| Google Quick Share | åªåœ¨ä½ åœ¨è®¾ç½®éŒæå¼€åŽ | åŒä¸€å±€åŸŸç½åæ¯æŒ Quick Share çšå®åè®¾å¤ï¼ˆmDNS + å±€åŸŸç½ / BLEï¼ | è®¾å¤åã€éå¯¹ç¡®è®¤ä¿¡æ¯åŠä½ é€æ©åé€çšæä»¶æˆé¾æŽ¥ |
| åŽä¸ºåˆäº«ï¼ˆå®žéªŒæ€§ï¼ | åªåœ¨ä½ åœ¨è®¾ç½®éŒæå¼€åŽ | åŒä¸€å±€åŸŸç½åçšåŽä¸º / é¸¿è™è®¾å¤ï¼ˆCoAP + å±€åŸŸç½ï¼ | è®¾å¤åä¸Žä½ é€æ©åé€çšæä»¶ |
| LocalSend v2 | åªåœ¨ä½ åœ¨è®¾ç½®éŒæå¼€åŽ | åŒä¸€ç½ç»œéŒè¿è¡Œ LocalSend çšè®¾å¤ï¼ˆUDP ç»æ­ 224.0.0.167ã€HTTPS 53317 ç«¯å£ï¼ | è®¾å¤åï¼Œä»¥åŠä½ é€æ©åé€çšæä»¶æˆé¾æŽ¥ |
| æŒéœ€ä¸è½½ Wi-Fi åºä»¶ï¼ˆ`v3.3+`ï¼ | ä»åœ¨å®è£é˜¶æ®µä¸æœ¬æœºæœªç¼å­˜å½åç½å¡åºä»¶æ¶ | å®˜æ¹åå¸ƒæº / éœåƒï¼ˆä¸è½½åŽåš SHA-256 æ ¡éªŒï¼ | æ™®é€š HTTPS åºä»¶ä¸è½½è¯·æ±ï¼Œä¸å«ä¸ªäººä¿¡æ¯ |
| æ£€æŸ¥æ´æ° | é»˜è®¤å¼€å¯ï¼Œå¯åœ¨ *å³äºŽä¸Žæ´æ° â æ´æ°è®¾ç½®* å³é­ | GitHubï¼ˆ`api.github.com`ã€`github.com`ï¼ï¼Œä¸å¯è¾¾æ¶åžé€€éœåƒ | æ™®é€š HTTPS çˆæœ¬åˆè¡¨è¯·æ±ï¼Œå®è£åŒæ ¡éªŒ GitHub SHA-256ï¼Œä¸å«ä¸ªäººä¿¡æ¯ |
| æ¨¡åååº | åªåœ¨ä½ æå¼€ *è®¾ç½® â ååº*ã€è£æœç¬¬ä¸æ¹æ¨¡åæ¶æå¼€ *è®¾ç½® â æä»¶*ï¼ˆæ£€æŸ¥æ´æ°ï¼ã€å®è£æˆæ´æ°æ¨¡åã€æ·»åŠ æ¥æºæ¶ | GitHubï¼ˆ`raw.githubusercontent.com`ã€`github.com`ï¼Œèªå®šä¹æ¥æºè¿˜ä¼šè®¿é® `api.github.com`ï¼ï¼Œä¸å¯è¾¾æ¶èµ°æ´æ°éœåƒ | è¯»åç­¾åæ¨¡åç®å½åŒä¸è½½ä½ å®è£çšæ¨¡åï¼Œä¸å«ä¸ªäººä¿¡æ¯ã€ã€Œä¸Šä¼ åˆ°ååºã€åªæ˜¯åœ¨æµè§ˆå™¨æå¼€ GitHub é¡µé¢ |
| ç¬¬ä¸æ¹æ¨¡å | åªæœä½ å®è£çšæ¨¡å | æ¨¡åèªå·±è¿žæŽ¥çšåœ°å€ã€è¿è¡Œåœ¨ Windows æ²™çï¼ˆAppContainerï¼ä¸­ï¼šæœªæŽˆæƒå°±ä¸èƒ½èç½ï¼Œåªèƒ½è®¿é®èªèº«ç®å½ã€ä¿å­˜ç®å½ï¼ˆæ¶æä»¶æ¶ï¼ã€ä½ é€æ©çšæä»¶å¤¹åŒå¾åé€æä»¶ã€ç»ä½ åè®¸å¯è¯»ååªè´´æ¿æå­ã€ä½¿ç¨èç™ / Wi-Fi æˆè¿žæŽ¥æœ¬æœºç¨åº | ç±æ¨¡åå³å®šï¼å®è£å Windrop ä¼šæ¸æ™°åˆåºå¶æƒé™ä¸Žç«¯å£ |
| ä»é™èç³»äºº / Apple ID ä¸Ž Apple ID Plus | åªåœ¨ä½ ç™»å½ Apple ID æˆæ˜¾å¼å¯ç¨å¯é€çš Apple ID Plus å®å¨å¯é¥æ¨¡åæ¶ | Appleï¼ˆ`gsa.apple.com` ç­ Apple ç™»å½æœåŠ¡ï¼ï¼é¦æ¬¡æ åç™»å½ä¼šä»Ž `apple.com` ä¸è½½ä¸€æ¬¡ Apple å®˜æ¹ iCloud for Windows ç»ä»¶ | è´¦å·å­æ®åªåç»™ Appleï¼Œä¸Ž Apple èªå®¶åºç¨ä¸€è´ï¼å­æ®ä¸Žè¯ä¹¦ä»ä¿å­˜åœ¨æœ¬æœº |
| é¾æŽ¥é¢è§ˆ | é€šè¿ AirDrop æ¶åˆ°ç½é¡µé¾æŽ¥ï¼ˆ`.url` / `.webloc`ï¼æ¶ | è¯¥é¾æŽ¥æ€åœ¨ç½ç«™ï¼ˆä¾å¦ YouTubeã€åå©åå© / `b23.tv`ï¼ | åå¤§å°ä¸Šé™çº¦æŸçš HTTPS è¯·æ±ï¼Œä»èŽ·åé¡µé¢æ é¢˜åŒå°é¢ç¼©ç¥å¾ |
| Wi-Fi ç½é¡µç™»å½ | ä½ åœ¨ Wi-Fi é¢æ¿ç¹å» **æå¼€ç™»å½é¡µ** æ¶ | æµè§ˆå™¨æå¼€ `http://www.msftconnecttest.com/redirect` | æµè§ˆå™¨ååº HTTP è¯·æ±ï¼Œæ€åœ¨ç½ç»œå¯å°å¶éå®šåè³è®¤è¯ç™»å½é¡µ |
| DNS æ£€æŸ¥ | å¹¶åæ¨¡å¼ä¸ï¼Œåªåœ¨ Windrop ç½å¡è®¾ç½®äºï¼ˆæˆä¹åè®¾ç½®è¿ï¼è·¯ç±å™¨ä»¥å¤çš DNS æ¶ | è¿™äº DNS æœåŠ¡å™¨åŒè·¯ç±å™¨ç»™çš DNS | æŸ¥è¯¢ `www.msftconnecttest.com`ï¼ˆWindows èªèº«ç¨äºŽèç½æ£€æµçšåŸŸåï¼ |
| Wi-Fi | å¹¶åæ¨¡å¼ | ä½ é€æ©è¿žæŽ¥çš Wi-Fi ç½ç»œ | æ­£å¸¸çšä¸Šç½æµé |

**è¯Šæ­æŠ¥åŠ**ï¼ˆ*å³äºŽä¸Žæ´æ° â çŸæˆè¯Šæ­æŠ¥åŠ* æˆ å¼€å§èœå â *Windrop - diagnostic report*ï¼åœ¨æœ¬æœºçŸæˆï¼ŒWindrop ä¸ä¼šèªåŠ¨ä¸Šä¼ ã€SSIDã€MACã€IP åœ°å€åŒç¨æˆ·åã€è®¡ç®æœºåéƒ½ä¼šæ¿æ¢æˆå ä½ç¬¦ï¼Œæ˜¯å¦åˆäº«å®Œå¨ç±ä½ å³å®šã€

æ¥å¿åªä¿å­˜åœ¨æœ¬æœºï¼ˆ`C:\ProgramData\Windrop`ã€`%LocalAppData%\Windrop`ï¼ã€å¸è½½ä¼šç§»é™¤ Windrop å¹¶æ¢å¤ Windows èªå¸¦çš Wi-Fi é©±åŠ¨ã€



