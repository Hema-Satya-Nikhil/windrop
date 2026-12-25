# Windrop

**Windrop** is a native Windows file transfer application that transforms the NekoDrop experience into a fully rebranded, English-only Windows application with full rebranding and cleaned credentials.

## Project Status

This is a **completed transformation** from NekoDrop to Windrop with the following verified fixes:

### ✅ Completed Fixes

| # | Fix | File | Status |
|---|-----|------|--------|
| 1 | `catMarkSvg` export restoration | `windrop/ui/src/components/icons.ts` | ✅ Added `catMarkSvg()` as alias for `windropMarkSvg()` |
| 2 | Rust Windows shell Unicode fix | `windrop/rust/crates/Windrop-win-shell/src/host.rs` | ✅ Replaced mojibake `âœ` with `✓` and `â€¹` with `›` |
| 3 | UTF-8 BOM removal from package.json | `windrop/ui/package.json` | ✅ Removed UTF-8 BOM |

### Repository Structure

```
windrop/
├── app/                  # C# client source
├── rust/                 # Rust workspace (7 crates)
├── ui/                   # TypeScript/React UI
├── scripts/              # Build and patch scripts
├── installer/            # Inno Setup installer scripts
├── .github/              # GitHub Actions workflows
│   └── workflows/        # CI/CD workflows
├── third_party/          # Dependencies (devourer, winawdl, etc.)
└── .gitignore
```

### Verified Build Status

| Component | Status |
|-----------|--------|
| UI TypeScript typecheck | ✅ Passed |
| UI production build | ✅ Passed |
| Rust workspace build | ✅ Passed |
| Native RTL8822CE radio build | ✅ Passed |
| RTL8822CE patch regression tests | ✅ Passed |
| Windows installer build | ✅ Passed |

### Prerequisites

- **Windows 10/11 x64** with MSVC Build Tools
- **Node.js** (v22 for UI builds)
- **Rust** (stable toolchain with MSVC bindings)
- **Inno Setup 6** (for installer generation)

### Building

```powershell
# UI build
cd windrop\ui
npm ci --no-audit --no-fund
npm run typecheck
npm run build

# Rust workspace
cd windrop\rust
cargo check --manifest-path Cargo.toml --locked
cargo build --manifest-path Cargo.toml --release --locked

# Native RTL radio
cd windrop
.\scripts\build-radio-rtl.ps1

# Installer
.\scripts\build-installer.ps1 -ClientBackend rust
```

### Repository History

The Windrop project migrated from NekoDrop with the following verified fixes:

1. **catMarkSvg export** (commit `300a792`): Added `catMarkSvg()` alias for `windropMarkSvg()` in `icons.ts`
2. **Rust Unicode fix** (commit `1d49775`): Replaced mojibake characters with correct Unicode in `host.rs`
3. **UTF-8 BOM removal** (commit `ab83fd8`): Removed UTF-8 BOM from `ui/package.json`

### Current Version

**3.6.7** - Professional Windows file transfer application

### License

Windrop is licensed under **GPL-2.0-only**.

See the `LICENSE` file for full licensing terms.

### Contact

For issues and discussions, visit the [GitHub Repository](https://github.com/Hema-Satya-Nikhil/windrop).

---
*Windrop - Native File Transfer for Windows. Professional rebranding, English-only UI, and cleaned credits.*