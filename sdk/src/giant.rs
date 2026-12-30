//! Suika's giant (Gigantification): what is built stands up to her landings, and shrinking leaves her
//! queasy and weak for a bit.
//!
//! A landing's blast spares every built block but the soft ones right under her. Built is what a
//! player placed, and what ground is never made of (planks, bricks, glass, chests), whoever put it
//! there and whenever. Only placed blocks that ground is made of too are written down, by chunk.

use std::collections::HashSet;
use std::sync::{LazyLock, Mutex};

use mod_api::{AttachmentCodec, AttachmentError, AttachmentType, Compound, EntityPlaceEvent, ExplosionDetonateEvent, ExplosionInteraction, ExplosionResistance, Holder, Placement, PlayerRef, ServerHost, Tag};

const GIANT: &str = "lunatic:giant";
const SHRINKING: &str = "lunatic:shrinking";
/// What shrinking leaves her with: how strong and how long, the four seconds of shrinking included.
const AFTER: [(&str, i32, i32); 2] = [("minecraft:nausea", 0, 12 * 20), ("minecraft:weakness", 0, 30 * 20)];
/// The engine's landing blast is this far over her feet; one within a block of it is hers.
const OVER: f64 = 0.15;
/// A built block breaks only when its middle is this near the landing, and it is softer than stone.
const UNDER: f64 = 1.0;
const HARD: f32 = 5.0;
/// The landing blast's radius, as the engine has it.
const RADIUS: f32 = 3.0;
/// So many placed blocks are kept for a chunk: past it the oldest go.
const MOST: usize = 4096;

/// Players who are giants now, and those whose shrinking has been seen.
static GIANTS: LazyLock<Mutex<HashSet<u128>>> = LazyLock::new(Default::default);
static SHRANK: LazyLock<Mutex<HashSet<u128>>> = LazyLock::new(Default::default);

/// A chunk's placed blocks that could pass for ground: where each is, packed.
static PLACED: AttachmentType<Vec<i32>> = AttachmentType {
    namespace: "lunatic",
    name: "placed_ground",
    default: Vec::new,
    codec: Some(AttachmentCodec { encode, decode }),
    copy_on_death: false,
    sync: false,
};

fn encode(all: &Vec<i32>) -> Result<Compound, AttachmentError> {
    Ok([("at".into(), Tag::IntArray(all.clone()))].into())
}

fn decode(data: &Compound) -> Result<Vec<i32>, AttachmentError> {
    match data.get(&"at".into()) {
        Some(Tag::IntArray(all)) => Ok(all.clone()),
        _ => Err(AttachmentError::Decode),
    }
}

fn packed([x, y, z]: [i32; 3]) -> i32 {
    y << 8 | (z & 15) << 4 | x & 15
}

fn chunk_of([x, _, z]: [i32; 3]) -> [i32; 2] {
    [x >> 4, z >> 4]
}

/// Whether ground, or what grows on it, is made of the block: these are built only where a player
/// placed them.
fn ground(id: &str) -> bool {
    let name = id.split('[').next().unwrap_or(id);
    let name = name.split_once(':').map_or(name, |n| n.1);
    const WORKED: [&str; 10] = ["polished", "smooth", "cut_", "chiseled", "cobble", "stripped", "brick", "tile", "glazed", "glowstone"];
    if WORKED.iter().any(|w| name.contains(w)) {
        return false;
    }
    const WHOLE: [&str; 40] = [
        "granite", "diorite", "andesite", "deepslate", "tuff", "calcite", "grass_block", "podzol", "mycelium", "dirt_path", "mud", "clay",
        "gravel", "snow", "snow_block", "ice", "packed_ice", "blue_ice", "moss_block", "pale_moss_block", "netherrack", "basalt", "soul_sand",
        "soul_soil", "magma_block", "short_grass", "tall_grass", "fern", "large_fern", "dead_bush", "seagrass", "tall_seagrass", "kelp",
        "kelp_plant", "vine", "cactus", "sugar_cane", "bamboo", "dripstone_block", "pointed_dripstone",
    ];
    const ENDS: [&str; 11] = ["stone", "dirt", "sand", "terracotta", "_ore", "_log", "_leaves", "_nylium", "_stem", "_mushroom", "_roots"];
    WHOLE.contains(&name) || ENDS.iter().any(|e| name.ends_with(e))
}

/// Whether a landing at `at` leaves a built block at `pos` standing: `resists` is what it holds
/// against blasts.
fn stands(at: [f64; 3], pos: [i32; 3], resists: impl FnOnce() -> f32) -> bool {
    let d: f64 = (0..3).map(|i| (f64::from(pos[i]) + 0.5 - at[i]).powi(2)).sum();
    d > UNDER * UNDER || resists() >= HARD
}

/// A player places a block: written down when it could pass for ground.
pub fn placed(host: &mut dyn ServerHost, event: &EntityPlaceEvent) {
    let by_player = event.placer.and_then(|e| e.uuid(host)).is_some_and(|u| host.player(u).is_some());
    // The likes of doors and beds come in twos, and none is ground.
    if !by_player || event.cancelled || !matches!(event.placement, Placement::Single) || !ground(&event.state.block().id(host)) {
        return;
    }
    let pos = [event.pos.x, event.pos.y, event.pos.z];
    // Of the dimension it is placed in.
    let holder = Holder::Chunk(chunk_of(pos));
    let mut all = PLACED.get_existing(host, holder).ok().flatten().unwrap_or_default();
    let new = packed(pos);
    if all.contains(&new) {
        return;
    }
    if all.len() >= MOST {
        all.remove(0);
    }
    all.push(new);
    let _ = PLACED.set(host, holder, all);
}

/// A blast is about to break `event.blocks`: a giant's landing leaves what is built.
pub fn blast(host: &mut dyn ServerHost, event: &mut ExplosionDetonateEvent<'_>) {
    let giants: Vec<u128> = GIANTS.lock().map(|g| g.iter().copied().collect()).unwrap_or_default();
    if giants.is_empty() || event.blocks.is_empty() {
        return;
    }
    let at = event.center;
    let hers = |uuid: u128| {
        let e = host.player(uuid)?.entity();
        let p = e.position(host)?;
        let near = (p[0] - at[0]).abs() < 1.0 && (p[1] + OVER - at[1]).abs() < 1.0 && (p[2] - at[2]).abs() < 1.0;
        e.level(host).filter(|_| near)
    };
    let Some(level) = giants.into_iter().find_map(hers) else { return };
    let mut chunks: Vec<([i32; 2], HashSet<i32>)> = Vec::new();
    for pos in event.blocks.iter() {
        let c = chunk_of(*pos);
        if !chunks.iter().any(|(at, _)| *at == c) {
            let here = PLACED.get_existing(host, Holder::Chunk(c)).ok().flatten().unwrap_or_default();
            chunks.push((c, here.into_iter().collect()));
        }
    }
    event.blocks.retain(|pos| {
        let Some(block) = level.block(host, *pos) else { return true };
        let built = !ground(&block.id(host)) || chunks.iter().any(|(c, here)| *c == chunk_of(*pos) && here.contains(&packed(*pos)));
        !(built && stands(at, *pos, || match level.explosion_resistance(host, *pos, None, at, RADIUS, false, ExplosionInteraction::Mob) {
            Some(ExplosionResistance::Resists(r)) => r,
            _ => 0.0,
        }))
    });
}

/// Each server tick.
pub fn tick(host: &mut dyn ServerHost, players: &[(PlayerRef, Option<String>)]) {
    let mut giants = HashSet::new();
    for (p, _) in players {
        let Some(living) = host.living(p.entity()) else { continue };
        let has = |id: &str| host.effect_key(id).is_some_and(|k| living.effect(host, k).is_some());
        if has(GIANT) {
            giants.insert(p.uuid());
        }
        let shrinks = has(SHRINKING);
        let first = SHRANK.lock().is_ok_and(|mut s| if shrinks { s.insert(p.uuid()) } else { s.remove(&p.uuid()) && false });
        if first {
            for (id, amp, ticks) in AFTER {
                if let Some(key) = host.effect_key(id) {
                    living.add_effect(host, &mod_api::ActiveEffect::new(key, ticks, amp, false, true, true));
                }
            }
        }
    }
    if let Ok(mut g) = GIANTS.lock() {
        *g = giants;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_built_is_told_from_ground() {
        for id in ["minecraft:stone", "minecraft:grass_block[snowy=false]", "minecraft:oak_log[axis=y]", "minecraft:deepslate_iron_ore", "biomesoplenty:white_sand", "minecraft:red_terracotta"] {
            assert!(ground(id), "{id}");
        }
        for id in ["minecraft:oak_planks", "minecraft:stone_bricks", "minecraft:cobblestone", "minecraft:glass", "minecraft:chest[facing=north]", "minecraft:smooth_stone", "minecraft:stripped_oak_log", "minecraft:glowstone", "minecraft:white_wool"] {
            assert!(!ground(id), "{id}");
        }
    }

    #[test]
    fn only_soft_blocks_right_under_her_break() {
        let feet = [0.5, 64.15, 0.5];
        assert!(!stands(feet, [0, 63, 0], || 3.0), "planks under her");
        assert!(stands(feet, [0, 63, 0], || 6.0), "stone under her");
        assert!(stands(feet, [1, 63, 0], || 0.3), "glass beside her");
        assert!(stands(feet, [0, 62, 0], || 3.0), "the floor's underside");
    }

    #[test]
    fn a_place_keeps_its_height_and_its_corner() {
        assert_ne!(packed([1, -60, 2]), packed([2, -60, 1]));
        assert_ne!(packed([1, -60, 2]), packed([1, -59, 2]));
        assert_eq!(packed([17, 70, -14]), packed([1, 70, 2]));
        assert_eq!(chunk_of([17, 70, -14]), [1, -1]);
        assert_eq!(decode(&encode(&vec![packed([3, -64, 9])]).unwrap()).unwrap(), [packed([3, -64, 9])]);
    }
}
