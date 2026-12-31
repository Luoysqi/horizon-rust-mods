# Horizon Rust Mods

This is an AI-built repository that ports some mods into Rust mods. Future updates are not guaranteed.

Target: **Horizon (Minecraft: Java Edition 26.4.1 in Rust)**, pinned to signed SDK build `b7fad5b4222906033b3a3621924169e9256b1eee`.

## Original repositories

- Visuality — https://github.com/PinkGoosik/visuality
- Zoomify — https://github.com/isXander/Zoomify
- ItemPhysic — https://github.com/CreativeMD/ItemPhysic
- ModernUI Unofficial Port — https://www.curseforge.com/minecraft/mc-mods/modernui-unofficial-port
- No Resource Pack Warnings — https://github.com/SpaceWalkerRS/no-resource-pack-warnings

## Mods

| Mod | Folder | Package | Notes |
| --- | --- | --- | --- |
| Visuality (Rust) | `mods/visuality` | `visuality.hmod` | Source-based port of Visuality particles (rev 157eac6). |
| Zoomify (Rust) | `mods/zoomify` | `zoomify.hmod` | Source-based port of Zoomify settings, transitions, interpolators and ZoomHelper (rev 9254ed2). |
| ItemPhysic (Rust) | `mods/itemphysic` | `itemphysic.hmod` | Source-based port of ItemPhysic fluid physics, burn rules and flat item rendering (rev 9594350). |
| ModernUI (Rust) - Essentials | `mods/modernui` | `modernui.hmod` | Client subset from upstream rev 61a1668: screen blur/background, inactive FPS cap, C-key zoom. |
| No Resource Pack Warnings (Rust) | `mods/nrpw` | `nrpw.hmod` | Native-route mod with two tiny mixins on the pack-list entry builders. |

Each mod folder has its own README with features, settings, build instructions and a **Differences from the original** section. Build artifacts are attached to GitHub Releases by `.github/workflows/release.yml`.

## Building

Install the mod tool from the pinned Horizon revision, then inside a mod folder run:

```sh
cargo install --locked --git https://github.com/horizon-rust/horizon --rev b7fad5b4222906033b3a3621924169e9256b1eee cargo-horizon-mod
cd mods/zoomify
cargo horizon-mod build --wasm     # WebAssembly mods
cd ../nrpw
cargo horizon-mod build            # native-route mod
```

The finished package is `target/horizon-mod/<id>.hmod`.

## Credits and licences

Original projects, authors and licences are listed in each mod's `NOTICE` and licence file. Original authors did not make these ports and do not support them; report problems about these ports in this repository.
