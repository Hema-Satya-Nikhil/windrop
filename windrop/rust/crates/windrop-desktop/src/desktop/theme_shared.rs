pub(crate) fn builtins() -> &'static [Value] {
    static PACKS: OnceLock<Vec<Value>> = OnceLock::new();
    macro_rules! packs {
        ($($id:literal),*)=>{vec![$(parse_builtin($id, include_str!(concat!("../../../../../app/client/Themes/",$id,".nekotheme")))),*]}
    }
    PACKS.get_or_init(|| {
        packs!(
            "system",
            "blue",
            "indigo",
            "rose",
            "teal",
            "colourful",
            "comic",
            "ink",
            "macos"
        )
    })
}

// serde_json rejects a leading UTF-8 BOM and the shipped .nekotheme files carry
// one, so builtins() used to panic here at startup and Windrop.exe exited with
// code 101 before its first frame (reproduced via `--demo`). Strip an optional
// BOM so BOM-prefixed and BOM-free themes both parse. This file is the single
// shared parser source for both desktop backends: the Tauri path includes it
// from desktop/theme.rs and the GPUI path from windrop-gpui's commands.rs.
fn strip_theme_bom(text: &str) -> &str {
    text.strip_prefix('\u{FEFF}').unwrap_or(text)
}

fn parse_builtin(id: &str, raw: &str) -> Value {
    serde_json::from_str(strip_theme_bom(raw)).unwrap_or_else(|error| {
        panic!("builtin theme '{id}' is corrupt and cannot be parsed: {error}")
    })
}

#[cfg(test)]
mod builtin_theme_tests {
    use super::*;

    #[test]
    fn all_nine_builtin_themes_parse() {
        let themes = builtins();
        assert_eq!(themes.len(), 9, "expected the nine built-in themes");
        let mut ids: Vec<&str> = themes
            .iter()
            .map(|t| t["id"].as_str().unwrap_or_default())
            .collect();
        ids.sort_unstable();
        assert_eq!(
            ids,
            ["", "blue", "colourful", "comic", "indigo", "ink", "macos", "rose", "teal"],
            "built-in theme ids changed; update the --theme-selftest check too"
        );
        for theme in themes {
            assert!(
                theme["schemaVersion"].is_u64(),
                "theme {:?} has no schemaVersion",
                theme["id"]
            );
            assert!(
                theme["name"].is_object(),
                "theme {:?} has no localized name table",
                theme["id"]
            );
        }
    }

    #[test]
    fn leading_bom_is_stripped_before_parsing() {
        // Regression: a UTF-8 BOM made serde_json fail at line 1 column 1 and
        // panic startup. The parser must tolerate it.
        let clean = r#"{"id":"bom-probe","schemaVersion":1}"#;
        let with_bom = format!("\u{FEFF}{clean}");
        assert_eq!(strip_theme_bom(&with_bom), clean);
        assert_eq!(strip_theme_bom(clean), clean);
        let parsed: Value = serde_json::from_str(strip_theme_bom(&with_bom)).unwrap();
        assert_eq!(parsed["id"], "bom-probe");
    }
}
