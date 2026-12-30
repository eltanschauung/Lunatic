//! Eirin's Longbow: a bow that needs no arrows. The game draws and looses only `minecraft:bow`, so
//! what she holds is one, marked and named; `lunatic:eirin_longbow` (from her starting kit or the
//! creative menu) becomes it once carried.
//!
//! - Drawn and let go: one arrow, with Power IV, for food. All its arrows fly twice as fast as a
//!   bow's, so farther and flatter, and hit no harder for it. With her heart awake it withers what it hits.
//! - Let go while sneaking: five arrows in a fan, for experience (VEXP first) and food.

use std::collections::HashSet;
use std::sync::{LazyLock, Mutex};

use mod_api::{Compound, HostSide, HostTransaction, Identifier, ItemPlace, ItemResource, ItemStack, PlayerRef, ServerHost, Tag, Text};

pub const TOKEN: &str = "lunatic:eirin_longbow";
/// In the bow's custom data; Gensokyo Flight knows her weapon by it too.
pub const MARK: &str = "lunatic_longbow";
const BOW: &str = "minecraft:bow";
const EIRIN: &str = "lunatic:yagokoro_eirin";

/// The fan: how many arrows, and how far to each side the outermost go, in degrees
/// (a Multishot crossbow: 10).
pub const FAN: (usize, f32) = (5, 5.0);
/// What a fan costs: levels (or twice that of VEXP, first) and exhaustion (four is a food point,
/// saturation first), as the other character weapons' shots.
pub const FAN_LEVELS: f32 = 0.4;
pub const FAN_EXHAUSTION: f32 = 4.0;
/// What a single arrow costs: half a food point, saturation first.
pub const SHOT_EXHAUSTION: f32 = 2.0;
/// How many times a bow's speed its arrows have. An arrow hits by its speed, so its own damage is
/// as many times less.
const SWIFT: f64 = 2.0;
/// Its Power, and what `MARK` holds on a bow made with it (1: made with Power V).
const POWER: i32 = 4;
const MADE: i8 = 2;
/// The shortest draw that looses anything.
const LEAST_DRAW: i32 = 3;
const WITHER_TICKS: i32 = 5 * 20;
const WITHER_LEVEL: i32 = 1;
/// The player's main inventory and offhand.
const SLOTS: std::ops::Range<i32> = 0..36;

/// Whose bow was let go last, if it was this one: its arrows are shot in the same call.
static SHOOTING: Mutex<Option<u128>> = Mutex::new(None);
/// Set as a bow is let go, for the arrows it looses in the same call.
static FANNING: Mutex<bool> = Mutex::new(false);
static WITHERING: Mutex<Option<u128>> = Mutex::new(None);
/// The withering arrows, by entity id, and whom they hit since the last tick.
static ARROWS: LazyLock<Mutex<HashSet<i32>>> = LazyLock::new(Default::default);
static HITS: Mutex<Vec<i32>> = Mutex::new(Vec::new());

fn text(s: &str, color: &str) -> Tag {
    let mut t = Compound::new();
    t.insert("text".into(), Tag::String(s.into()));
    t.insert("color".into(), Tag::String(color.into()));
    t.insert("italic".into(), Tag::Byte(0));
    Tag::Compound(t)
}

fn compound(entries: &[(&str, Tag)]) -> Tag {
    let mut c = Compound::new();
    for (k, v) in entries {
        c.insert((*k).into(), v.clone());
    }
    Tag::Compound(c)
}

fn lore() -> Tag {
    let lore = [
        "Eirin only. Needs no arrows: a shot costs half a food point, saturation first",
        "Heart awake: arrows wither what they hit",
        "Its arrows fly twice as fast, far and flat",
        "Sneak as you let go: five arrows, for experience and food",
    ];
    Tag::List(lore.iter().map(|l| text(l, "gray")).collect())
}

fn dressed() -> Compound {
    let mut patch = Compound::new();
    patch.insert("minecraft:item_name".into(), text("Eirin's Longbow", "#8FA8FF"));
    patch.insert("minecraft:lore".into(), lore());
    patch.insert("minecraft:custom_data".into(), compound(&[(MARK, Tag::Byte(MADE))]));
    patch.insert("minecraft:item_model".into(), Tag::String(TOKEN.into()));
    patch.insert("minecraft:repairable".into(), compound(&[("items", Tag::String("minecraft:string".into()))]));
    patch.insert(
        "minecraft:enchantments".into(),
        compound(&[("minecraft:power", Tag::Int(POWER)), ("lunatic:soulbound", Tag::Int(1))]),
    );
    patch
}

pub(crate) fn marked(stack: &ItemStack) -> bool {
    stack.components().is_some_and(|c| {
        let n = c.as_nbt();
        ["minecraft:custom_data", "custom_data"]
            .iter()
            .any(|k| matches!(n.get(&(*k).into()), Some(Tag::Compound(d)) if d.get(&MARK.into()).is_some()))
    })
}

fn unbreakable(stack: &ItemStack) -> bool {
    stack.components().is_some_and(|c| !["minecraft:unbreakable", "unbreakable"].iter().all(|k| c.as_nbt().get(&(*k).into()).is_none()))
}

fn hers(player: u128) -> bool {
    crate::all_mode::has(player, EIRIN) || crate::characters::of(player).as_deref() == Some(EIRIN)
}

/// From `arrow_nock`: whether `player` may not draw this bow.
pub fn refuse(host: &mut dyn ServerHost, player: u128, bow: &ItemStack) -> bool {
    if !marked(bow) {
        return false;
    }
    if hers(player) {
        let spent = crate::wear::is_spent(host, bow);
        if spent && let Some(p) = host.player(player) {
            let _ = p.action_bar(host, Text::literal(crate::wear::WORN_OUT));
        }
        return spent;
    }
    if let Some(p) = host.player(player) {
        let _ = p.action_bar(host, Text::literal("Only Eirin can draw this"));
    }
    true
}

/// The arrow the longbow makes for itself. It can't be picked up.
pub fn arrow(host: HostSide<'_>, bow: &ItemStack) -> Option<ItemStack> {
    if !marked(bow) {
        return None;
    }
    let id = Identifier::parse("minecraft:arrow").ok()?;
    let key = match host {
        HostSide::Server(h) => h.item_key(&id),
        HostSide::Client(h) => h.item_key(&id),
    }?;
    let mut stack = ItemStack::new(key, 1)?;
    let mut patch = Compound::new();
    patch.insert("minecraft:intangible_projectile".into(), compound(&[]));
    stack.apply_components(&patch).ok()?;
    Some(stack)
}

/// From `arrow_loose`: false when a fan can't be paid for.
pub fn loose(host: &mut dyn ServerHost, bow: &ItemStack, charge: i32) -> bool {
    if let (Ok(mut f), Ok(mut w), Ok(mut s)) = (FANNING.lock(), WITHERING.lock(), SHOOTING.lock()) {
        (*f, *w, *s) = (false, None, None);
    }
    if !marked(bow) || charge < LEAST_DRAW {
        return true;
    }
    let Some(player) = host.players().acting_player() else { return true };
    if let Ok(mut s) = SHOOTING.lock() {
        *s = Some(player.uuid());
    }
    let me = player.entity();
    let pays = player.is_creative(host) != Some(true) && !crate::all_mode::free(player.uuid());
    if !me.is_crouching(host).unwrap_or(false) {
        if pays {
            let _ = player.add_exhaustion(host, SHOT_EXHAUSTION);
        }
        if crate::perks::awake(me.id() as i32)
            && let Ok(mut w) = WITHERING.lock()
        {
            *w = Some(player.uuid());
        }
        return true;
    }
    if pays {
        if player.food(host).is_some_and(|f| f.level <= 0) {
            let _ = player.action_bar(host, Text::literal("Too hungry for five arrows"));
            return false;
        }
        if !crate::kit_items::pay(host, player, FAN_LEVELS) {
            let _ = player.action_bar(host, Text::literal("Needs experience or VEXP"));
            return false;
        }
        let _ = player.add_exhaustion(host, FAN_EXHAUSTION);
    }
    if let Ok(mut f) = FANNING.lock() {
        *f = true;
    }
    true
}

/// From the engine's count of the arrows a bow looses.
pub fn volley(usual: (usize, f32)) -> (usize, f32) {
    let fan = FANNING.lock().is_ok_and(|mut f| std::mem::take(&mut *f));
    if fan { FAN } else { usual }
}

/// From `entity_shoot_bow`: one of its arrows is off.
pub fn swift(host: &mut dyn ServerHost, player: u128, arrow: u32) {
    if SHOOTING.lock().ok().and_then(|s| *s) != Some(player) {
        return;
    }
    let Some(e) = host.entity(arrow) else { return };
    let (Some(way), Some(shaft)) = (e.velocity(host), host.projectile(e)) else { return };
    let Some(harm) = shaft.base_damage(host) else { return };
    if shaft.set_base_damage(host, harm / SWIFT) {
        let _ = e.set_velocity(host, way.map(|v| v * SWIFT));
    }
}

/// From `entity_shoot_bow`.
pub fn shot(player: u128, arrow: u32) {
    let withers = WITHERING.lock().ok().and_then(|mut w| w.take()) == Some(player);
    if withers && let Ok(mut a) = ARROWS.lock() {
        if a.len() > 1024 {
            a.clear();
        }
        a.insert(arrow as i32);
    }
}

/// From the damage hook: `direct` hit `entity`.
pub fn hit(direct: i32, entity: i32) {
    if direct != 0
        && ARROWS.lock().is_ok_and(|a| a.contains(&direct))
        && let Ok(mut h) = HITS.lock()
        && h.len() < 64
    {
        h.push(entity);
    }
}

pub fn clear() {
    ARROWS.lock().ok().map(|mut a| a.clear());
    HITS.lock().ok().map(|mut h| h.clear());
}

/// Each server tick.
pub fn tick(host: &mut dyn ServerHost, players: &[(PlayerRef, Option<String>)], tick: u64) {
    let hits = HITS.lock().map(|mut h| std::mem::take(&mut *h)).unwrap_or_default();
    for id in hits {
        let Some(living) = u32::try_from(id).ok().and_then(|id| host.entity(id)).and_then(|e| host.living(e)) else { continue };
        if let Some(key) = host.effect_key("minecraft:wither") {
            living.add_effect(host, &mod_api::ActiveEffect::new(key, WITHER_TICKS, WITHER_LEVEL, false, true, true));
        }
    }
    if tick % 10 == 0 {
        for (p, _) in players {
            dress(host, *p);
        }
    }
}

/// What a bow made with Power V has become, if this is one: a level less, unless it was raised.
fn remade(old: &Compound) -> Option<Compound> {
    let key = |c: &Compound, k: &str| [format!("minecraft:{k}"), k.to_owned()].into_iter().find(|k| c.get(&k.as_str().into()).is_some());
    let mut c = old.clone();
    let data = key(&c, "custom_data")?;
    let Some(Tag::Compound(d)) = c.get(&data.as_str().into()) else { return None };
    if matches!(d.get(&MARK.into()), Some(Tag::Byte(MADE))) {
        return None;
    }
    let mut d = d.clone();
    d.insert(MARK.into(), Tag::Byte(MADE));
    c.insert(data.as_str().into(), Tag::Compound(d));
    if let Some(k) = key(&c, "enchantments")
        && let Some(Tag::Compound(e)) = c.get(&k.as_str().into())
        && let Some(p) = key(e, "power")
        && matches!(e.get(&p.as_str().into()), Some(Tag::Int(5)))
    {
        let mut e = e.clone();
        e.insert(p.as_str().into(), Tag::Int(POWER));
        c.insert(k.as_str().into(), Tag::Compound(e));
    }
    let k = key(&c, "lore").unwrap_or_else(|| "minecraft:lore".into());
    c.insert(k.as_str().into(), lore());
    Some(c)
}

/// A carried `lunatic:eirin_longbow` becomes the bow itself; a second one from a new kit goes.
fn dress(host: &mut dyn ServerHost, p: PlayerRef) {
    let places = || {
        SLOTS
            .map(|slot| ItemPlace::PlayerSlot { player: p.uuid(), slot })
            .chain([ItemPlace::PlayerHand { player: p.uuid(), hand: mod_api::Hand::Off }])
    };
    // One from before it wore: made anew, with the enchantments it has.
    for at in places().collect::<Vec<_>>() {
        let Some(old) = at.stack(host).filter(|s| marked(s) && unbreakable(s)) else { continue };
        let mut new = old.clone();
        let Some(mut c) = old.components().map(|c| c.as_nbt().clone()) else { continue };
        c.remove(&"minecraft:unbreakable".into());
        c.remove(&"unbreakable".into());
        c.insert("minecraft:repairable".into(), compound(&[("items", Tag::String("minecraft:string".into()))]));
        if new.set_components(c).is_err() {
            continue;
        }
        let to = ItemResource::of(&new);
        let _ = host.transaction(|host, tx| if at.exchange(host, tx, &to, 1) == 1 { Ok(()) } else { Err(()) });
    }
    for at in places().collect::<Vec<_>>() {
        let Some(old) = at.stack(host).filter(marked) else { continue };
        let Some(c) = old.components().and_then(|c| remade(c.as_nbt())) else { continue };
        let mut new = old.clone();
        if new.set_components(c).is_err() {
            continue;
        }
        let to = ItemResource::of(&new);
        let _ = host.transaction(|host, tx| if at.exchange(host, tx, &to, 1) == 1 { Ok(()) } else { Err(()) });
    }
    let tokens: Vec<ItemPlace> =
        places().filter(|at| at.stack(host).is_some_and(|s| s.item().id(host) == TOKEN)).collect();
    if tokens.is_empty() {
        return;
    }
    let mut has = p.is_creative(host) != Some(true) && places().any(|at| at.stack(host).is_some_and(|s| marked(&s)));
    let Some(key) = Identifier::parse(BOW).ok().and_then(|id| host.item_key(&id)) else { return };
    for at in tokens {
        let (Some(token), Some(mut bow)) = (at.stack(host), ItemStack::new(key, 1)) else { continue };
        if bow.apply_components(&dressed()).is_err() {
            return;
        }
        let (token, bow) = (ItemResource::of(&token), ItemResource::of(&bow));
        let done = host.transaction(|host, tx| {
            if at.extract(host, tx, &token, 1) != 1 || (!has && at.insert(host, tx, &bow, 1) != 1) {
                return Err(());
            }
            Ok(())
        });
        has |= done.is_ok() && p.is_creative(host) != Some(true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fan_is_five_arrows_once() {
        *FANNING.lock().unwrap() = true;
        assert_eq!(volley((1, 0.0)), (5, 5.0));
        assert_eq!(volley((1, 0.0)), (1, 0.0));
    }

    #[test]
    fn only_her_withering_arrows_wither() {
        *WITHERING.lock().unwrap() = Some(7);
        shot(7, 41);
        shot(7, 42);
        hit(42, 5);
        hit(0, 5);
        hit(41, 6);
        assert_eq!(std::mem::take(&mut *HITS.lock().unwrap()), vec![6]);
    }

    #[test]
    fn it_has_power_four_and_wears() {
        let d = dressed();
        let Some(Tag::Compound(e)) = d.get(&"minecraft:enchantments".into()) else { panic!() };
        assert!(matches!(e.get(&"minecraft:power".into()), Some(Tag::Int(4))));
        assert!(remade(&d).is_none(), "new ones are as they should be");
        assert!(d.get(&"minecraft:unbreakable".into()).is_none() && d.get(&"minecraft:repairable".into()).is_some());
    }

    #[test]
    fn an_old_one_loses_a_level_once() {
        let mut d = dressed();
        d.insert("minecraft:custom_data".into(), compound(&[(MARK, Tag::Byte(1))]));
        d.insert("minecraft:enchantments".into(), compound(&[("minecraft:power", Tag::Int(5)), ("minecraft:flame", Tag::Int(1))]));
        let new = remade(&d).unwrap();
        let Some(Tag::Compound(e)) = new.get(&"minecraft:enchantments".into()) else { panic!() };
        assert!(matches!(e.get(&"minecraft:power".into()), Some(Tag::Int(4))) && e.get(&"minecraft:flame".into()).is_some());
        assert!(remade(&new).is_none());
    }
}
