//! Pure footstep rules for Rusty Footsteps.

/// An extra sound layered over the vanilla step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Extra {
    pub sound: &'static str,
    pub volume: f32,
    pub pitch: f32,
    /// One extra sound is allowed every `every` steps.
    pub every: u64,
}

pub fn path(id: &str) -> &str {
    id.strip_prefix("minecraft:").unwrap_or(id)
}

/// Whether a block is a piston head, which this mod makes sound wooden.
pub fn is_piston_head(id: &str) -> bool {
    path(id) == "piston_head"
}

/// The extra layer for a block, if any.
pub fn extra_for(id: &str) -> Option<Extra> {
    let path = path(id);
    if path.ends_with("chest") {
        return Some(Extra {
            sound: "minecraft:block.chest.open",
            volume: 0.10,
            pitch: 1.55,
            every: 3,
        });
    }
    if path == "magma_block" {
        return Some(Extra {
            sound: "minecraft:block.lava.pop",
            volume: 0.08,
            pitch: 1.1,
            every: 3,
        });
    }
    if path.contains("amethyst") {
        return Some(Extra {
            sound: "minecraft:block.amethyst_block.chime",
            volume: 0.18,
            pitch: 1.0,
            every: 4,
        });
    }
    if matches!(
        path,
        "grass" | "fern" | "tall_grass" | "large_fern" | "vine" | "short_grass"
    ) {
        return Some(Extra {
            sound: "minecraft:block.grass.break",
            volume: 0.10,
            pitch: 1.25,
            every: 2,
        });
    }
    None
}

/// Deterministic pitch multiplier in `0.94..1.06` from a step counter and block coordinates.
pub fn pitch_multiplier(counter: u64, pos: [i32; 3]) -> f32 {
    let mut x = counter.wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (pos[0] as i64 as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9)
        ^ (pos[2] as i64 as u64).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 29;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 32;
    let unit = (x >> 40) as f32 / (1u32 << 24) as f32;
    0.94 + unit * 0.12
}

/// Whether the extra layer is due on this step.
pub fn extra_due(counter: u64, every: u64) -> bool {
    every <= 1 || counter % every == 0
}

/// Sanitises a volume/pitch product so a bad config never sends a bad sound.
pub fn safe_factor(value: f32, min: f32, max: f32) -> f32 {
    if value.is_finite() {
        value.clamp(min, max)
    } else {
        1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chests_and_magma_have_layers() {
        assert_eq!(extra_for("minecraft:chest").unwrap().sound, "minecraft:block.chest.open");
        assert_eq!(extra_for("trapped_chest").unwrap().sound, "minecraft:block.chest.open");
        assert_eq!(extra_for("minecraft:magma_block").unwrap().sound, "minecraft:block.lava.pop");
        assert!(extra_for("minecraft:stone").is_none());
    }

    #[test]
    fn grass_and_amethyst_are_recognised() {
        assert!(extra_for("minecraft:tall_grass").is_some());
        assert!(extra_for("minecraft:amethyst_cluster").is_some());
    }

    #[test]
    fn piston_head_is_wooden_override() {
        assert!(is_piston_head("minecraft:piston_head"));
        assert!(!is_piston_head("minecraft:piston"));
    }

    #[test]
    fn pitch_multiplier_is_small_and_deterministic() {
        let a = pitch_multiplier(7, [1, 2, 3]);
        let b = pitch_multiplier(7, [1, 2, 3]);
        assert_eq!(a, b);
        for counter in 0..100 {
            let m = pitch_multiplier(counter, [counter as i32, 0, -3]);
            assert!((0.94..1.06).contains(&m), "multiplier {m}");
        }
    }

    #[test]
    fn extras_are_spacing_out() {
        assert!(extra_due(0, 1));
        assert!(extra_due(6, 3));
        assert!(!extra_due(7, 3));
        assert_eq!(safe_factor(f32::NAN, 0.5, 1.5), 1.0);
        assert_eq!(safe_factor(9.0, 0.5, 1.5), 1.5);
    }
}
