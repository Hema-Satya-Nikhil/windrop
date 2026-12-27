# Module guide

[English](#english) · full reference: [PLUGINS.md](PLUGINS.md)

---

## English

Windrop's core is AirDrop. Everything else is a **module**: Windrop's own (Quick Share, Huawei Share, LocalSend…) and other people's use **the same `plugin.json` format**. This guide takes you from the sample to a module of your own, debugged on your PC and listed in the store.

### 1. What a module is

- A folder with `plugin.json` (the manifest) and an entry program (an `.exe`) at its root.
- Packed, it is a `.nekoplugin` file (a zip).
- Windrop starts it and talks to it in **JSON lines** (commands on stdin, events on stdout).
- What it may do is set by `permissions` in the manifest, and Windrop enforces them: undeclared events are dropped, undeclared calls refused.

### 2. Start from the sample

Build the Rust example from the repository root:

```powershell
cargo build --locked --manifest-path rust/Cargo.toml -p Windrop-transfer --example folder-drop
Copy-Item rust/target/debug/examples/folder-drop.exe docs/plugins/folder-drop/ -Force
```

Copy [`docs/plugins/folder-drop`](plugins/folder-drop). It needs no network: sending copies files into an outbox folder, files put into an inbox folder arrive as requests, and it shows a settings section (a switch and a folder) and the `notify` call. Change `id` (for example `com.yourname.myshare`; `org.windrop.` is reserved), `name`, `description` and `publisher`.

### 3. The manifest

See [PLUGINS.md](PLUGINS.md#pluginjson) for the full specification. Example manifest:

```json
{
  "api": 2,
  "id": "com.yourname.myshare",
  "name": { "en": "My Share", "zh": "我的互传" },
  "description": { "en": "…", "zh": "…" },
  "version": "1.0.0",
  "kind": "transport",
  "category": "protocol",
  "minWindrop": "2.7.4",
  "entry": { "type": "exe", "program": "folder-drop.exe" },
  "permissions": ["lan", "send-files", "receive-files", "notify"],
  "firewall": ["tcp:49152-49160"],
  "settings": [
    { "key": "port", "type": "number", "label": { "en": "Port", "zh": "端口" }, "default": 49152, "min": 1024, "max": 65535 }
  ],
  "publisher": "Your name",
  "homepage": "https://github.com/yourname/myshare"
}
```

`"api": 2` or `"api": 3` is required for the store (`api 3` needs `"minWindrop": "3.0.0"` or later and adds `"kind": "integration"`, `capabilities`, and `service-state` / `send-urls` / `network-events`). A `protocol` module shows in **Settings → Sharing & relay** beside Quick Share and LocalSend, with its switch and settings; other categories show their settings under their entry in **Settings → Plugins**. Ask only for the permissions you need; users see each one before installing: `lan` (firewall rules for your ports), `send-files`, `receive-files`, `notify`, `open-url` (the user agrees each time), `clipboard` (Windrop tells the user), `internet` (without it, the local network at most).

**More permissions (Windrop 2.8.0):** `bluetooth` (BLE scans and advertisements, GATT client and server, RFCOMM, all through Windrop, so a module needs no Bluetooth library; [calls](PLUGINS.md#bluetooth)), `wifi`, `local-apps` (programs on this PC over `127.0.0.1`) and `clipboard-read`. Set `"minWindrop": "2.8.0"`. From 2.8.6, `dialog` shows a window with your text, up to three buttons and a text box ([`show_dialog`](PLUGINS.md#dialogs)). Users can turn most permissions off later, so handle a refused call. Details: [PLUGINS.md](PLUGINS.md#permissions).

Bluetooth runs through Windrop inside the sandbox; for example, scanning, connecting to a device and reading a characteristic (one JSON per line, written to stdout):

```json
{"call": "ble_scan", "seq": 1, "on": true}
{"call": "gatt_connect", "seq": 2, "address": "0A:1B:2C:3D:4E:5F", "addressType": "random", "service": "fff0"}
{"call": "gatt_read", "seq": 3, "conn": 1, "handle": 12}
```

`show_dialog`, for example, asking the user for a pairing code:

```json
{"call": "show_dialog", "seq": 7, "title": "Pair with Pixel 9?", "text": "Enter the pairing code shown on the phone.", "buttons": ["Cancel", "Pair"], "input": {"label": "Pairing code", "maxLength": 6}}
```

**Sandbox:** every third-party module runs in a Windows AppContainer. It may write only its `--data` folder, the save folder (with `receive-files`) and folders the user picked in its `folder` settings; the network follows its permissions (file transfer or `lan`: local network; `internet`: the internet). Keep your files in `--data`. Details: [PLUGINS.md](PLUGINS.md#the-sandbox).

### 4. Settings

Declare options and Windrop draws them and keeps the values: `switch`, `text`, `number`, `choice`, `folder`, `secret`. The **first line** your module reads is `{"do": "config", "values": {…}}`, for example:

```json
{"do": "config", "values": {"port": 49152}}
```

A change restarts the module, so read it once at start. Values are kept in one file per module under `%LocalAppData%\Windrop\module-settings\`; a `secret` shows as a password box and is stored encrypted for the Windows user (DPAPI), and the module gets it in plain text in `config`.

### 5. Talking to Windrop

Arguments: `--address`, `--name`, `--folder`, `--prefix`, `--data`. Commands: `config`, `look`, `send`, `answer`, `cancel`, `reply`, `quit`. Events: `peer`, `peer_gone`, `send` (need `send-files`); `asked`, `incoming`, `stored`, `lost` (need `receive-files`). Calls: `{"call": "notify", "seq": 1, "title": "…", "text": "…"}`, answered with `{"do": "reply", "seq": 1, "ok": true}`. Logs on stderr go to Windrop's engine.log. Details: [PLUGINS.md](PLUGINS.md#the-bridge-protocol).

Two things that are easy to get wrong:

- **Stay discoverable in the background**: the module keeps running with every window closed. `look` is only about finding *other* devices. Start your mDNS, broadcasts, `ble_advertise` and listening port when the module starts, and do not switch them with `look`.
- **The receive notification**: emit `asked` and Windrop shows Accept / Decline; the choice comes back as `answer`. `notify` and `show_dialog` are something else. Modules get no "Always accept", because a sender's name can be faked.

### 6. Debugging on your PC

Pack with `powershell -File scripts\pack-plugin.ps1 <folder> -Out build\plugins`, then double-click the `.nekoplugin` or use **Settings → Store → Install from file…**. Local installs need **no review**: any valid module installs, marked "not reviewed". Read `%LocalAppData%\Windrop\engine.log`; a refused call's `reply` says why (for example `permission: notify`). Reinstalling replaces the old version.

### 7. Getting into the store

The official store is the [`Windrop-store`](https://github.com/HEMA-SATYA-NIKHIL/Windrop-store) repository; **nothing is listed until the maintainer reviews it**, and listed modules show "reviewed". Three ways in:

1. **Source**: a pull request adding `plugins/<id>/` with your module folder.
2. **Mapping**: keep the module in your own repository (`plugin.json` at its root, the `.nekoplugin` in a release) and send a pull request adding `mappings/<id>.json` with `repo`, `tag`, `asset` and `sha256`. For example:

   ```json
   { "repo": "yourname/myshare", "tag": "v1.0.0", "asset": "com.yourname.myshare-1.0.0.nekoplugin", "sha256": "…" }
   ```

   Every new version is another pull request, so every version is reviewed.
3. **From the app**: **Settings → Store → Submit to the store…** checks and packs your module, opens the store's submission form with id, version and SHA-256 filled in, and shows you the file to drop into it. The store's CI turns it into a pull request.

**Themes** go into the same store: a pull request adding `themes/<id>/` with `<id>.nekotheme` and a `preview.png` (at most 2 MB); check it with `Windrop.exe --validate-theme` first. See [THEMES.md](THEMES.md#sharing-a-theme-in-the-store).

### 8. Sharing without the store

Your module's repository works on its own: anyone can add `yourname/myshare` under **Settings → Store → Module sources** (shown as "from yourname/myshare · not reviewed"). With an `index.json` at its root, one repository can offer several modules ([format](PLUGINS.md#indexjson)).

### 9. A new built-in module (maintainers)

Add `app/client/modules/<name>/plugin.json` with `"builtin": true`, `"module"` and `"files"` (`"@store.item.xxx"` texts may name UI strings), add the name to `Modules.All` in `Modules.cs` and to `$NekoModules` in `installer/install.ps1`. `Windrop.exe --plugin-selftest` checks that every module has a manifest and that the file lists agree.