# Theme packs on the Rust + GPUI desktop (`.nekotheme`)

**v3.3.4+ (Rust + GPUI Stable):** local and store `.nekotheme` packs use the same validator. GPUI natively reads supported palette tokens (light/dark accents, surfaces, borders, text), window backdrop materials (`mica`, `tabbed` / Mica Alt, `acrylic`, `solid`), geometry tokens (such as card corner radius, also adjustable live in **Settings â General**, along with the built-in **UI font selector**), and declarative window layout options (`layout`) from v1/v2/v3 manifests.

GPUI does **not** execute legacy WPF `styles.xaml` or experimental WebView2 `styles.css`. Keep colors, materials, geometry, and `layout` in `theme.json` for portable, zero-code themes that work cleanly across releases without requiring executable permissions. The CSS and WPF notes below are kept for reference with legacy `v3.2.x` builds.

> **ä¸­ææç¤ºï¼ˆ`v3.3.4+` GPUI æ­£å¼çˆï¼**ï¼šGPUI å®¢æˆ·ç«¯ä¼šç´æŽ¥å¤ç¨çŽ°æœ `.nekotheme`ï¼ˆv1/v2/v3ï¼ä¸­çšéè²ã€çªå£æè´¨ï¼ˆMica / Mica Alt / Acrylic / çº¯è²ï¼ã€å ä½åœè§ä¸Žå£°æ˜Žå¼å¸ƒå±€ï¼ˆ`layout`ï¼è®¾ç½®ï¼Œä½**ä¸åæ§è¡Œæ§çˆ WPF çš `styles.xaml` æˆæ©æœŸ WebView è¯éªŒçˆçš `styles.css`**ã€å¡çåœè§åŒçŒé¢å­ä½ä¹Ÿå¯ä»¥åœ¨ **è®¾ç½® â å¸¸è§** ä¸­å®žæ¶è°ƒæ´ã€

```json
{
  "schemaVersion": 3,
  "id": "lagoon",
  "name": { "en": "Lagoon", "zh": "æµ·æ¹¾" },
  "accent": { "light": "#10776D", "dark": "#75D6C7" },
  "layout": {
    "rail": "top",
    "header": "top",
    "sections": ["files", "nearby", "recent"],
    "gridColumns": "auto",
    "density": "compact"
  }
}
```

## Declarative layout options (`layout`, GPUI)

Themes can customize the main window's structure through an optional `layout` object in `theme.json` while keeping every built-in interaction intact (no custom scripts or button hijacking):

| Field | Values | Default | Effect |
|---|---|---|---|
| `rail` | `"left"` \| `"right"` \| `"top"` \| `"bottom"` | `"left"` | Places the navigation rail on the left, right, top bar, or bottom bar. |
| `header` | `"top"` \| `"bottom"` | `"top"` | Places the main window title bar (and its drag region, status pill, and popups) at the top or bottom edge. |
| `sections` | Array of `"nearby"`, `"files"`, `"recent"` (1â€3 unique items) | `["nearby", "files", "recent"]` | Reorders the main panel sections (any omitted section is appended in default order so no feature is hidden). |
| `gridColumns` | `1` \| `2` \| `3` \| `4` \| `"auto"` | `2` | Sets the number of columns in Grid device view (`"auto"` adapts to panel width; fixed values clamp safely on narrow windows). |
| `density` | `"compact"` \| `"comfortable"` \| `"spacious"` | `"comfortable"` | Adjusts card/row heights and spacing across the device list, grid, and main sections. |

> **å¸ƒå±€å­æ®µè¯´æ˜Žï¼ˆä¸­æï¼**ï¼šåœ¨ `theme.json` ä¸­æ·»åŠ å¯é€çš `layout` å¯¹è±¡å³å¯å£°æ˜Žå¼è°ƒæ´ GPUI ä¸»çªå£å¸ƒå±€ï¼š`rail` æŽ§åˆ¶å¯¼èˆªæ ä½ç½®ï¼ˆ`left` / `right` / `top` / `bottom`ï¼ï¼Œ`header` æŽ§åˆ¶æ é¢˜æ åœ¨é¡¶éƒ¨æˆåºéƒ¨ï¼ˆ`top` / `bottom`ï¼ï¼Œ`sections` è°ƒæ´ä¸»é¢æ¿ã€Œé™è¿è®¾å¤ / ææ½æšå­˜åŒº / æœ€è¿ä¼ è¾ã€çšåˆåŽé¡ºåºï¼ˆå§ç»ˆä¿ç™å¨éƒ¨é»˜è®¤äº¤äºï¼ï¼Œ`gridColumns` æŽ§åˆ¶ç½æ ¼è§å¾åˆæ°ï¼ˆ`1`â€`4` æˆ `"auto"`ï¼ï¼Œ`density` è°ƒæ´ç´§ååº¦ï¼ˆ`compact` / `comfortable` / `spacious`ï¼ã€ä¸»é¢˜ä»ä¿æŒçº¯æ°æ®ã€æ ä»£ç æ§è¡Œï¼Œä¸Ž `.nekoplugin` æ²™çæä»¶åˆç¦»ç®¡çã€

```powershell
Windrop.exe --validate-theme lagoon.nekotheme
Windrop.exe --demo --theme=lagoon.nekotheme
```

## Experimental WebView CSS reference (retired pre-GPUI branch)

Earlier pre-GPUI experimental builds accepted an optional `styles.css` (`schemaVersion: 3`) with `.nd-` selectors, `url(nd-theme://assets/example.png)`, and document-local `metrics.uiFont` (`font://Display.ttf#Display`) validated by [packs.rs](../rust/crates/Windrop-desktop/src/desktop/packs.rs). These CSS rules are ignored on GPUI.

## Legacy pack reference (WPF only)

Every theme in Windrop â€ **all 9 built-in themes** (`system`, `colourful`, `blue`, `indigo`, `teal`, `rose`, `ink`, `comic`, **`macos`**) and every user-installed theme â€ runs through the same **Theme Pack v2** engine ([`app/client/Theme.cs`](../app/client/Theme.cs) + [`app/client/ThemeXamlSandbox.cs`](../app/client/ThemeXamlSandbox.cs)).

## Installing a theme

1. **Drag and drop**:
   - Drag any `.nekotheme` file (single JSON or ZIP theme pack) into **Settings â General** â€ Windrop validates, installs, and applies it immediately.
   - Or drag it onto the **main panel** or **Finder window** background â€ Windrop prompts to confirm before installing. (Dropping onto a peer device still sends the file normally.)
2. **From the store**: **Settings â Store â Themes** lists the themes of the official store with a preview; **Install** downloads the `.nekotheme`, checks its SHA-256 against the signed list and installs it for the current user (no administrator rights); installed themes show **Use**.
3. **Import & manage**:
   - Use **Import themeâ€¦** and **Themes folder** (`%LocalAppData%\Windrop\themes\`) in **Settings â General**, or right-click / click **Remove theme** on any custom swatch.

## What a `.nekotheme` pack can customize

A `.nekotheme` file can be either a **single UTF-8 JSON file** (<= 256 KB) or a **ZIP archive renamed to `.nekotheme`** (<= 16 MB):

```
my-theme.nekotheme (ZIP)
âœâ€â€ theme.json            # Manifest: colors, light/dark modes, chrome, geometry, art slots
âœâ€â€ styles.xaml           # Optional sandboxed WPF ResourceDictionary overriding ANY control or menu
âœâ€â€ assets/               # Optional PNG/JPG/WEBP/GIF/BMP/ICO art (backgrounds, logos, hub, device icons)
ââ€â€ fonts/                # Optional .ttf / .otf fonts
```

- **Window chrome (`chrome`)**: `titleBar` (`"windows"` | `"macos"` traffic lights), `backdrop` (`"mica"` | `"acrylic"` frosted blur | `"tabbed"` | `"solid"`), `corners` (`"round"` | `"roundSmall"` | `"square"`).
- **Parametric geometry (`geometry`)**: corner radii (`cardRadius`, `buttonRadius`, `dialogRadius`, `popupRadius`, `inputRadius`, `segmentRadius`, `menuItemRadius`) and paddings/borders.
- **Custom art slots (`art`) & image brushes**: replace the brand mark, radar hub icon, per-device icons (`phone`, `tablet`, `laptop`, `desktop`, `default`), window background, and radar artwork via `asset://...`.
- **Sandboxed `styles.xaml`**: override any control or menu style (`WinCard`, `WinButton`, `WinPrimary`, `WinToggle`, `Pivot`, `Segment`, `SegmentBox`, `ModeCard`, `WinTextBox`, `WinCombo`, `WinContextMenu`, `WinMenuItem`, `TrayMenuPanel`, `TrayMenuItem`, `AskBubble`, `ScrollBar`, `MacTrafficDot`). A strict XML AST whitelist blocks XAML RCE gadgets, external URIs, DTDs, and arbitrary CLR namespaces.

## Sharing a theme in the store

Send a pull request to [`Windrop-store`](https://github.com/HEMA-SATYA-NIKHIL/Windrop-store) adding `themes/<id>/`:

- `<id>.nekotheme` â€ the id must be the one in its `theme.json`, not a built-in id, and `theme.json` needs an `author`;
- `preview.png` (or `.jpg` / `.webp`, at most 2 MB) â€ shown on the store card.

Run `Windrop.exe --validate-theme <id>.nekotheme` before sending it. The store accepts only `theme.json`, `styles.xaml`, images in `assets/` and `.ttf` / `.otf` in `fonts/` â€ no scripts or programs. After the maintainer merges it, the store's CI lists it in the signed `index.json`.

åœ¨ [`Windrop-store`](https://github.com/HEMA-SATYA-NIKHIL/Windrop-store) æ PRï¼Œæ°å¢ž `themes/<id>/`ï¼š`<id>.nekotheme`ï¼ˆid ä¸Ž `theme.json` ä¸€è´ã€ä¸èƒ½åŒåç½®ä¸»é¢˜éåï¼Œ`theme.json` è¦å™ `author`ï¼åŒä¸€å¼  `preview.png`ï¼ˆæˆ `.jpg` / `.webp`ï¼Œä¸è¶è¿ 2 MBï¼ã€æäº¤ååˆè· `Windrop.exe --validate-theme <id>.nekotheme`ã€åŒéŒåªèƒ½æœ `theme.json`ã€`styles.xaml`ã€`assets/` éŒçšå¾çåŒ `fonts/` éŒçšå­ä½ï¼Œä¸èƒ½å¸¦èšæœ¬æˆç¨åºã€ç»´æŠ¤è€åˆå¹¶åŽä¼šåºçŽ°åœ¨ã€Œè®¾ç½® â ååº â ä¸»é¢˜ã€éŒã€

## Authoring with AI or CLI

Invoke the repo's **`create-theme`** skill (`.agents/skills/create-theme/SKILL.md`), check the full token & template guide in [`.agents/skills/create-theme/references/token-reference.md`](../.agents/skills/create-theme/references/token-reference.md), or inspect the built-in reference packs in [`app/client/Themes/`](../app/client/Themes/) (especially `macos.nekotheme` + `macos.styles.xaml`).

```powershell
# Validate JSON/ZIP structure, assets, XAML sandbox, and all 70+ tokens (light + dark)
Windrop.exe --validate-theme .\my-theme.nekotheme

# Render off-screen PNG snapshots of all 35 UI states with your theme
Windrop.exe --snapshot .\preview --theme .\my-theme.nekotheme --lang zh
```


