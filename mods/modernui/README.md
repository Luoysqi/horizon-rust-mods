# ModernUI (Rust) - Essentials

Source-based client subset of [ModernUI Unofficial Port](https://github.com/Huziyang520/ModernUI-Unofficial-Port) (LGPL-3.0-or-later, revision `61a1668`) for Horizon / Minecraft 26.4.1. It is not the full ModernUI framework.

## Ported from upstream source

- Client `ConfigImpl` defaults: `blurEffect = true`, `additionalBlurEffect = false`, background color `#99000000`, `blurRadius = 7`, background animation duration 200 ms (stored/defaulted), `framerateInactive = 60`.
- `BlurHandler` screen background: blurs only when `blurEffect` and `additionalBlurEffect` are enabled and radius >= 1; default ChatScreen blacklist; draws `#99000000` over Horizon's menu blur. Vanilla screens are unblurred by default, matching upstream `additionalBlurEffect = false`.
- `MixinFramerateLimitTracker`: when unfocused and `framerateInactive != 0`, caps FPS to `min(framerateInactive, current limit)`; 0 disables.
- `UIManager.applyZoomFrame`: hold `C` while no screen is open, FOV × 0.25 (4x), smooth camera enabled, matching the upstream default `zoom = true`.

## Known gaps

- The full view/widget system, Unicode text layout engine, Arc3D renderer, SDF/emoji fonts, custom screens, rounded tooltips, window mode/GUI-scale overrides, inventory pause, shader packs and config migration are not implementable through Horizon's public mod API and are not included.
- Horizon exposes one game blur (no Gaussian radius control), so `blurRadius` and animation duration cannot be applied to the blur kernel/animation; they are kept as validated settings.
- The upstream `overrideVanillaBlur` and `blurBlacklist` class reflection are replaced by the default ChatScreen exclusion.
- Native-route source bundle: the Horizon launcher compiles it into the selected native instance. Unit tests, `cargo check` and `cargo horizon-mod check` pass; no live Horizon play-test was possible.
