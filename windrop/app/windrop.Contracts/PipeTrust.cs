// SPDX-License-Identifier: GPL-2.0-only
// Copyright (c) 2026 HEMA SATYA NIKHIL
// Windrop - Native File Transfer for Windows
// All rights reserved.
using System.IO.Pipes;
using System.Security.Principal;

namespace Windrop.Contracts;

/// <summary>
/// Named-pipe peer authentication helpers shared by all service IPC clients.
/// </summary>
public static class PipeTrust
{
    static readonly SecurityIdentifier LocalSystemSid = new(WellKnownSidType.LocalSystemSid, null);
    static readonly SecurityIdentifier AdministratorsSid = new(WellKnownSidType.BuiltinAdministratorsSid, null);

    /// <summary>
    /// Ensures \\.\pipe\Windrop is owned by LocalSystem (or Administrators) so another
    /// local user cannot squat the pipe while the service is stopped and capture Wi-Fi
    /// credentials or spoof service state.
    /// </summary>
    public static bool IsTrustedPipeServer(NamedPipeClientStream pipe)
    {
        try
        {
            var owner = pipe.GetAccessControl().GetOwner(typeof(SecurityIdentifier)) as SecurityIdentifier;
            return owner is not null && (owner == LocalSystemSid || owner == AdministratorsSid);
        }
        catch (Exception) { return false; }
    }
}



