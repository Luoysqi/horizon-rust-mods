# Visuality (Rust)

Client-side cosmetic particles for **Horizon (Minecraft 26.4.1)**. Ported from [Visuality](https://github.com/PinkGoosik/visuality) with its MIT-licensed particle textures and sprite definitions.

## Features

- **Crystal / shiny block sparkles** around amethyst clusters and buds, budding amethyst, amethyst blocks, end rods, beacons, diamond/emerald blocks, sea lanterns and glowstone.
- **Soul particles** rising from soul sand, soul soil and soul fire.
- **Slime blobs** in three sizes when slimes or magma cubes land.
- **Water circles** around a player moving in water, with color, density and radius settings.
- **Entity hit particles**: a burst of `sparkle` and `charge` sprites when a nearby tracked living entity is hurt.
- All toggles and values live on the mod's page in **Options > Mods**.

## Differences from the original

- **Charged creeper orbiting particles and sparkling armor are not ported.** Horizon's client API does not expose tracked entities' NBT/charged flag on the client, and there is no equipment sparkle pass in this port.
- The hit-particle entity allow-list and slime color picker from the Java config are not present; hits are emitted for nearby tracked living entities and slime blobs use the original textures.
- Sparkle blocks are a fixed list (the original also supports a configurable block list).
- Ambient block particles are picked with a deterministic hash on vanilla's `block_animate_tick` samples; frequencies are adapted, not copied.
- Uses Horizon's own settings screen instead of Mod Menu / Cloth Config.
- Unit tests cover trigger rules; no live Horizon play-test was possible in the build environment.

## Assets and licence

Particle textures, particle JSON files, icon and translation files are taken from Visuality (MIT, Copyright (c) 2021 Alexey Belyaev); see `LICENSE.visuality` and `NOTICE`. Rust code in `src/` is new.

## Build

```sh
cargo horizon-mod build --wasm
# target/horizon-mod/visuality.hmod
```
