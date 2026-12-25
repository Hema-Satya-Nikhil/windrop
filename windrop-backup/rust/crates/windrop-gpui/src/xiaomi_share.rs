// SPDX-License-Identifier: GPL-2.0-only
// Copyright (c) 2026 HEMA SATYA NIKHIL
// Windrop - Native File Transfer for Windows
// All rights reserved.
//! å°ç±³äºä¼ éå¯¹çªå£ã€
//!
//! è¿ç§»èª app/client/XiaomiShareWindow.xaml + XiaomiShareWindow.xaml.cs ä¸Ž
//! ui/src/views/DialogsView.ts çš buildXiaomiPairï¼šå¡«å™ Wi-Fi åç§°ï¼ˆSSIDï¼åŒ
//! ç½ç»œå¯é¥ â ååŽç«¯ `xiaomi_pairing_info` è¯·æ±éå¯¹ä¿¡æ¯ä¸ŽäºŒç»´ç  PNGã€
use super::*;
use base64::Engine as _;
use input::Edit;
use Windrop_core::l10n::L;
use Windrop_core::runtime::CoreRuntime;
use Windrop_core::xiaomi_pairing::XiaomiSharePairing;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// éå¯¹çŠ¶æ€ç±å¼æŽçš `protocol.event` / `pairing_ready` é©±åŠ¨ã€GPUI è¿ç¨éŒåªæœ
/// ä¸€ä¸ªæ¶åå¼æŽï¼Œç¨è¿ç¨çº§çŠ¶æ€å³å¯ï¼Œä¸éœ€è¦ç»™ `live::Desktop` å¢žåŠ å­æ®µï¼ˆæµè¯éŒ
/// æœå¤šå¤æå·¥æžé€  Desktopï¼Œå¢žåŠ å­æ®µä¼šæ³¢åŠå®ƒä»¬ï¼ã€
static PAIRING: Mutex<Option<XiaomiSharePairing>> = Mutex::new(None);

fn pairing() -> Result<std::sync::MutexGuard<'static, Option<XiaomiSharePairing>>, String> {
    PAIRING
        .lock()
        .map_err(|_| L::t("mx.err.pairingUnavailable"))
}

pub(crate) fn reset_pairing() {
    if let Ok(mut p) = pairing() { *p = None; }
}

/// å¤ç Engine çš `pairing_ready` äºä»¶ï¼Œè®°å½ææœºå¯è¿žæŽ¥çšåœ°å€ä¸Žç«¯å£ã€
pub(crate) fn pairing_ready(frame: &Value) {
    if frame["protocol"] != "xiaomi" || frame["data"]["event"] != "pairing_ready" {
        return;
    }
    let address = frame["data"]["address"].as_str().unwrap_or_default();
    let port: u16 = frame["data"]["port"]
        .as_u64()
        .and_then(|value| value.try_into().ok())
        .unwrap_or_default();
    if let Ok(mut state) = pairing() {
        state
            .get_or_insert_with(XiaomiSharePairing::default)
            .ready(address, port);
    }
}

/// åŽç«¯ `xiaomi_pairing_info` çš GPUI å®žçŽ°ã€
///
/// ä¸Ž `rust/crates/Windrop-desktop/src/desktop/transfers.rs:970-1000` ä¿æŒç¸åŒçš
/// JSON å¥çº¦ï¼š`{"ip","port","ssid","ready","qrDataUrl"}`ã€é¦æ¬¡è°ƒç¨ï¼ˆéå¯¹åœ°å€å°šæœª
/// ç± `pairing_ready` åè®®äºä»¶å™å¥ï¼æ¶å¯åŠ¨å°ç±³åè®®å¹¶è¿åž `ready:false`ï¼Œä¹åŽç¨
/// `pairing_ready` äºä»¶å¸¦åžçšåœ°å€ä¸Žç«¯å£çŸæˆäºŒç»´ç ã€
///
/// `args.ssid` ç¼ºçœï¼ˆnull / éžå­ç¬¦ä¸²ï¼æ¶èªåŠ¨æŽ¢æµæœ¬æœº Wi-Fi åç§°ï¼æ˜¾å¼ä¼ å¥ç©ºä¸²åˆ™
/// æŒç©º SSID çŸæˆï¼ˆWebView ä¸Ž WPF éƒ½ä¾èµè¿™ä¸€è¯­ä¹ï¼ã€`networkKey` åªåœ¨ SSID éžç©º
/// æ¶åä¸Ž payloadã€
pub(crate) fn pairing_info(core: &CoreRuntime, args: &Value) -> Result<Value, String> {
    let mut state = pairing()?;
    if !core.module_enabled(Windrop_core::modules::Modules::XIAOMI) {
        *state = None;
        return Err(L::t("mx.err.notInstalled"));
    }
    let pairing = state.get_or_insert_with(XiaomiSharePairing::default);
    if pairing.pairing().is_none() {
        core.protocol(
            "protocol.start",
            &json!({"protocol": "xiaomi", "qrPreview": true}),
        )?;
        return Ok(json!({
            "ip": "",
            "port": 0,
            "ssid": "",
            "ready": false,
            "qrDataUrl": "",
        }));
    }
    pairing.use_name(core.settings().map_err(|error| error.to_string())?.device_name);
    let ssid = args["ssid"]
        .as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| XiaomiSharePairing::read_network_hint().ssid);
    let network_key = if ssid.is_empty() {
        ""
    } else {
        args.get("networkKey").and_then(Value::as_str).unwrap_or("")
    };
    let payload = pairing.pairing_payload(&ssid, network_key)?;
    let info = pairing.pairing().ok_or_else(|| "not ready".to_owned())?;
    let qr = Windrop_media::qr::generate_png_data_url(&payload)
        .map_err(|error| error.to_string())?;
    Ok(json!({
        "ip": info.address,
        "port": info.port,
        "ssid": ssid,
        "ready": true,
        "qrDataUrl": qr,
    }))
}

/// åŽç«¯å·²ç»æŠŠäºŒç»´ç ç»æˆ PNG data URLï¼Œè¿™éŒåªè§£ç æˆ GPUI å¾çã€
fn qr_image(url: &str) -> Option<Arc<Image>> {
    let data = url.strip_prefix("data:image/png;base64,")?;
    let bytes = base64::engine::general_purpose::STANDARD.decode(data).ok()?;
    Some(Arc::new(Image::from_bytes(ImageFormat::Png, bytes)))
}

/// æå¼€å°ç±³äºä¼ éå¯¹çªå£ï¼å·²ç»æå¼€æ¶ç½®åè€Œä¸æ˜¯åå¼€ä¸€ä¸ªã€
pub fn open(parent: &Ui, cx: &mut App) {
    if let Some(existing) = cx
        .windows()
        .iter()
        .filter_map(|handle| handle.downcast::<Pairing>())
        .next()
    {
        let _ = existing.update(cx, |_, window, _| window.activate_window());
        return;
    }
    let owner = parent.clone();
    let live = parent.live.clone();
    let (target, scale, _) = placement::target(420., 520., false);
    let bounds = Bounds::new(
        point(px(target.left as f32 / scale), px(target.top as f32 / scale)),
        size(
            px(target.width() as f32 / scale),
            px(target.height() as f32 / scale),
        ),
    );
    let title = L::t("mx.pairTitle");
    let _ = cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: None,
            kind: WindowKind::Normal,
            is_resizable: false,
            is_minimizable: false,
            ..Default::default()
        },
        move |window, cx| {
            placement::place(window, target);
            #[cfg(windows)]
            touch::install(placement::handle(window));
            window.set_window_title(&title);
            let owner = owner.clone();
            let live = live.clone();
            cx.new(|cx| Pairing::new(owner, live, cx))
        },
    );
}

/// èªç»˜å°æŒé®ï¼ˆæ ç­¾æ¥èªè¿è¡Œæ¶æœ¬åœ°åŒå­ç¬¦ä¸²ï¼ã€

struct Pairing {
    /// çˆ¶çªå£ä¸è¢«æŒæœï¼šçªå£å³é­ä¸ä¾èµä¸»çªå£å­˜æ´»ï¼ä¿ç™å¼ç¨æ˜¯ä¸ºäºä¸Ž Finder çš
    /// å¼¹çªçº¦å®šä¸€è´ï¼Œå¹¶ä¿è¯é€æ¯é¡ºåºéŒ UI åˆäºŽå¨å±€èµæºéŠæ¾ã€
    _parent: Ui,
    live: Option<live::Live>,
    ssid: Entity<Edit>,
    key: Entity<Edit>,
    reveal: bool,
    qr: Option<Arc<Image>>,
    ip: String,
    port: u16,
    ready: bool,
    status: String,
    error: bool,
    /// æ¯æ¬¡è¾å¥å˜åŒ / æ°è¯·æ±éƒ½ +1ï¼åœ¨é€è¯·æ±åžæ¥æ¶ä»£å·ä¸ä¸€è´å°±ä¸¢å¼ƒã€
    generation: u64,
    /// æœ€è¿ä¸€æ¬¡è§å¯Ÿåˆ°çšè¾å¥åå®¹ï¼Œé¿ååžå¡« SSID è§¦åæ°ä¸€è½®è¯·æ±ã€
    seen_ssid: String,
    seen_key: String,
    _subs: Vec<Subscription>,
}

impl Pairing {
    fn new(owner: Ui, live: Option<live::Live>, cx: &mut Context<Self>) -> Self {
        let ssid = Edit::make(cx, String::new(), false);
        ssid.update(cx, |edit, _| edit.limit = Some(64));
        let key = Edit::make(cx, String::new(), true);
        key.update(cx, |edit, _| edit.limit = Some(128));
        let mut pairing = Pairing {
            _parent: owner,
            live,
            ssid,
            key,
            reveal: false,
            qr: None,
            ip: String::new(),
            port: 0,
            ready: false,
            status: L::t("mx.account.loading"),
            error: false,
            generation: 0,
            seen_ssid: String::new(),
            seen_key: String::new(),
            _subs: Vec::new(),
        };
        let ssid_sub = cx.observe(
            &pairing.ssid,
            |this: &mut Pairing, _: Entity<Edit>, cx: &mut Context<Pairing>| {
                this.on_changed(cx);
            },
        );
        let key_sub = cx.observe(
            &pairing.key,
            |this: &mut Pairing, _: Entity<Edit>, cx: &mut Context<Pairing>| {
                this.on_changed(cx);
            },
        );
        pairing._subs.push(ssid_sub);
        pairing._subs.push(key_sub);
        pairing.schedule(cx, true, Duration::ZERO, true);
        pairing
    }

    fn on_changed(&mut self, cx: &mut Context<Self>) {
        let ssid = self.ssid.read(cx).text.clone();
        let key = self.key.read(cx).text.clone();
        if ssid == self.seen_ssid && key == self.seen_key {
            return;
        }
        self.seen_ssid = ssid;
        self.seen_key = key;
        self.schedule(cx, false, Duration::from_millis(180), true);
    }

    /// éæ°è¯·æ±éå¯¹ä¿¡æ¯ã€
    ///
    /// - `detect_network`ï¼šæœ¬æ¬¡ `ssid` ä¼  nullï¼Œè®©åŽç«¯èªåŠ¨æŽ¢æµæœ¬æœº Wi-Fi åç§°ï¼
    /// - `delay`ï¼šè¾å¥é˜²æŠï¼
    /// - `clear`ï¼šåˆæ¸æŽæ§äºŒç»´ç å¹¶æ˜¾ç¤ºåŠ è½½æ€ï¼Œé¿åçŸ­æšå±ç¤ºè¿æœŸåå®¹ã€
    fn schedule(
        &mut self,
        cx: &mut Context<Self>,
        detect_network: bool,
        delay: Duration,
        clear: bool,
    ) {
        self.generation = self.generation.wrapping_add(1);
        let generation = self.generation;
        if clear {
            self.qr = None;
            self.ready = false;
            self.error = false;
            self.status = L::t("mx.account.loading");
            cx.notify();
        }
        let Some(live) = self.live.clone() else {
            self.qr = None;
            self.ready = false;
            self.error = true;
            self.status = L::t("mx.err.notReady");
            cx.notify();
            return;
        };
        let args = if detect_network {
            json!({"ssid": Value::Null, "networkKey": ""})
        } else {
            let ssid = self.ssid.read(cx).text.trim().to_owned();
            let key = self.key.read(cx).text.clone();
            json!({"ssid": ssid, "networkKey": key})
        };
        cx.spawn(async move |weak, cx| {
            if !delay.is_zero() {
                cx.background_executor().timer(delay).await;
                if weak
                    .update(cx, |this, _| this.generation == generation)
                    .ok()
                    != Some(true)
                {
                    return;
                }
            }
            let mut not_ready = 0u32;
            loop {
                if weak
                    .update(cx, |this, _| this.generation == generation)
                    .ok()
                    != Some(true)
                {
                    break;
                }
                let reply = live.request("xiaomi_pairing_info", args.clone()).await;
                let poll = weak
                    .update(cx, |this, cx| {
                        if this.generation != generation {
                            return None;
                        }
                        match reply {
                            Ok(value) if value["ready"] != true => {
                                this.qr = None;
                                this.ready = false;
                                this.error = false;
                                this.status = L::t("mx.err.notReady");
                                cx.notify();
                                Some(true)
                            }
                            Ok(value) => {
                                let ip = value["ip"].as_str().unwrap_or_default().to_owned();
                                let port = value["port"]
                                    .as_u64()
                                    .unwrap_or_default()
                                    .min(u16::MAX as u64)
                                    as u16;
                                let next_ssid = value["ssid"].as_str().unwrap_or_default();
                                if detect_network
                                    && this.ssid.read(cx).text.is_empty()
                                    && !next_ssid.is_empty()
                                {
                                    this.seen_ssid = next_ssid.to_owned();
                                    this.ssid.update(cx, |edit, cx| {
                                        edit.reset(next_ssid.to_owned());
                                        cx.notify();
                                    });
                                }
                                this.ip = ip;
                                this.port = port;
                                this.qr =
                                    value["qrDataUrl"].as_str().and_then(qr_image);
                                this.ready = true;
                                this.error = false;
                                if this.ssid.read(cx).text.trim().is_empty() {
                                    this.status = L::t("mx.fillSsid");
                                } else {
                                    this.status = L::t("mx.qrReady");
                                }
                                cx.notify();
                                Some(false)
                            }
                            Err(error) => {
                                this.qr = None;
                                this.ready = false;
                                this.error = true;
                                this.status = error;
                                cx.notify();
                                Some(false)
                            }
                        }
                    })
                    .ok()
                    .flatten();
                match poll {
                    Some(true) => {
                        // The engine reports ready=false until the Xiaomi
                        // protocol is up. Poll quickly at first, then back off
                        // and give up instead of querying forever.
                        not_ready += 1;
                        if not_ready > 30 {
                            break;
                        }
                        let wait = if not_ready < 8 { 750 } else { 1500 };
                        cx.background_executor()
                            .timer(Duration::from_millis(wait))
                            .await;
                    }
                    _ => break,
                }
            }
        })
        .detach();
    }
}

impl Render for Pairing {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let endpoint = if self.ready && !self.ip.is_empty() {
            L::f("mx.endpoint", &[&self.ip, &self.port])
        } else {
            L::t("mx.err.notReady")
        };
        let placeholder = if self.error {
            L::t("mx.err.qr")
        } else {
            L::t("mx.account.loading")
        };
        let status_color = if self.error { RED } else { SUB };
        let reveal = self.reveal;
        let mut root = div()
            .size_full()
            .bg(material::background(_window, cx))
            .font_family(ui_face())
            .relative()
            .overflow_hidden()
            .child(at(0., 0., 420., 4.).bg(rgb(0xff6900)))
            .child(at(0., 4., 420., 40.).window_control_area(WindowControlArea::Drag))
            .child(
                at(16., 14., 64., 20.)
                    .bg(rgb(0xfff0e5))
                    .rounded(px(5.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        label(L::t("mx.pairPill"), 10., 0xa33e00)
                            .font_weight(FontWeight::SEMIBOLD),
                    ),
            )
            .child(strong(txt(88., 24., 280., L::t("mx.pairTitle"), 15., INK)))
            .child(click(
                at(380., 4., 40., 40.)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon(20., 20., "\u{e8bb}", 10., SUB)),
                980,
                cx,
                |_, window, _| window.remove_window(),
            ))
            .child(
                at(112., 54., 196., 196.)
                    .bg(rgb(0xffffff))
                    .rounded(px(10.))
                    .border_1()
                    .border_color(rgb(EDGE)),
            );
        if let Some(qr) = self.qr.clone() {
            root = root.child(at(122., 64., 176., 176.).child(img(qr).size_full()));
        } else {
            root = root.child(center(210., 152., 180., placeholder, 11., SUB));
        }
        root.child(center(210., 266., 388., endpoint, 11., SUB))
            .child(txt(16., 288., 388., L::t("mx.ssid"), 11., SUB))
            .child(at(16., 298., 388., 30.).child(self.ssid.clone()))
            .child(txt(16., 338., 300., L::t("mx.networkKey"), 11., SUB))
            .child(at(16., 348., 332., 30.).child(self.key.clone()))
            .child(click(
                button(
                    354.,
                    348.,
                    50.,
                    30.,
                    L::t(if reveal { "mx.hideKey" } else { "mx.showKey" }),
                    false,
                ),
                981,
                cx,
                |this, _, cx| {
                    let reveal = !this.reveal;
                    this.reveal = reveal;
                    this.key.update(cx, |edit, cx| {
                        edit.secret = !reveal;
                        cx.notify();
                    });
                },
            ))
            .child(
                at(16., 384., 388., 28.)
                    .text_size(px(11.))
                    .line_height(px(13.))
                    .text_color(rgb(SUB))
                    .child(L::t("mx.networkKeyHint")),
            )
            .child(
                panel(16., 416., 388., 44., 7., CARD).child(
                    at(8., 6., 372., 32.)
                        .text_size(px(11.))
                        .line_height(px(13.))
                        .text_color(rgb(SUB))
                        .child(L::t("mx.keepOn")),
                ),
            )
            .child(at(0., 466., 420., 1.).bg(rgb(EDGE)))
            .child(
                at(16., 476., 172., 32.)
                    .flex()
                    .items_center()
                    .overflow_hidden()
                    .child(label(self.status.clone(), 11., status_color)),
            )
            .child(click(
                button(196., 476., 104., 32., L::t("mx.refresh"), false),
                982,
                cx,
                |this, _, cx| {
                    this.schedule(cx, false, Duration::ZERO, false);
                },
            ))
            .child(click(
                button(308., 476., 96., 32., L::t("dialog.confirm"), true),
                983,
                cx,
                |_, window, _| window.remove_window(),
            ))
    }
}



