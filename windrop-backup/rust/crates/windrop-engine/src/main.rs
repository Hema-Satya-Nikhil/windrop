// SPDX-License-Identifier: GPL-2.0-only
// Copyright (c) 2026 HEMA SATYA NIKHIL
// Windrop - Native File Transfer for Windows
// All rights reserved.
//! Unified multi-call executable for all GPL-2.0-only Windrop Rust applets.
//!
//! Eliminates 8x duplicate static linking of `std`, `tokio`, `rustls`, `serde`,
//! and `windows-sys` across separate binaries while keeping the GPL-3.0-only
//! `Windrop-huaweishare.exe` strictly separate.
//!
//! Dispatch order:
//! 1. `argv[0]` executable stem (BusyBox-style): `Windrop-airdrop`, `Windrop-cli`,
//!    `Windrop-service-rs`, `Windrop-service`, `Windrop-localsend`, `Windrop-mta`,
//!    `Windrop-quickshare`, `Windrop-xiaomi`, `Windrop-flclash-link`.
//! 2. First CLI argument (`argv[1]`): `<applet> [args...]`, `--selftest`, or `--list`.

use std::path::Path;
use std::process::ExitCode;

const APPLETS: &[&str] = &[
    "airdrop",
    "localsend",
    "mta",
    "mtav1",
    "quickshare",
    "xiaomi",
    "service",
    "cli",
    "flclash-link",
];

fn applet_from_argv0(argv0: Option<&str>) -> Option<&'static str> {
    let raw = argv0?;
    let stem = Path::new(raw).file_stem()?.to_str()?;
    match stem.to_ascii_lowercase().as_str() {
        "Windrop-airdrop" => Some("airdrop"),
        "Windrop-localsend" => Some("localsend"),
        "Windrop-mta" => Some("mta"),
        "Windrop-mtav1" => Some("mtav1"),
        "Windrop-quickshare" => Some("quickshare"),
        "Windrop-xiaomi" => Some("xiaomi"),
        "Windrop-service" | "Windrop-service-rs" => Some("service"),
        "Windrop-cli" => Some("cli"),
        "Windrop-flclash-link" => Some("flclash-link"),
        _ => None,
    }
}

fn dispatch(applet: &str, args: Vec<String>) -> Option<ExitCode> {
    match applet {
        "airdrop" => Some(Windrop_airdrop::cli::run_from_args(args)),
        "localsend" => Some(Windrop_localsend::cli::run_from_args(args)),
        "mta" => Some(Windrop_mta::run_from_args(args)),
        "mtav1" => Some(Windrop_mtav1::run_from_args(args)),
        "quickshare" => Some(Windrop_quickshare::cli::run_from_args(args)),
        "xiaomi" => Some(Windrop_xiaomi::run_from_args(args)),
        "service" | "service-rs" => Some(Windrop_service::run_from_args(args)),
        "cli" => Some(Windrop_cli::run_from_args(args)),
        "flclash-link" => Some(Windrop_flclash_link::run_from_args(args)),
        _ => None,
    }
}

fn run_all_selftests() -> ExitCode {
    let checks: &[(&str, &[&str])] = &[
        ("airdrop", &["--selftest"]),
        ("flclash-link", &["--selftest"]),
        ("service", &["--selftest"]),
        ("localsend", &["--selftest"]),
        ("quickshare", &["--selftest"]),
        ("mta", &["--selftest"]),
        ("mtav1", &["--selftest"]),
        ("xiaomi", &["--selftest"]),
        ("cli", &["selftest"]),
    ];
    for (applet, args) in checks {
        let owned: Vec<String> = args.iter().map(|s| (*s).to_string()).collect();
        let code = dispatch(applet, owned).unwrap_or(ExitCode::FAILURE);
        if code != ExitCode::SUCCESS {
            eprintln!("Windrop-engine selftest failed in applet: {applet}");
            return code;
        }
    }
    println!(
        "Windrop-engine selftest: all {} applets passed",
        checks.len()
    );
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let mut raw = std::env::args();
    let argv0 = raw.next();
    let rest: Vec<String> = raw.collect();

    if let Some(applet) = applet_from_argv0(argv0.as_deref()) {
        return dispatch(applet, rest).unwrap_or(ExitCode::FAILURE);
    }

    match rest.first().map(String::as_str) {
        Some("--list") => {
            for a in APPLETS {
                println!("{a}");
            }
            ExitCode::SUCCESS
        }
        Some("--selftest") => run_all_selftests(),
        Some("--help" | "-h") | None => {
            println!(
                "Usage: Windrop-engine <{}> [args...]\n       Windrop-engine --selftest | --list",
                APPLETS.join(" | ")
            );
            ExitCode::SUCCESS
        }
        Some(applet) => match dispatch(applet, rest[1..].to_vec()) {
            Some(code) => code,
            None => {
                eprintln!(
                    "Windrop-engine: unknown applet '{applet}' (expected one of: {})",
                    APPLETS.join(", ")
                );
                ExitCode::from(2)
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn argv0_stem_dispatch_matches_legacy_names() {
        assert_eq!(
            applet_from_argv0(Some(r"C:\Program Files\Windrop\Windrop-airdrop.exe")),
            Some("airdrop")
        );
        assert_eq!(
            applet_from_argv0(Some("Windrop-service-rs.exe")),
            Some("service")
        );
        assert_eq!(
            applet_from_argv0(Some("Windrop-flclash-link.exe")),
            Some("flclash-link")
        );
        assert_eq!(applet_from_argv0(Some("Windrop-engine.exe")), None);
    }
}



