# No Resource Pack Warnings (Rust)

Removes the red "outdated pack" border and the incompatible-pack confirmation dialog from Horizon's **Resource Packs** screen.

This is a **native-route** mod (not WebAssembly): Horizon's public mod API has no hook for pack compatibility or the pack-screen confirmation state, so the mod uses two tiny `RETURN` mixins that present each entry built for the Resource Packs list as `Compat::Compatible`:

- `horizon_client::game::packs::info`
- `horizon_client::game::packs::pack_infos` (all listed entries, including downloaded server/world packs)

The target functions, module path and `PackInfo`/`Compat` fields were checked against the pinned build data for `b7fad5b4222906033b3a3621924169e9256b1eee`.

## Differences from the original

- **Resource Packs screen only.** Data-pack entries built by Horizon's separate data-pack store (`horizon-client-render`) are not changed, so the world Data Packs screen may still show its warning colouring.
- Native-route mods are tied to one exact Horizon build; moving to another build needs a rebuild and a check of the mixin targets.
- The original mod's "skip the pop-up" behaviour is achieved indirectly: since no entry is incompatible, the confirmation screen is never opened.
- Pack loading itself is unchanged: this hides warnings, it does not make an incompatible pack load correctly.

## Build

```sh
cargo horizon-mod build
# writes target/horizon-mod/nrpw.hmod, then reports that mixins are built by the launcher
```

`cargo horizon-mod build` writes the native package and exits with an error saying direct builds do not apply `[[native.mixin]]` yet; the generated `.hmod` is still complete. Install it through Horizon's launcher (native mods section), which compiles the helpers against the pinned 26.4.1 build. Original: https://github.com/SpaceWalkerRS/no-resource-pack-warnings (MIT; see `LICENSE.nrpw`, `NOTICE`).
