// SPDX-License-Identifier: GPL-2.0-only
// Copyright (c) 2026 HEMA SATYA NIKHIL
// Windrop - Native File Transfer for Windows
// All rights reserved.
//! å°ç±³äºä¼ è´¦å·å¡çï¼šLyra æ«ç ç™»å½ã€
//!
//! è¿ç§»èª app/client/XiaomiShareWindow.xaml + XiaomiLyraLoginWindow.xaml åŒ
//! ui/src/views/DialogsView.ts çš buildXiaomiLoginï¼šå¼€å§æ«ç  â æ˜¾ç¤ºäºŒç»´ç  â
//! æ¯ç§è½®è¯¢ â å·²ç™»å½å±ç¤ºè´¦å· â é€€åºç™»å½ã€
use super::*;
use base64::Engine as _;
use serde_json::{Value, json};
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};
use std::time::Duration;

/// å¼€å§ / åæ¶ˆ / é€€åºç™»å½éƒ½ä¼š +1ï¼Œæ­£åœ¨è·çšè½®è¯¢å¾ªçŽ¯åçŽ°ä»£å·å˜äºå°±èªè¡Œé€€åºã€
static GENERATION: AtomicU64 = AtomicU64::new(0);

/// åŽç«¯ `xiaomi()` çšå­æ®µé¡ºåºï¼ˆaccounts.rs:53ï¼ã€
fn blank() -> Value {
    json!({"phase":"idle","signedIn":false,"qrDataUrl":null,"userId":"","nickname":"","error":""})
}

/// åŽç«¯å·²ç»æŠŠäºŒç»´ç ç»æˆ PNGï¼ˆ`qrDataUrl`ï¼Œaccounts.rs:305ï¼ï¼Œè¿™éŒåªè´Ÿè´£è§£ç ã€
/// Windrop-gpui æ²¡æœ qrcode ä¾èµï¼ˆå®ƒåœ¨ Windrop-media éŒï¼ï¼Œæ€ä»¥ä¸éæŽæ¨¡åçŸ©é˜µã€
fn image(url: &str) -> Option<Arc<Image>> {
    let data = url.strip_prefix("data:image/png;base64,")?;
    let bytes = base64::engine::general_purpose::STANDARD.decode(data).ok()?;
    Some(Arc::new(Image::from_bytes(ImageFormat::Png, bytes)))
}

impl Ui {
    /// å°ç±³äºä¼ å¡çï¼ˆå«æ«ç ç™»å½ï¼ã€`y` æ˜¯å¡çé¡¶è¾¹ï¼Œè¿åžåˆè¡¨ä¸Žå¡çé«˜åº¦ã€
    pub(super) fn xiaomi_card(
        &self,
        mut list: Div,
        y: f32,
        title: String,
        desc: String,
        cx: &mut Context<Self>,
    ) -> (Div, f32) {
        let p = self.prefs.xiaomi.clone();
        let phase = p["phase"].as_str().unwrap_or("idle");
        let signed = p["signedIn"] == true || phase == "signed_in";
        let waiting = matches!(phase, "waiting_scan" | "scanned");
        let error = p["error"].as_str().unwrap_or("");
        let code = p["qrDataUrl"].as_str().and_then(image);
        let (state, colour) = if signed {
            let uid = p["userId"].as_str().unwrap_or("");
            (
                if uid.is_empty() {
                    L::t("acct.xiaomiIn")
                } else {
                    format!("{} {uid}", L::t("acct.xiaomi"))
                },
                GREEN,
            )
        } else if !error.is_empty() {
            (error.to_owned(), RED)
        } else if waiting {
            (L::t("mx.account.waiting"), TEAL)
        } else if self.live.is_none() {
            (L::t("mx.account.demo"), SUB)
        } else {
            (L::t("acct.xiaomiOut"), SUB)
        };
        // Long translations (e.g. English/French mx.onHint) need more lines
        // than the Chinese original; grow the card and shift what follows.
        let desc = thai::wrap(cx, desc, 432., 12.);
        let desc_h = forms::height(cx,&desc,432.);
        let shift = desc_h - 68. + 40.;
        let h = (if code.is_some() { 446. } else { 188. }) + shift;
        let mode = self.prefs.xiaomi_mode.unwrap_or(
            if self.state.xiaomi_mode == "everyone" { "everyone" } else { "account" },
        );
        list = list
            .child(panel(16., y, 520., h, 8., CARD))
            .child(strong(txt(32., y + 22., 432., title, 13., INK)))
            .child(self.switch(4, y + 13., cx))
            .child(
                at(31., y + 36., 432., desc_h)
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(rgb(SUB))
                    .child(desc),
            )
            .child(click(
                button(31., y + 44. + desc_h, 130., 28., L::t("mx.mode.account"), mode == "account"),
                8710,
                cx,
                |ui, _, cx| {
                    ui.prefs.xiaomi_mode = Some("account");
                    cx.notify();
                },
            ))
            .child(click(
                button(169., y + 44. + desc_h, 150., 28., L::t("mx.mode.everyone"), mode == "everyone"),
                8711,
                cx,
                |ui, _, cx| {
                    ui.prefs.xiaomi_mode = Some("everyone");
                    cx.notify();
                },
            ))
            .child(at(31., y + 108. + shift, 490., 1.).bg(rgb(EDGE)))
            .child(
                at(31., y + 114. + shift, 490., 26.)
                    .text_size(px(12.))
                    .line_height(px(13.))
                    .text_color(rgb(colour))
                    .child(state),
            );
        let (label, primary) = if signed {
            (L::t("mx.account.signOut"), false)
        } else if waiting {
            (L::t("mx.account.cancelScan"), false)
        } else {
            (L::t("mx.account.scanSignIn"), true)
        };
        let now = p.clone();
        list = list
            .child(click(
                button(31., y + 148. + shift, 110., 30., label, primary),
                8700,
                cx,
                move |ui, w, cx| {
                    let phase = now["phase"].as_str().unwrap_or("idle");
                    if now["signedIn"] == true || phase == "signed_in" {
                        confirm::open(
                            cx,
                            w,
                            L::t("mx.account.signOutAsk"),
                            L::t("mx.account.signOut"),
                            |ui, cx| ui.xiaomi_sign_out(cx),
                        );
                    } else if matches!(phase, "waiting_scan" | "scanned") {
                        ui.xiaomi_cancel()
                    } else {
                        ui.xiaomi_begin(cx)
                    }
                },
            ))
            .child(click(
                button(151., y + 148. + shift, 100., 30., L::t("mx.account.refresh"), false),
                8701,
                cx,
                |ui, _, cx| ui.xiaomi_status(cx),
            ))
            .child(click(
                button(261., y + 148. + shift, 130., 30., L::t("mx.showQr"), false),
                8702,
                cx,
                |ui, _, cx| crate::xiaomi_share::open(ui, cx),
            ));
        if let Some(src) = code {
            list = list
                .child(at(31., y + 186. + shift, 240., 240.).child(img(src).size_full()))
                .child(
                    at(289., y + 186. + shift, 214., 120.)
                        .text_size(px(12.))
                        .line_height(px(18.))
                        .text_color(rgb(SUB))
                        .child(L::t("mx.pairLead")),
                );
        }
        (list, h)
    }
    /// æŠŠä¸€æ¬¡åŽç«¯åžå¤å¹¶è¿ `prefs.xiaomi`ï¼è¿åžåˆå¹¶åŽçš phaseï¼ˆç©ºä¸²è¡¨ç¤ºæœ¬å¾ªçŽ¯å·²è¢«åä»£ï¼ã€
    fn xiaomi_apply(&mut self, reply: Result<Value, String>, keep: Option<String>) -> String {
        let mut v = match reply {
            Ok(v) => v,
            Err(e) => {
                let mut v = self.prefs.xiaomi.clone();
                if v.is_null() {
                    v = blank()
                }
                v["phase"] = json!("error");
                v["qrDataUrl"] = Value::Null;
                v["error"] = json!(e);
                self.prefs.xiaomi = v;
                return "error".to_owned();
            }
        };
        if v.is_null() {
            v = blank()
        }
        if v["phase"].as_str().is_none() {
            v["phase"] = json!("error")
        }
        if v["error"].as_str().is_none() {
            v["error"] = json!("")
        }
        if v["signedIn"] == true || v["phase"] == "signed_in" {
            v["signedIn"] = json!(true);
            v["qrDataUrl"] = Value::Null;
            // åŽç«¯ poll æˆåŠŸæ¶ä¼š account_patch XiaomiShareOn=trueï¼ˆaccounts.rs:318ï¼ï¼Œ
            // æœ¬åœ°å¼€å³è·Ÿç€åŒæ­¥ï¼Œstate ä¹Ÿæ¹ï¼Œåå¾ä¿å­˜æ¶æŠŠå®ƒåˆå™åžåŽ»ã€
            if let Some(on) = self.options.get_mut(4) {
                *on = true
            }
            if let Some(on) = self.state.options.get_mut(4) {
                *on = true
            }
        } else if !v["qrDataUrl"].is_string() {
            // è½®è¯¢é€ä¸­åŽç«¯åªåž phase + qrDataUrl:nullï¼Œæ²¿ç¨ä¸Šä¸€å¼ ç ï¼
            // å·²ç»ä¸åœ¨æ«ç æµç¨éŒå°±æŠŠæ§ç ä¸¢æŽã€
            let scanning = matches!(v["phase"].as_str().unwrap_or(""), "waiting_scan" | "scanned");
            v["qrDataUrl"] = if scanning {
                keep.map(Value::String).unwrap_or(Value::Null)
            } else {
                Value::Null
            };
        }
        let phase = v["phase"].as_str().unwrap_or("idle").to_owned();
        self.prefs.xiaomi = v;
        phase
    }
    /// xiaomi_lyra_start_qr_login ç¶åŽæ¯ç§ xiaomi_lyra_poll_loginï¼Œç´åˆ°ç™»å½æˆåŠŸæˆæŠ¥é™ã€
    fn xiaomi_begin(&mut self, cx: &mut Context<Self>) {
        let Some(l) = self.live.clone() else { return };
        let generation = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
        let mut v = blank();
        v["phase"] = json!("waiting_scan");
        self.prefs.xiaomi = v;
        cx.spawn(async move |weak, cx| {
            let mut keep: Option<String> = None;
            let mut next = Some(l.request("xiaomi_lyra_start_qr_login", Value::Null).await);
            loop {
                let reply = match next.take() {
                    Some(reply) => reply,
                    None => {
                        cx.background_executor()
                            .timer(Duration::from_millis(1000))
                            .await;
                        l.request("xiaomi_lyra_poll_login", Value::Null).await
                    }
                };
                if let Ok(v) = &reply {
                    if let Some(qr) = v["qrDataUrl"].as_str() {
                        keep = Some(qr.to_owned())
                    }
                }
                let held = keep.clone();
                let phase = weak
                    .update(cx, move |ui, cx| {
                        if GENERATION.load(Ordering::SeqCst) != generation {
                            return String::new();
                        }
                        let phase = ui.xiaomi_apply(reply, held);
                        cx.notify();
                        phase
                    })
                    .unwrap_or_default();
                if phase.is_empty() || matches!(phase.as_str(), "signed_in" | "error") {
                    break;
                }
            }
        })
        .detach();
    }
    /// åæ¶ˆæ«ç ï¼šè®©åŽç«¯é£è½®ç™»å½èªçŸèªç­ï¼Œæ¸æŽæœ¬åœ°äºŒç»´ç ã€
    fn xiaomi_cancel(&mut self) {
        GENERATION.fetch_add(1, Ordering::SeqCst);
        let mut v = self.prefs.xiaomi.clone();
        if v.is_null() {
            v = blank()
        }
        v["phase"] = json!("idle");
        v["qrDataUrl"] = Value::Null;
        v["error"] = json!("");
        self.prefs.xiaomi = v;
    }
    /// éæ°æä¸€æ¬¡ xiaomi_lyra_statusï¼ˆæåŠ¨åˆ·æ°æŒé®ï¼ã€ä¿ç™å·²æ˜¾ç¤ºçšäºŒç»´ç ï¼Œ
    /// åå¾è½®è¯¢ä¸­é€åˆ·æ°æŠŠç æ¦æŽã€
    fn xiaomi_status(&mut self, cx: &mut Context<Self>) {
        let Some(l) = self.live.clone() else { return };
        let keep = self.prefs.xiaomi["qrDataUrl"].as_str().map(str::to_owned);
        cx.spawn(async move |weak, cx| {
            let reply = l.request("xiaomi_lyra_status", Value::Null).await;
            let _ = weak.update(cx, move |ui, cx| {
                ui.xiaomi_apply(reply, keep);
                cx.notify();
            });
        })
        .detach();
    }
    /// é€€åºç™»å½ï¼šxiaomi_lyra_logout åž nullï¼ŒæˆåŠŸå³æ¸ç©ºè´¦å·æ€ã€
    fn xiaomi_sign_out(&mut self, cx: &mut Context<Self>) {
        let Some(l) = self.live.clone() else { return };
        GENERATION.fetch_add(1, Ordering::SeqCst);
        cx.spawn(async move |weak, cx| {
            let reply = l.request("xiaomi_lyra_logout", Value::Null).await;
            let _ = weak.update(cx, |ui, cx| {
                match reply {
                    Ok(_) => ui.prefs.xiaomi = blank(),
                    Err(e) => {
                        let mut v = ui.prefs.xiaomi.clone();
                        if v.is_null() {
                            v = blank()
                        }
                        v["phase"] = json!("error");
                        v["error"] = json!(e);
                        ui.prefs.xiaomi = v;
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
}


