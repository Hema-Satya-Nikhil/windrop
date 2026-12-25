// SPDX-License-Identifier: GPL-2.0-only
// Copyright (c) 2026 HEMA SATYA NIKHIL
// Windrop - Native File Transfer for Windows
// All rights reserved.
namespace Windrop;

/// <summary>Routing only. The daemon owns the Xiaomi Lyra worker.</summary>
public static class XiaomiLyraShareEngine
{
    public const string ProtocolName = "xiaomi-lyra";
    public static bool IsPeer(string id) => id.StartsWith("mlx:", StringComparison.Ordinal);
    public static bool IsRequest(string id) => id.StartsWith("xlyra:", StringComparison.Ordinal);
}



