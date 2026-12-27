# Theme packs on the Rust + GPUI desktop (`.nekotheme`)

**v3.3.4+ (Rust + GPUI Stable):** local and store `.nekotheme` packs use the same validator. GPUI natively reads supported palette tokens (light/dark accents, surfaces, borders, text), window backdrop materials (`mica`, `tabbed` / Mica Alt, `acrylic`, `solid`), geometry tokens (such as card corner radius, also adjustable live in **Settings → General**, along with the built-in **UI font selector**), and declarative window layout options (`layout`) from v1/v2/v3 manifests.

GPUI does **not** execute legacy WPF `styles.xaml` or experimental WebView2 `styles.css`. Keep colors, materials, geometry, and `layout` in `theme.json` for portable, zero-code themes that work cleanly across releases without requiring executable permissions. The CSS and WPF notes below are kept for reference with legacy `v3.2.x` builds.

```json
{
  "schemaVersion": 3,
  "id": "lagoon",
  "name": { "en": "Lagoon", "zh": "海湾" },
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
| `sections` | Array of `"nearby"`, `"files"`, `"recent"` (1–3 unique items) | `["nearby", "files", "recent"]` | Reorders the main panel sections (any omitted section is appended in default order so no feature is hidden). |
| `gridColumns` | `1` \| `2` \| `3` \| `4` \| `"auto"` | `2` | Sets the number of columns in Grid device view (`"auto"` adapts to panel width; fixed values clamp safely on narrow windows). |
| `density` | `"compact"` \| `"comfortable"` \| `"spacious"` | `"comfortable"` | Adjusts card/row heights and spacing across the device list, grid, and main sections. |

> **Layout field notes**: Adding an optional `layout` object to `theme.json` declaratively adjusts the GPUI main window layout: `rail` controls the navigation rail position (`left` / `right` / `top` / `bottom`), `header` controls whether the title bar is at the top or bottom (`top` / `bottom`), `sections` reorders the main panel's "nearby devices / drag-and-drop staging area / recent transfers" sections (all default interactions are always preserved), `gridColumns` controls the number of grid-view columns (`1`–`4` or `"auto"`), and `density` adjusts compactness (`compact` / `comfortable` / `spacious`). Themes remain pure data with no code execution and are managed separately from `.nekoplugin` sandbox plugins.

```powershell
Windrop.exe --validate-theme lagoon.nekotheme
Windrop.exe --demo --theme=lagoon.nekotheme
```

## Experimental WebView CSS reference (retired pre-GPUI branch)

Earlier pre-GPUI experimental builds accepted an optional `styles.css` (`schemaVersion: 3`) with `.nd-` selectors, `url(nd-theme://assets/example.png)`, and document-local `metrics.uiFont` (`font://Display.ttf#Display`) validated by [packs.rs](../rust/crates/Windrop-desktop/src/desktop/packs.rs). These CSS rules are ignored on GPUI.

## Legacy pack reference (WPF only)

Every theme in Windrop — **all 9 built-in themes** (`system`, `colourful`, `blue`, `indigo`, `teal`, `rose`, `ink`, `comic`, **`macos`**) and every user-installed theme — runs through the same **Theme Pack v2** engine ([`app/client/Theme.cs`](../app/client/Theme.cs) + [`app/client/ThemeXamlSandbox.cs`](../app/client/ThemeXamlSandbox.cs)).

## Installing a theme

1. **Drag and drop**:
   - Drag any `.nekotheme` file (single JSON or ZIP theme pack) into **Settings → General** — Windrop validates, installs, and applies it immediately.
   - Or drag it onto the **main panel** or **Finder window** background — Windrop prompts to confirm before installing. (Dropping onto a peer device still sends the file normally.)
2. **From the store**: **Settings → Store → Themes** lists the themes of the official store with a preview; **Install** downloads the `.nekotheme`, checks its SHA-256 against the signed list and installs it for the current user (no administrator rights); installed themes show **Use**.
3. **Import & manage**:
   - Use **Import theme…** and **Themes folder** (`%LocalAppData%\Windrop\themes\`) in **Settings → General**, or right-click / click **Remove theme** on any custom swatch.

## What a `.nekotheme` pack can customize

A `.nekotheme` file can be either a **single UTF-8 JSON file** (<= 256 KB) or a **ZIP archive renamed to `.nekotheme`** (<= 16 MB):

```
my-theme.nekotheme (ZIP)
├── theme.json            # Manifest: colors, light/dark modes, chrome, geometry, art slots
├── styles.xaml           # Optional sandboxed WPF ResourceDictionary overriding ANY control or menu
├── assets/               # Optional PNG/JPG/WEBP/GIF/BMP/ICO art (backgrounds, logos, hub, device icons)
└── fonts/                # Optional .ttf / .otf fonts
```

- **Window chrome (`chrome`)**: `titleBar` (`"windows"` | `"macos"` traffic lights), `backdrop` (`"mica"` | `"acrylic"` frosted blur | `"tabbed"` | `"solid"`), `corners` (`"round"` | `"roundSmall"` | `"square"`).
- **Parametric geometry (`geometry`)**: corner radii (`cardRadius`, `buttonRadius`, `dialogRadius`, `popupRadius`, `inputRadius`, `segmentRadius`, `menuItemRadius`) and paddings/borders.
- **Custom art slots (`art`) & image brushes**: replace the brand mark, radar hub icon, per-device icons (`phone`, `tablet`, `laptop`, `desktop`, `default`), window background, and radar artwork via `asset://...`.
- **Sandboxed `styles.xaml`**: override any control or menu style (`WinCard`, `WinButton`, `WinPrimary`, `WinToggle`, `Pivot`, `Segment`, `SegmentBox`, `ModeCard`, `WinTextBox`, `WinCombo`, `WinContextMenu`, `WinMenuItem`, `TrayMenuPanel`, `TrayMenuItem`, `AskBubble`, `ScrollBar`, `MacTrafficDot`). A strict XML AST whitelist blocks XAML RCE gadgets, external URIs, DTDs, and arbitrary CLR namespaces.

## Sharing a theme in the store

Send a pull request to [`Windrop-store`](https://github.com/HEMA-SATYA-NIKHIL/Windrop-store) adding `themes/<id>/`:

- `<id>.nekotheme` — the id must be the one in its `theme.json`, not a built-in id, and `theme.json` needs an `author`;
- `preview.png` (or `.jpg` / `.webp`, at most 2 MB) — shown on the store card.

Run `Windrop.exe --validate-theme <id>.nekotheme` before sending it. The store accepts only `theme.json`, `styles.xaml`, images in `assets/` and `.ttf` / `.otf` in `fonts/` — no scripts or programs. After the maintainer merges it, the store's CI lists it in the signed `index.json`, and it then appears in **Settings → Store → Themes**.

## Authoring with AI or CLI

Invoke the repo's **`create-theme`** skill (`.agents/skills/create-theme/SKILL.md`), check the full token & template guide in [`.agents/skills/create-theme/references/token-reference.md`](../.agents/skills/create-theme/references/token-reference.md), or inspect the built-in reference packs in [`app/client/Themes/`](../app/client/Themes/) (especially `macos.nekotheme` + `macos.styles.xaml`).

```powershell
# Validate JSON/ZIP structure, assets, XAML sandbox, and all 70+ tokens (light + dark)
Windrop.exe --validate-theme .\my-theme.nekotheme

# Render off-screen PNG snapshots of all 35 UI states with your theme
Windrop.exe --snapshot .\preview --theme .\my-theme.nekotheme --lang zh
```


