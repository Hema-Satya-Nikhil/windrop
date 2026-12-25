// SPDX-License-Identifier: GPL-2.0-only
// Copyright (c) 2026 HEMA SATYA NIKHIL
// Windrop - Native File Transfer for Windows
// All rights reserved.
//! The chat preview and saved plain text use the same bounded, structured data.
use serde_json::{json, Value};
use std::fmt::Write;

// A healthy Wi-Fi adapter does not imply a healthy USB Bluetooth function
// (#662). Never infer a failed start from a missing row or a failed CM query.
pub fn bluetooth_failed_start(s: &Value) -> bool {
    s.pointer("/windows_evidence/net_devices/bluetooth_usb")
        .and_then(Value::as_array)
        .is_some_and(|rows| rows.iter().any(|row| {
            row["CONFIGRET"] == 0 && row["problem"] == 10 && row["DN_STARTED"] == false
        }))
}

fn near_airdrop(trace: &Value, row: &Value) -> bool {
    trace[1] == "airdrop"
        && trace[0].as_u64().is_some_and(|at| {
            ["near_trace_ms", "last_ms", "unix_ms"]
                .iter()
                .filter_map(|key| row[*key].as_u64())
                // Service logs can arrive just after the trace over a separate IPC pipe.
                .any(|ms| ms <= at.saturating_add(5_000) && at <= ms.saturating_add(60_000))
                && (row["signal"] != "awdl_yield_bursts"
                    || row["first_ms"].as_u64().is_none_or(|first| {
                        let last = row["last_ms"].as_u64().unwrap_or(at);
                        last.saturating_sub(first) <= 120_000
                    }))
        })
}

/// One observed signal and one check. The most recent event is not necessarily
/// the incident the user meant; the client matches time and direction in chat.
pub fn analysis(s: &Value) -> Value {
    let trace = current(s);
    let stage = trace[2].as_str().unwrap_or_default();
    let r = &s["radio"];
    let diagnostics = s["recent_diagnostics"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    let signal_count = |name: &str, nearby: bool| {
        diagnostics
            .iter()
            .filter(|e| e["signal"] == name && (!nearby || near_airdrop(trace, e)))
            .map(|e| e["count"].as_u64().unwrap_or(1))
            .fold(0, u64::saturating_add)
    };
    let has_signal = |name: &str, minimum| signal_count(name, false) >= minimum;
    let nearby_signal = |name: &str, minimum| signal_count(name, true) >= minimum;
    let cause = diagnostics
        .iter()
        .find(|e| {
            e["source"] == trace[1]
                && e.get("near_trace_ms")
                    .unwrap_or(&e["unix_ms"])
                    .as_u64()
                    .zip(trace[0].as_u64())
                    .is_some_and(|(a, b)| a.abs_diff(b) <= 10_000)
                && matches!(
                    e["category"].as_str(),
                    Some("certificate" | "timeout" | "storage" | "permission")
                )
        })
        .and_then(|e| e["category"].as_str());
    let (observed, assessment, check) = match stage {
        "declined" => (
            "åé€è¯·æ±è¢«æç»",
            "å·²åˆ°è¾¾æŽ¥æ¶ç¡®è®¤é˜¶æ®µ",
            "è®©å¯¹ç«¯ç¡®è®¤æŽ¥æ¶ï¼Œåè¯ä¸€ä¸ªå°æä»¶ã€",
        ),
        "cancelled" | "rx-cancelled" => (
            "ä¼ è¾å·²åæ¶ˆ",
            "æœ¬æ¬¡è®°å½ä¸è¶³ä»¥åˆ¤æ­è¿žæŽ¥æéšœ",
            "ç¡®è®¤åªä¸€ç«¯åæ¶ˆï¼Œåéè¯ä¸€æ¬¡ã€",
        ),
        "failed" if cause == Some("certificate") => (
            "åé€å¤±è´¥ï¼ŒåŒåè®®é™è¿æœè¯ä¹¦é™è¯¯",
            "å¯èƒ½å¡åœ¨å®å¨æ¡æé˜¶æ®µ",
            "æ ¸å¯¹ä¸¤ç«¯çˆæœ¬åŒç³»ç»Ÿæ¶é´ï¼Œç¨åŒä¸€å¯¹ç«¯éè¯ã€",
        ),
        "failed" if cause == Some("timeout") => (
            "åé€å¤±è´¥ï¼ŒåŒåè®®é™è¿æœè¶æ¶è®°å½",
            "å¯¹ç«¯ååºå¯èƒ½è¶æ¶",
            "è®©å¯¹ç«¯ä¿æŒåå°ï¼Œååä¸€ä¸ªå°æä»¶ã€",
        ),
        "failed" if cause == Some("storage") => (
            "åé€å¤±è´¥ï¼ŒåŒåè®®é™è¿æœç©ºé´ä¸è¶³è®°å½",
            "å¯èƒ½æ²¡æœè¶³å¤Ÿçšå­˜å¨ç©ºé´",
            "æ ¸å¯¹æŽ¥æ¶ç®å½æ€åœ¨ç£ç˜çšå©ä½™ç©ºé´ã€",
        ),
        "failed" if cause == Some("permission") => (
            "åé€å¤±è´¥ï¼ŒåŒåè®®é™è¿æœæƒé™é™è¯¯",
            "æä»¶è®¿é®å¯èƒ½è¢«æç»",
            "æ ¸å¯¹æºæä»¶è¯»åæƒé™åŒæŽ¥æ¶ç®å½å™å¥æƒé™ã€",
        ),
        "failed" if nearby_signal("rx_ba_restore_failed", 1) => (
            "åé€å¤±è´¥ï¼ŒåŒæ¶é´æ®µæ çº¿çµæŽ¥æ¶ç«¯ Block Ack æ¢å¤å¤±è´¥",
            "åˆæ¢å¯¹ç«¯åŽåŒæ¹çšæŽ¥æ¶èšåˆçŠ¶æ€å¯èƒ½å¤±æ­¥",
            "åˆæ¢å¯¹ç«¯ååˆåžï¼Œæ¯è¾ƒç«å³éè¯ä¸Žç­å¾çº¦ä¸€åˆéŸåŽçšç»æžœã€",
        ),
        "failed" => (
            "åé€å¤±è´¥",
            "éœ€è¦åŒºåˆè¿žæŽ¥å¤±è´¥åŒä¼ è¾ä¸­æ­",
            "å¯¹ç§åŒä¸€æ¶æ®µçšæ¥å¿åˆç±»ï¼Œç¡®è®¤å¯¹ç«¯æ˜¯å¦åºçŽ°æŽ¥æ¶æç¤ºã€",
        ),
        "rx-auth-timeout" => (
            "æŽ¥æ¶ç«¯ç™»å½è¶æ¶",
            "ä¼šè¯æœªå®Œæˆè®¤è¯",
            "éæ°è¿žæŽ¥å¯¹ç«¯ï¼Œè§å¯Ÿæ˜¯å¦å®Œæˆç™»å½ã€",
        ),
        "rx-port-timeout" | "rx-udp-timeout" | "rx-setup-error" => (
            "æŽ¥æ¶ä¼šè¯å»ºç«å¼å¸¸",
            "æ°æ®é€šéå¯èƒ½æœªå»ºç«",
            "è®©ä¸¤ç«¯è¿žæŽ¥åŒä¸€éžéšç¦»ç½ç»œï¼Œååä¸€ä¸ªå°æä»¶ã€",
        ),
        "rx-declined" => (
            "å·²æç»æŽ¥æ¶è¯·æ±",
            "å·²åˆ°è¾¾æŽ¥æ¶ç¡®è®¤é˜¶æ®µ",
            "ç¡®è®¤æ˜¯å¦ç±æŽ¥æ¶ç«¯ä¸»åŠ¨æç»ã€",
        ),
        "tx-gatt-error" => (
            "åé€æ¶èç™ GATT è¿žæŽ¥æˆæŸ¥è¯¢å¤±è´¥",
            "å°šæœªè¿å¥ Wi-Fi ç´è¿žé˜¶æ®µï¼Œä¸èƒ½ä»å­è¿™æ¡è®°å½åˆ¤æ­æ˜¯åªä¸ªèç™æŽ§åˆ¶å™¨",
            "ç¡®è®¤å¯¹ç«¯ä»åœ¨äºä¼ é¡µé¢ï¼Œæ ¸å¯¹ä¸¤ç«¯èç™çŠ¶æ€ã€",
        ),
        "lost" => (
            "æŽ¥æ¶æœªå®Œæˆ",
            "å½åè®°å½æœªæŒæ˜Žä¸­æ­åŽŸå ",
            "æ ¸å¯¹æŽ¥æ¶æç¤ºä¸ŽåŒä¸€æ¶æ®µçšæ¥å¿åˆç±»ã€",
        ),
        stage if stage.starts_with("rx-") && stage.ends_with("-error") => (
            "æŽ¥æ¶é˜¶æ®µåºé™",
            "éœ€è¦æ ¸å¯¹æŽ¥æ¶å¤±è´¥çšå·ä½é˜¶æ®µ",
            "åœ¨æœ€è¿äºä»¶ä¸­æŸ¥çœå¯¹åºçš rx é˜¶æ®µã€",
        ),
        stage if stage.starts_with("tx-") && stage.ends_with("-error") => (
            "åé€é˜¶æ®µåºé™",
            "éœ€è¦æ ¸å¯¹åé€å¤±è´¥çšå·ä½é˜¶æ®µ",
            "åœ¨æœ€è¿äºä»¶ä¸­æŸ¥çœå¯¹åºçš tx é˜¶æ®µã€",
        ),
        "asking" | "offered" => (
            "æœ€è¿äºä»¶æ˜¯æŽ¥æ¶è¯·æ±",
            "å°šæœªçœåˆ°æœ¬æ¬¡ä¼ è¾çšå®Œæˆè®°å½",
            "ç¡®è®¤æŽ¥æ¶ç«¯æœæ²¡æœå¼¹åºæç¤ºå¹¶æŽ¥åã€",
        ),
        "tx" | "rx" => (
            "æœ€è¿äºä»¶æ˜¯ä¼ è¾è¿åº¦",
            "ä»å­è¿åº¦ä¸èƒ½åˆ¤æ­æ˜¯å¦ä¸­æ­",
            "åæ¬¡è¯»åä¼ è¾å­èŠæ°ï¼Œç¡®è®¤æ˜¯å¦ç»§ç»­å¢žåŠ ã€",
        ),
        "sent" if nearby_signal("tx_ba_fallback", 1) => (
            "æœ€è¿ä¸€æ¬¡ AirDrop åé€å·²å®Œæˆï¼ŒåŒæœŸåé€ç«¯ Block Ack èšåˆåžé€€æˆåœæ»ž",
            "åé€é€Ÿåº¦å¯èƒ½åé™äºŽåå¸§ä¼ è¾é€ŸçŽ",
            "ååŒä¸€å¯¹ç«¯éåæä»¶ï¼Œæ£€æŸ¥èšåˆæ˜¯å¦æ¢å¤ã€Block Ack è®¡æ°æ˜¯å¦ç»§ç»­å¢žé¿ã€",
        ),
        "sent" | "stored" if nearby_signal("awdl_yield_bursts", 3) => (
            "æœ€è¿ä¸€æ¬¡ AirDrop ä¼ è¾å·²å®Œæˆï¼ŒåŒæœŸ AWDL é¢ç¹ä¸º Windows æµéè®©åºåé€æ¶æ®µ",
            "å¯ç¨åé€æ¶é´ç¼©çŸ­ï¼Œå¯èƒ½é™åˆ¶å¹¶åæ¨¡å¼ï¼ˆConcurrentï¼çšåžåé",
            "æšåœåŽå°åŒæ­¥åŒä¸è½½ï¼Œåå¯¹æ¯åŒä¿¡éå¹¶åæ¨¡å¼æˆæŒéœ€æ¨¡å¼ï¼ˆOn-Demandï¼ä¸çšé€Ÿåº¦ã€",
        ),
        "sent" | "stored" => (
            "æœ€è¿ä¸€æ¬¡æ¶åå·²å®Œæˆ",
            "è¿™æ¡è®°å½æœªæ˜¾ç¤ºå¤±è´¥",
            "æŒæéšœæ¶é´åŒæ¶åæ¹åæŸ¥æ¾å¤±è´¥è®°å½ã€",
        ),
        _ if s["service_connected"] != false
            && r["radio"] != "on"
            && has_signal("fw_nvm_or_boot_failed", 1) =>
        {
            (
                "è¿æœŸæœæ çº¿çµå¯åŠ¨å¤±è´¥è®°å½",
                "å¯èƒ½å¡åœ¨åºä»¶å¯åŠ¨æˆ NVM è¯»åé˜¶æ®µ",
                "æ ¸å¯¹å®Œæ´ç¡¬ä»¶ IDã€åºä»¶çˆæœ¬åŒæ¿çº§æ°æ®æ˜¯å¦åŒ¹éï¼Œå¹¶ç¡®è®¤éè¯åŽæ˜¯å¦å°±ç»ªã€",
            )
        }
        _ if s["online"] == false => (
            "æ²¡æœè¿è¡Œä¸­çšä¼ è¾åè®®",
            "è®¾å¤åçŽ°å¯èƒ½å°šæœªå¯åŠ¨",
            "æ ¸å¯¹ä¸¤ç«¯é€æ©çšåè®®ï¼Œå¯åŠ¨åŽåˆ·æ°é™è¿è®¾å¤ã€",
        ),
        _ if s["service_connected"] == false => (
            "æœ¬æœºæœåŠ¡æœªè¿žæŽ¥",
            "ä¾èµæ çº¿çµçš AirDrop åçŽ°å¯èƒ½åå½±å",
            "è¥ä½¿ç¨ AirDropï¼Œæ£€æŸ¥ WindropService æ˜¯å¦åœ¨è¿è¡Œã€",
        ),
        _ if r["mode"] == "off" => (
            "æ çº¿çµå·²å³é­",
            "AirDrop æ æ³é€šè¿æ çº¿çµåçŽ°å¯¹ç«¯",
            "æ ¸å¯¹ç½å¡æ¨¡å¼åŽéæ°æœç´¢ã€",
        ),
        _ if r["deaf"] == true => (
            "æ çº¿çµæŽ¥æ¶åœæ»ž",
            "è®¾å¤åçŽ°å¯èƒ½åé˜»",
            "éè¯åçŽ°å¹¶æ£€æŸ¥æŽ¥æ¶çŠ¶æ€æ˜¯å¦æ¢å¤ã€",
        ),
        _ if r["concurrentFallback"] == true => (
            "å¹¶åæ¨¡å¼å·²åžé€€",
            "å½åæ¨¡å¼ä¸Žæ€é€æ¨¡å¼ä¸åŒ",
            "æ ¸å¯¹ç½å¡æ¯æŒçšæ¨¡å¼åŒå½åä¿¡éã€",
        ),
        "" if bluetooth_failed_start(s) => (
            "Windows æŠ¥åŠ USB èç™æŽ§åˆ¶å™¨å¯åŠ¨å¤±è´¥ï¼ˆCode 10ï¼",
            "èç™åçŽ°å¯èƒ½åå½±åï¼Wi-Fi åœ¨çº¿ä¸èƒ½æŽé™¤èç™æéšœï¼Œä¹Ÿä¸èƒ½æ®æ­¤ç¡®å®šåŽŸå ",
            "åœ¨è®¾å¤ç®¡çå™¨ä¸­æ ¸å¯¹èç™æŽ§åˆ¶å™¨çŠ¶æ€ã€è¥æœå¤šä¸ªæŽ§åˆ¶å™¨ï¼Œè¯·ç¡®è®¤å®žé™ä½¿ç¨çšæ˜¯åªä¸€ä¸ªã€",
        ),
        _ if s["error_present"] == true => (
            "å®¢æˆ·ç«¯æŠ¥åŠé™è¯¯",
            "éœ€å®šä½é™è¯¯åçŸçšé˜¶æ®µ",
            "æŒåçŸæ¶é´æ ¸å¯¹æ¥å¿åˆç±»ã€",
        ),
        _ if has_signal("rx_ba_restore_failed", 1) => (
            "è¿æœŸæœæŽ¥æ¶ç«¯ Block Ack æ¢å¤å¤±è´¥è®°å½",
            "åˆæ¢å¯¹ç«¯æˆéå»ºç«™ç¹åŽï¼ŒåŒæ¹çšæŽ¥æ¶èšåˆçŠ¶æ€å¯èƒ½å¤±æ­¥",
            "åˆæ¢å¯¹ç«¯ååˆåžï¼Œæ¯è¾ƒç«å³éè¯åŒç­å¾çº¦ä¸€åˆéŸåŽéè¯çšç»æžœã€",
        ),
        _ if has_signal("tx_ba_fallback", 1) => (
            "è¿æœŸæœåé€ç«¯ Block Ack èšåˆåœæ»žæˆåžé€€è®°å½",
            "åé€å¯èƒ½å·²åžé€€åˆ°åå¸§æ¨¡å¼ï¼Œå¯¼è´åžåä¸é™",
            "æ ¸å¯¹è¯¥å¯¹ç«¯çš HE æˆ VHT èƒ½åŠï¼Œéè¯æ¶æ£€æŸ¥èšåˆçŠ¶æ€åŒ Block Ack è®¡æ°æ˜¯å¦æ¢å¤å¢žé¿ã€",
        ),
        _ if has_signal("awdl_yield_bursts", 3) => (
            "è¿æœŸå¤šæ¬¡å  Windows åé€æµéè€Œç¼©çŸ­ AWDL åé€æ¶æ®µ",
            "å¹¶åæ¨¡å¼ä¸ï¼ŒåŽå°æµéå¯èƒ½æŒ¤å  AirDrop ä¼ è¾æ¶é´",
            "æšåœåŽå°åŒæ­¥åŒä¸è½½ï¼Œåå¯¹æ¯åŒä¿¡éå¹¶åæ¨¡å¼æˆæŒéœ€æ¨¡å¼ä¸çšé€Ÿåº¦ã€",
        ),
        _ => (
            "å½åçŠ¶æ€æœªå®šä½åˆ°æéšœ",
            "éœ€è¦å¯¹ç§è¿™æ¬¡æä½œ",
            "ç¡®è®¤æ˜¯æœä¸åˆ°è®¾å¤ã€æ²¡æœæŽ¥æ¶æç¤ºï¼Œè¿˜æ˜¯ä¼ åˆ°ä¸€åŠä¸­æ­ã€",
        ),
    };
    json!({"observed":observed,"assessment":assessment,"check":check})
}

fn current(s: &Value) -> &Value {
    let latest = &s["trace"][0];
    match (s["unix_ms"].as_u64(), latest[0].as_u64()) {
        (Some(now), Some(t)) if t <= now && now - t <= 600_000 => latest,
        _ => &Value::Null,
    }
}

fn select(row: &Value, keys: &[&str]) -> Value {
    let mut out = json!({});
    for key in keys {
        if let Some(value) = row.get(key) {
            out[*key] = value.clone();
        }
    }
    out
}

fn section(out: &mut String, title: &str, value: &Value) {
    let _ = writeln!(out, "\n## {title}\n\n~~~json");
    match value {
        Value::Array(rows) => {
            out.push_str("[\n");
            for (i, row) in rows.iter().enumerate() {
                let _ = writeln!(out, "  {row}{}", if i + 1 == rows.len() { "" } else { "," });
            }
            out.push_str("]\n");
        }
        _ => {
            let _ = writeln!(out, "{value}");
        }
    }
    out.push_str("~~~\n");
}

fn utc(ms: u64) -> Option<String> {
    use windows_sys::Win32::{
        Foundation::{FILETIME, SYSTEMTIME},
        System::Time::FileTimeToSystemTime,
    };
    let ticks = ms.checked_add(11_644_473_600_000)?.checked_mul(10_000)?;
    let ft = FILETIME {
        dwLowDateTime: ticks as u32,
        dwHighDateTime: (ticks >> 32) as u32,
    };
    let mut st: SYSTEMTIME = unsafe { std::mem::zeroed() };
    (unsafe { FileTimeToSystemTime(&ft, &mut st) } != 0).then(|| {
        format!(
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
            st.wYear, st.wMonth, st.wDay, st.wHour, st.wMinute, st.wSecond
        )
    })
}

fn cell(v: &Value) -> String {
    match v {
        Value::Null => "â€".to_owned(),
        Value::String(s) => s.replace(['\n', '\r', '|'], " "),
        _ => v.to_string(),
    }
}

pub fn render(s: &Value) -> String {
    let mut out = String::from("# Windrop æŽéšœæŠ¥åŠ\n\n## 00 Â· é€Ÿè§ˆ\n\n|é¡¹ç®|ééå€¼|\n|---|---|\n");
    let win = &s["windows_evidence"];
    let os = &win["windows"];
    let radio = &s["radio"];
    let online = s["active_protocols"]
        .as_array()
        .map(|items| {
            if items.is_empty() {
                "æ ".to_owned()
            } else {
                items.iter().map(cell).collect::<Vec<_>>().join(", ")
            }
        })
        .unwrap_or_else(|| "â€".into());
    let _=writeln!(out,"|Windrop|{}|\n|Windows Build|{}.{}|\n|æ çº¿ç½å¡|{} Â· {}|\n|æ¨¡å¼ / ä¿¡é|{} / {}|\n|åœ¨çº¿åè®®|{}|\n|è¿ 10 åˆéŸåˆç±»äºä»¶|{} æ¡ï¼ˆééèŒƒå´åï¼|\n",
    cell(&s["version"]),cell(&os["CurrentBuildNumber"]),cell(&os["UBR"]),cell(&radio["card"]),cell(&radio["hardwareId"]),
    cell(radio.get("effectiveMode").filter(|v|!v.is_null()).unwrap_or(&radio["mode"])),cell(&radio["channel"]),online,cell(&s["log_window"]["events_10m"]));
    if bluetooth_failed_start(s) {
        out.push_str("**èç™**ï¼šè³å°ä¸€ä¸ª USB èç™æŽ§åˆ¶å™¨å¯åŠ¨å¤±è´¥ï¼ˆCode 10ï¼ã€Wi-Fi å¯èƒ½ä»æ­£å¸¸ã€è¯¦è§ç¬¬ 05 èŠï¼è¥æœå¤šå¼ ç½å¡ï¼Œè¯·æ ¸å¯¹å®žé™ä½¿ç¨çšèç™æŽ§åˆ¶å™¨ã€\n\n");
    }
    out.push_str("null æˆç¼ºé¡¹è¡¨ç¤ºæœªåå¾ï¼false è¡¨ç¤ºå¦ã€unix_ms ä¸º Unix æ¯«ç§ï¼Œage_s ä¸ºç¸å¯¹ééæ¶é´çšç§æ°ã€äºä»¶ç±æ°åˆ°æ§ã€\n");
    let at = s["unix_ms"].as_u64();
    let age = |t: &Value| {
        t.as_u64()
            .zip(at)
            .map(|(t, now)| (i128::from(t) - i128::from(now)) / 1000)
    };
    let mut info = select(
        s,
        &[
            "version",
            "unix_ms",
            "online",
            "active_protocols",
            "device_count",
            "service_connected",
            "error_present",
            "busy",
            "lost_windows",
            "runtime",
            "write",
            "trial_allowed",
            "show_transfer_speed",
        ],
    );

    info["time"] = json!(at.and_then(utc));
    info["log_window"] = select(
        &s["log_window"],
        &[
            "requested_s",
            "from_ms",
            "until_ms",
            "covered_s",
            "oldest_ms",
            "newest_ms",
            "capacity_truncated",
            "started_late",
            "events",
            "events_10m",
            "groups_omitted",
        ],
    );
    section(
        &mut out,
        "01 Â· å®¢æˆ·ç«¯ä¸ŽæœåŠ¡è¿žæŽ¥ / CoreRuntime.status",
        &info,
    );

    section(&mut out, "02 Â· Windows / CurrentVersion", &win["windows"]);
    section(
        &mut out,
        "03 Â· WindropService / QueryServiceStatusï¼ˆçŠ¶æ€ 1 åœæ­¢ï¼Œ4 è¿è¡Œï¼",
        &win["WindropService"],
    );
    out.push_str("\n## 04 Â· ååè®®è¿è¡ŒçŠ¶æ€ / ProtocolHost\n\n|åè®®|å·²æ³¨åŒ|éç½®å¼€å¯|å°±ç»ª|å¸¸é©»|å·²åˆå»º|åœ¨çº¿|è®©åºæ çº¿çµ|\n|---|---|---|---|---|---|---|---|\n");
    if let Some(rows) = s["protocols"].as_object() {
        for (protocol, row) in rows {
            let _ = writeln!(
                out,
                "|{protocol}|{}|{}|{}|{}|{}|{}|{}|",
                row["registered"],
                row["enabled"],
                row["ready"],
                row["resident"],
                row["created"],
                row["online"],
                row["radio_yield"]
            );
        }
    }
    section(
        &mut out,
        "05 Â· ç©çç½å¡ã€USB èç™æŽ§åˆ¶å™¨ä¸Žé©±åŠ¨ / SetupAPIã€CM_Get_DevNode_Statusã€Class æ³¨åŒè¡¨",
        &win["net_devices"],
    );
    let table = win["interfaces"].clone();
    if let Some(rows) = table["rows"].as_array() {
        // A compact matrix preserves counters and column names while fitting
        // machines with many filter interfaces in a copyable Markdown report.
        let columns = [
            "ifIndex",
            "Type",
            "Mtu",
            "OperStatus",
            "AdminStatus",
            "MediaConnectState",
            "PhysicalMediumType",
            "ReceiveLinkSpeed",
            "TransmitLinkSpeed",
            "InOctets",
            "OutOctets",
            "InErrors",
            "OutErrors",
            "InDiscards",
            "OutDiscards",
        ];
        let matrix = rows
            .iter()
            .map(|r| columns.map(|c| &r[c]))
            .collect::<Vec<_>>();
        let _ = writeln!(
            out,
            "\n## 06 Â· ç½ç»œæŽ¥å£ / GetIfTable2ï¼ˆifIndex å³èï¼Œé€ŸçŽ bit/sï¼Œè®¡æ°å™¨ä¸ºç´¯è®¡å€¼ï¼\n\n~~~json"
        );
        let _ = writeln!(
            out,
            "{{\"count\":{},\"omitted\":{},\"columns\":{},\"rows\":[",
            table["count"],
            table["omitted"],
            json!(columns)
        );
        for (i, row) in matrix.iter().enumerate() {
            let _ = writeln!(
                out,
                "  {}{}",
                json!(row),
                if i + 1 == matrix.len() { "" } else { "," }
            );
        }
        out.push_str("]}\n~~~\n");
    } else {
        section(&mut out, "06 Â· ç½ç»œæŽ¥å£ / GetIfTable2", &table);
    }
    section(
        &mut out,
        "07 Â· æ çº¿çµ / æœåŠ¡çŠ¶æ€",
        &select(
            &s["radio"],
            &[
                "card",
                "hardwareId",
                "radio",
                "mode",
                "effectiveMode",
                "modeChanging",
                "wifi",
                "channel",
                "pinChannel",
                "channelWidth",
                "idleSeconds",
                "deaf",
                "concurrentFallback",
                "scanning",
                "supportedOptions",
                "highThroughput",
                "dataPlaneAccel",
                "stationWifi6",
                "coexPlan",
                "fastUnlock",
                "stationRetained",
                "quickReleaseOnDemand",
                "radioSaved",
                "radioTrial",
            ],
        ),
    );
    let mut buffers = s["buffers"].clone();
    if let Some(skipped) = s.get("inactive_defaults_omitted") {
        if buffers.is_object() {
            buffers["inactive_defaults_omitted"] = skipped.clone();
        }
    }
    section(
        &mut out,
        "08 Â· çŸæˆéç½® / tuning.resolvedï¼ˆç¼å²åŒº KiBï¼Œé€šéæ°ä¸ºæ´æ°ï¼",
        &buffers,
    );
    let mut stages = Vec::new();
    if let Some(trace) = s["trace"].as_array() {
        for row in trace.iter().take(32) {
            if let Some(fields) = row.as_array() {
                let mut fields = fields.iter().take(5).cloned().collect::<Vec<_>>();
                fields.push(json!(age(&row[0])));
                stages.push(Value::Array(fields));
            }
        }
    }
    section(
        &mut out,
        "09 Â· ä¼ è¾é˜¶æ®µ / TransferTrace [unix_ms, protocol, stage, bytes, total, age_s]ï¼ˆæœ€å¤š 32 æ¡ï¼",
        &Value::Array(stages),
    );
    for (key, label, keys, limit) in [
        (
            "recent_diagnostics",
            "10 Â· æ¥å¿äºä»¶ / log_queryï¼ˆæœ€è¿ 60 åˆéŸï¼ŒåŒç±»åˆå¹¶ï¼Œæœ€å¤š 32 ç»ï¼å®žé™è¦çè§ 01ï¼",
            &[
                "unix_ms",
                "source",
                "event",
                "category",
                "code",
                "signal",
                "count",
                "first_ms",
                "last_ms",
                "near_trace_ms",
            ][..],
            32,
        ),
        (
            "recent_failures",
            "11 Â· åŽå²å¤±è´¥ / history_queryï¼ˆæœ¬æœºè®°å½æ¶é´ï¼æœ€å¤š 12 æ¡ï¼",
            &[
                "time",
                "direction",
                "status",
                "bytes",
                "kind",
                "category",
                "signal",
            ][..],
            12,
        ),
        (
            "samples",
            "12 Â· AirDrop æ€§èƒ½æ ·æœ¬ / TXã€RXï¼ˆtimestamp ä¸º Unix æ¯«ç§ï¼æœ€å¤š 32 æ¡ï¼",
            &[
                "timestamp",
                "direction",
                "bytes",
                "MiB_s",
                "upload_ms",
                "ack_ms",
                "receive_ms",
            ][..],
            32,
        ),
        (
            "actions",
            "13 Â· æœ¬æ¬¡ä¼šè¯çšæä½œåŒç»æžœ / auditï¼ˆrequested å·²è¯·æ±ï¼Œverified å·²åžè¯»ï¼æœ€å¤š 32 æ¡ï¼",
            &["unix_ms", "operation", "outcome"][..],
            32,
        ),
    ] {
        let rows = s[key].as_array().map(Vec::as_slice).unwrap_or_default();
        let mut selected = rows.iter().map(|row| select(row, keys)).collect::<Vec<_>>();
        if key == "samples" {
            selected.reverse();
        }
        selected.truncate(limit);
        for row in &mut selected {
            if row["unix_ms"].is_number() {
                row["age_s"] = json!(age(&row["unix_ms"]));
            }
        }
        section(&mut out, label, &Value::Array(selected));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bluetooth_failed_start_is_separate_from_wifi_and_transfer_outcome() {
        let mut s = json!({"online":true,"radio":{"wifi":"connected"},"windows_evidence":{
            "net_devices":{"bluetooth_usb":[
                {"CONFIGRET":0,"problem":0,"DN_STARTED":true},
                {"CONFIGRET":0,"problem":10,"DN_STARTED":false}
            ]}}});
        assert!(bluetooth_failed_start(&s));
        assert!(analysis(&s)["observed"].as_str().unwrap().contains("Code 10"));
        assert!(render(&s).split("## 01").next().unwrap().contains("Code 10"));
        for (key, value, expected) in [
            ("online", json!(false), "æ²¡æœè¿è¡Œä¸­çšä¼ è¾åè®®"),
            ("service_connected", json!(false), "æœ¬æœºæœåŠ¡æœªè¿žæŽ¥"),
            ("radio", json!({"mode":"off"}), "æ çº¿çµå·²å³é­"),
            ("radio", json!({"deaf":true}), "æ çº¿çµæŽ¥æ¶åœæ»ž"),
            ("radio", json!({"concurrentFallback":true}), "å¹¶åæ¨¡å¼å·²åžé€€"),
        ] {
            let mut other = s.clone();
            other[key] = value;
            assert_eq!(analysis(&other)["observed"], expected);
            assert!(bluetooth_failed_start(&other));
        }
        s["unix_ms"] = json!(2000);
        s["trace"] = json!([[1900,"airdrop","declined",0,1]]);
        assert_eq!(analysis(&s)["observed"], "åé€è¯·æ±è¢«æç»");
        for (stage, expected) in [
            ("rx-declined", "å·²æç»æŽ¥æ¶è¯·æ±"),
            ("rx-handshake-error", "æŽ¥æ¶é˜¶æ®µåºé™"),
            ("tx-gatt-error", "åé€æ¶èç™ GATT è¿žæŽ¥æˆæŸ¥è¯¢å¤±è´¥"),
            ("tx-transfer-error", "åé€é˜¶æ®µåºé™"),
            ("lost", "æŽ¥æ¶æœªå®Œæˆ"),
            ("rx-cancelled", "ä¼ è¾å·²åæ¶ˆ"),
        ] {
            s["trace"] = json!([[1900,"mtav1",stage,0,1]]);
            assert_eq!(analysis(&s)["observed"], expected);
            assert!(bluetooth_failed_start(&s));
        }
        for stage in ["started", "future-stage"] {
            s["trace"] = json!([[1900,"mtav1",stage,0,1]]);
            assert!(!analysis(&s)["observed"].as_str().unwrap().contains("Code 10"));
        }
        s["unix_ms"] = json!(601901);
        assert!(analysis(&s)["observed"].as_str().unwrap().contains("Code 10"));
        for invalid in [
            json!({"CONFIGRET":1,"problem":10,"DN_STARTED":false}),
            json!({"CONFIGRET":0,"problem":10,"DN_STARTED":true}),
            json!({"CONFIGRET":0,"problem":22,"DN_STARTED":false}),
            json!({"CONFIGRET":0,"problem":10}),
        ] {
            s["windows_evidence"]["net_devices"]["bluetooth_usb"][1] = invalid;
            assert!(!bluetooth_failed_start(&s));
        }
        assert!(!bluetooth_failed_start(&json!({})));
    }

    #[test]
    fn radio_analysis_uses_only_static_advice() {
        for (signal, count, expected) in [
            ("fw_nvm_or_boot_failed", 1, "NVM"),
            ("rx_ba_restore_failed", 1, "å¤±æ­¥"),
            ("tx_ba_fallback", 1, "åå¸§"),
            ("awdl_yield_bursts", 3, "åŽå°æµé"),
        ] {
            let mut s = json!({"recent_diagnostics":[{
                "source":"service","category":"radio","signal":signal,"count":count,"raw":"secret"
            }]});
            let result = analysis(&s);
            assert!(result["assessment"].as_str().unwrap().contains(expected));
            assert!(!result.to_string().contains("secret"));
            assert!(!render(&s).contains("secret"));
            s["unix_ms"] = json!(1000);
            s["trace"] = json!([[999, "airdrop", "failed"]]);
            assert_eq!(analysis(&s)["observed"], "åé€å¤±è´¥");
        }
    }

    #[test]
    fn boot_failure_precedes_generic_errors_only_while_radio_is_down() {
        let mut s = json!({"unix_ms":3000000,"service_connected":true,"online":false,
            "error_present":true,"radio":{"mode":"off","radio":"off"},
            "recent_diagnostics":[{"signal":"fw_nvm_or_boot_failed","last_ms":600000}]});
        assert_eq!(
            analysis(&s)["assessment"],
            "å¯èƒ½å¡åœ¨åºä»¶å¯åŠ¨æˆ NVM è¯»åé˜¶æ®µ"
        );
        s["online"] = json!(true);
        s["service_connected"] = json!(false);
        assert_eq!(analysis(&s)["observed"], "æœ¬æœºæœåŠ¡æœªè¿žæŽ¥");
        s["service_connected"] = json!(true);
        s["radio"] = json!({"radio":"on","deaf":true});
        assert_eq!(analysis(&s)["observed"], "æ çº¿çµæŽ¥æ¶åœæ»ž");
    }

    #[test]
    fn nearby_airdrop_allows_brief_ipc_delay() {
        let trace = json!([100000, "airdrop", "sent"]);
        assert!(near_airdrop(&trace, &json!({"unix_ms":102000})));
        assert!(!near_airdrop(&trace, &json!({"unix_ms":120000})));
    }

    #[test]
    fn completed_airdrop_requires_concentrated_yields() {
        for stage in ["sent", "stored"] {
            let mut s = json!({"unix_ms":3100000,"trace":[[3100000,"airdrop",stage]],
                "recent_diagnostics":[{"signal":"awdl_yield_bursts","count":3,
                    "first_ms":99000,"last_ms":3099000}]});
            assert_eq!(analysis(&s)["observed"], "æœ€è¿ä¸€æ¬¡æ¶åå·²å®Œæˆ");
            s["recent_diagnostics"][0]["first_ms"] = json!(3070000);
            assert!(analysis(&s)["observed"].as_str().unwrap().contains("AWDL"));
        }
    }

    #[test]
    fn tx_fallback_requires_a_nearby_airdrop_send() {
        let mut s = json!({"unix_ms":200000,"trace":[[190000,"airdrop","sent"]]});
        let completed = analysis(&s);
        assert_eq!(completed["observed"], "æœ€è¿ä¸€æ¬¡æ¶åå·²å®Œæˆ");
        s["recent_diagnostics"] = json!([{"signal":"tx_ba_fallback","last_ms":129999}]);
        assert_eq!(analysis(&s), completed);
        s["recent_diagnostics"][0]["last_ms"] = json!(130000);
        assert!(analysis(&s)["assessment"].as_str().unwrap().contains("åå¸§"));
        s["trace"][0][2] = json!("stored");
        assert_eq!(analysis(&s), completed);
        s["trace"] = json!([[190000,"localsend","sent"]]);
        assert_eq!(analysis(&s), completed);
    }

    #[test]
    fn completed_airdrop_counts_only_nearby_yield_groups() {
        for stage in ["sent", "stored"] {
            let mut s = json!({"unix_ms":200000,"trace":[[190000,"airdrop",stage]],
                "recent_diagnostics":[
                    {"signal":"awdl_yield_bursts","unix_ms":180000,"count":2},
                    {"signal":"awdl_yield_bursts","last_ms":100000}
                ]});
            assert_eq!(analysis(&s)["observed"], "æœ€è¿ä¸€æ¬¡æ¶åå·²å®Œæˆ");
            s["recent_diagnostics"][1]["last_ms"] = json!(195000);
            assert!(analysis(&s)["observed"].as_str().unwrap().contains("AWDL"));
            s["trace"] = json!([]);
            assert!(analysis(&s)["observed"].as_str().unwrap().contains("AWDL"));
        }
    }

    #[test]
    fn failed_airdrop_prefers_protocol_cause_over_rx_restore_failure() {
        let mut s = json!({"unix_ms":200000,"trace":[[190000,"airdrop","failed"]],
            "recent_diagnostics":[{"signal":"rx_ba_restore_failed","near_trace_ms":189000}]});
        assert_eq!(
            analysis(&s)["observed"],
            "åé€å¤±è´¥ï¼ŒåŒæ¶é´æ®µæ çº¿çµæŽ¥æ¶ç«¯ Block Ack æ¢å¤å¤±è´¥"
        );
        s["recent_diagnostics"]
            .as_array_mut()
            .unwrap()
            .push(json!({"source":"airdrop","category":"certificate","unix_ms":190000}));
        assert_eq!(analysis(&s)["observed"], "åé€å¤±è´¥ï¼ŒåŒåè®®é™è¿æœè¯ä¹¦é™è¯¯");
    }

    #[test]
    fn repeated_yields_rank_below_radio_failures() {
        let mut s = json!({"recent_diagnostics":[{"signal":"awdl_yield_bursts","count":2}]});
        assert_eq!(analysis(&s), analysis(&json!({})));
        s["recent_diagnostics"][0]["count"] = json!(3);
        s["recent_diagnostics"]
            .as_array_mut()
            .unwrap()
            .push(json!({"signal":"tx_ba_fallback"}));
        assert!(analysis(&s)["assessment"]
            .as_str()
            .unwrap()
            .contains("åå¸§"));
        s["radio"] = json!({"deaf":true});
        assert_eq!(analysis(&s)["observed"], "æ çº¿çµæŽ¥æ¶åœæ»ž");
    }

    #[test]
    fn time_and_summary() {
        assert_eq!(utc(0).as_deref(), Some("1970-01-01T00:00:00Z"));
        assert!(utc(u64::MAX).is_none());
        let s = json!({"unix_ms":30000,"log_window":{"events_10m":9,"secret":"secret"},
            "recent_diagnostics":[{"unix_ms":25000,"count":9,"first_ms":10000,"last_ms":25000,"raw":"secret"}],
            "trace":[[21000,"airdrop","failed",20,30]],"buffers":{},"inactive_defaults_omitted":["xiaomi"]});
        let t = render(&s);
        for k in [
            "## 00",
            "9 æ¡",
            "1970-01-01T00:00:30Z",
            "\"age_s\":-5",
            "20,30,-9",
            "\"count\":9",
            "inactive_defaults_omitted",
        ] {
            assert!(t.contains(k), "{k}");
        }
        assert!(!t.contains("secret"));
    }
    #[test]
    fn correlate_by_protocol_and_time() {
        let mut s = json!({"unix_ms":800000,"trace":[[799000,"airdrop","failed",0,5]],
            "recent_diagnostics":[{"unix_ms":798900,"source":"airdrop","category":"certificate"}]});
        assert!(analysis(&s).to_string().contains("æ¡æ"));
        s["recent_diagnostics"][0]["source"] = json!("localsend");
        assert!(!analysis(&s).to_string().contains("æ¡æ"));
        s["recent_diagnostics"][0]["source"] = json!("airdrop");
        s["recent_diagnostics"][0]["unix_ms"] = json!(1000);
        assert!(!analysis(&s).to_string().contains("æ¡æ"));
        s["unix_ms"] = json!(1600000);
        assert!(analysis(&s).to_string().contains("æœªå®šä½"));
    }

    #[test]
    fn no_raw_fields_in_shared_report() {
        let s = json!({"radio":{"ssid":"secret","card":"Adapter"},"raw":"secret","trace":[],
            "actions":[{"operation":"undo","outcome":"verified","detail":"secret"}],
            "recent_failures":[{"time":"2026-01-02T12:00:01","direction":"sent","category":"storage","path":"secret"}]});
        let text = render(&s);
        assert!(!text.contains("secret"));
        assert!(text.starts_with("# Windrop") && !text.contains("åˆæ­¥åˆ¤æ­"));
        let blocks = text.split("~~~json\n").skip(1).count();
        assert_eq!(blocks, 12);
        for block in text.split("~~~json\n").skip(1) {
            serde_json::from_str::<Value>(block.split("~~~").next().unwrap()).unwrap();
        }
        assert!(text.contains("undo") && text.contains("verified") && text.contains("storage"));
    }
}



