# Rusty Footsteps

An **original** client-side footstep mod for Horizon (Minecraft 26.4.1). It adds small, quiet vanilla-sound details to the player's steps.

> **Why not a Presence Footsteps port?** Presence Footsteps is licensed under **PolyForm Shield 1.0.0**. Its Noncompete terms do not allow publishing a competing port, even on another platform or for free. This project therefore uses no Presence Footsteps code, sounds, mappings or other assets and is not named after it. If you need the full Presence Footsteps experience, use the original Java mod in Java Edition.

## Features

- **Subtle step pitch variation** (`0.94x–1.06x`) so repeated steps sound less mechanical.
- **Volume multiplier** (0.5x–1.5x).
- **Quiet layered details** on top of vanilla steps:
  - chests / trapped chests / ender chests — occasional quiet creak (`block.chest.open` at low volume and higher pitch);
  - tall grass, ferns, vines, grass — occasional dry rustle (`block.grass.break`, quiet);
  - magma blocks — occasional low lava pop;
  - amethyst blocks/clusters — occasional chime;
- **Wooden piston heads**: stepping on a piston head is replaced with the vanilla wooden step sound, while piston bodies keep their stone step.
- All features can be toggled on the mod's page in **Options > Mods**.

## What is not included

Dedicated custom footstep audio, community sound packs, per-entity footsteps (shulkers, boats, armour stands), and the large block-to-material map of Presence Footsteps are not part of this original mod. It covers only the local player's steps through Horizon's `entity_footstep` hook.

## Build

```sh
cargo horizon-mod build --wasm
# target/horizon-mod/rustyfootsteps.hmod
```

Original code for this repository; see `NOTICE`.
