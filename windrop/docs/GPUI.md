# GPUI dependencies and linking exception / GPUI ä¾èµä¸Žé¾æŽ¥ä¾å¤

The Windows desktop client [`Windrop-gpui`](https://github.com/HEMA-SATYA-NIKHIL/Windrop/blob/main/rust/crates/Windrop-gpui/Cargo.toml) (installed as `Windrop.exe`) uses [GPUI 0.2.2](https://docs.rs/crate/gpui/0.2.2) with `default-features = false`. The client remains [GPL-2.0-only](https://github.com/HEMA-SATYA-NIKHIL/Windrop/blob/main/LICENSE). GPUI is [Apache-2.0](GPUI-LICENSE-APACHE.txt), copyright 2022â€2025 Zed Industries, Inc.

Windows æ¡Œé¢ç«¯ç´æŽ¥ä¾èµ GPUI 0.2.2ï¼Œå³é­äºé»˜è®¤åŠŸèƒ½ã€ä¸è¡¨æŒ [Cargo.lock](https://github.com/HEMA-SATYA-NIKHIL/Windrop/blob/main/rust/Cargo.lock) éå®šçšåŒååŒçˆæœ¬åŽ»éã€[å®Œæ´æ¸å](GPUI-dependencies.csv) ä¿ç™ä¸Šæ¸¸è®¸å¯è¯åŽŸæå£°æ˜Žï¼Œä¸æ¹å˜ Windrop çšè®¸å¯ã€

| Relative to `gpui` / ä¸Ž GPUI çšå³ç³» | Normal / æ™®é€š | Proc-macro path / è¿ç¨å®è·¯å¾ | Build path / æžå»ºè·¯å¾ | Total / åˆè®¡ |
| --- | ---: | ---: | ---: | ---: |
| GPUI itself / æœ¬ä½ | 1 | 0 | 0 | 1 |
| Direct / ç´æŽ¥ä¾èµ | 45 | 3 | 1 | 49 |
| Transitive / ä¼ é€ä¾èµ | 309 | 44 | 20 | 373 |

## GPUI family / GPUI ç³»åˆ

All eleven crates below are version **0.2.2**, licensed under **Apache-2.0**. / ä»¥ä¸ 11 ä¸ªåŒåä¸º 0.2.2 çˆï¼Œéç¨ Apache-2.0ã€

| Path / è·¯å¾ | Packages / åŒå |
| --- | --- |
| UI framework / æ¡æž¶ | `gpui` |
| Direct libraries / ç´æŽ¥ä¾èµåº | `gpui_collections`, `gpui_http_client`, `gpui_refineable`, `gpui_semantic_version`, `gpui_sum_tree`, `gpui_util` |
| Direct procedural macros / ç´æŽ¥ä¾èµçšè¿ç¨å® | `gpui-macros`, `gpui_util_macros` |
| Transitive via macros / ç»è¿ç¨å®å¼å¥ | `gpui_derive_refineable`, `gpui_perf` |

Other Apache-2.0-only packages / å¶ä»ä»å£°æ˜Ž Apache-2.0 çšåŒï¼š`stacksafe 0.1.4`, `stacksafe-macro 0.1.4`, `sync_wrapper 1.0.3`. See the [inventory](GPUI-dependencies.csv) for compound terms such as `ring 0.17.14` (`Apache-2.0 AND ISC`).

## GPLv2 linking exception

As a special exception to the GNU General Public License version 2, the copyright holders of the GPL-2.0-only Windrop code incorporated into the `Windrop-gpui` desktop client, including the portions of Windrop workspace libraries used by that client, give you permission to:

- build and link that client, statically or dynamically, with GPUI 0.2.2 and the Apache-2.0-licensed portions of the dependencies identified by name and version in the [accompanying inventory](GPUI-dependencies.csv); and
- copy and distribute the resulting combination in source or object form with those Apache-2.0 portions remaining under their own terms.

In all other respects, you must comply with GPLv2 for the covered Windrop code, including its corresponding source obligations, and with all applicable third-party licenses and notices. This exception does not relicense third-party code or extend to unrelated dependencies, drivers, radio backends or separate programs. If you modify the covered code, you may extend this exception to your changes, but are not required to do so.

**ä¸­æè¯´æ˜Žï¼š** æƒåˆ©äººåè®¸æ¡Œé¢ç«¯åŠç¼å¥å¶ä¸­çš Windrop èªç ä»£ç ä¸Ž GPUI 0.2.2 åŠæ¸åæ€åˆçˆæœ¬ä¾èµä¸­æŒ Apache-2.0 æŽˆæƒçšéƒ¨åˆé™æ€æˆåŠ¨æ€é¾æŽ¥ï¼Œå¹¶åè®¸ä»¥æºç æˆç®æ ä»£ç å½¢å¼åˆåç»åˆæˆæžœã€è¿™äº Apache-2.0 éƒ¨åˆä¿ç™åŽŸè®¸å¯ã€å¶ä½™ GPLv2 ä¹åŠ¡ï¼ˆåŒæ¬æä¾å¯¹åºæºç ï¼åŠç¬¬ä¸æ¹è®¸å¯ä¸Žå£°æ˜Žè¦æ±ä¸å˜ã€ä¾å¤ä¸é€ç¨äºŽæ å³ä¾èµã€é©±åŠ¨ã€æ çº¿åŽç«¯æˆç¬ç«ç¨åºã€ä¿®æ¹è€å¯èªè¡Œå³å®šæ˜¯å¦å°ä¾å¤å»¶ä¼¸è³èªå·±çšæ¹åŠ¨ã€

## Installed files / å®è£æä»¶

The Rust installer places this notice, [GPUI-LICENSE-APACHE.txt](GPUI-LICENSE-APACHE.txt), [GPUI-dependencies.csv](GPUI-dependencies.csv) and `Windrop-GPL-2.0.txt` together in `licenses\`. ZIP support is separate from GPUI: `zip 2.6.1` uses `flate2` for DEFLATE without enabling `zopfli`.

Rust çˆå®è£ç®å½çš `licenses\` ä¸å¯ç¦»çº¿æŸ¥é˜æœ¬è¯´æ˜Žã€GPUI ä¸Šæ¸¸è®¸å¯ã€ä¾èµæ¸ååŒ GPLv2 æ­£æã€ZIP åŠŸèƒ½ä¸å±žäºŽ GPUI å­æ ï¼Œä½¿ç¨ `flate2` è¯»å™ DEFLATEï¼Œä¸å¯ç¨ `zopfli`ï¼Œæ éœ€æ©å¤§é¾æŽ¥ä¾å¤ã€

## Inventory scope / æ¸åèŒƒå´

The [423 rows](GPUI-dependencies.csv) cover only the `Windrop-gpui â gpui` subtree of the [Windows CI desktop build](https://github.com/HEMA-SATYA-NIKHIL/Windrop/blob/main/.github/workflows/build.yml), not all of `Windrop.exe`. A build dependency is not necessarily part of the distributed binary.

æ¸åä»ç»Ÿè®¡ Windows CI èåˆæžå»ºä¸­ä»¥ `gpui` ä¸ºæ ¹çšå­æ ï¼Œä¸å«å¼€åä¾èµã€è¥åŒä¸€åŒæœå¤šæ¡è·¯å¾ï¼Œä¼˜åˆå½å¥æ™®é€šä¾èµï¼Œå¶æ¬¡ä¸ºè¿ç¨å®è·¯å¾ï¼Œæœ€åŽä¸ºæžå»ºè·¯å¾ã€ä»æžå»º `Windrop-gpui` æ¶ä¼šå°ä¸¤é¡¹ï¼š`rand 0.8.8`ã€`rand_chacha 0.3.1`ã€æ¸åä¸æ˜¯å®è£åŒæ€å«ä»£ç çšé´å®šç»æžœï¼Œä¹Ÿä¸èƒ½æ¿ä»£åˆåæ¶é¡»é™å¸¦çšè®¸å¯ææœ¬åŒå£°æ˜Žã€

From the repository root, select the `1gpui` subtree under `0Windrop-gpui` in this output. Repeat with `--edges normal` and `--edges normal,no-proc-macro` to distinguish build and macro paths. Review the inventory and exception when updating the lockfile.

```sh
cargo tree --locked --manifest-path rust/Cargo.toml --target x86_64-pc-windows-msvc -p Windrop-desktop -p Windrop-gpui -p Windrop-mta -p Windrop-localsend -p Windrop-quickshare -p Windrop-xiaomi --edges normal,build --no-dedupe --prefix depth --format '{p}|{l}'
```


