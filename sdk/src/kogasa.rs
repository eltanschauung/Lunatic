//! Kogasa, who smiths well and loves to startle. What she crafts is a little better than anyone
//! else's: it counts as one level more of the enchantments that suit it, and armour gives a little
//! more. The item only carries a mark: nothing of it shows as an enchantment. And what doesn't see
//! her coming takes more from her hit; Chen has a little of that too.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use mod_api::{
    AttributeModifier, AttributeOperation, Compound, EquipmentSlot, EquipmentSlotGroup, GetEnchantmentLevelEvent, Hand, HostTransaction, Identifier,
    ItemAttributeModifierEvent, ItemPlace, ItemStack, PlayerRef, ServerHost, Tag, Text,
};

const KOGASA: &str = "lunatic:tatara_kogasa";
pub const PARASOL: &str = "lunatic:kogasa_parasol";
const MARK: &str = "lunatic_kogasa_made";

/// What an item in a tag counts as one level more of, by bit of its mark.
const GIFTS: [(&str, &str); 9] = [
    ("minecraft:enchantable/durability", "minecraft:unbreaking"),
    ("minecraft:enchantable/sharp_weapon", "minecraft:sharpness"),
    ("minecraft:enchantable/mining", "minecraft:efficiency"),
    ("minecraft:enchantable/bow", "minecraft:power"),
    ("minecraft:enchantable/crossbow", "minecraft:quick_charge"),
    ("minecraft:enchantable/trident", "minecraft:impaling"),
    ("minecraft:enchantable/mace", "minecraft:density"),
    ("minecraft:enchantable/fishing", "minecraft:lure"),
    ("minecraft:enchantable/armor", ""),
];
const ARMOUR_BIT: i32 = 1 << 8;
/// What each piece of armour gives over its own.
const ARMOUR: f64 = 0.3;
/// The highest Quick Charge that still draws: a sixth would never finish.
const MOST_QUICK_CHARGE: u32 = 5;

/// A hit nobody saw coming, one on a warden that hasn't sensed her, and what her parasol adds.
const UNSEEN: f32 = 1.5;
const WARDEN: f32 = 2.0;
const PARASOL_BONUS: f32 = 0.25;
/// What a blow with it takes on top of any blow's 0.1: exhaustion, four a food point, saturation first.
const PARASOL_EXHAUSTION: f32 = 1.0;
/// Chen's, on anything that hasn't noticed her.
const CHEN_UNSEEN: f32 = 1.1;
/// How far off she is watched for, how often (ticks), and how wide a mob sees: the cosine of 70
/// degrees to either side.
const WATCHED: f64 = 48.0;
const EVERY: u64 = 2;
const SEES: f64 = 0.342;
/// How long a crafted item is waited for, in ticks: it may sit on the cursor a while.
const WAITS: u64 = 60 * 20;

struct Made {
    player: u128,
    stack: ItemStack,
    mark: i32,
    until: u64,
}

static MADE: LazyLock<Mutex<Vec<Made>>> = LazyLock::new(Default::default);
/// By her and whom, what her hit on it is multiplied by.
static OFF_GUARD: LazyLock<Mutex<HashMap<(i32, i32), f32>>> = LazyLock::new(Default::default);

fn is_kogasa(player: u128, character: Option<&str>) -> bool {
    character == Some(KOGASA) || crate::all_mode::has(player, KOGASA)
}

fn mark_in(components: &Compound) -> i32 {
    match components.get(&"minecraft:custom_data".into()) {
        Some(Tag::Compound(d)) => match d.get(&MARK.into()) {
            Some(Tag::Int(n)) => *n,
            _ => 0,
        },
        _ => 0,
    }
}

fn mark_of(stack: &ItemStack) -> i32 {
    stack.components().map_or(0, |c| mark_in(c.as_nbt()))
}

/// The enchantments a mark counts for.
fn gifts(mark: i32) -> impl Iterator<Item = &'static str> {
    GIFTS.iter().enumerate().filter(move |(i, g)| mark & 1 << i != 0 && !g.1.is_empty()).map(|(_, g)| g.1)
}

/// From the crafting and smithing hooks: what `player` just made.
pub fn made(host: &mut dyn ServerHost, player: u128, stack: &ItemStack) {
    if !is_kogasa(player, crate::characters::of(player).as_deref()) || mark_of(stack) != 0 {
        return;
    }
    let item = stack.item();
    let mark = GIFTS.iter().enumerate().fold(0, |mark, (i, (tag, _))| {
        let within = Identifier::parse(tag).ok().and_then(|id| host.tags().key(&id)).and_then(|t| host.tags().is_in_tag(item, t));
        if within == Some(true) { mark | 1 << i } else { mark }
    });
    if mark != 0
        && let Ok(mut m) = MADE.lock()
        && m.len() < 256
    {
        m.push(Made { player, stack: stack.clone(), mark, until: crate::perks::now() + WAITS });
    }
}

/// Marks what was made, once it is in her hands: false while it is nowhere to be found.
fn mark_made(host: &mut dyn ServerHost, p: PlayerRef, m: &Made) -> bool {
    let cursor = p.container_menu(&*host).map(|menu| ItemPlace::PlayerCursor { menu });
    let player = p.uuid();
    let place = (0..41)
        .map(|slot| ItemPlace::PlayerSlot { player, slot })
        .chain([ItemPlace::PlayerHand { player, hand: Hand::Off }])
        .chain(cursor)
        .find(|at| at.stack(host).is_some_and(|s| s.item() == m.stack.item() && s.components() == m.stack.components()));
    let Some(place) = place else { return false };
    host.transaction(|host, tx| {
        place
            .edit(host, tx, |s| {
                let mut patch = s.components().map(|c| c.as_nbt().clone()).unwrap_or_default();
                let mut data = match patch.get(&"minecraft:custom_data".into()) {
                    Some(Tag::Compound(d)) => d.clone(),
                    _ => Compound::default(),
                };
                data.insert(MARK.into(), Tag::Int(m.mark));
                patch.insert("minecraft:custom_data".into(), Tag::Compound(data));
                let _ = s.set_components(patch);
            })
            .then_some(())
            .ok_or(())
    })
    .is_ok()
}

/// What gameplay reads of a stack's enchantments: one level more of what suits what she made.
pub fn enchantments(event: &mut GetEnchantmentLevelEvent<'_>) {
    let mark = mark_of(event.stack);
    if mark == 0 {
        return;
    }
    for id in gifts(mark) {
        if event.target.is_some_and(|t| t.to_string() != id) {
            continue;
        }
        let Ok(id) = Identifier::parse(id) else { continue };
        let level = event.enchantments.level(&id);
        if id.to_string() != "minecraft:quick_charge" || level < MOST_QUICK_CHARGE {
            event.enchantments.set(id, level + 1);
        }
    }
}

fn piece(slot: EquipmentSlotGroup) -> Option<&'static str> {
    Some(match slot {
        EquipmentSlotGroup::Head => "head",
        EquipmentSlotGroup::Chest => "chest",
        EquipmentSlotGroup::Legs => "legs",
        EquipmentSlotGroup::Feet => "feet",
        EquipmentSlotGroup::Body => "body",
        _ => return None,
    })
}

/// A little more from each piece of armour she made.
pub fn attributes(event: &mut ItemAttributeModifierEvent<'_>) {
    if mark_of(event.stack) & ARMOUR_BIT == 0 {
        return;
    }
    let slot = event.modifiers.iter().filter(|m| m.attribute.to_string() == "minecraft:armor").find_map(|m| Some((m.slot, piece(m.slot)?)));
    if let Some((slot, name)) = slot
        && let (Ok(armor), Ok(id)) = (Identifier::parse("minecraft:armor"), Identifier::parse(&format!("lunatic:kogasa_{name}")))
    {
        event.modifiers.add(armor, AttributeModifier::new(id, ARMOUR, AttributeOperation::AddValue), slot);
    }
}

/// Whether eyes at `eye` turned to `yaw` (the way the head faces) have `at` before them.
fn before(eye: [f64; 3], yaw: f32, at: [f64; 3]) -> bool {
    let (x, z) = (at[0] - eye[0], at[2] - eye[2]);
    let far = x.hypot(z);
    let (sin, cos) = f64::from(yaw).to_radians().sin_cos();
    far < 0.6 || (-sin * x + cos * z) / far > SEES
}

/// What a hit is multiplied by.
fn harm(warden: bool, parasol: bool) -> f32 {
    (if warden { WARDEN } else { UNSEEN }) + if parasol { PARASOL_BONUS } else { 0.0 }
}

/// From the damage hook: what `hitter`'s hit on `victim` is multiplied by.
pub fn sneak(hitter: i32, victim: i32) -> f32 {
    let Ok(mut o) = OFF_GUARD.lock() else { return 1.0 };
    let Some(k) = o.get(&(hitter, victim)).copied() else { return 1.0 };
    // Until it is looked at again, the next one is no surprise.
    o.remove(&(hitter, victim));
    if let Ok(mut s) = STARTLED.lock()
        && s.len() < 64
    {
        s.push(hitter);
    }
    k
}

static STARTLED: LazyLock<Mutex<Vec<i32>>> = LazyLock::new(Default::default);

/// Each server tick.
pub fn tick(host: &mut dyn ServerHost, players: &[(PlayerRef, Option<String>)], tick: u64) {
    let pending = MADE.lock().map(|mut m| std::mem::take(&mut *m)).unwrap_or_default();
    for m in pending {
        let Some((p, _)) = players.iter().find(|(p, _)| p.uuid() == m.player) else { continue };
        if !mark_made(host, *p, &m)
            && tick < m.until
            && let Ok(mut left) = MADE.lock()
        {
            left.push(m);
        }
    }
    for hitter in STARTLED.lock().map(|mut s| std::mem::take(&mut *s)).unwrap_or_default() {
        if let Some((p, _)) = players.iter().find(|(p, _)| p.entity().id() as i32 == hitter) {
            let _ = p.action_bar(host, Text::literal("Surprise!"));
        }
    }
    if tick % EVERY != 0 {
        return;
    }
    let mut off = HashMap::new();
    for (p, character) in players {
        let hers = is_kogasa(p.uuid(), character.as_deref());
        if !hers && character.as_deref() != Some(crate::chen::CHEN) && !crate::all_mode::borrows(p.uuid(), crate::chen::CHEN) {
            continue;
        }
        let me = p.entity();
        let (Some(level), Some(at)) = (me.level(host), me.position(host)) else { continue };
        let holds = |slot| host.living(me).and_then(|l| l.equipment(host, slot)).is_some_and(|s| s.item().id(host) == PARASOL);
        let parasol = holds(EquipmentSlot::MainHand) || holds(EquipmentSlot::OffHand);
        for near in level.entities_in(host, at.map(|v| v - WATCHED), at.map(|v| v + WATCHED)).unwrap_or_default() {
            if near.id() == me.id() {
                continue;
            }
            let Some(living) = host.living(near) else { continue };
            let warden = near.kind(host).is_some_and(|k| k.id(host) == "minecraft:warden");
            let aware = if warden {
                // Blind: it is her it is after, or it hasn't noticed.
                host.mob(near).and_then(|m| m.target(host)).is_some_and(|t| t.entity().id() == me.id())
            } else {
                match (near.position(host), near.head_yaw(host)) {
                    (Some(eye), Some(yaw)) => before(eye, yaw, at) && living.has_line_of_sight(host, me) != Some(false),
                    // What has no face can't be crept up on.
                    _ => true,
                }
            };
            if !aware {
                off.insert((me.id() as i32, near.id() as i32), if hers { harm(warden, parasol) } else { CHEN_UNSEEN });
            }
        }
    }
    if let Ok(mut o) = OFF_GUARD.lock() {
        *o = off;
    }
}

/// From `attack_entity`: her parasol is heavy to swing.
pub fn swung(host: &mut dyn ServerHost) {
    let Some(player) = host.players().acting_player() else { return };
    let held = (ItemPlace::PlayerHand { player: player.uuid(), hand: Hand::Main }).stack(host);
    if held.is_some_and(|s| s.item().id(host) == PARASOL) && player.is_creative(host) != Some(true) && !crate::all_mode::free(player.uuid()) {
        let _ = player.add_exhaustion(host, PARASOL_EXHAUSTION);
    }
}

pub fn clear() {
    if let Ok(mut m) = MADE.lock() {
        m.clear();
    }
    if let Ok(mut o) = OFF_GUARD.lock() {
        o.clear();
    }
    if let Ok(mut s) = STARTLED.lock() {
        s.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mob_sees_what_is_before_it() {
        let eye = [0.0, 64.0, 0.0];
        // Yaw 0 faces +z, 90 faces -x.
        assert!(before(eye, 0.0, [0.0, 64.0, 5.0]));
        assert!(!before(eye, 0.0, [0.0, 64.0, -5.0]));
        assert!(!before(eye, 0.0, [5.0, 64.0, 0.0]));
        assert!(before(eye, 90.0, [-5.0, 70.0, 1.0]));
        assert!(before(eye, 360.0, [1.0, 64.0, 5.0]));
    }

    #[test]
    fn a_startling_hit_does_what_was_asked() {
        assert_eq!((harm(false, false), harm(false, true)), (1.5, 1.75));
        assert_eq!((harm(true, false), harm(true, true)), (2.0, 2.25));
        OFF_GUARD.lock().unwrap().insert((91, 92), 1.5);
        assert_eq!(sneak(91, 93), 1.0);
        assert_eq!(sneak(91, 92), 1.5);
        assert_eq!(sneak(91, 92), 1.0);
    }

    #[test]
    fn a_mark_says_what_the_item_counts_for() {
        assert_eq!(gifts(0b11).collect::<Vec<_>>(), ["minecraft:unbreaking", "minecraft:sharpness"]);
        assert_eq!(gifts(ARMOUR_BIT | 1).collect::<Vec<_>>(), ["minecraft:unbreaking"]);
        assert_eq!(GIFTS[8].0, "minecraft:enchantable/armor");
        let data: Compound = [(MARK.into(), Tag::Int(5))].into_iter().collect();
        let all: Compound = [("minecraft:custom_data".into(), Tag::Compound(data))].into_iter().collect();
        assert_eq!(mark_in(&all), 5);
        assert_eq!(mark_in(&Compound::default()), 0);
    }
}
