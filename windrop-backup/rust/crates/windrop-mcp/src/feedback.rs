// SPDX-License-Identifier: GPL-2.0-only
// Copyright (c) 2026 HEMA SATYA NIKHIL
// Windrop - Native File Transfer for Windows
// All rights reserved.
//! Drafts only. GitHub authentication and publishing stay with the client.
use serde_json::{Value, json};

const REPO: &str = "HEMA-SATYA-NIKHIL/Windrop";
pub const QUESTION: &str =
    "ä½ ä¼šç¨ GitHub æäº¤æˆè¡¥å Issue åï¼Ÿè¯·åžç­ã€Œä¼šã€ã€Œä¸ä¼šã€æˆã€Œæšä¸åé¦ˆã€ã€";

pub fn draft(kind: &str, answer: &str, snapshot: &Value) -> Result<Value, &'static str> {
    let report = Windrop_mcp::report::render(snapshot);
    if !matches!(
        kind,
        "report" | "group" | "issue" | "new_card" | "pull_request"
    ) {
        return Err("Unknown feedback kind");
    }
    if kind == "report" || !matches!(answer, "yes" | "no") {
        return Ok(json!({"kind":"report","report":report,"question":QUESTION,
            "next":"åˆå±ç¤ºç¨åºçŸæˆçš Markdown åŽŸå§æŠ¥åŠã€åˆæžå™åœ¨æŠ¥åŠå¤ã€éœ€è¦åé¦ˆæ¶åç¬é® questionï¼Œç­å¾æ˜Žç¡®åžç­ã€ä¸è¦æ¿ç¨æˆ·é€ã€æšä¸åé¦ˆå°±åœæ­¢ã€"}));
    }
    if answer == "no" {
        return Ok(json!({"kind":"group","report":report,"next":include_str!("group.md")}));
    }
    if kind == "group" {
        return Err("Choose issue, new_card or pull_request for GitHub");
    }
    let (title, template, fields) = match kind {
        "issue" => (
            "é®é¢˜åé¦ˆ",
            "issues/new?template=bug_report.yml",
            "çˆæœ¬ã€ç½å¡ã€åçŸäºä»€ä¹ˆï¼ˆæ¹åã€å¤çŽ°æ­¥éª¤ã€é¢æœŸä¸Žå®žé™ç»æžœï¼ã€è¯Šæ­æŠ¥åŠ",
        ),
        "new_card" => (
            "[card] ç½å¡é€é",
            "issues/new?template=new_card.yml",
            "å®Œæ´ç¡¬ä»¶ IDã€ç½å¡åŒçµèåžå·ã€Windows çˆæœ¬ã€é€éç®æ ã€èƒ½å¦ååŠ©å®žæµã€è¯Šæ­æŠ¥åŠ",
        ),
        "pull_request" => (
            "ä¿®å¤",
            "compare",
            "å³è Issueã€å¤çŽ°æ­¥éª¤ã€æ ¹å ã€æ¹åŠ¨ã€ä¿®å¤ååŽç»æžœã€åžå½æµè¯",
        ),
        _ => return Err("Choose report, group, issue, new_card or pull_request"),
    };
    let body = report;
    let subject = if kind == "issue" {
        Windrop_mcp::report::analysis(snapshot)["observed"]
            .as_str()
            .unwrap()
            .to_owned()
    } else {
        title.to_owned()
    };
    Ok(
        json!({"repository":REPO,"kind":kind,"title":subject,"fields":fields,"body":body,
        "url":format!("https://github.com/{REPO}/{template}"),
        "search":format!("repo:{REPO} is:issue in:title,body"),
        "workflow":include_str!("report.md")}),
    )
}
/// Inputs are fields from GitHub's pull response. The caller establishes
/// causality by reproducing the regression across the supplied merge SHA.
pub fn credit(a: &Value) -> Result<Value, &'static str> {
    let sha = a["introducing_commit"].as_str().unwrap_or("");
    let Some(pr) = a["number"].as_u64().filter(|n| *n > 0) else {
        return Err("Expected PR number");
    };
    let url = format!("https://github.com/{REPO}/pull/{pr}");
    if sha.len() != 40
        || !sha.bytes().all(|b| b.is_ascii_hexdigit())
        || a["merge_commit_sha"] != sha
        || a["html_url"] != url
        || a["merged"] != true
    {
        return Err("Check repository, merged state and introducing SHA");
    }
    let login = a["login"].as_str().unwrap_or("");
    if login.is_empty()
        || login.len() > 39
        || login.starts_with('-')
        || login.ends_with('-')
        || login.contains("--")
        || !login
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        || a["user_type"] != "User"
    {
        return Ok(json!({"url":url,"reference":format!("#{pr}")}));
    }
    Ok(
        json!({"url":url,"reference":format!("å³è #{pr} Â· @{login} è¯·å¸®å¿™å¤æ ¸ä»¥ä¸åžå½ï¼š"),"commit":sha}),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_author() {
        let hash = "a".repeat(40);
        let mut a = json!({"html_url":"https://github.com/HEMA-SATYA-NIKHIL/Windrop/pull/15","number":15,"merged":true,"login":"contributor","user_type":"User","introducing_commit":hash,"merge_commit_sha":hash});
        assert!(
            credit(&a).unwrap()["reference"]
                .as_str()
                .unwrap()
                .contains("@contributor")
        );
        a["login"] = json!("robot[bot]");
        assert_eq!(credit(&a).unwrap()["reference"], "#15");
        a["merge_commit_sha"] = json!("b".repeat(40));
        assert!(credit(&a).is_err());
    }
    #[test]
    fn report_before_handoff() {
        let s = json!({"version":"3.4.1","service_connected":false});
        for kind in ["report", "group", "issue", "new_card", "pull_request"] {
            let d = draft(kind, "unknown", &s).unwrap();
            assert_eq!(d["question"], QUESTION);
            assert_eq!(d["kind"], "report");
            assert!(d.get("url").is_none() && !d.to_string().contains("1137780084"));
        }
        let d = draft("group", "no", &s).unwrap();
        assert!(d["next"].as_str().unwrap().contains("1137780084"));
        assert!(d.get("url").is_none() && d.get("workflow").is_none());
        assert!(draft("group", "yes", &s).is_err());
        assert_eq!(draft("issue", "no", &s).unwrap()["kind"], "group");
        for (kind, suffix) in [
            ("issue", "bug_report.yml"),
            ("new_card", "new_card.yml"),
            ("pull_request", "compare"),
        ] {
            let d = draft(kind, "yes", &s).unwrap();
            assert!(d["url"].as_str().unwrap().ends_with(suffix));
            assert!(d["body"].as_str().unwrap().contains("æŽéšœæŠ¥åŠ"));
        }
    }
    #[test]
    fn draft_has_no_raw_input() {
        let d = draft(
            "issue",
            "yes",
            &json!({"version":"3","raw":"secret","error":"secret","paths":["secret"]}),
        )
        .unwrap();
        assert!(!d["body"].as_str().unwrap().contains("secret"));
    }
}



