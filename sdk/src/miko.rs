//! Sanae's Miko Stick. A hit after falling is a weaker mace's: about half its added damage, and it
//! breaks the fall. And one hit in [`CHANCE`] is a small miracle: a blessing on her, or a curse on
//! what she hit; each level above the first, up to [`MOST`], comes on the same chance again.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use mod_api::{EntityRef, PlayerRef, ServerHost, SoundSource, Text};

const STICK: &str = "lunatic:miko_stick";
const SANAE: &str = "lunatic:kochiya_sanae";
pub const CHANCE: f32 = 0.15;
pub const MOST: i32 = 3;
/// A fall that counts, in blocks, and the least a tick she must still be falling by: flying down
/// gently is no smash.
const FALL: f64 = 1.5;
const FALLING: f64 = 0.35;
const EFFECT_TICKS: i32 = 200;
const POISON_TICKS: i32 = 60;

/// Effects on her, and on what she hit ("" throws it back).
const BLESSINGS: [(&str, &str); 3] =
    [("minecraft:strength", "Strength"), ("minecraft:speed", "Speed"), ("minecraft:regeneration", "Regeneration")];
const CURSES: [(&str, &str); 4] =
    [("minecraft:weakness", "Weakness"), ("minecraft:slowness", "Slowness"), ("minecraft:poison", "Poison"), ("", "Knockback")];

#[derive(Clone, Copy, Default)]
struct Fall {
    y: f64,
    blocks: f64,
    speed: f64,
}

/// Every Sanae with the stick in her main hand, by entity id, and how far she has fallen.
static HOLDERS: LazyLock<Mutex<HashMap<i32, Fall>>> = LazyLock::new(Default::default);
/// The miracles each holder has still to see, by their place in blessings then curses: every one of
/// them comes before any comes again.
static LEFT: LazyLock<Mutex<HashMap<u128, Vec<usize>>>> = LazyLock::new(Default::default);
/// Hits since the last tick: by whom, on whom, and whether a smash.
static HITS: Mutex<Vec<(i32, i32, bool)>> = Mutex::new(Vec::new());

/// What a smash after falling `blocks` adds: half a mace's.
pub fn smash(blocks: f64) -> f32 {
    if blocks <= FALL {
        return 0.0;
    }
    let mace = if blocks <= 3.0 {
        4.0 * blocks
    } else if blocks <= 8.0 {
        12.0 + 2.0 * (blocks - 3.0)
    } else {
        22.0 + blocks - 8.0
    };
    (mace / 2.0) as f32
}

/// The level a miracle has, 0 for none, from the rolls (each 0 to 1) in turn.
pub fn miracle(mut roll: impl FnMut() -> f32) -> i32 {
    (0..MOST).take_while(|_| roll() < CHANCE).count() as i32
}

/// From the damage hook: a melee hit by `hitter` on `hit`; the damage a smash adds.
pub fn hit(hitter: i32, hit: i32) -> f32 {
    let Ok(mut holders) = HOLDERS.lock() else { return 0.0 };
    let Some(fall) = holders.get_mut(&hitter) else { return 0.0 };
    let more = if fall.speed >= FALLING { smash(fall.blocks) } else { 0.0 };
    if more > 0.0 {
        fall.blocks = 0.0;
    }
    if let Ok(mut h) = HITS.lock()
        && h.len() < 64
    {
        h.push((hitter, hit, more > 0.0));
    }
    more
}

/// The next miracle from those `left`; a curse only when there is someone to curse.
fn next(left: &mut Vec<usize>, someone: bool, roll: f32) -> usize {
    let fits = |n: &usize| someone || *n < BLESSINGS.len();
    if !left.iter().any(fits) {
        *left = (0..BLESSINGS.len() + CURSES.len()).collect();
    }
    let can: Vec<usize> = (0..left.len()).filter(|i| fits(&left[*i])).collect();
    left.remove(can[((roll * can.len() as f32) as usize).min(can.len() - 1)])
}

fn falls(host: &dyn ServerHost, e: EntityRef, last: Option<Fall>) -> Fall {
    let y = e.position(host).map_or(0.0, |p| p[1]);
    let Some(last) = last else { return Fall { y, ..Fall::default() } };
    let down = last.y - y;
    let stopped = e.on_ground(host) != Some(false)
        || e.is_in_water(host) == Some(true)
        || e.is_passenger(host) == Some(true)
        || !(-0.01..=10.0).contains(&down);
    if stopped {
        return Fall { y, ..Fall::default() };
    }
    // No move heard from her client this tick: still falling as she was.
    if down.abs() < 1e-6 {
        return last;
    }
    Fall { y, blocks: last.blocks + down.max(0.0), speed: down }
}

fn roman(level: i32) -> &'static str {
    ["I", "I", "II", "III"][level.clamp(0, 3) as usize]
}

fn effect(host: &mut dyn ServerHost, e: EntityRef, id: &str, ticks: i32, level: i32) {
    if let (Some(living), Some(key)) = (host.living(e), host.effect_key(id)) {
        living.add_effect(host, &mod_api::ActiveEffect::new(key, ticks, level - 1, false, true, true));
    }
}

/// Throws `e` away from `from`, `by` blocks a tick.
fn throw(host: &mut dyn ServerHost, from: [f64; 3], e: EntityRef, by: f64) {
    let Some(at) = e.position(host) else { return };
    let (x, z) = (at[0] - from[0], at[2] - from[2]);
    let far = (x * x + z * z).sqrt().max(0.01);
    let _ = e.push(host, [x / far * by, 0.25, z / far * by]);
}

fn land(host: &mut dyn ServerHost, p: PlayerRef, struck: Option<EntityRef>, smashed: bool) {
    let me = p.entity();
    let Some(from) = me.position(host) else { return };
    if smashed {
        let _ = me.reset_fall_distance(host);
        let v = me.velocity(host).unwrap_or_default();
        let _ = p.set_velocity(host, [v[0], 0.01, v[2]]);
        if let Some(level) = me.level(host) {
            level.play_sound(host, "minecraft:item.mace.smash_air", from, SoundSource::Players, 0.6, 1.3);
        }
        if let Some(e) = struck {
            throw(host, from, e, 0.4);
        }
    }
    let level = miracle(crate::abilities::roll);
    if level == 0 {
        return;
    }
    let Ok(which) = LEFT.lock().map(|mut l| next(l.entry(p.uuid()).or_default(), struck.is_some(), crate::abilities::roll())) else { return };
    let text = match struck.filter(|_| which >= BLESSINGS.len()) {
        Some(e) => {
            let (id, name) = CURSES[which - BLESSINGS.len()];
            match id {
                "" => throw(host, from, e, 0.5 + 0.5 * f64::from(level)),
                "minecraft:poison" => effect(host, e, id, POISON_TICKS, level),
                _ => effect(host, e, id, EFFECT_TICKS, level),
            }
            format!("Miracle: {name} {} on them", roman(level))
        }
        None => {
            let (id, name) = BLESSINGS[which.min(BLESSINGS.len() - 1)];
            effect(host, me, id, EFFECT_TICKS, level);
            format!("Miracle: {name} {}", roman(level))
        }
    };
    if let Some(level) = me.level(host) {
        level.play_sound(host, "minecraft:block.amethyst_block.chime", from, SoundSource::Players, 1.0, 1.4);
    }
    let _ = p.action_bar(host, Text::literal(text));
}

/// Each server tick: the hits since the last, then who holds the stick and how they fall.
pub fn tick(host: &mut dyn ServerHost, players: &[(PlayerRef, Option<String>)]) {
    let hits = HITS.lock().map(|mut h| std::mem::take(&mut *h)).unwrap_or_default();
    for (by, on, smashed) in hits {
        let Some((p, _)) = players.iter().find(|(p, _)| p.entity().id() as i32 == by) else { continue };
        let struck = u32::try_from(on).ok().and_then(|id| host.entity(id));
        land(host, *p, struck, smashed);
    }
    let was = HOLDERS.lock().map(|h| h.clone()).unwrap_or_default();
    let mut holders = HashMap::new();
    for (p, character) in players {
        if character.as_deref() != Some(SANAE) && !crate::all_mode::has(p.uuid(), SANAE) {
            continue;
        }
        let e = p.entity();
        let held = host.living(e).and_then(|l| l.equipment(host, mod_api::EquipmentSlot::MainHand)).map(|s| s.item().id(host));
        if held.as_deref() == Some(STICK) {
            let id = e.id() as i32;
            holders.insert(id, falls(host, e, was.get(&id).copied()));
        }
    }
    if let Ok(mut h) = HOLDERS.lock() {
        *h = holders;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_smash_is_half_a_maces() {
        assert_eq!(smash(1.5), 0.0);
        assert_eq!(smash(3.0), 6.0);
        assert_eq!(smash(8.0), 11.0);
        assert_eq!(smash(20.0), 17.0);
    }

    #[test]
    fn each_level_is_another_roll_and_three_is_the_most() {
        let of = |rolls: &[f32]| {
            let mut r = rolls.iter().copied();
            miracle(|| r.next().unwrap_or(0.0))
        };
        assert_eq!(of(&[0.5]), 0);
        assert_eq!(of(&[0.1, 0.5]), 1);
        assert_eq!(of(&[0.1, 0.1, 0.9]), 2);
        assert_eq!(of(&[0.0, 0.0, 0.0, 0.0]), 3);
    }

    #[test]
    fn every_miracle_comes_before_one_comes_again() {
        let mut left = Vec::new();
        for _ in 0..3 {
            let mut seen: Vec<usize> = (0..7).map(|i| next(&mut left, true, i as f32 * 0.37 % 1.0)).collect();
            seen.sort_unstable();
            assert_eq!(seen, [0, 1, 2, 3, 4, 5, 6]);
        }
        let mut left = vec![4, 6];
        assert!(next(&mut left, false, 0.99) < 3);
    }

    #[test]
    fn only_a_holder_smashes_and_only_once_a_fall() {
        assert_eq!(hit(991, 5), 0.0);
        HOLDERS.lock().unwrap().insert(992, Fall { y: 60.0, blocks: 3.0, speed: 0.6 });
        assert_eq!(hit(992, 5), 6.0);
        assert_eq!(hit(992, 6), 0.0);
        HOLDERS.lock().unwrap().insert(993, Fall { y: 60.0, blocks: 30.0, speed: 0.1 });
        assert_eq!(hit(993, 5), 0.0);
    }
}
