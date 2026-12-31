# ModernUI (Rust) - Essentials

A focused, honest subset of [ModernUI](https://www.curseforge.com/minecraft/mc-mods/modernui-unofficial-port) for **Horizon (Minecraft 26.4.1)**. It ports three client-side quality features that Horizon's API can express; it is **not** a replacement for the full ModernUI framework.

## Features

- **Frosted screen backgrounds**: on in-game screens, asks the game for its menu blur, paints a soft dark blue tint over it and suppresses the flat vanilla gradient. If blur is unavailable (menu blur off, no budget left), the vanilla gradient stays.
- **Inactive window FPS cap** (5–120 FPS, default 30).
- **Skip rendering while minimized** through the `framerate_limit` hook's zero-limit path; ticks continue.
- **Smooth zoom** on `C` (rebindable), default 4x, toggleable, configurable 2x–8x and smooth/non-smooth.
- Settings live on the mod's page in **Options > Mods**.

## Differences from the original

This is **ModernUI Essentials**, not the full mod:

- The Java view/widget system, Unicode text layout engine, Arc3D renderer, SDF/emoji font pipeline, custom pause/settings/mod screens, rounded tooltip borders, adaptive tooltip styling, shader packs, window-mode controls and configuration migration are **not ported**.
- Inventory pause, title-screen/mods-list redesigns and other mixin-driven UI replacements are absent.
- Screen blur depends on Horizon's `apply_screen_blur` and the player's menu blur setting; it uses the game's own blur, not a custom Gaussian post chain.
- Zoom has no relative sensitivity or scroll-wheel steps (use Zoomify if those are needed).
- The original mod's `modernui` config file/format is not read; all settings are Horizon mod settings.
- Unit tests cover the numeric rules; no live Horizon play-test was possible in the build environment.

## Credits

Original framework by BloCamLimb; unofficial port by Huziyang520, DragonHua and contributors. LGPL-3.0-or-later; see `LICENSE.modernui` and `NOTICE`. No original source, shaders or assets are included.

## Build

```sh
cargo horizon-mod build --wasm
# target/horizon-mod/modernui.hmod
```
