//! Yoshika's body, and for a while that of whoever her danmaku turned (Touhou Items' [`ZOMBIE_TAG`]):
//! dead, as a husk's is. Poison heals it and healing harms it: potions the other way round, and what
//! else means to heal it (regeneration, a hug, a doll) poisons it instead. Food poisons it for five
//! seconds, rotten flesh doesn't sicken it, its blows bring hunger, zombies leave it be, and with no
//! armour on the sun wears at it a little.

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex};

use mod_api::{ActiveEffect, EffectApplicable, EffectKey, EquipmentSlot, Host, LivingRef, PlayerRef, ServerHost};

pub const YOSHIKA: &str = "lunatic:miyako_yoshika";
const ZOMBIE_TAG: &str = "thkaguyamod.zombie";
/// Poison heals a point each this many ticks.
const POISON_EVERY: i32 = 25;
const FOOD_TICKS: i32 = 5 * 20;
/// A husk's, at normal.
const HUNGER_TICKS: i32 = 7 * 20;
const SUN_EVERY: u64 = 4 * 20;
const SUN_HARM: f32 = 1.0;
/// How much harder a turned player strikes.
const TURNED_BLOW: f32 = 3.0;
const ZOMBIES: [&str; 5] =
    ["minecraft:zombie", "minecraft:husk", "minecraft:drowned", "minecraft:zombie_villager", "minecraft:zombified_piglin"];

#[derive(Default)]
struct State {
    /// The dead, by entity id, and which of them were turned.
    dead: HashSet<u32>,
    turned: HashSet<u32>,
    /// Healing meant for them, to poison them with.
    healed: Vec<(u32, f32)>,
    struck: Vec<u32>,
    /// Who finished using something, and each one's food a tick ago.
    ate: HashSet<u32>,
    food: HashMap<u32, (i32, f32)>,
    hunger: Option<EffectKey>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Default::default);

thread_local! {
    /// While a potion's turned-round doing is done, so that it isn't turned again.
    static TURNING: Cell<bool> = const { Cell::new(false) };
}

fn is_dead(entity: u32) -> bool {
    STATE.lock().is_ok_and(|s| s.dead.contains(&entity))
}

/// What an effect does to a player, as the engine's effects say it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Doing {
    Heal(f32),
    /// Magic harm.
    Harm(f32),
    Poison,
}

/// What `doing` does to the dead instead. A potion heals whole points, two or more: a point is
/// regeneration's, and a fraction a mod's own healing.
fn turned(doing: Doing) -> Option<Doing> {
    match doing {
        Doing::Heal(n) if n >= 2.0 && n.fract() == 0.0 => Some(Doing::Harm(n * 1.5)),
        Doing::Harm(n) => Some(Doing::Heal((n / 1.5).round().max(1.0))),
        Doing::Poison => Some(Doing::Heal(1.0)),
        Doing::Heal(_) => None,
    }
}

/// From the engine's effects: what `doing` is to `entity`, when not itself.
pub fn effect(entity: u32, doing: Doing) -> Option<Doing> {
    if TURNING.get() || !is_dead(entity) { None } else { turned(doing) }
}

/// Does `f` with nothing turned round.
pub fn plainly(f: impl FnOnce()) {
    TURNING.set(true);
    f();
    TURNING.set(false);
}

/// `entity` is about to heal `amount`: whether it is poisoned with that instead. Its own slow
/// healing on a full stomach stays.
pub fn heals(entity: u32, amount: f32) -> bool {
    if amount <= 1.0 || TURNING.get() || !is_dead(entity) {
        return false;
    }
    if let Ok(mut s) = STATE.lock()
        && s.healed.len() < 256
    {
        s.healed.push((entity, amount));
    }
    true
}

pub fn applicable(entity: u32, effect: EffectKey) -> Option<EffectApplicable> {
    STATE.lock().is_ok_and(|s| s.hunger == Some(effect) && s.dead.contains(&entity)).then_some(EffectApplicable::Deny)
}

/// Whether the mob of `kind` leaves `target` be.
pub fn left_alone(kind: &str, target: u32) -> bool {
    ZOMBIES.contains(&kind) && is_dead(target)
}

pub fn finished_using(entity: u32) {
    if let Ok(mut s) = STATE.lock()
        && s.dead.contains(&entity)
    {
        s.ate.insert(entity);
    }
}

/// `causing` strikes `victim` hand to hand: the damage that adds.
pub fn strikes(causing: u32, victim: u32) -> f32 {
    let Ok(mut s) = STATE.lock() else { return 0.0 };
    if !s.dead.contains(&causing) {
        return 0.0;
    }
    if s.struck.len() < 64 {
        s.struck.push(victim);
    }
    if s.turned.contains(&causing) { TURNED_BLOW } else { 0.0 }
}

fn poison(host: &mut dyn ServerHost, living: LivingRef, ticks: i32, amplifier: i32) {
    let Some(key) = host.effect_key("minecraft:poison") else { return };
    // More of the same comes on top.
    let had = living.effect(host, key).filter(|e| e.amplifier == amplifier && e.duration > 0).map_or(0, |e| e.duration);
    living.add_effect(host, &ActiveEffect::new(key, (had + ticks).min(60 * 20), amplifier, false, true, true));
}

/// Whether the sun reaches it, with nothing on.
fn burns(host: &dyn ServerHost, p: PlayerRef, living: LivingRef) -> bool {
    let entity = p.entity();
    let (Some(level), Some(at)) = (entity.level(host), entity.position(host)) else { return false };
    let eye = entity.eye_height(host).unwrap_or(1.6);
    let pos = [at[0].floor() as i32, (at[1] + eye).floor() as i32, at[2].floor() as i32];
    let bare = [EquipmentSlot::Head, EquipmentSlot::Chest, EquipmentSlot::Legs, EquipmentSlot::Feet]
        .into_iter()
        .all(|s| living.equipment(host, s).is_none_or(|s| s.count() == 0));
    bare
        && level.dimension_id() != "minecraft:the_end"
        && level.day_time(host).is_some_and(|t| t.rem_euclid(24000) < 13000)
        && level.can_see_sky(host, pos) == Some(true)
        && level.is_raining_at(host, pos) != Some(true)
        && entity.is_in_water(host) != Some(true)
}

/// Each server tick.
pub fn tick(host: &mut dyn ServerHost, players: &[(PlayerRef, Option<String>)], tick: u64) {
    let mut dead = Vec::new();
    let mut turned = HashSet::new();
    for (p, character) in players {
        let entity = p.entity();
        let zombie = entity.tags(host).unwrap_or_default().iter().any(|t| t == ZOMBIE_TAG);
        if zombie {
            turned.insert(entity.id());
        }
        if zombie || character.as_deref() == Some(YOSHIKA) || crate::all_mode::borrows(p.uuid(), YOSHIKA) {
            dead.push(*p);
        }
    }
    let (healed, struck, ate, food) = {
        let hunger = host.effect_key("minecraft:hunger");
        let Ok(mut s) = STATE.lock() else { return };
        s.hunger = hunger;
        s.turned = turned;
        s.dead = dead.iter().map(|p| p.entity().id()).collect();
        (std::mem::take(&mut s.healed), std::mem::take(&mut s.struck), std::mem::take(&mut s.ate), std::mem::take(&mut s.food))
    };
    if let Some(key) = host.effect_key("minecraft:hunger") {
        for id in struck {
            if let Some(l) = host.entity(id).and_then(|e| host.living(e)) {
                l.add_effect(host, &ActiveEffect::new(key, HUNGER_TICKS, 0, false, true, true));
            }
        }
    }
    let mut now = HashMap::new();
    for p in dead {
        let entity = p.entity();
        let id = entity.id();
        let Some(living) = host.living(entity).filter(|l| l.health(host).is_some_and(|h| h > 0.0)) else { continue };
        if let Some(f) = p.food(host) {
            // Something eaten: it filled the stomach, as a drink doesn't.
            if ate.contains(&id) && food.get(&id).is_some_and(|(level, full)| f.level > *level || f.saturation > *full) {
                poison(host, living, FOOD_TICKS, 0);
            }
            now.insert(id, (f.level, f.saturation));
        }
        if let Some(key) = host.effect_key("minecraft:regeneration")
            && let Some(e) = living.effect(host, key)
        {
            living.remove_effect(host, key);
            poison(host, living, if e.duration < 0 { 60 * 20 } else { e.duration }, e.amplifier);
        }
        let much: f32 = healed.iter().filter(|(h, _)| *h == id).map(|(_, n)| n).sum();
        if much > 0.0 {
            poison(host, living, much.ceil() as i32 * POISON_EVERY, 0);
        }
        if tick % SUN_EVERY == 0 && burns(host, p, living) {
            let _ = entity.hurt(host, "minecraft:on_fire", SUN_HARM, None, None);
        }
        // Zombies that were after them before they died lose interest.
        if tick % 20 == 0
            && let (Some(level), Some(at)) = (entity.level(host), entity.position(host))
        {
            for near in level.entities_in(host, at.map(|v| v - 40.0), at.map(|v| v + 40.0)).unwrap_or_default() {
                if near.kind(host).is_some_and(|k| ZOMBIES.contains(&k.id(host).as_ref()))
                    && let Some(mob) = host.mob(near)
                    && mob.target(host).is_some_and(|t| t.entity().id() == id)
                {
                    let _ = mob.set_target(host, None::<LivingRef>);
                }
            }
        }
    }
    if let Ok(mut s) = STATE.lock() {
        s.food = now;
    }
}

/// From the engine's targeting: whether `mob` may not go for `target`.
pub fn spares(host: &dyn Host, mob: mod_api::EntityRef, target: Option<LivingRef>) -> bool {
    target.is_some_and(|t| is_dead(t.entity().id())) && mob.kind(host).is_some_and(|k| target.is_some_and(|t| left_alone(k.id(host).as_ref(), t.entity().id())))
}

pub fn clear() {
    if let Ok(mut s) = STATE.lock() {
        *s = State::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn potions_work_the_other_way_round() {
        // Healing (4) harms as Harming (6) would, and the other way.
        assert_eq!(turned(Doing::Heal(4.0)), Some(Doing::Harm(6.0)));
        assert_eq!(turned(Doing::Harm(6.0)), Some(Doing::Heal(4.0)));
        assert_eq!(turned(Doing::Harm(12.0)), Some(Doing::Heal(8.0)));
        assert_eq!(turned(Doing::Poison), Some(Doing::Heal(1.0)));
        assert_eq!(turned(Doing::Heal(1.0)), None);
        assert_eq!(turned(Doing::Heal(5.001)), None);
    }

    #[test]
    fn only_the_dead_are_turned_round() {
        {
            let mut s = STATE.lock().unwrap();
            s.dead.extend([61_001, 61_002]);
            s.turned.insert(61_002);
        }
        assert_eq!(effect(61_009, Doing::Poison), None);
        assert_eq!(effect(61_001, Doing::Poison), Some(Doing::Heal(1.0)));
        plainly(|| assert_eq!(effect(61_001, Doing::Heal(4.0)), None));
        assert!(heals(61_001, 3.0) && !heals(61_001, 1.0) && !heals(61_009, 3.0));
        plainly(|| assert!(!heals(61_001, 4.0)));
        assert_eq!((strikes(61_001, 5), strikes(61_002, 5), strikes(61_009, 5)), (0.0, TURNED_BLOW, 0.0));
        assert!(left_alone("minecraft:husk", 61_001));
        assert!(!left_alone("minecraft:skeleton", 61_001));
        assert!(!left_alone("minecraft:husk", 61_009));
    }
}
