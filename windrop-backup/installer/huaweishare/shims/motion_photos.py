# SPDX-License-Identifier: GPL-3.0-only
"""Windrop's stand-in for anDrop's motion_photos.

anDrop converts Live Photos and Huawei moving pictures with macOS frameworks.
Windrop sends and keeps files exactly as they are.
"""

async def prepare_send(paths, workspace, target='android'):
    return list(paths)

async def materialize_received(saved, diagnostic=None):
    return list(saved)


