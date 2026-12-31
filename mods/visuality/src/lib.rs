//! Visuality (Rust) for Horizon: client-side cosmetic particles built on the typed particle and
//! client hooks. Particle textures come from the MIT-licensed Visuality project.
#![forbid(unsafe_code)]

mod rules;

use mod_api::{
    BlockAnimateTickEvent, BlockKey, ClientHost, ClientLivingHurtEvent, ClientTickPostEvent, Hooks,
    ParticleKey, ParticleOptions, Registrar, RegistrationContext,
};
use rules::{Ambient, SpawnKind};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

#[derive(Clone, Copy, Debug, Default)]
struct Keys {
    sparkle: Option<ParticleKey>,
    soul: Option<ParticleKey>,
    charge: Option<ParticleKey>,
    water_circle: Option<ParticleKey>,
    slime: [Option<ParticleKey>; 3],
}

#[derive(Clone, Debug)]
struct Config {
    slime: bool,
    sparkle: bool,
    soul: bool,
    water_circle: bool,
    water_circle_colored: bool,
    water_circle_density: i32,
    water_circle_radius: f32,
    hit_particles: bool,
    shiny_blocks: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            slime: true,
            sparkle: true,
            soul: true,
            water_circle: true,
            water_circle_colored: true,
            water_circle_density: 4,
            water_circle_radius: 0.9,
            hit_particles: true,
            shiny_blocks: true,
        }
    }
}

impl Config {
    fn read(host: &dyn ClientHost) -> Self {
        let d = Self::default();
        let b = |key: &str, fallback: bool| host.setting_bool(key).unwrap_or(fallback);
        let density = host
            .setting_f64("water_circle_density")
            .map(|v| {
                if v.is_finite() {
                    v.round() as i32
                } else {
                    d.water_circle_density
                }
            })
            .unwrap_or(d.water_circle_density)
            .clamp(1, 10);
        let radius = host
            .setting_f64("water_circle_radius")
            .map(|v| v as f32)
            .filter(|v| v.is_finite())
            .unwrap_or(d.water_circle_radius)
            .clamp(0.2, 4.0);
        Self {
            slime: b("slime", d.slime),
            sparkle: b("sparkle", d.sparkle),
            soul: b("soul", d.soul),
            water_circle: b("water_circle", d.water_circle),
            water_circle_colored: b("water_circle_colored", d.water_circle_colored),
            water_circle_density: density,
            water_circle_radius: radius,
            hit_particles: b("hit_particles", d.hit_particles),
            shiny_blocks: b("shiny_blocks", d.shiny_blocks),
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Spawn {
    kind: SpawnKind,
    at: [f64; 3],
    velocity: [f64; 3],
}

struct State {
    tick: u64,
    slime_ground: HashMap<u32, bool>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            tick: 0,
            slime_ground: HashMap::new(),
        }
    }
}

#[derive(Default)]
struct Mod {
    keys: Mutex<Keys>,
    state: Mutex<State>,
    ambient_counter: AtomicU64,
    targets: OnceLock<Vec<(BlockKey, Ambient)>>,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn register_settings(reg: &mut dyn Registrar) -> Result<(), String> {
    let specs = [
        mod_api::SettingSpec::toggle("slime", "visuality.setting.slime", true),
        mod_api::SettingSpec::toggle("sparkle", "visuality.setting.sparkle", true),
        mod_api::SettingSpec::toggle("soul", "visuality.setting.soul", true),
        mod_api::SettingSpec::toggle("water_circle", "visuality.setting.water_circle", true),
        mod_api::SettingSpec::toggle(
            "water_circle_colored",
            "visuality.setting.water_circle_colored",
            true,
        ),
        mod_api::SettingSpec::range(
            "water_circle_density",
            "visuality.setting.water_circle_density",
            1.0,
            10.0,
            1.0,
            4.0,
        ),
        mod_api::SettingSpec::range(
            "water_circle_radius",
            "visuality.setting.water_circle_radius",
            0.2,
            4.0,
            0.1,
            0.9,
        ),
        mod_api::SettingSpec::toggle(
            "hit_particles",
            "visuality.setting.hit_particles",
            true,
        ),
        mod_api::SettingSpec::toggle(
            "shiny_blocks",
            "visuality.setting.shiny_blocks",
            true,
        ),
    ];
    for spec in specs {
        let key = spec.key.clone();
        reg.register_setting(spec)
            .map_err(|e| format!("{key}: {e}"))?;
    }
    Ok(())
}

impl Mod {
    fn keys(&self) -> Keys {
        *lock(&self.keys)
    }

    fn particle_for(
        &self,
        key: Option<ParticleKey>,
        kind: SpawnKind,
        cfg: &Config,
    ) -> Option<ParticleOptions> {
        let key = key?;
        Some(match kind {
            SpawnKind::WaterCircle if cfg.water_circle_colored => {
                ParticleOptions::colored(key, [0.32, 0.62, 1.0, 0.85])
            }
            _ => ParticleOptions::simple(key),
        })
    }

    fn emit(&self, host: &mut dyn ClientHost, spawns: &[Spawn], cfg: &Config) {
        let keys = self.keys();
        for spawn in spawns {
            let key = match spawn.kind {
                SpawnKind::Sparkle => keys.sparkle,
                SpawnKind::Soul => keys.soul,
                SpawnKind::Charge => keys.charge,
                SpawnKind::WaterCircle => keys.water_circle,
                SpawnKind::SlimeBlob(variant) => keys.slime[variant.min(2) as usize],
            };
            let Some(options) = self.particle_for(key, spawn.kind, cfg) else {
                continue;
            };
            host.add_particle(&options, spawn.at, spawn.velocity);
        }
    }
}

/// Client-side water check: reads the fluid of the block at the player's feet.
fn feet_in_water(host: &dyn ClientHost, level: mod_api::LevelRef, pos: [f64; 3]) -> bool {
    let feet = [
        pos[0].floor() as i32,
        (pos[1] + 0.1).floor() as i32,
        pos[2].floor() as i32,
    ];
    let Some(state) = level.block_state(host, feet) else {
        return false;
    };
    let Some(fluid) = host.state_fluid_state(state) else {
        return false;
    };
    !fluid.is_empty() && fluid.fluid.id(host) == "minecraft:water"
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, reg: &mut dyn Registrar, _cx: &RegistrationContext) {
        let mut keys = lock(&self.keys);
        keys.sparkle = Some(reg.particle_key("visuality:sparkle"));
        keys.soul = Some(reg.particle_key("visuality:soul"));
        keys.charge = Some(reg.particle_key("visuality:charge"));
        keys.water_circle = Some(reg.particle_key("visuality:water_circle"));
        keys.slime[0] = Some(reg.particle_key("visuality:small_slime_blob"));
        keys.slime[1] = Some(reg.particle_key("visuality:medium_slime_blob"));
        keys.slime[2] = Some(reg.particle_key("visuality:big_slime_blob"));
        drop(keys);
        let target_ids: &[(&str, Ambient)] = &[
            ("minecraft:amethyst_cluster", Ambient::Sparkle),
            ("minecraft:large_amethyst_bud", Ambient::Sparkle),
            ("minecraft:medium_amethyst_bud", Ambient::Sparkle),
            ("minecraft:small_amethyst_bud", Ambient::Sparkle),
            ("minecraft:budding_amethyst", Ambient::Sparkle),
            ("minecraft:amethyst_block", Ambient::Sparkle),
            ("minecraft:end_rod", Ambient::Sparkle),
            ("minecraft:beacon", Ambient::Sparkle),
            ("minecraft:diamond_block", Ambient::Sparkle),
            ("minecraft:emerald_block", Ambient::Sparkle),
            ("minecraft:sea_lantern", Ambient::Sparkle),
            ("minecraft:glowstone", Ambient::Sparkle),
            ("minecraft:soul_sand", Ambient::Soul),
            ("minecraft:soul_soil", Ambient::Soul),
            ("minecraft:soul_fire", Ambient::Soul),
        ];
        let targets = target_ids
            .iter()
            .map(|(id, ambient)| (reg.block_key(id), *ambient))
            .collect();
        let _ = self.targets.set(targets);
        let _ = register_settings(reg);
    }

    fn block_animate_tick(&self, host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
        let Some(targets) = self.targets.get() else {
            return;
        };
        let block = event.state.block();
        let Some(ambient) = targets
            .iter()
            .find(|(key, _)| *key == block)
            .map(|(_, ambient)| *ambient)
        else {
            return;
        };
        let cfg = Config::read(host);
        match ambient {
            Ambient::Sparkle if !cfg.sparkle || !cfg.shiny_blocks => return,
            Ambient::Soul if !cfg.soul => return,
            _ => {}
        }
        let counter = self.ambient_counter.fetch_add(1, Ordering::Relaxed);
        if !rules::ambient_due(counter, event.pos, 26) {
            return;
        }
        let p = event.pos;
        let at = [
            p[0] as f64 + 0.5 + rules::jitter(counter, p, 11) as f64 * 0.8,
            p[1] as f64 + 0.55 + rules::unit(counter, p, 17) as f64 * 0.6,
            p[2] as f64 + 0.5 + rules::jitter(counter, p, 23) as f64 * 0.8,
        ];
        let spawn = Spawn {
            kind: match ambient {
                Ambient::Sparkle => SpawnKind::Sparkle,
                Ambient::Soul => SpawnKind::Soul,
            },
            at,
            velocity: [0.0, 0.025, 0.0],
        };
        self.emit(host, &[spawn], &cfg);
    }

    fn client_living_hurt(&self, host: &mut dyn ClientHost, event: &mut ClientLivingHurtEvent) {
        if host.is_paused() {
            return;
        }
        let cfg = Config::read(host);
        if !cfg.hit_particles {
            return;
        }
        let Some(player) = host.local_player() else {
            return;
        };
        let Some(origin) = player.entity().position(host) else {
            return;
        };
        let Some(pos) = event.entity.position(host) else {
            return;
        };
        let dx = pos[0] - origin[0];
        let dy = pos[1] - origin[1];
        let dz = pos[2] - origin[2];
        if dx * dx + dy * dy + dz * dz > 32.0 * 32.0 {
            return;
        }
        let count = rules::hit_particle_count(true);
        let seed = event.entity.id() as u64;
        let mut spawns = Vec::with_capacity(count);
        for i in 0..count {
            let angle = (i as f32 / count as f32) * std::f32::consts::TAU
                + rules::unit(seed, [i as i32, 0, 0], 5) * 0.8;
            let at = [
                pos[0] + (angle.cos() as f64) * 0.35,
                pos[1] + 0.65 + rules::unit(seed, [i as i32, 1, 0], 7) as f64 * 0.75,
                pos[2] + (angle.sin() as f64) * 0.35,
            ];
            let speed = 0.06 + rules::unit(seed, [i as i32, 2, 0], 9) as f64 * 0.08;
            spawns.push(Spawn {
                kind: if i % 3 == 2 {
                    SpawnKind::Charge
                } else {
                    SpawnKind::Sparkle
                },
                at,
                velocity: [angle.cos() as f64 * speed, 0.06, angle.sin() as f64 * speed],
            });
        }
        self.emit(host, &spawns, &cfg);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        if host.is_paused() {
            return;
        }
        let Some(player) = host.local_player() else {
            return;
        };
        let player_entity = player.entity();
        let Some(origin) = player_entity.position(host) else {
            return;
        };
        let Some(player_level) = player_entity.level(host) else {
            return;
        };
        let cfg = Config::read(host);
        let tick = {
            let mut state = lock(&self.state);
            state.tick = state.tick.wrapping_add(1);
            state.tick
        };

        let mut spawns: Vec<Spawn> = Vec::new();

        if cfg.water_circle {
            let interval = (12 - cfg.water_circle_density as u64).max(2);
            if tick % interval == 0 && feet_in_water(host, player_level, origin) {
                let radius = cfg.water_circle_radius as f64;
                let jx = rules::jitter(tick, [0, 0, 0], 31) as f64 * radius * 2.0;
                let jz = rules::jitter(tick, [1, 0, 0], 37) as f64 * radius * 2.0;
                spawns.push(Spawn {
                    kind: SpawnKind::WaterCircle,
                    at: [
                        origin[0] + jx,
                        origin[1] + 0.55 + rules::unit(tick, [2, 0, 0], 41) as f64 * 0.5,
                        origin[2] + jz,
                    ],
                    velocity: [0.0, 0.018, 0.0],
                });
            }
        }

        if tick % 2 == 0 {
            let near = [origin[0] - 24.0, origin[1] - 14.0, origin[2] - 24.0];
            let far = [origin[0] + 24.0, origin[1] + 14.0, origin[2] + 24.0];
            let Some(entities) = player_level.entities_in(host, near, far) else {
                self.emit(host, &spawns, &cfg);
                return;
            };
            let mut slime_seen: HashSet<u32> = HashSet::new();
            let mut slime_updates: Vec<(u32, bool)> = Vec::new();
            let mut extra_spawns: Vec<Spawn> = Vec::new();
            for entity in entities {
                let Some(kind_key) = entity.kind(host) else {
                    continue;
                };
                let kind = kind_key.id(host);
                match kind.as_str() {
                    "minecraft:end_crystal" if cfg.sparkle && tick % 6 == 0 => {
                        let Some(pos) = entity.position(host) else {
                            continue;
                        };
                        let id = entity.id() as u64;
                        let a = tick as f32 * 0.7 + id as f32;
                        spawns.push(Spawn {
                            kind: SpawnKind::Sparkle,
                            at: [
                                pos[0] + a.cos() as f64 * 0.8,
                                pos[1] + 0.7 + ((tick / 6) % 4) as f64 * 0.35,
                                pos[2] + a.sin() as f64 * 0.8,
                            ],
                            velocity: [0.0, 0.02, 0.0],
                        });
                    }
                    "minecraft:slime" | "minecraft:magma_cube" if cfg.slime => {
                        let id = entity.id();
                        let grounded = entity.on_ground(host).unwrap_or(false);
                        let landed = {
                            let state = lock(&self.state);
                            let previous = state.slime_ground.get(&id).copied();
                            rules::landed(previous, grounded)
                        };
                        slime_seen.insert(id);
                        slime_updates.push((id, grounded));
                        if landed {
                            if let Some(pos) = entity.position(host) {
                                let count = rules::slime_blob_count(1);
                                for i in 0..count {
                                    let a = (i as f32 / count as f32) * std::f32::consts::TAU;
                                    let speed = 0.05 + (i % 3) as f64 * 0.02;
                                    extra_spawns.push(Spawn {
                                        kind: SpawnKind::SlimeBlob(rules::slime_blob_variant(
                                            i, 1,
                                        )),
                                        at: [
                                            pos[0] + a.cos() as f64 * 0.35,
                                            pos[1] + 0.12,
                                            pos[2] + a.sin() as f64 * 0.35,
                                        ],
                                        velocity: [
                                            a.cos() as f64 * speed,
                                            0.05 + (i % 2) as f64 * 0.03,
                                            a.sin() as f64 * speed,
                                        ],
                                    });
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
            if cfg.slime {
                let mut state = lock(&self.state);
                for (id, grounded) in slime_updates {
                    state.slime_ground.insert(id, grounded);
                }
                state.slime_ground.retain(|id, _| slime_seen.contains(id));
            }
            spawns.extend(extra_spawns);
        }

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
            mod_api::SettingSpec::range("water_circle_density", "l", 1.0, 10.0, 1.0, 4.0),
            mod_api::SettingSpec::range("water_circle_radius", "l", 0.2, 4.0, 0.1, 0.9),
            mod_api::SettingSpec::toggle("slime", "l", true),
        ] {
            spec.check().unwrap();
        }
    }
}
