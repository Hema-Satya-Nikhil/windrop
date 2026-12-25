// SPDX-License-Identifier: GPL-2.0-only
// Copyright (c) 2026 HEMA SATYA NIKHIL
// Windrop - Native File Transfer for Windows
// All rights reserved.
//! Shared transfer primitives for Windrop protocols.
pub mod atomic;
pub mod disk;
pub mod media;
pub mod names;
pub mod netif;
pub mod paths;
pub mod progress;
pub mod store;
pub mod time;
pub mod tuning;
pub mod sample;

#[cfg(test)]
mod tests;



