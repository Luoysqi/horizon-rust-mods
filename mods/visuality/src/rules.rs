//! Pure trigger and placement rules for Visuality's particles.

/// The ambient particle family chosen for a block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ambient {
    Sparkle,
    Soul,
}

/// The particle kinds this mod can emit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpawnKind {
    Sparkle,
    Soul,
    Charge,
    WaterCircle,
    SlimeBlob(u8),
}

/// Blocks that emit crystal or shiny-block sparkles.
#[allow(dead_code)]
pub fn ambient_for(block_id: &str) -> Option<Ambient> {
    let path = block_id.strip_prefix("minecraft:").unwrap_or(block_id);
    match path {
        "amethyst_cluster"
        | "large_amethyst_bud"
        | "medium_amethyst_bud"
        | "small_amethyst_bud"
        | "budding_amethyst"
        | "amethyst_block"
        | "end_rod"
        | "beacon"
        | "diamond_block"
        | "emerald_block"
        | "sea_lantern"
        | "glowstone" => Some(Ambient::Sparkle),
        "soul_sand" | "soul_soil" | "soul_fire" => Some(Ambient::Soul),
        _ => None,
    }
}

/// Stable integer hash over a block position and a counter.
pub fn hash_u64(counter: u64, pos: [i32; 3], salt: u64) -> u64 {
    let mut x = counter.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ salt;
    x ^= (pos[0] as i64 as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= (pos[1] as i64 as u64).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= (pos[2] as i64 as u64).wrapping_mul(0xD6E8_FEB8_6659_FD93);
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

/// A unit float in `0.0..1.0` derived from the hash.
pub fn unit(counter: u64, pos: [i32; 3], salt: u64) -> f32 {
    (hash_u64(counter, pos, salt) >> 40) as f32 / (1u32 << 24) as f32
}

/// A signed offset in `-0.5..0.5`.
pub fn jitter(counter: u64, pos: [i32; 3], salt: u64) -> f32 {
    unit(counter, pos, salt) - 0.5
}

/// Whether an ambient particle should spawn for this pick: roughly one in `every`.
pub fn ambient_due(counter: u64, pos: [i32; 3], every: u64) -> bool {
    let every = every.max(1);
    hash_u64(counter, pos, 0xA14B_1E5) % every == 0
}

/// Number of blob particles a slime leaves when landing, scaled by vanilla size.
pub fn slime_blob_count(size: i32) -> usize {
    match size {
        i32::MIN..=0 => 3,
        1 => 4,
        2 => 6,
        _ => 8,
    }
}

/// Which blob size variant to draw for a slime of `size`.
pub fn slime_blob_variant(index: usize, size: i32) -> u8 {
    let base = match size {
        i32::MIN..=0 => 0,
        1 => 1,
        _ => 2,
    };
    ((base + index as i32) % 3) as u8
}

/// Particles emitted for one hurt notice, by whether the victim is a player.
pub fn hit_particle_count(is_player: bool) -> usize {
    if is_player { 8 } else { 6 }
}

/// Approach detection for landing slimes: returns true on an airborne -> grounded edge.
pub fn landed(previous: Option<bool>, grounded_now: bool) -> bool {
    matches!(previous, Some(false)) && grounded_now
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ambient_blocks_are_recognised_with_or_without_namespace() {
        assert_eq!(ambient_for("minecraft:amethyst_cluster"), Some(Ambient::Sparkle));
        assert_eq!(ambient_for("soul_sand"), Some(Ambient::Soul));
        assert_eq!(ambient_for("minecraft:stone"), None);
    }

    #[test]
    fn ambient_due_is_stable_and_bounded() {
        let mut due = 0;
        for counter in 0..2400 {
            if ambient_due(counter, [3, 64, -9], 24) {
                due += 1;
            }
        }
        assert!(due > 50 && due < 150, "due {due}");
    }

    #[test]
    fn unit_and_jitter_stay_in_range() {
        for counter in 0..100 {
            let u = unit(counter, [counter as i32, -4, 7], 33);
            assert!((0.0..1.0).contains(&u));
            let j = jitter(counter, [counter as i32, -4, 7], 33);
            assert!((-0.5..0.5).contains(&j));
        }
    }

    #[test]
    fn slime_landing_needs_airborne_previous_tick() {
        assert!(landed(Some(false), true));
        assert!(!landed(Some(true), true));
        assert!(!landed(None, true));
        assert!(!landed(Some(false), false));
    }

    #[test]
    fn slime_blobs_scale_with_size() {
        assert!(slime_blob_count(0) < slime_blob_count(1));
        assert!(slime_blob_count(1) < slime_blob_count(2));
        assert!(slime_blob_count(4) >= 8);
        for i in 0..8 {
            assert!(slime_blob_variant(i, 2) < 3);
        }
    }
}
