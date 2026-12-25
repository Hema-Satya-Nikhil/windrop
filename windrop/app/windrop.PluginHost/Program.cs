// SPDX-License-Identifier: GPL-2.0-only
// Copyright (c) 2026 HEMA SATYA NIKHIL
// Windrop - Native File Transfer for Windows
// All rights reserved.
using System.Text;
using Windrop;

Console.InputEncoding = Console.OutputEncoding = new UTF8Encoding(false);
try
{
    if (args.Length != 3) return 2;
    return await PluginBridgeEngine.RunSandboxAsync(args[0], args[1], args[2]);
}
catch (Exception e)
{
    Console.Error.WriteLine(e.Message);
    return 1;
}



