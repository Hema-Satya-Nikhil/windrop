## What and why / æ¹äºä»€ä¹ˆã€ä¸ºä»€ä¹ˆ

<!-- The problem (issue link if any), the root cause, the change. / é®é¢˜ï¼ˆæœ issue è¯·é™é¾æŽ¥ï¼ã€æ ¹å ã€æ¹åŠ¨ã€ -->

## Tests / æµè¯

<!-- What you ran and on which hardware. Say what you could not verify. / è·äºä»€ä¹ˆã€åœ¨ä»€ä¹ˆç¡¬ä»¶ä¸Šï¼æ²¡èƒ½éªŒè¯çšéƒ¨åˆè¯·å™æ˜Žã€ -->

---

### Adding or changing a Wi-Fi card? / é€éæˆä¿®æ¹ç½å¡ï¼Ÿ

Follow [`.agents/skills/add-wifi-card/SKILL.md`](https://github.com/HEMA-SATYA-NIKHIL/Windrop/blob/main/.agents/skills/add-wifi-card/SKILL.md) (also a guide for people) and [docs/ADDING-A-CARD.md](https://github.com/HEMA-SATYA-NIKHIL/Windrop/blob/main/docs/ADDING-A-CARD.md). Reports without code belong in a new card issue. For a PR, mark pending items and attach a handoff:

æŒ [`.agents/skills/add-wifi-card/SKILL.md`](https://github.com/HEMA-SATYA-NIKHIL/Windrop/blob/main/.agents/skills/add-wifi-card/SKILL.md)ï¼ˆäººä¹Ÿèƒ½ç´æŽ¥è¯»ï¼åŒ [docs/ADDING-A-CARD.md](https://github.com/HEMA-SATYA-NIKHIL/Windrop/blob/main/docs/ADDING-A-CARD.md) æ¥åšã€åªç³è¯·é€éè¯·ç¨æ°ç½å¡ Issueï¼Œæœªå®Œæˆé¡¹è¯·æ³¨æ˜Žå¾æµï¼Œå¯åˆæèç¨¿ PRï¼š

- [ ] The card: PCI / USB ID (`VEN_xxxx&DEV_yyyy`, subsystem), family, firmware file and where it comes from (pinned commit + SHA-256) / ç½å¡ PCI / USB IDã€å®¶æã€åºä»¶æä»¶åŠæ¥æºï¼ˆéå®šæäº¤ + SHA-256ï¼
- [ ] A diagnostic report **and** the full log from a real run (Start menu â *Windrop - diagnostic report*): bring-up all `ok`, AWDL frames heard / çœŸæœºè¿è¡Œçšè¯Šæ­æŠ¥åŠ**åŒ**å®Œæ´æ¥å¿ï¼šå¯åŠ¨åæ­¥ `ok`ã€æ¶åˆ° AWDL å¸§
- [ ] AirDrop both ways (PC â iPhone/Mac and back), with speeds; Concurrent mode tested if the PR claims it / åŒå AirDrop å¹¶å™æ˜Žé€Ÿåº¦ï¼å£°ç§°æ¯æŒã€ŒåŒæ¶è¿ž Wi-Fiã€çšéœ€å®žæµ
- [ ] Cards that already work behave exactly as before: new paths are gated on the new family / å·²æ¯æŒçšç½å¡è¡Œä¸ºä¸å˜ï¼šæ°ä»£ç åªåœ¨æ°ç½å¡ä¸ŠçŸæˆ
- [ ] Shared iwxradio code is C++17 and warning-free under MSVC `/W4 /WX` (the kernel compile in CI) / å±ç¨ iwxradio ä»£ç ç¬¦åˆ C++17ï¼ŒMSVC `/W4 /WX` ä¸æ è­¦åŠ
- [ ] `installer/install.ps1` and `installer/report.ps1` tables byte-identical and ASCII-only; self-tests updated / ä¸¤ä¸ªèšæœ¬çšè¡¨é€å­èŠä¸€è´ã€çº¯ ASCIIï¼Œèªæ£€å·²æ´æ°
- [ ] `docs/cards.json`, `python scripts/card_docs.py --write`, `docs/COMPATIBILITY*.md`, release notes when applicable / README ç½å¡è¡¨ã€å¼å®¹æ€§ææ¡£ã€CHANGELOG
- [ ] `./dev.ps1 test`, Rust/C# launch parity, applicable build / verify / report-test checks Â· ç¦»çº¿èªæ£€ä¸Žé€ç¨çš CIã€PR ä¸çŸæˆå®è£åŒã€


