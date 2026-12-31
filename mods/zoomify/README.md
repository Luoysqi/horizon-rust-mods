# Zoomify (Rust)

A configurable zoom mod for **Horizon (Minecraft 26.4.1)**, built on Horizon's typed `zoom`, input, FOV and HUD hooks.

## Features

- **Hold zoom** on `C` (rebindable in Options > Controls).
- **Toggle zoom** and **Secondary zoom** keybinds (unbound by default).
- **Scroll zoom** while zooming, with a configurable step count and multiplier.
- **14 easing curves** with separate zoom-in and zoom-out durations.
- **Relative mouse sensitivity** scaled by the zoom factor.
- **Hand FOV** follows the world zoom when enabled.
- **Secondary zoom** has its own amount, timings and optional HUD hiding.
- Every setting is on the mod's page in **Options > Mods**.

## Differences from the original

- Spyglass override/combine modes, spyglass overlay/sound options, cinematic camera smoothing, relative view bobbing, keybind-scrolling mode and automatic conflicting-keybind unbinding are **not ported**: Horizon's `zoom` hook does not expose those controls, and the spyglass view still wins over mod zoom.
- Configuration uses Horizon's native mod settings page instead of YACL; the config file name and preset/migration actions are therefore absent.
- Secondary zoom and toggle zoom default to unbound keys instead of guessing extra defaults. Hold zoom stays on `C`.
- Default values, transition curves (including the 1023-normalised exponential curves) and the main zoom state logic are translated from upstream `ZoomifySettings.kt`, `TransitionType.kt` and `ZoomHelper.kt` at revision `9254ed2`.
- Verified by unit tests only in this repository; see the release notes for build status. No gameplay test on a running Horizon instance was possible in the build environment.

## Build

```sh
cargo horizon-mod build --wasm
# target/horizon-mod/zoomify.hmod
```

Pinned API build: `b7fad5b4222906033b3a3621924169e9256b1eee`. Original: https://github.com/isXander/Zoomify (LGPL-3.0-only; see `LICENSE.zoomify` and `NOTICE`).
