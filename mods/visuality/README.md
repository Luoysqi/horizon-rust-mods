# Visuality (Rust)

Source-based Horizon port of [Visuality](https://github.com/PinkGoosik/visuality) (MIT, revision `157eac6`) for Minecraft 26.4.1.

## Ported from upstream source

- All 13 particle types: block `sparkle`, `soul`, `charge`, `water_circle`, 3 slime blob sizes, `bone`, `wither_bone`, `feather`, `cold_feather`, `warm_feather`, `emerald`.
- Default settings matching `VisualityConfig`: slime / charge / sparkle / soul / water circles / hit particles / shiny armor / shiny blocks, water density 10, radius 16, colored true.
- Shiny blocks from the default tags `#minecraft:gold_ores`, `#minecraft:diamond_ores`, `#minecraft:emerald_ores` and `minecraft:amethyst_cluster`, emitted on exposed block faces (`BlockMixin`).
- Soul particles above `soul_sand` / `soul_soil` and while sprinting over them.
- Hit particles from the default entity list (`skeleton`/`skeleton_horse`/`stray` → bone, `wither_skeleton` → wither bone, `chicken` → feather, `villager`/`zombie_villager` → emerald) with the upstream 10-tick victim cooldown.
- Shiny armor sparkles for the default golden/diamond armor pieces, hiding the local player in first person and accounting for sneaking height.
- Slime blobs selected by slime size (1 / 2 / other) and water circles under rain when the player is not underwater.

## Known gaps in the Horizon API

- Charged creeper detection: the client entity API exposes no powered flag, so charge particles only appear if the entity carries a `powered` tag.
- Client mixins cannot redirect vanilla particle spawns; slime blob / hit timing is driven from client tick and uses deterministic sampling instead of replacing vanilla's particle calls one-for-one.
- Custom hit-particle entries support the `entity/visuality:particle` form; item tag queries for armor entries are unavailable.
- Water circle color uses the upstream blue tint instead of sampling biome water color; animation duration/pose captured by upstream particles is handled by the game's particle renderer.
- Native-route source bundle: compiled by the Horizon launcher. Unit tests, `cargo check` and `cargo horizon-mod check` pass; no live Horizon play-test was possible.
