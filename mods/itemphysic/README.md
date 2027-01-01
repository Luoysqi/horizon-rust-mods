# ItemPhysic (Rust)

Source-based Horizon port of [ItemPhysic](https://github.com/CreativeMD/ItemPhysic) (LGPL-3.0-or-later, revision `9594350`) for Minecraft 26.4.1.

## Ported from upstream source

- `ItemPhysicConfig` defaults: `swimming_items`, `burning_items`, `undestroyable_items`, `vanilla_flow_behavior`, `vanilla_rendering`, `vanilla_rendered`.
- `ItemPhysicServer.updatePre` fluid force: swim items use `min(0.04, 0.1 - vy)` while `vy < 0.1`; other items get `-0.02 / viscosity`; fast-sinking items (`vy < -0.1`) get `vy *= 0.8`; lava uses viscosity 2.
- Horizontal fluid damping `1 / (1.2 * viscosity)` unless vanilla flow behavior is enabled.
- Non-burning items are extinguished; undestroyable items are protected; non-burnable lava items cancel their vanilla tick to avoid lava destruction.
- Dropped-item rendering (`ItemEntityRendererMixin`): default item is laid flat (X 90°, entity yaw), offset by bob offset, and uses ground display context unless vanilla rendering is selected or the item is listed in `vanilla_rendered`.
- Material matching follows the upstream material/tag classes (wood, planks, logs, wool, leaves, flowers, ice, snow, soft plant items, extra burning list).

## Known gaps in the Horizon API

- Custom pickup ranges, custom throw charging, pickup tooltips, cactus damage immunity, fall sounds and block offset rendering are not ported (no corresponding public hooks; an entity tick/mixin would be required).
- Vanilla fluid force cannot be cancelled from the public tick hook, so horizontal damping is applied on top of vanilla flow.
- Burning damage ticks are omitted because item-entity damage cancellation is not exposed; only extinguish/undestroyable/lava protection is applied.
- The renderer reads the entity's synced pitch/yaw instead of maintaining the original per-frame rotation accumulator.
- Native-route source bundle: the Horizon launcher compiles it into the selected native instance. Unit tests, `cargo check` and `cargo horizon-mod check` pass; no live Horizon play-test was possible.
