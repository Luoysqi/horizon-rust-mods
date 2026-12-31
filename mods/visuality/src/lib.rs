//! Visuality (Rust) for Horizon — source-based translation of PinkGoosik's Visuality.
//! Original: https://github.com/PinkGoosik/visuality (MIT), revision 157eac6.
#![forbid(unsafe_code)]

mod rules;

use mod_api::{
    BlockAnimateTickEvent, BlockKey, ClientHost, ClientLivingHurtEvent, ClientTickPostEvent,
    EquipmentSlot, Hooks, ParticleKey, ParticleOptions, Registrar, RegistrationContext,
};
use rules::HitParticle;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

#[derive(Clone, Copy, Debug, Default)]
struct Keys {
    sparkle: Option<ParticleKey>,
    soul: Option<ParticleKey>,
    charge: Option<ParticleKey>,
    water_circle: Option<ParticleKey>,
    slime: [Option<ParticleKey>; 3],
    bone: Option<ParticleKey>,
    wither_bone: Option<ParticleKey>,
    feather: Option<ParticleKey>,
    cold_feather: Option<ParticleKey>,
    warm_feather: Option<ParticleKey>,
    emerald: Option<ParticleKey>,
}

#[derive(Clone, Debug)]
struct Config {
    slime: bool,
    charge: bool,
    sparkle: bool,
    soul: bool,
    water: bool,
    water_colored: bool,
    water_density: i32,
    water_radius: i32,
    hit_particles: bool,
    shiny_armor: bool,
    shiny_blocks: bool,
    hit_entries: Vec<String>,
    armor_entries: Vec<String>,
    shiny_entries: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            slime: true,
            charge: true,
            sparkle: true,
            soul: true,
            water: true,
            water_colored: true,
            water_density: 10,
            water_radius: 16,
            hit_particles: true,
            shiny_armor: true,
            shiny_blocks: true,
            hit_entries: rules::DEFAULT_HIT_PARTICLES.iter().map(|s| s.to_string()).collect(),
            armor_entries: rules::DEFAULT_SHINY_ARMOR.iter().map(|s| s.to_string()).collect(),
            shiny_entries: rules::DEFAULT_SHINY_BLOCKS.iter().map(|s| s.to_string()).collect(),
        }
    }
}

impl Config {
    fn read(host: &dyn ClientHost) -> Self {
        let d = Self::default();
        let b = |key: &str, fallback: bool| host.setting_bool(key).unwrap_or(fallback);
        let list = |key: &str, fallback: &[String]| host.setting_text_list(key).unwrap_or_else(|| fallback.to_vec());
        let density = host
            .setting_f64("water_circles.density")
            .map(|v| if v.is_finite() { v.round() as i32 } else { d.water_density })
            .unwrap_or(d.water_density)
            .clamp(0, 64);
        let radius = host
            .setting_f64("water_circles.radius")
            .map(|v| if v.is_finite() { v.round() as i32 } else { d.water_radius })
            .unwrap_or(d.water_radius)
            .clamp(0, 64);
        Self {
            slime: b("slime_enabled", d.slime),
            charge: b("charge_enabled", d.charge),
            sparkle: b("sparkle_enabled", d.sparkle),
            soul: b("soul_enabled", d.soul),
            water: b("water_circles.enabled", d.water),
            water_colored: b("water_circles.colored", d.water_colored),
            water_density: density,
            water_radius: radius,
            hit_particles: b("hit_particles_enabled", d.hit_particles),
            shiny_armor: b("shiny_armor_enabled", d.shiny_armor),
            shiny_blocks: b("shiny_blocks_enabled", d.shiny_blocks),
            hit_entries: list("hit_particle_entries", &d.hit_entries),
            armor_entries: list("shiny_armor_entries", &d.armor_entries),
            shiny_entries: list("shiny_block_entries", &d.shiny_entries),
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Spawn {
    kind: u8, // 0 sparkle 1 soul 2 charge 3 water 4 small slime 5 medium 6 big 7 bone 8 wither_bone 9 feather 10 cold_feather 11 warm_feather 12 emerald
    at: [f64; 3],
    velocity: [f64; 3],
}

#[derive(Default)]
struct State {
    tick: u64,
    hit_cooldowns: HashMap<u32, i64>,
    last_player_pos: Option<[f64; 3]>,
}

#[derive(Default)]
struct Mod {
    keys: Mutex<Keys>,
    state: Mutex<State>,
    counter: AtomicU64,
    soul_blocks: OnceLock<[BlockKey; 2]>,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

fn register_settings(reg: &mut dyn Registrar) -> Result<(), String> {
    let specs = [
        mod_api::SettingSpec::toggle("slime_enabled", "visuality.setting.slime", true),
        mod_api::SettingSpec::toggle("charge_enabled", "visuality.setting.charge", true),
        mod_api::SettingSpec::toggle("sparkle_enabled", "visuality.setting.sparkle", true),
        mod_api::SettingSpec::toggle("soul_enabled", "visuality.setting.soul", true),
        mod_api::SettingSpec::toggle("water_circles.enabled", "visuality.setting.water_circles", true),
        mod_api::SettingSpec::toggle("water_circles.colored", "visuality.setting.water_circles_colored", true),
        mod_api::SettingSpec::range("water_circles.density", "visuality.setting.water_circles_density", 0.0, 64.0, 1.0, 10.0),
        mod_api::SettingSpec::range("water_circles.radius", "visuality.setting.water_circles_radius", 0.0, 64.0, 1.0, 16.0),
        mod_api::SettingSpec::toggle("hit_particles_enabled", "visuality.setting.hit_particles", true),
        mod_api::SettingSpec::toggle("shiny_armor_enabled", "visuality.setting.shiny_armor", true),
        mod_api::SettingSpec::toggle("shiny_blocks_enabled", "visuality.setting.shiny_blocks", true),
        mod_api::SettingSpec::text_list(
            "hit_particle_entries",
            "visuality.setting.hit_particle_entries",
            rules::DEFAULT_HIT_PARTICLES.iter().copied(),
            96,
        ),
        mod_api::SettingSpec::text_list(
            "shiny_armor_entries",
            "visuality.setting.shiny_armor_entries",
            rules::DEFAULT_SHINY_ARMOR.iter().copied(),
            96,
        ),
        mod_api::SettingSpec::text_list(
            "shiny_block_entries",
            "visuality.setting.shiny_block_entries",
            rules::DEFAULT_SHINY_BLOCKS.iter().copied(),
            96,
        ),
    ];
    for spec in specs {
        let key = spec.key.clone();
        reg.register_setting(spec).map_err(|e| format!("{key}: {e}"))?;
    }
    Ok(())
}

impl Mod {
    fn emit(&self, host: &mut dyn ClientHost, spawns: &[Spawn], cfg: &Config) {
        let k = *lock(&self.keys);
        for s in spawns {
            let key = match s.kind {
                0 => k.sparkle,
                1 => k.soul,
                2 => k.charge,
                3 => k.water_circle,
                4 => k.slime[0],
                5 => k.slime[1],
                6 => k.slime[2],
                7 => k.bone,
                8 => k.wither_bone,
                9 => k.feather,
                10 => k.cold_feather,
                11 => k.warm_feather,
                _ => k.emerald,
            };
            let Some(key) = key else { continue };
            let options = if s.kind == 3 && cfg.water_colored {
                let mut options = ParticleOptions::simple(key);
                options.color = [0.25, 0.45, 0.85, 0.8];
                options
            } else {
                ParticleOptions::simple(key)
            };
            host.add_particle(&options, s.at, s.velocity);
        }
    }

    fn is_shiny_block(&self, host: &dyn ClientHost, key: BlockKey, cfg: &Config) -> bool {
        let id = key.id(host);
        for entry in cfg.shiny_entries.iter().map(|s| s.trim()).filter(|s| !s.is_empty()) {
            if entry.starts_with('#') {
                let tag = entry.trim_start_matches('#').trim_start_matches("minecraft:");
                if host.block_in_tag(key, &format!("minecraft:{tag}")).unwrap_or(false) {
                    return true;
                }
            } else if rules::is_direct_shiny_block(entry, &id) {
                return true;
            }
        }
        false
    }

    fn is_shiny_armor(&self, host: &dyn ClientHost, entity: mod_api::EntityRef, cfg: &Config) -> bool {
        let Some(living) = host.living(entity) else { return false };
        for slot in [EquipmentSlot::Feet, EquipmentSlot::Legs, EquipmentSlot::Chest, EquipmentSlot::Head] {
            let Some(stack) = living.equipment(host, slot) else { continue };
            let id = stack.item().id(host);
            for entry in cfg.armor_entries.iter().map(|s| s.trim()).filter(|s| !s.is_empty()) {
                if !entry.starts_with('#') && entry == id {
                    return true;
                }
                if rules::is_default_shiny_armor(&id) && entry.starts_with('#') {
                    // No item-tag query in the current Horizon client API; keep default items working.
                    return true;
                }
            }
        }
        false
    }
}

fn state_is_air(host: &dyn ClientHost, state: mod_api::BlockState) -> bool {
    let id = state.block().id(host);
    matches!(id.as_str(), "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air")
}

fn direction_offset(d: usize) -> [i32; 3] {
    match d {
        0 => [0, -1, 0],
        1 => [0, 1, 0],
        2 => [0, 0, -1],
        3 => [0, 0, 1],
        4 => [-1, 0, 0],
        _ => [1, 0, 0],
    }
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, reg: &mut dyn Registrar, _cx: &RegistrationContext) {
        let mut k = lock(&self.keys);
        k.sparkle = Some(reg.particle_key("visuality:sparkle"));
        k.soul = Some(reg.particle_key("visuality:soul"));
        k.charge = Some(reg.particle_key("visuality:charge"));
        k.water_circle = Some(reg.particle_key("visuality:water_circle"));
        k.slime[0] = Some(reg.particle_key("visuality:small_slime_blob"));
        k.slime[1] = Some(reg.particle_key("visuality:medium_slime_blob"));
        k.slime[2] = Some(reg.particle_key("visuality:big_slime_blob"));
        k.bone = Some(reg.particle_key("visuality:bone"));
        k.wither_bone = Some(reg.particle_key("visuality:wither_bone"));
        k.feather = Some(reg.particle_key("visuality:feather"));
        k.cold_feather = Some(reg.particle_key("visuality:cold_feather"));
        k.warm_feather = Some(reg.particle_key("visuality:warm_feather"));
        k.emerald = Some(reg.particle_key("visuality:emerald"));
        drop(k);
        let _ = self.soul_blocks.set([reg.block_key("minecraft:soul_sand"), reg.block_key("minecraft:soul_soil")]);
        let _ = register_settings(reg);
    }

    fn block_animate_tick(&self, host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
        let cfg = Config::read(host);
        let block = event.state.block();
        let pos = event.pos;
        let id = block.id(host);
        let mut spawns = Vec::new();
        let counter = self.counter.fetch_add(1, Ordering::Relaxed);
        let Some(player) = host.local_player() else { return; };
        let Some(level) = player.level(host) else { return; };
        let rnd = |salt: u64| rules::unit(counter ^ pos[0] as u64 ^ ((pos[1] as u64) << 8) ^ ((pos[2] as u64) << 16), salt);

        // BlockMixin: soul particles above soul sand/soil (WITHER_SUMMON_BASE_BLOCKS).
        if cfg.soul && matches!(id.as_str(), "minecraft:soul_sand" | "minecraft:soul_soil") {
            if rnd(41) > 0.995 {
                let above = [pos[0], pos[1] + 1, pos[2]];
                let air = level.block_state(host, above).map(|s| state_is_air(host, s)).unwrap_or(false);
                if air {
                    spawns.push(Spawn {
                        kind: 1,
                        at: [
                            pos[0] as f64 + rnd(43) as f64,
                            pos[1] as f64 + 1.1,
                            pos[2] as f64 + rnd(47) as f64,
                        ],
                        velocity: [0.0; 3],
                    });
                }
            }
        }

        // BlockMixin: shiny block sparkles on exposed faces.
        if cfg.shiny_blocks && self.is_shiny_block(host, block, &cfg) {
            for d in 0..6 {
                let off = direction_offset(d);
                let neighbor = [pos[0] + off[0], pos[1] + off[1], pos[2] + off[2]];
                let non_solid = match level.block_state(host, neighbor) {
                    Some(s) => state_is_air(host, s) || host.state_outline(s).map(|o| o.is_empty()).unwrap_or(false),
                    None => true,
                };
                if non_solid && rnd(53 + d as u64) > 0.8 {
                    let axis = if off[0] != 0 { 0 } else if off[1] != 0 { 1 } else { 2 };
                    let mut x = rnd(59 + d as u64) as f64;
                    let mut y = rnd(61 + d as u64) as f64;
                    let mut z = rnd(67 + d as u64) as f64;
                    if axis == 0 { x = 0.5 + 0.5625 * off[0] as f64; }
                    if axis == 1 { y = 0.5 + 0.5625 * off[1] as f64; }
                    if axis == 2 { z = 0.5 + 0.5625 * off[2] as f64; }
                    spawns.push(Spawn {
                        kind: 0,
                        at: [pos[0] as f64 + x, pos[1] as f64 + y, pos[2] as f64 + z],
                        velocity: [0.0; 3],
                    });
                }
            }
        }
        if !spawns.is_empty() {
            self.emit(host, &spawns, &cfg);
        }
    }

    fn client_living_hurt(&self, host: &mut dyn ClientHost, event: &mut ClientLivingHurtEvent) {
        let cfg = Config::read(host);
        if !cfg.hit_particles {
            return;
        }
        let Some(kind_key) = event.entity.kind(host) else { return };
        let kind_id = kind_key.id(host);
        let mut chosen: Option<HitParticle> = None;
        for entry in cfg.hit_entries.iter().map(|s| s.trim()).filter(|s| !s.is_empty()) {
            if let Some((ent, particle)) = rules::parse_hit_entry(entry) {
                if ent == kind_id {
                    chosen = Some(particle);
                    break;
                }
            } else if let Some(particle) = rules::default_hit_particle(&kind_id) {
                chosen = Some(particle);
                break;
            }
        }
        let Some(particle) = chosen else { return };
        let Some(pos) = event.entity.position(host) else { return };
        let Some(dims) = event.entity.dimensions(host) else { return };
        let tick = {
            let mut st = lock(&self.state);
            let now = st.tick as i64;
            if let Some(until) = st.hit_cooldowns.get(&event.entity.id()).copied() {
                if now < until { return; }
            }
            st.hit_cooldowns.insert(event.entity.id(), now + rules::HIT_COOLDOWN_TICKS as i64);
            st.tick
        };
        let count = rules::default_hit_count(tick.wrapping_add(event.entity.id() as u64));
        let height = if dims[1] * 100.0 < 100.0 { 1.0 } else { dims[1] + 0.5 };
        let max = count.min(10);
        let mut spawns = Vec::new();
        for i in 0..=max {
            let seed = tick.wrapping_mul(31).wrapping_add(i as u64).wrapping_add(event.entity.id() as u64);
            let rand_y = (rules::unit(seed, 7) as f64 * height).floor() / 10.0;
            let kind = match particle {
                HitParticle::Bone => 7,
                HitParticle::WitherBone => 8,
                HitParticle::Feather => 9,
                HitParticle::Emerald => 12,
            };
            spawns.push(Spawn {
                kind,
                at: [pos[0], pos[1] + 0.2 + rand_y, pos[2]],
                velocity: [0.0; 3],
            });
        }
        self.emit(host, &spawns, &cfg);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        if host.is_paused() {
            return;
        }
        let Some(player) = host.local_player() else { return };
        let entity = player.entity();
        let Some(origin) = entity.position(host) else { return };
        let Some(level) = entity.level(host) else { return };
        let cfg = Config::read(host);
        let tick = {
            let mut st = lock(&self.state);
            st.tick = st.tick.wrapping_add(1);
            st.tick
        };
        let mut spawns: Vec<Spawn> = Vec::new();

        // CirclesOnWaterEvent: level tick, chooses around player, checks rain + water source + air above.
        if cfg.water && cfg.water_density > 0 && cfg.water_radius > 0 && tick % 2 == 0 {
            let underwater = entity.is_under_water(host).unwrap_or(false);
            if !underwater && level.is_raining(host) == Some(true) {
                let density = cfg.water_density;
                let radius = cfg.water_radius;
                let attempts = rules::water_circle_attempts(tick, density);
                for i in 0..=attempts {
                    let seed = tick.wrapping_mul(131).wrapping_add(i as u64);
                    let x = (rules::unit(seed, 11) * radius as f32) as i32 - radius / 2;
                    let z = (rules::unit(seed, 13) * radius as f32) as i32 - radius / 2;
                    let col = [origin[0].floor() as i32 + x, origin[2].floor() as i32 + z];
                    let base_y = origin[1].floor() as i32;
                    let mut top = None;
                    for y in (base_y - 24..=base_y + 24).rev() {
                        if let Some(s) = level.block_state(host, [col[0], y, col[1]]) {
                            if !state_is_air(host, s) {
                                top = Some([col[0], y + 1, col[1]]);
                                break;
                            }
                        }
                    }
                    let Some(top) = top else { continue };
                    let below = [top[0], top[1] - 1, top[2]];
                    let Some(below_state) = level.block_state(host, below) else { continue };
                    if below_state.block().id(host) != "minecraft:water" {
                        continue;
                    }
                    let Some(top_state) = level.block_state(host, top) else { continue };
                    if !state_is_air(host, top_state) {
                        continue;
                    }
                    if level.fluid_state(host, below).map(|f| f.amount == 8 && f.fluid.id(host) == "minecraft:water").unwrap_or(false) {
                        if level.precipitation_at(host, top) == Some(mod_api::BiomePrecipitation::Rain) {
                            spawns.push(Spawn {
                                kind: 3,
                                at: [
                                    top[0] as f64 + rules::unit(seed, 17) as f64,
                                    top[1] as f64 + 0.05,
                                    top[2] as f64 + rules::unit(seed, 19) as f64,
                                ],
                                velocity: [0.0; 3],
                            });
                        }
                    }
                }
            }
        }

        // EntityMixin spawnSprintParticle: soul particles when sprinting over soul blocks.
        if cfg.soul && tick % 2 == 0 {
            let feet = [origin[0].floor() as i32, (origin[1] - 0.2).floor() as i32, origin[2].floor() as i32];
            if let Some(s) = level.block_state(host, feet) {
                if matches!(s.block().id(host).as_str(), "minecraft:soul_sand" | "minecraft:soul_soil") {
                    if rules::unit(tick, 29) < 0.2 {
                        spawns.push(Spawn { kind: 1, at: [origin[0], origin[1] + 0.1, origin[2]], velocity: [0.0; 3] });
                    }
                }
            }
        }

        // LivingEntityMixin tick: shiny armor sparkles around nearby armour wearers.
        // CreeperEntityMixin charge, SlimeEntityMixin blob replacement, and shiny-armor scanning are entity-side
        // behaviours; with the current client hook set they are driven from this tick pass.
        if tick % 2 == 0 {
            let near = [origin[0] - 24.0, origin[1] - 16.0, origin[2] - 24.0];
            let far = [origin[0] + 24.0, origin[1] + 16.0, origin[2] + 24.0];
            if let Some(entities) = level.entities_in(host, near, far) {
                for e in entities {
                    let Some(kind_key) = e.kind(host) else { continue };
                    let kind = kind_key.id(host);
                    let Some(pos) = e.position(host) else { continue };
                    if kind == "minecraft:slime" && cfg.slime {
                        let dims = e.dimensions(host).unwrap_or([0.52, 0.52]);
                        let size = rules::slime_size_from_height(dims[1]);
                        let variant = rules::slime_variant_for_size(size);
                        if tick % 4 == 0 {
                            let seed = tick.wrapping_add(e.id() as u64);
                            spawns.push(Spawn {
                                kind: 4 + variant,
                                at: [
                                    pos[0] + rules::jitter(seed, 3) as f64 * dims[0],
                                    pos[1] + 0.1 + rules::unit(seed, 5) as f64 * dims[1],
                                    pos[2] + rules::jitter(seed, 9) as f64 * dims[0],
                                ],
                                velocity: [0.0, 0.0, 0.0],
                            });
                        }
                    }
                    if cfg.shiny_armor && e.is_alive(host) == Some(true) && self.is_shiny_armor(host, e, &cfg) {
                        let is_local = e.id() == entity.id();
                        let hide_first_person = is_local && host.camera_type().is_first_person();
                        if !hide_first_person {
                            let Some(living) = host.living(e) else { continue };
                            let mut heights: Vec<f32> = Vec::new();
                            let shiny = |slot: EquipmentSlot| -> bool {
                                let Some(stack) = living.equipment(host, slot) else { return false };
                                let id = stack.item().id(host);
                                cfg.armor_entries.iter().any(|entry| {
                                    let entry = entry.trim();
                                    !entry.is_empty() && !entry.starts_with('#') && entry == id
                                }) || (rules::is_default_shiny_armor(&id) && cfg.armor_entries.iter().any(|x| x.trim().starts_with('#')))
                            };
                            if shiny(EquipmentSlot::Feet) { heights.push(0.25); }
                            if shiny(EquipmentSlot::Legs) { heights.push(0.65); }
                            if shiny(EquipmentSlot::Chest) { heights.push(1.1); }
                            if shiny(EquipmentSlot::Head) {
                                let sneaking = e.is_shift_key_down(host).unwrap_or(false);
                                heights.push(if sneaking { 1.65 } else { 1.85 });
                            }
                            if !heights.is_empty() {
                                let seed = tick.wrapping_add(e.id() as u64).wrapping_mul(17);
                                let denom = (20 - heights.len() * 2).max(1) as u64;
                                if seed % denom == 0 {
                                    let h = heights[(seed as usize) % heights.len()];
                                    spawns.push(Spawn {
                                        kind: 0,
                                        at: [
                                            pos[0] + rules::jitter(seed, 23) as f64,
                                            pos[1] + h as f64 + (rules::unit(seed, 27) as f64 * 2.0 - 1.0) / 5.0,
                                            pos[2] + rules::jitter(seed, 29) as f64,
                                        ],
                                        velocity: [0.0; 3],
                                    });
                                }
                            }
                        }
                    }
                    // Creeper charge particles: the client API exposes no powered flag query.
                    // Emit only for creeper entities carrying the vanilla powered tag when available.
                    if cfg.charge && kind == "minecraft:creeper" && e.is_alive(host) == Some(true) {
                        if e.tags(host).map(|t| t.iter().any(|x| x == "powered")).unwrap_or(false) {
                            let seed = tick.wrapping_add(e.id() as u64);
                            if seed % 20 == 0 {
                                spawns.push(Spawn {
                                    kind: 2,
                                    at: [
                                        pos[0] + (rules::unit(seed, 31) as f64 * 2.0 - 1.0),
                                        pos[1] + rules::unit(seed, 33) as f64 + 1.0,
                                        pos[2] + (rules::unit(seed, 37) as f64 * 2.0 - 1.0),
                                    ],
                                    velocity: [0.0; 3],
                                });
                            }
                        }
                    }
                }
            }
        }

        // update cooldown table pruning occasionally (avoid unbounded growth)
        if tick % 200 == 0 {
            let mut st = lock(&self.state);
            let now = tick as i64;
            st.hit_cooldowns.retain(|_, until| *until >= now);
        }
        let _ = self.counter.fetch_add(1, Ordering::Relaxed);
        if !spawns.is_empty() {
            self.emit(host, &spawns, &cfg);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn default_settings_are_valid() {
        for spec in [
            mod_api::SettingSpec::range("water_circles.density", "l", 0.0, 64.0, 1.0, 10.0),
            mod_api::SettingSpec::range("water_circles.radius", "l", 0.0, 64.0, 1.0, 16.0),
            mod_api::SettingSpec::toggle("slime_enabled", "l", true),
        ] {
            spec.check().unwrap();
        }
    }
}
