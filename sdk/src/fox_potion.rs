//! Tsukasa's Unlucky Draught: a splash potion that fills itself again. What it splashes is
//! [marked](crate::abilities::lucky) for a while: her hits on it are lucky more often. It shows on
//! them as vanilla's Bad Luck, which does nothing to a mob by itself.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex};

use mod_api::{Compound, HostSide, InteractionResult, ItemPart, ServerHost, Tag, Text, UseItemEvent};

pub const ITEM: &str = "lunatic:unlucky_draught";
const TSUKASA: &str = "lunatic:kudamaki_tsukasa";
const BOTTLE: &str = "minecraft:splash_potion";
const RECHARGE: i32 = 25 * 20;
/// What a throw costs, in levels (or twice that of VEXP, first).
const LEVELS: f32 = 0.25;
const SPEED: f64 = 0.9;
/// How far it splashes, as vanilla's do.
const REACH: [f64; 3] = [4.0, 2.0, 4.0];
const MARKED_TICKS: u64 = 15 * 20;
/// What a mark adds to the chance of a lucky hit: in melee, and for a shot.
pub const MARK_LUCK: (f32, f32) = (0.25, 0.10);
const COLOR: i32 = 0x3FA85A;

static NOW: AtomicU64 = AtomicU64::new(0);
/// Bottles in the air: their thrower (entity, player) and where they last were.
static THROWN: LazyLock<Mutex<HashMap<u32, (u32, u128, [f64; 3])>>> = LazyLock::new(Default::default);
/// Who is marked, by entity id, and until which tick.
static MARKED: LazyLock<Mutex<HashMap<i32, u64>>> = LazyLock::new(Default::default);

/// What `victim` adds to the chance of a lucky hit on it.
pub fn luck(victim: i32) -> (f32, f32) {
    let now = NOW.load(Ordering::Relaxed);
    if MARKED.lock().is_ok_and(|m| m.get(&victim).is_some_and(|until| *until > now)) { MARK_LUCK } else { (0.0, 0.0) }
}

fn map(entries: impl IntoIterator<Item = (&'static str, Tag)>) -> Compound {
    entries.into_iter().map(|(k, v)| (k.into(), v)).collect()
}

/// The bottle as it flies, thrown by `owner` with `motion`.
fn bottle(owner: u128, motion: [f64; 3]) -> Compound {
    let unlucky = map([("id", Tag::String("minecraft:unluck".into())), ("duration", Tag::Int(MARKED_TICKS as i32)), ("amplifier", Tag::Byte(0))]);
    let contents = map([("custom_color", Tag::Int(COLOR)), ("custom_effects", Tag::List(vec![Tag::Compound(unlucky)]))]);
    let item = map([
        ("id", Tag::String(BOTTLE.into())),
        ("count", Tag::Int(1)),
        ("components", Tag::Compound(map([("minecraft:potion_contents", Tag::Compound(contents))]))),
    ]);
    let uuid = [96, 64, 32, 0].map(|s| (owner >> s) as u32 as i32).to_vec();
    map([
        ("Item", Tag::Compound(item)),
        ("Owner", Tag::IntArray(uuid)),
        ("Motion", Tag::List(motion.iter().map(|v| Tag::Double(v.to_bits())).collect())),
    ])
}

pub struct Draught;

impl ItemPart for Draught {
    fn item_subscribed(&self) -> &'static [Option<mod_api::HookId>] {
        &[Some(mod_api::HookId::UseItem)]
    }

    fn use_item(&self, host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        let player = host.player(event.player)?;
        if !crate::all_mode::has(event.player, TSUKASA) && crate::characters::of(event.player).as_deref() != Some(TSUKASA) {
            let _ = player.action_bar(host, Text::literal("Only Tsukasa can throw this"));
            return Some(InteractionResult::Fail);
        }
        let rested = crate::all_mode::rested(event.player);
        if !rested && player.has_item_cooldown(host, ITEM).unwrap_or(false) {
            return Some(InteractionResult::Fail);
        }
        let me = player.entity();
        let (Some(level), Some(at), Some(look)) = (me.level(host), me.position(host), me.view_vector(host)) else {
            return Some(InteractionResult::Fail);
        };
        if player.is_creative(host) != Some(true) && !crate::kit_items::pay(host, player, LEVELS) {
            let _ = player.action_bar(host, Text::literal("Needs experience or VEXP"));
            return Some(InteractionResult::Fail);
        }
        let eye = me.eye_height(host).unwrap_or(1.5);
        let from = [at[0] + look[0] * 0.5, at[1] + eye - 0.1 + look[1] * 0.5, at[2] + look[2] * 0.5];
        // A little up, as a thrown potion goes.
        let motion = [look[0] * SPEED, look[1] * SPEED + 0.15, look[2] * SPEED];
        let dimension = level.dimension_id().to_owned();
        let id = host.summon(&dimension, BOTTLE, from, bottle(event.player, motion))?;
        if let Ok(mut t) = THROWN.lock() {
            t.insert(id, (me.id(), event.player, from));
        }
        let _ = player.set_item_cooldown(host, ITEM, if rested { 10 } else { RECHARGE });
        level.play_sound(host, "minecraft:entity.splash_potion.throw", at, mod_api::SoundSource::Players, 0.5, 0.5);
        Some(InteractionResult::Success)
    }
}

/// Which of `thrown` broke at `pos`: the nearest, if any was near enough to have.
fn broke(thrown: &HashMap<u32, (u32, u128, [f64; 3])>, pos: [f64; 3]) -> Option<u32> {
    let far = |at: &[f64; 3]| (0..3).map(|i| (at[i] - pos[i]).powi(2)).sum::<f64>();
    thrown.iter().map(|(id, t)| (*id, far(&t.2))).filter(|(_, d)| *d < 9.0).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(id, _)| id)
}

/// A potion splashed at `pos`.
pub fn splashed(host: &mut dyn ServerHost, item: &str, pos: [f64; 3]) {
    if item != BOTTLE {
        return;
    }
    let Some((thrower, player, _)) = THROWN.lock().ok().and_then(|mut t| broke(&t, pos).and_then(|id| t.remove(&id))) else { return };
    let Some(level) = host.player(player).and_then(|p| p.level(host)) else { return };
    let low = [0, 1, 2].map(|i| pos[i] - REACH[i]);
    let high = [0, 1, 2].map(|i| pos[i] + REACH[i]);
    let near: Vec<i32> = level
        .entities_in(host, low, high)
        .unwrap_or_default()
        .into_iter()
        .filter(|e| e.id() != thrower && host.living(*e).and_then(|l| l.health(host)).is_some_and(|h| h > 0.0))
        .map(|e| e.id() as i32)
        .collect();
    let until = NOW.load(Ordering::Relaxed) + MARKED_TICKS;
    if let Ok(mut m) = MARKED.lock() {
        m.extend(near.iter().map(|id| (*id, until)));
    }
    if !near.is_empty() && let Some(p) = host.player(player) {
        let _ = p.action_bar(host, Text::literal(format!("{} out of luck for {} seconds", near.len(), MARKED_TICKS / 20)));
    }
}

/// Each server tick.
pub fn tick(host: &dyn ServerHost, tick: u64) {
    NOW.store(tick, Ordering::Relaxed);
    if let Ok(mut t) = THROWN.lock()
        && !t.is_empty()
    {
        t.retain(|id, (_, _, at)| match host.entity(*id).and_then(|e| e.position(host)) {
            Some(now) => {
                *at = now;
                true
            }
            None => false,
        });
    }
    if tick % 100 == 0 && let Ok(mut m) = MARKED.lock() {
        m.retain(|_, until| *until > tick);
    }
}

pub fn clear() {
    THROWN.lock().ok().map(|mut t| t.clear());
    MARKED.lock().ok().map(|mut m| m.clear());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mark_wears_off() {
        MARKED.lock().unwrap().insert(71_001, NOW.load(Ordering::Relaxed) + 5);
        assert_eq!(luck(71_001), MARK_LUCK);
        assert_eq!(luck(71_002), (0.0, 0.0));
        MARKED.lock().unwrap().insert(71_001, 0);
        assert_eq!(luck(71_001), (0.0, 0.0));
    }

    #[test]
    fn a_splash_is_the_nearest_bottles() {
        let t = HashMap::from([(1, (9, 9, [0.0, 0.0, 0.0])), (2, (9, 9, [2.0, 0.0, 0.0]))]);
        assert_eq!(broke(&t, [1.8, 0.0, 0.0]), Some(2));
        assert_eq!(broke(&t, [20.0, 0.0, 0.0]), None);
    }

    #[test]
    fn the_bottle_knows_its_thrower() {
        let b = bottle(1 << 96 | 2, [0.0, 1.0, 0.0]);
        assert_eq!(b.get(&"Owner".into()), Some(&Tag::IntArray(vec![1, 0, 0, 2])));
    }
}
