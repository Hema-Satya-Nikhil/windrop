# æ¨¡ååˆ¶ä½œæŒå / Module guide

[ä¸­æ](#ä¸­æ) Â· [English](#english) Â· å®Œæ´è§èŒƒ / full reference: [PLUGINS.md](PLUGINS.md)

---

## ä¸­æ

Windrop çšæ ¸å¿ƒæ˜¯ AirDropã€å¶ä½™åŠŸèƒ½éƒ½æ˜¯**æ¨¡å**ï¼šWindrop èªå¸¦çšï¼ˆQuick Shareã€åŽä¸ºäºä¼ ã€LocalSendâ€¦ï¼åŒåˆ«äººå™çšï¼Œç¨çšæ˜¯**åŒä¸€ä¸ª `plugin.json` æ ¼å¼**ã€è¿™ä»½æŒåå¸¦ä½ ä»Žç¤ºä¾å¼€å§ï¼Œå™ä¸€ä¸ªç¬¬ä¸æ¹æ¨¡åï¼Œåœ¨æœ¬æœºè°ƒè¯ï¼Œç¶åŽä¸Šæž¶åˆ°ååºã€

### 1. æ¨¡åæ˜¯ä»€ä¹ˆ

- ä¸€ä¸ªæä»¶å¤¹ï¼Œæ ¹ç®å½æœ `plugin.json`ï¼ˆæ¸åï¼åŒä¸€ä¸ªå¥å£ç¨åºï¼ˆ`.exe`ï¼ã€
- æåŒåŽæ˜¯ä¸€ä¸ª `.nekoplugin` æä»¶ï¼ˆå¶å®žå°±æ˜¯ zipï¼ã€
- Windrop å¯åŠ¨å®ƒï¼Œç¨**ä¸€è¡Œä¸€ä¸ª JSON** çšæ¹å¼åŒå®ƒè¯´è¯ï¼ˆstdin åå½ä»¤ã€stdout æ¶äºä»¶ï¼ã€
- å®ƒèƒ½åšä»€ä¹ˆï¼Œç±æ¸åéŒçš `permissions` å³å®šï¼ŒWindrop ä¼šå¼ºåˆ¶æ§è¡Œï¼šæ²¡å£°æ˜Žçšäºä»¶ä¼šè¢«ä¸¢æŽï¼Œæ²¡å£°æ˜Žçšè°ƒç¨ä¼šè¢«æç»ã€

### 2. ä»Žç¤ºä¾å¼€å§

åœ¨ä»åºæ ¹ç®å½ç¼è¯ Rust ç¤ºä¾ï¼ˆä¸æä¾èšæœ¬è§£éŠå™¨ï¼ï¼š

```powershell
cargo build --locked --manifest-path rust/Cargo.toml -p Windrop-transfer --example folder-drop
Copy-Item rust/target/debug/examples/folder-drop.exe docs/plugins/folder-drop/ -Force
```

å¤åˆ¶ [`docs/plugins/folder-drop`](plugins/folder-drop) åˆ°ä¸€ä¸ªæ°æä»¶å¤¹ã€è¿™ä¸ªç¤ºä¾ä¸éœ€è¦ç½ç»œï¼š

- åé€ï¼šæŠŠæä»¶å¤åˆ¶åˆ°ã€Œåä»¶ç®±ã€æä»¶å¤¹ï¼
- æŽ¥æ¶ï¼šæ¾è¿ã€Œæ¶ä»¶ç®±ã€çšæä»¶ä¼šä½œä¸ºæŽ¥æ¶è¯·æ±åºçŽ°ï¼
- æ¼ç¤ºäº settings æ®µï¼ˆä¸€ä¸ªå¼€å³ã€ä¸€ä¸ªæä»¶å¤¹é€æ©ï¼åŒ `notify` è°ƒç¨ã€

æ¹ `plugin.json` éŒçš `id`ï¼ˆä¾å¦ `com.yourname.myshare`ï¼Œ`org.Windrop.` å¼€å¤´çšç™ç»™å®˜æ¹ï¼ã€`name`ã€`description`ã€`publisher`ã€

### 3. å™æ¸å

```json
{
  "api": 2,
  "id": "com.yourname.myshare",
  "name": { "en": "My Share", "zh": "æˆçšäºä¼ " },
  "description": { "en": "â€¦", "zh": "â€¦" },
  "version": "1.0.0",
  "kind": "transport",
  "category": "protocol",
  "minWindrop": "2.7.4",
  "entry": { "type": "exe", "program": "folder-drop.exe" },
  "permissions": ["lan", "send-files", "receive-files", "notify"],
  "firewall": ["tcp:49152-49160"],
  "settings": [
    { "key": "port", "type": "number", "label": { "en": "Port", "zh": "ç«¯å£" }, "default": 49152, "min": 1024, "max": 65535 }
  ],
  "publisher": "Your name",
  "homepage": "https://github.com/yourname/myshare"
}
```

- `"api": 2` æˆ `"api": 3` å¿é¡»å™ï¼Œååºåªæ¶ api 2 / 3ï¼ˆ`api 3` éœ€ `"minWindrop": "3.0.0"` åŠä»¥ä¸Šï¼Œé¢å¤æ¯æŒ `"kind": "integration"`ã€`capabilities` ä¸Ž `service-state` / `send-urls` / `network-events`ï¼ã€
- `category` æ˜¯ `protocol` çšæ¨¡åä¼šåºçŽ°åœ¨ã€Œè®¾ç½® â äºä¼ ä¸Žä¸­ç»§ã€éŒï¼ŒåŒ Quick Shareã€LocalSend æ¾åœ¨ä¸€èµ·ï¼Œå¸¦å¼€å³åŒå®ƒèªå·±çšè®¾ç½®ï¼å¶ä»åˆç±»çšè®¾ç½®æ˜¾ç¤ºåœ¨ã€Œè®¾ç½® â æä»¶ã€éŒå®ƒçšæ¡ç®ä¸é¢ã€
- åªç³è¯·ä½ çœŸæ­£éœ€è¦çšæƒé™ï¼Œç¨æˆ·å®è£åä¼šçœåˆ°æ¯ä¸€é¡¹ï¼š

| æƒé™ | ä½œç¨ |
|---|---|
| `lan` | ä¸º `firewall` éŒçšç«¯å£å¼€æœ¬åœ°ç½ç»œçšå¥ç«™è§åˆ™ |
| `send-files` | æ˜¾ç¤ºè®¾å¤ã€æŽ¥æ¶ç¨æˆ·ååºçšæä»¶ |
| `receive-files` | è¯·æ±æŠŠæä»¶å­˜åˆ°çµèä¸Š |
| `notify` | æ˜¾ç¤ºé€šçŸ¥ï¼ˆæœ€å¤šæ¯ 3 ç§ä¸€æ¡ï¼ |
| `open-url` | æå¼€ http/https é¾æŽ¥ï¼ˆæ¯æ¬¡éƒ½ä¼šé®ç¨æˆ·ï¼ |
| `clipboard` | å¾€åªè´´æ¿å™æå­ï¼ˆWindrop ä¼šåŠè¯ç¨æˆ·ï¼ |
| `internet` | è®¿é®äºèç½ï¼ˆä¸ç³è¯·å°±åªæœæœ¬åœ°ç½ç»œï¼Œçšè³æ²¡æœç½ç»œï¼ |
| `bluetooth` | ä½¿ç¨èç™ï¼šæ«æåŒåé€ä½ŽåŠŸè€å¹¿æ­ã€GATT è¿žæŽ¥è¯»å™ã€åš GATT æœåŠ¡ç«¯ã€RFCOMMï¼ˆç»å¸èç™ï¼æ¶å |
| `wifi` | ç¨ Windows çš Wi-Fi æŽ¥å£ï¼ˆ`Windows.Devices.WiFi`ï¼æŸ¥çœåŒåˆæ¢ç½ç»œ |
| `local-apps` | é€šè¿ `127.0.0.1` è¿žæŽ¥è¿™å°çµèä¸Šçšå¶ä»ç¨åº |
| `clipboard-read` | è¯»ååªè´´æ¿éŒçšæå­ï¼ˆ`read_clipboard`ï¼ |
| `dialog` | å¼¹åºçªå£ï¼šæ˜¾ç¤ºæå­ã€æœ€å¤šä¸ä¸ªæŒé®ã€ä¸€ä¸ªè¾å¥æ¡ï¼ˆ`show_dialog`ï¼ |
| `ui-bar` | åœ¨ä¸»é¢æ¿é¡¶éƒ¨æ˜¾ç¤ºçŠ¶æ€ä¸Žå¿«æ·æä½œæ¡ï¼ˆ`set_bar`ï¼Œéœ€ `api: 3`ï¼ |
| `ui-menu` | åœ¨æ˜ç˜èœåï¼ˆæœ€å¤š 3 é¡¹ï¼åŒèªèº«è®¾å¤å³é®èœåï¼ˆæœ€å¤š 4 é¡¹ï¼ä¸­æ·»åŠ å¥å£ï¼ˆ`set_menu`ï¼Œéœ€ `api: 3`ï¼ |

ç¹å»æä½œæ¡æŒé®æˆèœåé¡¹æ¶ï¼ŒWindrop ä¼šå¾€ stdin å `{"do": "ui_action", "source": "bar"|"tray"|"peer", "id": "â€¦"}`ï¼ˆè®¾å¤èœåè¿˜å¸¦ `"peer"`ï¼ï¼Œæ¨¡åéšå³æ§è¡ŒåŠ¨ä½œæˆå¼¹ `show_dialog`ã€è¯¦è§ [PLUGINS.md](PLUGINS.md#interactive-bar-and-menus)ã€

`bluetooth`ã€`wifi`ã€`local-apps`ã€`clipboard-read` éœ€è¦ Windrop 2.8.0ï¼Œ`dialog` éœ€è¦ 2.8.6ï¼Œæ¸åéŒçš `minWindrop` è¦å™åˆ°å¯¹åºçˆæœ¬ã€é™¤äºæ¶åæä»¶ã€`lan` åŒ `local-apps`ï¼Œå¶ä½™æƒé™ç¨æˆ·è£å®ŒåŽéƒ½å¯ä»¥åœ¨ã€Œè®¾ç½® â æä»¶ã€éŒé€é¡¹å³æŽï¼Œæ€ä»¥è°ƒç¨è¢«æç»æ¶ï¼ˆ`permission: â€¦`ï¼æ¨¡åè¦èƒ½ç»§ç»­å·¥ä½œã€

**å¼¹çª**ï¼šçªå£ç± Windrop ç»˜åˆ¶ï¼Œé¡¶éƒ¨åºå®šæ˜¾ç¤ºæ¨¡ååã€ä¾å¦è¯·ç¨æˆ·è¾å¥éå¯¹ç ï¼š

```json
{"call": "show_dialog", "seq": 7, "title": "åŒ Pixel 9 éå¯¹ï¼Ÿ", "text": "è¾å¥ææœºä¸Šæ˜¾ç¤ºçšéå¯¹ç ã€", "buttons": ["åæ¶ˆ", "éå¯¹"], "input": {"label": "éå¯¹ç ", "maxLength": 6}}
```

ç¨æˆ·ç¹äºæŒé®æä¼šæ¶åˆ°åžå¤ï¼š`{"do": "reply", "seq": 7, "ok": true, "button": 1, "text": "482913"}`ï¼Œ`button` ä»Ž 0 æ°èµ·ã€ç¨æˆ·ç´æŽ¥å³æŽçªå£æ¶æ˜¯ `"ok": false, "error": "closed"`ï¼Œä¹åŽ 30 ç§åä¸èƒ½åå¼¹ã€åŒä¸€æ¶é´åªèƒ½å¼€ä¸€ä¸ªã€å¨éƒ¨è§åˆ™è§ [PLUGINS.md](PLUGINS.md#dialogs)ã€

**èç™**ï¼šæ²™çéŒä¸èƒ½ç´æŽ¥ç¨èç™ï¼Œç± Windrop ä»£ä¸ºæ§è¡Œï¼Œæ¨¡åä¸ç¨è£ä»»ä½èç™åºã€ä¾å¦æ«æã€è¿žæŽ¥ä¸€å°è®¾å¤ã€è¯»ä¸€ä¸ªç¹å¾å€¼ï¼ˆæ¯è¡Œä¸€ä¸ª JSONï¼Œå™åˆ° stdoutï¼ï¼š

```json
{"call": "ble_scan", "seq": 1, "on": true}
{"call": "gatt_connect", "seq": 2, "address": "0A:1B:2C:3D:4E:5F", "addressType": "random", "service": "fff0"}
{"call": "gatt_read", "seq": 3, "conn": 1, "handle": 12}
```

æ«æåˆ°çšè®¾å¤ä»Ž stdin é€æ¥ï¼š`{"do": "ble", "address": "â€¦", "addressType": "random", "rssi": -50, â€¦}`ã€è¿žæŽ¥æˆåŠŸçšåžå¤éŒæœ `conn` åŒåä¸ªç¹å¾çš `handle`ï¼Œè¯»åˆ°çšåå®¹åœ¨åžå¤çš `data` éŒï¼ˆåå­è¿åˆ¶ï¼ã€å¨éƒ¨è°ƒç¨åŒæ¶ˆæ¯è§ [PLUGINS.md](PLUGINS.md#bluetooth)ã€

**æ²™ç**ï¼šç¬¬ä¸æ¹æ¨¡åéƒ½è·åœ¨ Windows çš AppContainer æ²™çéŒã€å®ƒåªèƒ½å™èªå·±çš `--data` æä»¶å¤¹ã€ä¿å­˜ç®å½ï¼ˆç³è¯·äº `receive-files` æ¶ï¼åŒç¨æˆ·åœ¨å®ƒçšã€Œæä»¶å¤¹ã€è®¾ç½®éŒé€çšæä»¶å¤¹ï¼ç½ç»œæŒæƒé™ç»™ï¼šæ¶åæä»¶æˆ `lan` ç»™æœ¬åœ°ç½ç»œï¼Œ`internet` ç»™äºèç½ã€æ€ä»¥åˆ«åœ¨ä»£ç éŒåè®¾èƒ½è¯»å™ç¨æˆ·ç®å½ï¼Œæ°æ®éƒ½æ¾ `--data`ã€è¯¦è§ [PLUGINS.md](PLUGINS.md#the-sandbox)ã€

### 4. settingsï¼šè®©æ¨¡ååºçŽ°åœ¨è®¾ç½®éŒ

åœ¨æ¸åéŒå£°æ˜Žé€é¡¹ï¼ŒWindrop è´Ÿè´£ç»çŒé¢ã€ä¿å­˜å€¼ï¼Œæ¨¡åä¸ç¨èªå·±åšçŒé¢ã€æ¯æŒ `switch`ï¼ˆå¼€å³ï¼ã€`text`ï¼ˆææœ¬ï¼ã€`number`ï¼ˆæ°å­ï¼ã€`choice`ï¼ˆä¸æï¼ã€`folder`ï¼ˆæä»¶å¤¹ï¼ã€`secret`ï¼ˆå¯ç  / ä»¤çŒï¼ã€

æ¨¡åå¯åŠ¨åŽæ¶åˆ°çš**ç¬¬ä¸€è¡Œ**å°±æ˜¯è®¾ç½®ï¼š

```json
{"do": "config", "values": {"port": 49152}}
```

ç¨æˆ·æ¹äºè®¾ç½®ï¼ŒWindrop ä¼šéå¯æ¨¡åï¼Œæ€ä»¥åªéœ€è¦åœ¨å¯åŠ¨æ¶è¯»ä¸€æ¬¡ã€è®¾ç½®æŒæ¨¡ååˆæä»¶ä¿å­˜åœ¨ `%LocalAppData%\Windrop\module-settings\` ä¸ï¼`secret` ç±»åžæ˜¾ç¤ºä¸ºå¯ç æ¡ï¼Œç¨ Windows å½åç¨æˆ·åŠ å¯ï¼ˆDPAPIï¼ä¿å­˜ï¼Œæ¨¡ååœ¨ `config` éŒæ¿åˆ°çšæ˜¯æ˜Žæã€

### 5. åŒ Windrop é€šä¿¡

å¯åŠ¨åæ°ï¼š`--address`ï¼ˆæœ¬æœºå±€åŸŸç½ IPv4ï¼`--name`ï¼ˆè®¾å¤åï¼`--folder`ï¼ˆä¿å­˜ä½ç½®ï¼`--prefix`ï¼ˆå­ç½åç¼€ï¼`--data`ï¼ˆæ¨¡åèªå·±çšæ°æ®æä»¶å¤¹ï¼ã€

Windrop åç»™æ¨¡åï¼ˆstdinï¼ï¼š`config`ã€`look`ã€`send`ã€`answer`ã€`cancel`ã€`reply`ã€`quit`ã€
æ¨¡ååç»™ Windropï¼ˆstdoutï¼ï¼š

- äºä»¶ï¼š`peer` / `peer_gone` / `send`ï¼ˆè¦ `send-files`ï¼ï¼Œ`asked` / `incoming` / `stored` / `lost`ï¼ˆè¦ `receive-files`ï¼ï¼
- è°ƒç¨ï¼š`{"call": "notify", "seq": 1, "title": "â€¦", "text": "â€¦"}`ï¼ŒWindrop åž `{"do": "reply", "seq": 1, "ok": true}`ã€

ä¸¤ä¸ªå®¹æ˜å¼é™çšåœ°æ¹ï¼š

- **åŽå°ä¹Ÿè¦èƒ½è¢«åçŽ°**ï¼šæ¨¡åä¸€ç´åœ¨åŽå°è¿è¡Œï¼Œå³æŽæ€æœçªå£ä¹Ÿä¸€æ ·ã€`look` åªè¡¨ç¤ºè¦ä¸è¦æœç´¢**åˆ«çšè®¾å¤**ï¼ˆå³æŽé¢æ¿çº¦ 90 ç§åŽå˜æˆ `false`ï¼ã€è®©**è¿™å°çµè**è¢«åçŽ°çšéƒ¨åˆï¼ˆmDNSã€UDP å¹¿æ­ã€`ble_advertise`ã€çå¬ç«¯å£ï¼åœ¨æ¨¡åå¯åŠ¨æ¶å°±æå¼€ï¼Œä¸è¦è·Ÿç€ `look` å¼€å³ï¼Œå¦åˆ™åªæœå¼€ç€ä¸»çŒé¢æèƒ½è¢«æœåˆ°ã€
- **æŽ¥æ¶æä»¶çšå¼¹çª**ï¼šå `asked` äºä»¶ï¼ŒWindrop å°±ä¼šå¼¹åºå¸¦ã€ŒæŽ¥å / æç»ã€çšé€šçŸ¥ï¼Œç»æžœä»Ž `answer` ä¼ åžã€`notify` åŒ `show_dialog` å¼¹çšä¸æ˜¯å®ƒã€ç¬¬ä¸æ¹æ¨¡åæ²¡æœã€Œæ€»æ˜¯æŽ¥åã€ï¼Œå ä¸ºåé€æ¹çšåå­å¯ä»¥ååã€

æ¥å¿å™åˆ° stderrï¼Œä¼šè¿ Windrop çšæ¥å¿ï¼ˆengine.logï¼ï¼Œåé¢å¸¦æ¨¡å idã€æ¯ä¸ªå­æ®µçšå«ä¹è§ [PLUGINS.md](PLUGINS.md#the-bridge-protocol)ã€

### 6. åœ¨æœ¬æœºè°ƒè¯

1. æåŒï¼š

   ```powershell
   powershell -File scripts\pack-plugin.ps1 ä½ çšæ¨¡åæä»¶å¤¹ -Out build\plugins
   ```

2. å®è£ï¼šåŒå»çŸæˆçš `.nekoplugin`ï¼Œæˆã€Œè®¾ç½® â ååº â ä»Žæä»¶å®è£â€¦ã€ã€æœ¬åœ°å®è£**ä¸éœ€è¦å®¡æ ¸**ï¼Œæ ¼å¼æ­£ç¡®å°±èƒ½è£ï¼Œä¼šæ ã€Œæœªå®¡æ ¸ã€ã€
3. çœæ¥å¿ï¼š`%LocalAppData%\Windrop\engine.log`ï¼Œæœä½ çšæ¨¡å idã€è¢«æç»çšè°ƒç¨ä¼šåœ¨ `reply` éŒå¸¦åŽŸå ï¼ˆä¾å¦ `permission: notify`ï¼ã€é€šçŸ¥å¼¹ä¸åºæ¥æ¶æœ `notification:`ï¼ŒåŽé¢å™ç€åŽŸå ï¼`notify` çš `reply` ä¹Ÿä¼šå¸¦ `not shown: â€¦`ã€
4. æ¹äºä»£ç å°±éæ°æåŒã€åè£ä¸€æ¬¡ï¼ˆä¼šè¦çæ§çˆæœ¬ï¼ã€

### 7. ä¸Šæž¶åˆ°ååº

å®˜æ¹ååºæ˜¯ [`Windrop-store`](https://github.com/HEMA-SATYA-NIKHIL/Windrop-store) ä»åºï¼Œ**ç»´æŠ¤è€å®¡æ ¸é€šè¿æä¼šä¸Šæž¶**ï¼Œä¸Šæž¶çšæ¨¡åæ˜¾ç¤ºã€Œå·²å®¡æ ¸ã€ã€ä¸ç§æäº¤æ¹å¼ï¼š

1. **ç´æŽ¥æäº¤æºç **ï¼šåœ¨ `Windrop-store` éŒæ°å»º `plugins/<id>/` æ¾æ¨¡åæä»¶å¤¹ï¼Œæ PRã€
2. **æ˜ å°ä½ èªå·±çšä»åº**ï¼šæ¨¡åæ¾åœ¨ä½ èªå·±çšä»åºï¼ˆæ ¹ç®å½ `plugin.json`ï¼ŒRelease éŒæ¾ `.nekoplugin`ï¼ï¼Œåœ¨ `Windrop-store` éŒåŠ  `mappings/<id>.json`ï¼š

   ```json
   { "repo": "yourname/myshare", "tag": "v1.0.0", "asset": "com.yourname.myshare-1.0.0.nekoplugin", "sha256": "â€¦" }
   ```

   æ¯ä¸ªæ°çˆæœ¬åæä¸€æ¬¡ PRï¼Œæ€ä»¥æ¯ä¸ªçˆæœ¬éƒ½ç»è¿å®¡æ ¸ã€
3. **ä»Ž App ä¸Šä¼ **ï¼šã€Œè®¾ç½® â ååº â ä¸Šä¼ åˆ°ååºâ€¦ã€ï¼Œé€æ¨¡åçš `plugin.json` æˆ `.nekoplugin`ã€App ä¼šæ£€æŸ¥ã€æåŒï¼Œæå¼€ååºçšæäº¤é¡µé¢å¹¶å¡«å¥½ idã€çˆæœ¬åŒ SHA-256ï¼Œä½ æŠŠæä»¶æè¿åŽ»æäº¤ã€ååºçš CI ä¼šæŠŠå®ƒå˜æˆ PRã€

**ä¸»é¢˜**ä¹Ÿä¸Šæž¶åˆ°åŒä¸€ä¸ªååºï¼šåœ¨ `Windrop-store` éŒæ°å»º `themes/<id>/`ï¼Œæ¾ `<id>.nekotheme` åŒä¸€å¼  `preview.png`ï¼ˆä¸è¶è¿ 2 MBï¼ï¼Œæ PRï¼æäº¤ååˆç¨ `Windrop.exe --validate-theme` æ£€æŸ¥ã€è¯¦è§ [THEMES.md](THEMES.md#sharing-a-theme-in-the-store)ã€

### 8. ä¸ä¸Šæž¶ä¹Ÿèƒ½åˆäº«

ä½ çšæ¨¡åä»åºæœ¬èº«å°±èƒ½ç¨ï¼šåˆ«äººåœ¨ã€Œè®¾ç½® â ååº â æ¨¡åæ¥æºã€éŒå¡« `yourname/myshare` å°±èƒ½çœåˆ°å¹¶å®è£ï¼ˆæ˜¾ç¤ºã€Œæ¥æºï¼šyourname/myshare Â· æœªå®¡æ ¸ã€ï¼ã€ä»åºæ ¹ç®å½æ¾ `index.json` çšè¯ï¼Œä¸€ä¸ªä»åºå¯ä»¥æä¾å¤šä¸ªæ¨¡åï¼Œæ ¼å¼è§ [PLUGINS.md](PLUGINS.md#indexjson)ã€

### 9. ç»™ Windrop æ°å¢žèªå¸¦æ¨¡åï¼ˆç»´æŠ¤è€ï¼

1. åœ¨ [`app/client/modules`](../app/client/modules) æ°å»º `<åå­>/plugin.json`ï¼Œå™ `"builtin": true`ã€`"module"`ã€`"files"`ï¼ˆå®ƒç¬æœçšå®è£ç®å½é¡¶å±æä»¶ï¼ï¼åç§°åŒè¯´æ˜Žå¯ä»¥ç¨ `"@store.item.xxx"` å¼ç¨çŒé¢ææ¡ˆã€
2. åœ¨ `Modules.cs` åŠ å¸¸éå¹¶æ¾è¿ `Modules.All`ï¼Œåœ¨ `installer/install.ps1` çš `$NekoModules` åŠ åŒåæ¡ç®ã€
3. `Windrop.exe --plugin-selftest` ä¼šæ£€æŸ¥æ¯ä¸ªæ¨¡åéƒ½æœæ¸åã€æä»¶åˆè¡¨ä¸€è´ã€

---

## English

Windrop's core is AirDrop. Everything else is a **module**: Windrop's own (Quick Share, Huawei Share, LocalSendâ€¦) and other people's use **the same `plugin.json` format**. This guide takes you from the sample to a module of your own, debugged on your PC and listed in the store.

### 1. What a module is

- A folder with `plugin.json` (the manifest) and an entry program (an `.exe`) at its root.
- Packed, it is a `.nekoplugin` file (a zip).
- Windrop starts it and talks to it in **JSON lines** (commands on stdin, events on stdout).
- What it may do is set by `permissions` in the manifest, and Windrop enforces them: undeclared events are dropped, undeclared calls refused.

### 2. Start from the sample

Build the Rust example from the repository root:

```powershell
cargo build --locked --manifest-path rust/Cargo.toml -p Windrop-transfer --example folder-drop
Copy-Item rust/target/debug/examples/folder-drop.exe docs/plugins/folder-drop/ -Force
```

Copy [`docs/plugins/folder-drop`](plugins/folder-drop). It needs no network: sending copies files into an outbox folder, files put into an inbox folder arrive as requests, and it shows a settings section (a switch and a folder) and the `notify` call. Change `id` (for example `com.yourname.myshare`; `org.Windrop.` is reserved), `name`, `description` and `publisher`.

### 3. The manifest

See the example in the Chinese section above or in [PLUGINS.md](PLUGINS.md#pluginjson). `"api": 2` or `"api": 3` is required for the store (`api 3` needs `"minWindrop": "3.0.0"` or later and adds `"kind": "integration"`, `capabilities`, and `service-state` / `send-urls` / `network-events`). A `protocol` module shows in **Settings â Sharing & relay** beside Quick Share and LocalSend, with its switch and settings; other categories show their settings under their entry in **Settings â Plugins**. Ask only for the permissions you need; users see each one before installing: `lan` (firewall rules for your ports), `send-files`, `receive-files`, `notify`, `open-url` (the user agrees each time), `clipboard` (Windrop tells the user), `internet` (without it, the local network at most).

**More permissions (Windrop 2.8.0):** `bluetooth` (BLE scans and advertisements, GATT client and server, RFCOMM, all through Windrop, so a module needs no Bluetooth library; [calls](PLUGINS.md#bluetooth)), `wifi`, `local-apps` (programs on this PC over `127.0.0.1`) and `clipboard-read`. Set `"minWindrop": "2.8.0"`. From 2.8.6, `dialog` shows a window with your text, up to three buttons and a text box ([`show_dialog`](PLUGINS.md#dialogs)). Users can turn most permissions off later, so handle a refused call. Details: [PLUGINS.md](PLUGINS.md#permissions).

**Sandbox:** every third-party module runs in a Windows AppContainer. It may write only its `--data` folder, the save folder (with `receive-files`) and folders the user picked in its `folder` settings; the network follows its permissions (file transfer or `lan`: local network; `internet`: the internet). Keep your files in `--data`. Details: [PLUGINS.md](PLUGINS.md#the-sandbox).

### 4. Settings

Declare options and Windrop draws them and keeps the values: `switch`, `text`, `number`, `choice`, `folder`, `secret`. The **first line** your module reads is `{"do": "config", "values": {â€¦}}`. A change restarts the module, so read it once at start. Values are kept in one file per module under `%LocalAppData%\Windrop\module-settings\`; a `secret` shows as a password box and is stored encrypted for the Windows user (DPAPI), and the module gets it in plain text in `config`.

### 5. Talking to Windrop

Arguments: `--address`, `--name`, `--folder`, `--prefix`, `--data`. Commands: `config`, `look`, `send`, `answer`, `cancel`, `reply`, `quit`. Events: `peer`, `peer_gone`, `send` (need `send-files`); `asked`, `incoming`, `stored`, `lost` (need `receive-files`). Calls: `{"call": "notify", "seq": 1, "title": "â€¦", "text": "â€¦"}`, answered with `{"do": "reply", "seq": 1, "ok": true}`. Logs on stderr go to Windrop's engine.log. Details: [PLUGINS.md](PLUGINS.md#the-bridge-protocol).

Two things that are easy to get wrong:

- **Stay discoverable in the background**: the module keeps running with every window closed. `look` is only about finding *other* devices. Start your mDNS, broadcasts, `ble_advertise` and listening port when the module starts, and do not switch them with `look`.
- **The receive notification**: emit `asked` and Windrop shows Accept / Decline; the choice comes back as `answer`. `notify` and `show_dialog` are something else. Modules get no "Always accept", because a sender's name can be faked.

### 6. Debugging on your PC

Pack with `powershell -File scripts\pack-plugin.ps1 <folder> -Out build\plugins`, then double-click the `.nekoplugin` or use **Settings â Store â Install from fileâ€¦**. Local installs need **no review**: any valid module installs, marked "not reviewed". Read `%LocalAppData%\Windrop\engine.log`; a refused call's `reply` says why (for example `permission: notify`). Reinstalling replaces the old version.

### 7. Getting into the store

The official store is the [`Windrop-store`](https://github.com/HEMA-SATYA-NIKHIL/Windrop-store) repository; **nothing is listed until the maintainer reviews it**, and listed modules show "reviewed". Three ways in:

1. **Source**: a pull request adding `plugins/<id>/` with your module folder.
2. **Mapping**: keep the module in your own repository (`plugin.json` at its root, the `.nekoplugin` in a release) and send a pull request adding `mappings/<id>.json` with `repo`, `tag`, `asset` and `sha256`. Every new version is another pull request, so every version is reviewed.
3. **From the app**: **Settings â Store â Submit to the storeâ€¦** checks and packs your module, opens the store's submission form with id, version and SHA-256 filled in, and shows you the file to drop into it. The store's CI turns it into a pull request.

**Themes** go into the same store: a pull request adding `themes/<id>/` with `<id>.nekotheme` and a `preview.png` (at most 2 MB); check it with `Windrop.exe --validate-theme` first. See [THEMES.md](THEMES.md#sharing-a-theme-in-the-store).

### 8. Sharing without the store

Your module's repository works on its own: anyone can add `yourname/myshare` under **Settings â Store â Module sources** (shown as "from yourname/myshare Â· not reviewed"). With an `index.json` at its root, one repository can offer several modules ([format](PLUGINS.md#indexjson)).

### 9. A new built-in module (maintainers)

Add `app/client/modules/<name>/plugin.json` with `"builtin": true`, `"module"` and `"files"` (`"@store.item.xxx"` texts may name UI strings), add the name to `Modules.All` in `Modules.cs` and to `$NekoModules` in `installer/install.ps1`. `Windrop.exe --plugin-selftest` checks that every module has a manifest and that the file lists agree.


