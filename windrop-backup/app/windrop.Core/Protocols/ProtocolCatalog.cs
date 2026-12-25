// SPDX-License-Identifier: GPL-2.0-only
// Copyright (c) 2026 HEMA SATYA NIKHIL
// Windrop - Native File Transfer for Windows
// All rights reserved.

namespace Windrop;

/// <summary>The non-AirDrop protocols, their switches and what each needs to run.</summary>
static class ProtocolCatalog
{
    public static ProtocolSpec[] Create() =>
    [
        new("mta2", s => s.MtaOn, MtaEngine.IsMtaPeer, MtaEngine.IsMtaRequest,
            () => NativeOnly("Windrop-mta.exe"), () => throw new NotSupportedException("MTA runs in Rust")),
        new(LocalSendEngine.ProtocolName, s => s.LocalSendOn, LocalSendEngine.IsPeer, LocalSendEngine.IsRequest,
            () => NativeOnly("Windrop-localsend.exe"), () => throw new NotSupportedException("LocalSend runs in Rust"),
            SendsUrls: true, UntrustedNames: true),
        new(QuickShareEngine.Protocol, s => s.QuickShareOn, QuickShareEngine.IsPeer, QuickShareEngine.IsRequest,
            () => NativeOnly("Windrop-quickshare.exe"), () => throw new NotSupportedException("Quick Share runs in Rust"),
            SendsUrls: true, UntrustedNames: true),
        new(HuaweiShareEngine.Protocol, s => s.HuaweiShareOn, HuaweiShareEngine.IsPeer, HuaweiShareEngine.IsRequest,
            () => NativeOnly("Windrop-huaweishare.exe"), () => throw new NotSupportedException("Huawei Share runs in Rust"),
            UntrustedNames: true),
    ];

    /// <summary>Reported readiness when the Rust daemon or protocol binary is absent.</summary>
    static Readiness NativeOnly(string binary) =>
        Readiness.No($"requires Windrop-cli.exe and {binary}");
}



