# SPDX-License-Identifier: GPL-2.0-only
"""Regenerate the localized card tables. No network, no version changes."""
import argparse
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DATA = json.loads((ROOT/"docs/cards.json").read_text(encoding="utf8"))
BINDINGS = json.loads((ROOT/"sdk/radio/catalog.json").read_text(encoding="utf8"))["bindings"]
URL = "https://Windrop.windrop.dev/cards/"
GIT = "https://github.com/HEMA-SATYA-NIKHIL/Windrop"
LABELS = {
    "en": "Adapter status & evidence|Concurrent / On demand|On demand|Experimental|In progress|Not supported|All supported cards",
    "zh-CN": "ç½å¡ç­çº§ä¸Žå®žæµä¾æ®|åŒæ¶ / æŒéœ€|æŒéœ€|å®žéªŒæ€§|é€éä¸­|æšæœªé€é|å·²é€é",
    "zh-Hant": "ç¶²å¡ç­ç´šèˆå¯¦æ¸¬ä¾æš|åŒæ™ / æŒéœ€|æŒéœ€|å¯¦é©æ€§|é©éä¸­|æš«ä¸æ¯æ´|å·²æ¯æ´",
    "es": "Compatibilidad y pruebas|SimultÃ¡neo / Bajo demanda|Bajo demanda|Experimental|En desarrollo|Sin soporte|Compatibles",
    "fr": "CompatibilitÃ© et tests|SimultanÃ© / Ã€ la demande|Ã€ la demande|ExpÃ©rimental|En cours|Non pris en charge|Compatibles",
    "ja": "å¯¾å¿œçŠ¶æ³ã¨å®Ÿæ¸¬è¨˜éŒ²|åŒæ™ / ãªãƒ³ãƒãƒžãƒ³ãƒ|ãªãƒ³ãƒãƒžãƒ³ãƒ|å®Ÿé¨çš|å¯¾å¿œä¸­|æœªå¯¾å¿œ|å¯¾å¿œæ¸ˆã¿",
    "ko": "ì§€ì í˜í™© ë° íŒìŠ¤íŠ¸|ë™ìœ / ì˜¨ëë§¨ëœ|ì˜¨ëë§¨ëœ|ì¤í˜ì |ê°œë°œ ì¤|ë¯¸ì§€ì|ì§€ìë¨",
    "ru": "ÐŸÐ¾Ð´Ð´ÐµÑ€Ð¶ÐºÐ° Ð¸ ÑÐµÑÑÑ|ÐžÐ´Ð½Ð¾Ð²Ñ€ÐµÐ¼ÐµÐ½Ð½Ð¾ / ÐŸÐ¾ Ð·Ð°Ð¿Ñ€Ð¾ÑÑƒ|ÐŸÐ¾ Ð·Ð°Ð¿Ñ€Ð¾ÑÑƒ|Ð­ÐºÑÐ¿ÐµÑ€Ð¸Ð¼ÐµÐ½ÑÐ°Ð»ÑŒÐ½Ð¾|Ð Ñ€Ð°Ð±Ð¾ÑÐµ|ÐÐµ Ð¿Ð¾Ð´Ð´ÐµÑ€Ð¶Ð¸Ð²Ð°ÐµÑÑÑ|ÐŸÐ¾Ð´Ð´ÐµÑ€Ð¶Ð¸Ð²Ð°ÐµÑÑÑ",
    "uk": "ÐŸÑÐ´ÑÑ€Ð¸Ð¼ÐºÐ° ÑÐ° ÑÐµÑÑÐ¸|ÐžÐ´Ð½Ð¾ÑÐ°ÑÐ½Ð¾ / ÐÐ° Ð²Ð¸Ð¼Ð¾Ð³Ñƒ|ÐÐ° Ð²Ð¸Ð¼Ð¾Ð³Ñƒ|ÐÐºÑÐ¿ÐµÑ€Ð¸Ð¼ÐµÐ½ÑÐ°Ð»ÑŒÐ½Ð¾|Ð£ Ñ€Ð¾Ð±Ð¾ÑÑ|ÐÐµÐ· Ð¿ÑÐ´ÑÑ€Ð¸Ð¼ÐºÐ¸|ÐŸÑÐ´ÑÑ€Ð¸Ð¼ÑƒÑÑÑŒÑÑ",
}

def backend(c):
    if c["tier"] in ("progress","none"):
        return "â€"
    bus = "USB" if c["mode"] == "usb" else "PCI"
    return BINDINGS[bus+":"+c["ids"][0]]["backend"]

def matrix(lang, wiki=False):
    title, both, demand, exp, progress, no, yes = LABELS[lang].split("|")
    modes = dict(both=both, demand=demand, exp=both+" ðŸ§ª", five=both+" (5 GHz)",
                 usb=demand+" Â· USB", none="â€", lan="LAN")
    prefix = "docs/" if lang=="en" else "../"
    out = []
    for c in DATA["cards"]:
        tier=c["tier"]
        label={"progress":progress,"none":no}.get(tier,tier.title())
        if not wiki and tier not in ("progress","none"):
            label=f'<img src="{prefix}badges/tier-{tier}.png" alt="{label}" height="24">'
        name=c["name"]
        ids=" ".join(c["ids"])
        if c.get("board"):
            ids+=" Â· "+c["board"]
        refs=" ".join(f"[#{n}]({GIT}/issues/{n})" for n in c["refs"])
        if wiki:
            note=c["zh" if lang=="zh-CN" else "en"]
            if "speed" in c:
                note+=" TX / RX: "+" / ".join(str(x or "â€") for x in c["speed"])+" MB/s."
            out.append(f'| {c["vendor"]} {name} | {ids} | {modes[c["mode"]]} | {label} | {note} {refs} |')
        elif tier not in ("progress","none"):
            extra = c["zh"] if lang=="zh-CN" else c["en"] if lang=="en" else ""
            if "speed" in c:
                extra+=" TX / RX: "+" / ".join(str(x or "â€") for x in c["speed"])+" MB/s"
            notes = " ".join((extra,refs)).strip()
            if notes:
                label+="<br><sub>"+notes+"</sub>"
            out.append(f'| **{c["vendor"]}** | '+chr(96)+backend(c)+chr(96)+f' | {name}<br><sub>{ids}</sub> | {modes[c["mode"]]} | {label} |')
    if not wiki:
        out.extend(["",f"**[{title} â]({URL}?lang={lang})** Â· {yes} / {progress} / {no} Â· {DATA['asOf']}"])
        if lang in ("en","zh-CN"):
            summary = ("TX / RX ä¸ºç«žé€Ÿæ¦œ AirDrop åŒæ¶æ¨¡å¼åæ¹åæœ€é«˜ç´¯è®¡åé€Ÿï¼Œéžå³°å€¼ï¼â€ è¡¨ç¤ºæšæ è®°å½ã€åˆå¹¶åžå·ä¸æåˆã€"
                if lang=="zh-CN" else "TX / RX are top per-direction concurrent AirDrop race averages, not peaks. A dash means no result. Grouped models are not split.")
            out.extend(["",summary+f" [Race](https://Windrop.windrop.dev/race/) Â· [Card Lab]({prefix}CARD-LAB.md)"])
    return "\n".join(out)

def replace(s, start, end, data):
    left, right="<!-- cards:begin -->", "<!-- cards:end -->"
    if left in s:
        start, end = s.index(left), s.index(right)+len(right)
    return s[:start]+left+"\n"+data+"\n"+right+s[end:]

def render(path):
    s=path.read_text(encoding="utf8")
    if path.parent.name=="wiki":
        zh=path.name=="Supported-Cards.md"
        lang="zh-CN" if zh else "en"
        head=("åžå· | ç¡¬ä»¶ ID | æ¨¡å¼ | ç­çº§ / è¿åº¦ | å®žæµä¸Žå¾æµ" if zh else "Adapter | Hardware ID | Mode | Tier / status | Evidence & pending tests")
        intro=("å·²é€éæŒä¸»çº¿åç½®ã€é»çŸ³ï¼šå¹¶åç¨³å®šä¸åŒåå®žæµåè¾¾ 20 MB/sï¼ééï¼šç¨³å®šå¹¶ååŒå½è¿˜ï¼é»éï¼šç¨³å®šæŒéœ€åŒå½è¿˜ï¼ç™½é¶ï¼šå·²è·é€šåŒåä½æ ·æœ¬æˆèƒ½åŠæœé™ï¼ééœï¼šå·²åç½®å¾åŒåéªŒè¯ã€é€éä¸­ä¸ä»£è¡¨å½åçˆæœ¬å¯ç¨ã€"
               if zh else "Built-in: Diamond = stable concurrent with 20+ MB/s both ways; Platinum = stable concurrent and restore; Gold = stable on demand and restore; Silver = two-way but limited; Bronze = awaiting two-way tests. Work in progress is not shipped.")
        note=("TX / RXï¼šç«žé€Ÿæ¦œåŒæ¶æ¨¡å¼ AirDrop ç´¯è®¡åé€Ÿåæ¹åæœ€é«˜å€¼ï¼Œéžå³°å€¼ã€ä»åˆåºéƒ¨åˆæœªé€éåžå·ã€RTL8821CU ä»ç¨ MI_02ï¼Œéœ€ç¦ç¨åç½® MI_00 èç™å¹¶æ­éæ¯æŒ BLE å¤è®¾è§è²çšå¤ç½®èç™ã€"
              if zh else "TX / RX: best concurrent AirDrop race averages, not peaks. Unsupported examples are not exhaustive. RTL8821CU: use MI_02 only, disable internal MI_00 Bluetooth and use external BLE with the peripheral role.")
        block=f"[{LABELS[lang].split('|')[0]}]({URL}?lang={lang}) Â· {DATA['asOf']} Â· [Race](https://Windrop.windrop.dev/race/)\n\n{intro}\n\n{note}\n\n| {head} |\n|---|---|---|---|---|\n"+matrix(lang,True)
        if "<!-- cards:begin -->" in s:
            return replace(s,0,0,block)
        return replace(s,s.index("### Intel"),s.index("## è¡¨æ ¼éŒçšå ä¸ªå³é®è¯" if zh else "## What the table terms mean")-2,block)
    lang="en" if path.name=="README.md" else path.name.split(".")[1]
    if "<!-- cards:begin -->" in s:
        header=s.split("<!-- cards:begin -->\n")[1].splitlines()[:2]
        return replace(s,0,0,"\n".join(header)+"\n"+matrix(lang))
    first=re.search(r"(?m)^\| \*\*Intel\*\*.*?tier-diamond.*$",s).start()
    start=s.rfind("\n",0,s.rfind("\n",0,first-1))+1
    end=max(m.end() for m in re.finditer(r"(?m)^\|.*tier-unsupported.*$",s))
    return replace(s,start,end,s[start:first]+matrix(lang))

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument("--write",action="store_true")
    args=parser.parse_args()
    represented=set()
    for c in DATA["cards"]:
        if c["tier"] in ("progress","none"):
            continue
        for hwid in c["ids"]:
            key=("USB:" if c["mode"]=="usb" else "PCI:")+hwid
            if BINDINGS[key]["backend"]!=backend(c):
                raise ValueError(key)
            represented.add(key)
    if represented!=set(BINDINGS):
        raise ValueError("Missing bindings: "+str(set(BINDINGS)-represented))
    for path in [ROOT/"README.md",*sorted((ROOT/"docs/readme").glob("README.*.md")),
                 *sorted((ROOT/"docs/wiki").glob("Supported-Cards*.md"))]:
        output=render(path)
        if output != path.read_text(encoding="utf8"):
            if not args.write:
                raise ValueError(f"Outdated {path}: run python scripts/card_docs.py --write")
            path.write_text(output,encoding="utf8")
    print(len(represented),"binding IDs; localized tables checked")

if __name__=="__main__":
    main()


