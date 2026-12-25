// SPDX-License-Identifier: GPL-2.0-only
// Copyright (c) 2026 HEMA SATYA NIKHIL
// Windrop - Native File Transfer for Windows
// All rights reserved.
// Bluetooth activation uses COM both directly and through windows-core.
// Resolve those imports only if the beacon is actually started.
fn main() {
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bin=Windrop-airdrop=/DELAYLOAD:ole32.dll");
        println!("cargo:rustc-link-arg-bin=Windrop-airdrop=delayimp.lib");
    }
}



