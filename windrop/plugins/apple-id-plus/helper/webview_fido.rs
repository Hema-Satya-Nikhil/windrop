// SPDX-License-Identifier: GPL-2.0-only
// Copyright (c) 2026 HEMA SATYA NIKHIL
// Windrop - Native File Transfer for Windows
// All rights reserved.
//! WebView2 WebAuthn ceremony for the isolated Apple ID Plus helper.
//! The page is served by Apple's gsa.apple.com origin; the user click gives
//! WebAuthn its transient user activation. PIN/touch stay in Windows Security.
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::platform::run_return::EventLoopExtRunReturn;
use tao::platform::windows::EventLoopBuilderExtWindows;
use tao::window::WindowBuilder;
use wry::WebViewBuilder;

pub fn run_webview_ceremony(challenge_json: String) -> Result<String, &'static str> {
    let challenge = serde_json::to_string(&challenge_json).map_err(|_| "webview-encode")?;
    let script = r#"
(function() {
  const CHALLENGE_JSON = __CHALLENGE__;
  function b64ToBytes(s) {
    s = s.replace(/-/g, '+').replace(/_/g, '/');
    while (s.length % 4) s += '=';
    const bin = atob(s);
    return Uint8Array.from(bin, c => c.charCodeAt(0));
  }
  function bufToB64(buf) {
    const bytes = new Uint8Array(buf);
    let binary = '';
    for (let i = 0; i < bytes.length; i++) binary += String.fromCharCode(bytes[i]);
    return btoa(binary);
  }
  const REQUESTED_LANG = __LANG__;
  const TEXTS = {
    en: {
      title: "Security key verification",
      desc: "Click the button below, then follow the Windows prompt to touch your security key or enter its PIN. Verification data is sent only to Apple.",
      useKey: "Use security key",
      footer: "After Apple ID sign-in, Windrop goes on to request AirDrop credentials",
      waiting: "Waiting for Windowsâ€¦",
      prompt: "Finish the touch or PIN step in the Windows security key window",
      verified: "Verified",
      continuing: "Verified. Continuing Apple ID sign-inâ€¦",
      cancelled: "Verification cancelled. Click the button to try again.",
      failed: "Security key verification failed. Try again.",
      retry: "Retry security key"
    },
    zh: {
      title: "å®å¨å¯é¥éªŒè¯",
      desc: "è¯·ç¹å»ä¸æ¹æŒé®ï¼Œç¶åŽæŒ Windows æç¤ºè§¦æ¸å®å¨å¯é¥æˆè¾å¥ PINã€éªŒè¯ä¿¡æ¯åªåé€ç»™ Appleã€",
      useKey: "ä½¿ç¨å®å¨å¯é¥éªŒè¯",
      footer: "Apple ID ç™»å½å®ŒæˆåŽï¼ŒWindrop ä¼šç»§ç»­ç³è¯· AirDrop å­æ®",
      waiting: "ç­å¾ Windows éªŒè¯â€¦",
      prompt: "è¯·åœ¨ Windows å®å¨å¯é¥çªå£ä¸­å®Œæˆè§¦æ¸æˆ PIN",
      verified: "éªŒè¯å®Œæˆ",
      continuing: "éªŒè¯å®Œæˆï¼Œæ­£åœ¨ç»§ç»­ Apple ID ç™»å½â€¦",
      cancelled: "å·²åæ¶ˆéªŒè¯ï¼Œå¯ç¹å»æŒé®éè¯ã€",
      failed: "å®å¨å¯é¥éªŒè¯å¤±è´¥ï¼Œè¯·éè¯ã€",
      retry: "éè¯å®å¨å¯é¥éªŒè¯"
    },
    "zh-Hant": {
      title: "å®å¨å¯é°é©è­",
      desc: "è«é»žæŠä¸æ¹æŒéˆï¼Œç¶å¾Œä¾ç§ Windows æç¤ºè§¸ç¢°å®å¨å¯é°æˆè¼¸å¥ PINã€é©è­è³è¨Šåªæœƒå³é€çµ¦ Appleã€",
      useKey: "ä½¿ç¨å®å¨å¯é°é©è­",
      footer: "Apple ID ç™»å¥å®Œæˆå¾Œï¼ŒWindrop æœƒç¹¼çºŒç³è« AirDrop æè­",
      waiting: "ç­å€™ Windows é©è­â€¦",
      prompt: "è«åœ¨ Windows å®å¨å¯é°è¦çªä¸­å®Œæˆè§¸ç¢°æˆ PIN",
      verified: "é©è­å®Œæˆ",
      continuing: "é©è­å®Œæˆï¼Œæ­£åœ¨ç¹¼çºŒ Apple ID ç™»å¥â€¦",
      cancelled: "å·²åæ¶ˆé©è­ï¼Œå¯é»žæŠæŒéˆéè©¦ã€",
      failed: "å®å¨å¯é°é©è­å¤±æï¼Œè«éè©¦ã€",
      retry: "éè©¦å®å¨å¯é°é©è­"
    },
    fr: {
      title: "VÃ©rification de la clÃ© de sÃ©curitÃ©",
      desc: "Cliquez sur le bouton ci-dessous, puis suivez les instructions de Windows pour toucher votre clÃ© de sÃ©curitÃ© ou saisir son code PIN. Les donnÃ©es de vÃ©rification sont envoyÃ©es uniquement Ã  Apple.",
      useKey: "Utiliser la clÃ© de sÃ©curitÃ©",
      footer: "Une fois la connexion Ã  lâ€™identifiant Apple terminÃ©e, Windrop demandera les identifiants AirDrop.",
      waiting: "En attente de Windowsâ€¦",
      prompt: "Touchez la clÃ© ou saisissez le code PIN dans la fenÃªtre Windows.",
      verified: "VÃ©rification effectuÃ©e",
      continuing: "VÃ©rification effectuÃ©e. Poursuite de la connexion Ã  lâ€™identifiant Appleâ€¦",
      cancelled: "VÃ©rification annulÃ©e. Cliquez sur le bouton pour rÃ©essayer.",
      failed: "Ãchec de la vÃ©rification de la clÃ© de sÃ©curitÃ©. RÃ©essayez.",
      retry: "RÃ©essayer la vÃ©rification"
    },
    es: {
      title: "VerificaciÃ³n de la clave de seguridad",
      desc: "Haz clic en el botÃ³n de abajo y sigue las indicaciones de Windows para tocar la clave de seguridad o escribir su PIN. Los datos de verificaciÃ³n solo se envÃ­an a Apple.",
      useKey: "Usar la clave de seguridad",
      footer: "Cuando termine el inicio de sesiÃ³n con el ID de Apple, Windrop solicitarÃ¡ la credencial de AirDrop.",
      waiting: "Esperando a Windowsâ€¦",
      prompt: "Completa el toque o el PIN en la ventana de la clave de seguridad de Windows.",
      verified: "VerificaciÃ³n completada",
      continuing: "VerificaciÃ³n completada. Continuando con el inicio de sesiÃ³n de Apple IDâ€¦",
      cancelled: "VerificaciÃ³n cancelada. Haz clic en el botÃ³n para volver a intentarlo.",
      failed: "No se pudo verificar la clave de seguridad. IntÃ©ntalo de nuevo.",
      retry: "Reintentar la verificaciÃ³n de la clave de seguridad"
    },
    ko: {
      title: "ë³´ìˆ í¤ ì¸ì¦",
      desc: "ìëž˜ ë²íŠ¼ì í´ë¦­íœ ë¤ìŒ Windows ìˆë´ì ë°ë¼ ë³´ìˆ í¤ë¥¼ í°ì¹˜í˜ê±°ë˜ PINì ìžë ¥í˜ì¸ìš. ì¸ì¦ ì ë³´ëŠ Appleìë§Œ ì ì¡ë©ëˆë¤.",
      useKey: "ë³´ìˆ í¤ë¡œ ì¸ì¦",
      footer: "Apple ID ë¡œê·¸ì¸ì´ ì™ë£Œë˜ë©´ Windropì´ AirDrop ìžê²© ì¦ëªì ê³ì ìšì²­í©ëˆë¤",
      waiting: "Windows ì¸ì¦ ëŒ€ê¸° ì¤â€¦",
      prompt: "Windows ë³´ìˆ í¤ ì°½ììœ í°ì¹˜ ë˜ëŠ PINì ì™ë£Œí˜ì¸ìš",
      verified: "ì¸ì¦ ì™ë£Œ",
      continuing: "ì¸ì¦ ì™ë£Œ. Apple ID ë¡œê·¸ì¸ì ê³ìí˜ëŠ ì¤â€¦",
      cancelled: "ì¸ì¦ì´ ì·¨ìŒë˜ìˆìŠµëˆë¤. ë²íŠ¼ì í´ë¦­í˜ì¬ ë¤ìœ ìœëí˜ì¸ìš.",
      failed: "ë³´ìˆ í¤ ì¸ì¦ì ì¤íŒ¨íˆìŠµëˆë¤. ë¤ìœ ìœëí˜ì¸ìš.",
      retry: "ë³´ìˆ í¤ ì¸ì¦ ë¤ìœ ìœë"
    },
    ja: {
      title: "ã»ã­ãƒ¥ãƒªãƒã£ã­ãƒ¼ã®ç¢ºèª",
      desc: "ä¸ã®ãƒœã¿ãƒ³ãã¯ãƒªãƒƒã¯ãã€Windows ã®æ¡ˆåã«å¾ã£ã¦ã»ã­ãƒ¥ãƒªãƒã£ã­ãƒ¼ãã¿ãƒƒãƒã™ãã PIN ãå¥åŠãã¦ãã ããã€ç¢ºèªæƒå ±ã¯ Apple ã«ã®ã¿é€ä¿¡ããŒã¾ã™ã€",
      useKey: "ã»ã­ãƒ¥ãƒªãƒã£ã­ãƒ¼ã§ç¢ºèª",
      footer: "Apple ID ã®ãµã¤ãƒ³ã¤ãƒ³ãŒå®Œäºã™ãã¨ã€Windrop ãŒå¼ãç¶šã AirDrop èªè¨¼æƒå ±ãè¦æ±ãã¾ã™",
      waiting: "Windows ã®ç¢ºèªãå¾ã£ã¦ãã¾ã™â€¦",
      prompt: "Windows ã®ã»ã­ãƒ¥ãƒªãƒã£ã­ãƒ¼ ã¦ã£ãƒ³ãƒã¦ã§ã¿ãƒƒãƒã¾ãŸã¯ PIN ãå®Œäºãã¦ãã ãã",
      verified: "ç¢ºèªå®Œäº",
      continuing: "ç¢ºèªå®Œäºã€Apple ID ã®ãµã¤ãƒ³ã¤ãƒ³ãç¶šè¡Œãã¦ãã¾ã™â€¦",
      cancelled: "ç¢ºèªãŒã­ãƒ£ãƒ³ã»ãƒ«ããŒã¾ããŸã€ãƒœã¿ãƒ³ãã¯ãƒªãƒƒã¯ãã¦åè©¦è¡Œãã¦ãã ããã€",
      failed: "ã»ã­ãƒ¥ãƒªãƒã£ã­ãƒ¼ã®ç¢ºèªã«å¤±æãã¾ããŸã€ããä¸€åº¦ãŠè©¦ããã ããã€",
      retry: "ã»ã­ãƒ¥ãƒªãƒã£ã­ãƒ¼ã®ç¢ºèªãåè©¦è¡Œ"
    },
    ru: {
      title: "ÐŸÑ€Ð¾Ð²ÐµÑ€ÐºÐ° ÐºÐ»ÑŽÑÐ° Ð±ÐµÐ·Ð¾Ð¿Ð°ÑÐ½Ð¾ÑÑÐ¸",
      desc: "ÐÐ°Ð¶Ð¼Ð¸ÑÐµ ÐºÐ½Ð¾Ð¿ÐºÑƒ Ð½Ð¸Ð¶Ðµ, Ð·Ð°ÑÐµÐ¼ ÑÐ»ÐµÐ´ÑƒÐ¹ÑÐµ Ð¿Ð¾Ð´ÑÐºÐ°Ð·ÐºÐ°Ð¼ Windows, ÑÑÐ¾Ð±Ñ ÐºÐ¾ÑÐ½ÑƒÑÑŒÑÑ ÐºÐ»ÑŽÑÐ° Ð±ÐµÐ·Ð¾Ð¿Ð°ÑÐ½Ð¾ÑÑÐ¸ Ð¸Ð»Ð¸ Ð²Ð²ÐµÑÑÐ¸ PIN-ÐºÐ¾Ð´. ÐÐ°Ð½Ð½ÑÐµ Ð¿Ñ€Ð¾Ð²ÐµÑ€ÐºÐ¸ Ð¾ÑÐ¿Ñ€Ð°Ð²Ð»ÑÑŽÑÑÑ ÑÐ¾Ð»ÑŒÐºÐ¾ Apple.",
      useKey: "Ð˜ÑÐ¿Ð¾Ð»ÑŒÐ·Ð¾Ð²Ð°ÑÑŒ ÐºÐ»ÑŽÑ Ð±ÐµÐ·Ð¾Ð¿Ð°ÑÐ½Ð¾ÑÑÐ¸",
      footer: "ÐŸÐ¾ÑÐ»Ðµ Ð·Ð°Ð²ÐµÑ€ÑˆÐµÐ½Ð¸Ñ Ð²ÑÐ¾Ð´Ð° Ð² Apple ID Windrop Ð¿Ñ€Ð¾Ð´Ð¾Ð»Ð¶Ð¸Ñ Ð·Ð°Ð¿Ñ€Ð°ÑˆÐ¸Ð²Ð°ÑÑŒ Ð´Ð°Ð½Ð½ÑÐµ AirDrop.",
      waiting: "ÐžÐ¶Ð¸Ð´Ð°Ð½Ð¸Ðµ Windowsâ€¦",
      prompt: "ÐÐ°Ð²ÐµÑ€ÑˆÐ¸ÑÐµ ÐºÐ°ÑÐ°Ð½Ð¸Ðµ Ð¸Ð»Ð¸ Ð²Ð²Ð¾Ð´ PIN-ÐºÐ¾Ð´Ð° Ð² Ð¾ÐºÐ½Ðµ ÐºÐ»ÑŽÑÐ° Ð±ÐµÐ·Ð¾Ð¿Ð°ÑÐ½Ð¾ÑÑÐ¸ Windows.",
      verified: "ÐŸÑ€Ð¾Ð²ÐµÑ€ÐºÐ° Ð·Ð°Ð²ÐµÑ€ÑˆÐµÐ½Ð°",
      continuing: "ÐŸÑ€Ð¾Ð²ÐµÑ€ÐºÐ° Ð·Ð°Ð²ÐµÑ€ÑˆÐµÐ½Ð°. ÐŸÑ€Ð¾Ð´Ð¾Ð»Ð¶ÐµÐ½Ð¸Ðµ Ð²ÑÐ¾Ð´Ð° Ð² Apple IDâ€¦",
      cancelled: "ÐŸÑ€Ð¾Ð²ÐµÑ€ÐºÐ° Ð¾ÑÐ¼ÐµÐ½ÐµÐ½Ð°. ÐÐ°Ð¶Ð¼Ð¸ÑÐµ ÐºÐ½Ð¾Ð¿ÐºÑƒ, ÑÑÐ¾Ð±Ñ Ð¿Ð¾Ð²ÑÐ¾Ñ€Ð¸ÑÑŒ Ð¿Ð¾Ð¿ÑÑÐºÑƒ.",
      failed: "ÐÐµ ÑƒÐ´Ð°Ð»Ð¾ÑÑŒ Ð¿Ñ€Ð¾Ð²ÐµÑ€Ð¸ÑÑŒ ÐºÐ»ÑŽÑ Ð±ÐµÐ·Ð¾Ð¿Ð°ÑÐ½Ð¾ÑÑÐ¸. ÐŸÐ¾Ð²ÑÐ¾Ñ€Ð¸ÑÐµ Ð¿Ð¾Ð¿ÑÑÐºÑƒ.",
      retry: "ÐŸÐ¾Ð²ÑÐ¾Ñ€Ð¸ÑÑŒ Ð¿Ñ€Ð¾Ð²ÐµÑ€ÐºÑƒ ÐºÐ»ÑŽÑÐ° Ð±ÐµÐ·Ð¾Ð¿Ð°ÑÐ½Ð¾ÑÑÐ¸"
    },
    uk: {
      title: "ÐŸÐµÑ€ÐµÐ²ÑÑ€ÐºÐ° ÐºÐ»ÑŽÑÐ° Ð±ÐµÐ·Ð¿ÐµÐºÐ¸",
      desc: "ÐÐ°ÑÐ¸ÑÐ½ÑÑÑŒ ÐºÐ½Ð¾Ð¿ÐºÑƒ Ð½Ð¸Ð¶ÑÐµ, Ð° Ð¿Ð¾ÑÑÐ¼ Ð´Ð¾ÑÑ€Ð¸Ð¼ÑƒÐ¹ÑÐµÑÑŒ Ð¿ÑÐ´ÐºÐ°Ð·Ð¾Ðº Windows, ÑÐ¾Ð± ÑÐ¾Ñ€ÐºÐ½ÑƒÑÐ¸ÑÑ ÐºÐ»ÑŽÑÐ° Ð±ÐµÐ·Ð¿ÐµÐºÐ¸ Ð°Ð±Ð¾ Ð²Ð²ÐµÑÑÐ¸ PIN-ÐºÐ¾Ð´. ÐÐ°Ð½Ñ Ð¿ÐµÑ€ÐµÐ²ÑÑ€ÐºÐ¸ Ð½Ð°Ð´ÑÐ¸Ð»Ð°ÑŽÑÑŒÑÑ Ð»Ð¸ÑˆÐµ Apple.",
      useKey: "ÐÐ¸ÐºÐ¾Ñ€Ð¸ÑÑÐ°ÑÐ¸ ÐºÐ»ÑŽÑ Ð±ÐµÐ·Ð¿ÐµÐºÐ¸",
      footer: "ÐŸÑÑÐ»Ñ Ð·Ð°Ð²ÐµÑ€ÑˆÐµÐ½Ð½Ñ Ð²ÑÐ¾Ð´Ñƒ Ð² Apple ID Windrop Ð¿Ñ€Ð¾Ð´Ð¾Ð²Ð¶Ð¸ÑÑŒ Ð·Ð°Ð¿Ð¸ÑÑƒÐ²Ð°ÑÐ¸ Ð´Ð°Ð½Ñ AirDrop.",
      waiting: "ÐžÑÑÐºÑƒÐ²Ð°Ð½Ð½Ñ Windowsâ€¦",
      prompt: "ÐÐ°Ð²ÐµÑ€ÑˆÑÑÑŒ Ð´Ð¾ÑÐ¸Ðº Ð°Ð±Ð¾ Ð²Ð²ÐµÐ´ÐµÐ½Ð½Ñ PIN-ÐºÐ¾Ð´Ñƒ Ñƒ Ð²ÑÐºÐ½Ñ ÐºÐ»ÑŽÑÐ° Ð±ÐµÐ·Ð¿ÐµÐºÐ¸ Windows.",
      verified: "ÐŸÐµÑ€ÐµÐ²ÑÑ€ÐºÑƒ Ð·Ð°Ð²ÐµÑ€ÑˆÐµÐ½Ð¾",
      continuing: "ÐŸÐµÑ€ÐµÐ²ÑÑ€ÐºÑƒ Ð·Ð°Ð²ÐµÑ€ÑˆÐµÐ½Ð¾. ÐŸÑ€Ð¾Ð´Ð¾Ð²Ð¶ÐµÐ½Ð½Ñ Ð²ÑÐ¾Ð´Ñƒ Ð² Apple IDâ€¦",
      cancelled: "ÐŸÐµÑ€ÐµÐ²ÑÑ€ÐºÑƒ ÑÐºÐ°ÑÐ¾Ð²Ð°Ð½Ð¾. ÐÐ°ÑÐ¸ÑÐ½ÑÑÑŒ ÐºÐ½Ð¾Ð¿ÐºÑƒ, ÑÐ¾Ð± ÑÐ¿Ñ€Ð¾Ð±ÑƒÐ²Ð°ÑÐ¸ ÑÐµ Ñ€Ð°Ð·.",
      failed: "ÐÐµ Ð²Ð´Ð°Ð»Ð¾ÑÑ Ð¿ÐµÑ€ÐµÐ²ÑÑ€Ð¸ÑÐ¸ ÐºÐ»ÑŽÑ Ð±ÐµÐ·Ð¿ÐµÐºÐ¸. Ð¡Ð¿Ñ€Ð¾Ð±ÑƒÐ¹ÑÐµ ÑÐµ Ñ€Ð°Ð·.",
      retry: "ÐŸÐ¾Ð²ÑÐ¾Ñ€Ð¸ÑÐ¸ Ð¿ÐµÑ€ÐµÐ²ÑÑ€ÐºÑƒ ÐºÐ»ÑŽÑÐ° Ð±ÐµÐ·Ð¿ÐµÐºÐ¸"
    }
  };
  function selectedLanguage() {
    let tag = String(REQUESTED_LANG || '').toLowerCase().replace(/_/g, '-');
    if (!tag || tag === 'auto') tag = (navigator.language || '').toLowerCase().replace(/_/g, '-');
    if (tag.startsWith('zh')) return /(hant|tw|hk|mo)/.test(tag) ? 'zh-Hant' : 'zh';
    const primary = tag.split('-')[0];
    return TEXTS[primary] ? primary : 'en';
  }
  const ACTIVE_TEXT = TEXTS[selectedLanguage()] || TEXTS.en;
  const T = key => ACTIVE_TEXT[key] || TEXTS.en[key] || key;
  const css = `
    :root {
      color-scheme: light dark;
      --nd-bg: #f4f5f7;
      --nd-card: #ffffff;
      --nd-border: #e3e6ec;
      --nd-text: #171a20;
      --nd-sub: #626a78;
      --nd-accent: #2563eb;
      --nd-accent-hover: #1d4ed8;
      --nd-error: #b42318;
      --nd-shadow: 0 18px 48px rgba(20, 28, 45, .14);
    }
    @media (prefers-color-scheme: dark) {
      :root {
        --nd-bg: #0f1115;
        --nd-card: #171a20;
        --nd-border: #2a2f39;
        --nd-text: #f2f4f8;
        --nd-sub: #a1a8b5;
        --nd-accent: #5b8cff;
        --nd-accent-hover: #7aa2ff;
        --nd-error: #ff8a80;
        --nd-shadow: 0 22px 55px rgba(0, 0, 0, .48);
      }
    }
    html, body {
      margin: 0 !important;
      padding: 0 !important;
      width: 100% !important;
      height: 100% !important;
      overflow: hidden !important;
      background: var(--nd-bg) !important;
    }
    body > :not(#Windrop-fido-overlay) {
      display: none !important;
      visibility: hidden !important;
    }
    #Windrop-fido-overlay {
      position: fixed;
      inset: 0;
      z-index: 2147483647;
      display: flex;
      align-items: center;
      justify-content: center;
      box-sizing: border-box;
      padding: 24px;
      background: var(--nd-bg);
      color: var(--nd-text);
      font-family: "Segoe UI", "Microsoft YaHei UI", "Microsoft YaHei", system-ui, sans-serif;
      -webkit-user-select: none;
      user-select: none;
    }
    .nd-card {
      width: 100%;
      max-width: 380px;
      box-sizing: border-box;
      padding: 28px 28px 22px;
      background: var(--nd-card);
      border: 1px solid var(--nd-border);
      border-radius: 16px;
      box-shadow: var(--nd-shadow);
      text-align: center;
    }
    .nd-logo {
      width: 42px;
      height: 42px;
      margin: 0 auto 14px;
      display: block;
      color: var(--nd-text);
    }
    .nd-kicker {
      margin: 0 0 6px;
      color: var(--nd-accent);
      font-size: 12px;
      font-weight: 600;
      letter-spacing: .08em;
      text-transform: uppercase;
    }
    .nd-title {
      margin: 0;
      font-size: 21px;
      font-weight: 650;
      line-height: 1.3;
    }
    .nd-desc {
      margin: 12px 0 20px;
      color: var(--nd-sub);
      font-size: 13px;
      line-height: 1.65;
    }
    .nd-btn {
      width: 100%;
      min-height: 42px;
      padding: 10px 16px;
      border: 0;
      border-radius: 10px;
      background: var(--nd-accent);
      color: #fff;
      font: inherit;
      font-size: 14px;
      font-weight: 600;
      cursor: pointer;
      transition: background .15s ease, opacity .15s ease;
    }
    .nd-btn:hover:not(:disabled) { background: var(--nd-accent-hover); }
    .nd-btn:disabled { opacity: .62; cursor: default; }
    .nd-status {
      min-height: 20px;
      margin: 12px 0 0;
      color: var(--nd-sub);
      font-size: 12px;
      line-height: 1.5;
    }
    .nd-status.error { color: var(--nd-error); }
    .nd-footer {
      margin: 16px 0 0;
      padding-top: 12px;
      border-top: 1px solid var(--nd-border);
      color: var(--nd-sub);
      font-size: 11px;
      letter-spacing: .02em;
    }
  `;
  function mount() {
    if (location.hostname !== 'gsa.apple.com') {
      window.ipc.postMessage(JSON.stringify({type:'error', code:'webview-origin'}));
      return;
    }
    if (document.getElementById('Windrop-fido-overlay')) return;
    const style = document.createElement('style');
    style.textContent = css;
    document.head.appendChild(style);
    const overlay = document.createElement('div');
    overlay.id = 'Windrop-fido-overlay';
    overlay.innerHTML = `
      <div class="nd-card">
        <svg class="nd-logo" viewBox="0 0 32 32" aria-hidden="true">
          <path fill="currentColor" d="M 16.0,6.32 C 17.97,6.32 19.35,6.75 20.5,7.12 L 26.3,2.46 C 26.96,1.92 28.0,2.03 28.1,3.23 L 28.87,12.6 C 29.81,13.78 30.5,16.1 30.5,19.0 C 30.5,26.29 23.59,29.89 16.0,29.89 C 8.41,29.89 1.5,26.29 1.5,19.0 C 1.5,16.1 2.19,13.78 3.13,12.6 L 3.9,3.23 C 4.0,2.03 5.04,1.92 5.7,2.46 L 11.5,7.12 C 12.65,6.75 14.03,6.32 16.0,6.32 Z"/>
          <circle cx="10.82" cy="18.56" r="1.75" fill="var(--nd-card)"/>
          <circle cx="21.18" cy="18.56" r="1.75" fill="var(--nd-card)"/>
        </svg>
        <p class="nd-kicker">Windrop Â· Apple ID Plus</p>
        <h1 class="nd-title">${T('title')}</h1>
        <p class="nd-desc">${T('desc')}</p>
        <button id="Windrop-fido-btn" class="nd-btn" type="button">${T('useKey')}</button>
        <p id="Windrop-fido-status" class="nd-status" role="status"></p>
        <p class="nd-footer">${T('footer')}</p>
      </div>`;
    (document.body || document.documentElement).appendChild(overlay);
    const btn = document.getElementById('Windrop-fido-btn');
    const status = document.getElementById('Windrop-fido-status');
    const setStatus = (text, isError = false) => {
      status.textContent = text;
      status.classList.toggle('error', isError);
    };
    btn.addEventListener('click', async () => {
      btn.disabled = true;
      btn.textContent = T('waiting');
      setStatus(T('prompt'));
      try {
        const c = JSON.parse(CHALLENGE_JSON);
        const cred = await navigator.credentials.get({publicKey: {
          challenge: b64ToBytes(c.encoded),
          rpId: c.rpId,
          allowCredentials: c.credentials.map(id => ({type:'public-key', id: b64ToBytes(id)})),
          timeout: 120000,
          userVerification: 'preferred'
        }});
        const r = cred.response;
        const out = {
          credentialID: bufToB64(cred.rawId),
          authenticatorData: bufToB64(r.authenticatorData),
          signature: bufToB64(r.signature),
          clientData: bufToB64(r.clientDataJSON),
          userHandle: r.userHandle ? bufToB64(r.userHandle) : null
        };
        btn.textContent = T('verified');
        setStatus(T('continuing'));
        window.ipc.postMessage(JSON.stringify({type:'assertion', value: out}));
      } catch (e) {
        const cancelled = e && e.name === 'NotAllowedError';
        setStatus(cancelled ? T('cancelled') : T('failed'), true);
        btn.disabled = false;
        btn.textContent = T('retry');
        window.ipc.postMessage(JSON.stringify({type:'error', code: cancelled ? 'webview-fido-cancelled' : 'webview-fido-failed'}));
      }
    });
  }
  window.addEventListener('DOMContentLoaded', mount);
  if (document.readyState !== 'loading') setTimeout(mount, 300);
})();
"#
    .replace("__CHALLENGE__", &challenge)
    .replace("__LANG__", &serde_json::to_string(&std::env::var("APPLEID_LANG").unwrap_or_default())
        .unwrap_or_else(|_| "\"\"".into()));
    let state: Arc<Mutex<Option<Result<String, &'static str>>>> = Arc::new(Mutex::new(None));
    let ipc_state = state.clone();
    let (done_tx, done_rx) = mpsc::channel();
    let join = std::thread::spawn(move || {
        let mut builder = EventLoopBuilder::new();
        builder.with_any_thread(true);
        let mut event_loop = builder.build();
        let window = match WindowBuilder::new()
            .with_title("Windrop Â· Apple ID Plus")
            .with_inner_size(LogicalSize::new(460.0, 360.0))
            .with_resizable(false)
            .build(&event_loop)
        {
            Ok(window) => window,
            Err(_) => {
                let _ = done_tx.send(Err("webview-window"));
                return;
            }
        };
        let _ = window.set_always_on_top(true);
        window.set_focus();
        let _webview = match WebViewBuilder::new()
            .with_url("https://gsa.apple.com/robots.txt")
            .with_navigation_handler(|url| url.starts_with("https://gsa.apple.com/"))
            .with_initialization_script(script)
            .with_ipc_handler(move |request| {
                let value: serde_json::Value = match serde_json::from_str(request.body()) {
                    Ok(value) => value,
                    Err(_) => {
                        if let Ok(mut slot) = ipc_state.lock() {
                            if slot.is_none() {
                                *slot = Some(Err("fido-failed"));
                            }
                        }
                        return;
                    }
                };
                let outcome = match (value["type"].as_str(), value["value"].is_object()) {
                    (Some("assertion"), true) => Ok(value["value"].to_string()),
                    (Some("error"), _) => Err(match value["code"].as_str() {
                        Some("webview-origin") => "webview-origin",
                        Some("webview-fido-cancelled") => "fido-cancelled",
                        _ => "fido-failed",
                    }),
                    _ => Err("fido-failed"),
                };
                if let Ok(mut slot) = ipc_state.lock() {
                    if slot.is_none() {
                        *slot = Some(outcome);
                    }
                }
            })
            .build(&window)
        {
            Ok(webview) => webview,
            Err(_) => {
                let _ = done_tx.send(Err("webview-create"));
                return;
            }
        };
        let state = state.clone();
        event_loop.run_return(move |event, _, control_flow| {
            let _keep = &_webview;
            *control_flow = ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(100));
            if let Event::WindowEvent { event: WindowEvent::CloseRequested, .. } = event {
                if let Ok(mut slot) = state.lock() {
                    if slot.is_none() {
                        *slot = Some(Err("window-closed"));
                    }
                }
                *control_flow = ControlFlow::Exit;
                return;
            }
            let outcome = state.lock().ok().and_then(|mut slot| slot.take());
            if let Some(outcome) = outcome {
                let _ = done_tx.send(outcome);
                *control_flow = ControlFlow::Exit;
            }
        });
    });
    match done_rx.recv_timeout(Duration::from_secs(600)) {
        Ok(outcome) => {
            let _ = join.join();
            outcome
        }
        Err(_) => Err("webview-timeout"),
    }
}



