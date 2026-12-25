// SPDX-License-Identifier: GPL-2.0-only
// Copyright (c) 2026 HEMA SATYA NIKHIL
// Windrop - Native File Transfer for Windows
// All rights reserved.
fn main() -> std::process::ExitCode {
    Windrop_quickshare::cli::run_from_args(std::env::args().skip(1).collect())
}



