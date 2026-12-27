# Privacy

**Windrop does not automatically upload diagnostics.** It does not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it. The connections it can make are listed below.

## Bug reports

Only explicit submission sends your text, optional email, required structured diagnostics (hardware, drivers, transfer events and error categories) and selected images over HTTPS to our Cloudflare service (Windrop.windrop.dev, secondary origin windrop.pages.dev) for allowlisted maintainers. Inspect logs and hide sensitive details first. The feedback service does not use AI. Reports expire in 90 days and private images in 30; expired records are inaccessible and database cleanup runs on requests. Keep the receipt private: its holder can see status and public replies. Maintainer exports are outside server retention controls.

## English

| What | When | Where it goes | What is sent |
|---|---|---|---|
| AirDrop | You turn on receiving, or send a file | Apple devices next to you, over Wi-Fi (AWDL) and Bluetooth | What AirDrop needs: your device name, and the files/links you choose to send |
| OPPO Share | Only when you turn it on in Settings | OPPO / OnePlus / realme phones on your own Wi-Fi network | Your device name, and the files you choose to send |
| Xiaomi Share | Only when you turn it on in Settings | Xiaomi / HyperOS devices on your own network (plus Xiaomi account authentication only if you choose QR account login for native Lyra sharing) | Your device name and files; account login communicates with Xiaomi auth endpoints only when you explicitly scan to sign in |
| Google Quick Share | Only when you turn it on in Settings | Android Quick Share devices on your own network (mDNS + LAN / BLE) | Your device name, pairing confirmation, and the files/links you choose to send |
| Huawei Share (experimental) | Only when you turn it on in Settings | Huawei / HarmonyOS devices on your own network (CoAP + LAN) | Your device name and the files you choose to send |
| LocalSend v2 | Only when you turn it on in Settings | Devices running LocalSend on your own network (UDP multicast 224.0.0.167 and HTTPS on port 53317) | Your device name, and the files/links you choose to send |
| On-demand Wi-Fi firmware (`v3.3+`) | During installation, only if the firmware for your detected Wi-Fi card is not already cached locally | Official release / firmware download mirrors verified against SHA-256 checksums | A normal HTTPS download of the firmware file for your card; no personal data |
| Update check | On by default; turn off in *About & Updates → Update settings* | GitHub (`api.github.com`, `github.com`), or configured update mirrors when GitHub is unreachable | A normal HTTPS request for the release list; installers are verified by GitHub SHA-256; no personal data |
| Module store | Only when you open *Settings → Store*, open *Settings → Plugins* with third-party modules installed (to check for updates), install/update a module, or add a source | GitHub (`raw.githubusercontent.com`, `github.com`, `api.github.com` for sources you add), or update mirrors when GitHub does not answer | Requests for the signed module catalog and packages you install; no personal data. **Submit to the store** only opens a GitHub page in your browser |
| Third-party modules | Only modules you install | What the module itself contacts. It runs in a Windows sandbox (AppContainer): no network unless its permissions grant local network or internet, and no files beyond its own folder, the save folder (if it receives files), folders you pick for it, and files you send with it. With permission it can also read clipboard text, use Bluetooth/Wi-Fi, and talk to local programs | Decided by the module; Windrop displays its permissions and ports before installing |
| Contacts Only with Apple ID & Apple ID Plus | Only when you sign in with your Apple ID (or enable the optional Apple ID Plus security-key module) | Apple (`gsa.apple.com` and related Apple sign-in services); Apple's iCloud for Windows component is downloaded once from `apple.com` | Your Apple ID credentials go to Apple only, just as in Apple's own apps. Credentials and certificates stay on this PC |
| Link previews | When you receive a web link (`.url` / `.webloc`) by AirDrop | The site in that link (for example YouTube or Bilibili / `b23.tv`) | A size-bounded HTTPS request for the page's title and thumbnail |
| Wi-Fi web sign-in | You click **Open sign-in page** in the Wi-Fi panel | Your browser opens `http://www.msftconnecttest.com/redirect` | An HTTP request from your browser that the network can redirect to its sign-in page |
| DNS check | Concurrent mode, only when DNS servers other than the router's are set on the Windrop adapter or were set before | Those DNS servers and the router's | A DNS lookup of `www.msftconnecttest.com`, the name Windows itself uses to test connectivity |
| Wi-Fi | Concurrent mode | The Wi-Fi network you choose | Normal network traffic |

The **diagnostic report** (*About & Updates → Generate diagnostic report* or Start menu → *Windrop - diagnostic report*) is generated locally on your PC and never uploaded by Windrop. It replaces SSIDs, MAC and IP addresses, and user/computer names with placeholders; you decide whether to share it.

Logs stay on your PC (`C:\ProgramData\Windrop`, `%LocalAppData%\Windrop`). Uninstalling removes Windrop and restores Windows' own Wi-Fi driver.
