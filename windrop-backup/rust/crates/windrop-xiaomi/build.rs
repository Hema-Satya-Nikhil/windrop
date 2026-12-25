// SPDX-License-Identifier: GPL-2.0-only
// Copyright (c) 2026 HEMA SATYA NIKHIL
// Windrop - Native File Transfer for Windows
// All rights reserved.
fn main() -> std::io::Result<()> {
    let dir = std::path::Path::new("../../../app/client/Protocols/xiaomi");
    let schema = ["auth.proto", "lyra.proto", "features.proto"].map(|p| dir.join(p));
    println!("cargo:rerun-if-changed={}", dir.display());
    prost_build::Config::new()
        .protoc_executable(protoc_bin_vendored::protoc_bin_path().expect("protoc"))
        .compile_protos(&schema, &[dir])
}


