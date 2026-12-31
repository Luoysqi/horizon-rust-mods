# ItemPhysic (Rust)

Dropped-item physics and presentation for **Horizon (Minecraft 26.4.1)**, ported in behaviour from [ItemPhysic](https://github.com/CreativeMD/ItemPhysic).

## Features

- **Floating and sinking items**: wooden, plant-fibre, wool and similar items get buoyancy in water; stone, metal and other dense items get a small sinking push.
- **Only burnable items burn**: non-burnable items are extinguished and protected from lava/fire destruction; burnable items keep vanilla behaviour.
- **Configurable despawn time** from 300 to 1800 seconds (vanilla 300; longer lifetimes are added through `item_expire`).
- **Still ground pose**: dropped items stop bobbing and spinning on the client, keep a fixed varied yaw, and can be scaled (0.5x–2.0x). Gameplay ticking, pickup and collision stay vanilla.
- Configuration file: `config/itemphysic-common.toml`.

```toml
floating_items = true
burnable_only = true
enhanced_animation = true
item_scale = 1.0
despawn_time_seconds = 300
```

## Differences from the original

- **Custom pickup, custom throw, pickup tooltips, igniting items, cactus immunity and custom despawn under 300 seconds are not ported.** Vanilla pickup/throw remain; `item_expire` can only extend lifetime, so values below 300 s add nothing.
- Material classes are a compact built-in keyword table for vanilla items and common modded naming patterns, not a full density/material table. Unknown items default to sinking and non-burnable.
- Non-burnable items inside lava have their tick paused to prevent vanilla's unconditional item destruction; they resume if the lava moves away.
- The ground animation is a still item at a fixed yaw with an optional scale, not the original's full per-item animation model.
- Uses a single TOML file instead of CreativeCore's config UI and does not require CreativeCore or IGCM.
- Unit tests cover parsing and material rules; no live Horizon play-test was possible in the build environment.

## Credits

Original authors: CreativeMD and contributors. Original licence: LGPL-3.0-or-later (see `LICENSE.itemphysic`, `NOTICE`). The icon and language files are from the original project; the Rust code is new.

## Build

```sh
cargo horizon-mod build --wasm
# target/horizon-mod/itemphysic.hmod
```
