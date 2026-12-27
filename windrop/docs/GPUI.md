# GPUI dependencies and linking exception

The Windows desktop client [`Windrop-gpui`](https://github.com/HEMA-SATYA-NIKHIL/Windrop/blob/main/rust/crates/Windrop-gpui/Cargo.toml) (installed as `Windrop.exe`) uses [GPUI 0.2.2](https://docs.rs/crate/gpui/0.2.2) with `default-features = false`. The client remains [GPL-2.0-only](https://github.com/HEMA-SATYA-NIKHIL/Windrop/blob/main/LICENSE). GPUI is [Apache-2.0](GPUI-LICENSE-APACHE.txt), copyright 2022–2025 Zed Industries, Inc.

| Relative to `gpui` | Normal | Proc-macro path | Build path | Total |
| --- | ---: | ---: | ---: | ---: |
| GPUI itself | 1 | 0 | 0 | 1 |
| Direct | 45 | 3 | 1 | 49 |
| Transitive | 309 | 44 | 20 | 373 |

## GPUI family

All eleven crates below are version **0.2.2**, licensed under **Apache-2.0**.

| Path | Packages |
| --- | --- |
| UI framework | `gpui` |
| Direct libraries | `gpui_collections`, `gpui_http_client`, `gpui_refineable`, `gpui_semantic_version`, `gpui_sum_tree`, `gpui_util` |
| Direct procedural macros | `gpui-macros`, `gpui_util_macros` |
| Transitive via macros | `gpui_derive_refineable`, `gpui_perf` |

Other Apache-2.0-only packages: `stacksafe 0.1.4`, `stacksafe-macro 0.1.4`, `sync_wrapper 1.0.3`. See the [inventory](GPUI-dependencies.csv) for compound terms such as `ring 0.17.14` (`Apache-2.0 AND ISC`).

## GPLv2 linking exception

As a special exception to the GNU General Public License version 2, the copyright holders of the GPL-2.0-only Windrop code incorporated into the `Windrop-gpui` desktop client, including the portions of Windrop workspace libraries used by that client, give you permission to:

- build and link that client, statically or dynamically, with GPUI 0.2.2 and the Apache-2.0-licensed portions of the dependencies identified by name and version in the [accompanying inventory](GPUI-dependencies.csv); and
- copy and distribute the resulting combination in source or object form with those Apache-2.0 portions remaining under their own terms.

In all other respects, you must comply with GPLv2 for the covered Windrop code, including its corresponding source obligations, and with all applicable third-party licenses and notices. This exception does not relicense third-party code or extend to unrelated dependencies, drivers, radio backends or separate programs. If you modify the covered code, you may extend this exception to your changes, but are not required to do so.

## Installed files

The Rust installer places this notice, [GPUI-LICENSE-APACHE.txt](GPUI-LICENSE-APACHE.txt), [GPUI-dependencies.csv](GPUI-dependencies.csv) and `Windrop-GPL-2.0.txt` together in `licenses\`. ZIP support is separate from GPUI: `zip 2.6.1` uses `flate2` for DEFLATE without enabling `zopfli`.

## Inventory scope

The [423 rows](GPUI-dependencies.csv) cover only the `Windrop-gpui → gpui` subtree of the [Windows CI desktop build](https://github.com/HEMA-SATYA-NIKHIL/Windrop/blob/main/.github/workflows/build.yml), not all of `Windrop.exe`. A build dependency is not necessarily part of the distributed binary.

From the repository root, select the `1gpui` subtree under `0Windrop-gpui` in this output. Repeat with `--edges normal` and `--edges normal,no-proc-macro` to distinguish build and macro paths. Review the inventory and exception when updating the lockfile.

```sh
cargo tree --locked --manifest-path rust/Cargo.toml --target x86_64-pc-windows-msvc -p Windrop-desktop -p Windrop-gpui -p Windrop-mta -p Windrop-localsend -p Windrop-quickshare -p Windrop-xiaomi --edges normal,build --no-dedupe --prefix depth --format '{p}|{l}'
```

