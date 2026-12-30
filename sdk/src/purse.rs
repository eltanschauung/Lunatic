//! Jo'on's Purse: a bundle, and the only place Spend Wealth takes anything from. What she carries
//! outside it is never spent. It holds things by what they are worth, not how many they are, and only
//! what may be spent and is worth something by itself.

use std::sync::Mutex;

use mod_api::{ClientHost, Compound, HookId, ItemBarEvent, ItemPart, ItemStack, PlayerRef, ServerHost, StackedOnOther, Tag};

pub const PURSE: &str = "lunatic:joon_purse";
/// What it holds, in hundredths of a coin: about what ten wealth levels would cost, were the last five
/// paid in coins too, each two and a half times the one below.
pub const HOLDS: i128 = 250_000 * 100;
/// Stacks in it at the most: it is one item, sent and saved whole.
pub const STACKS: usize = 64;
const CONTENTS: &str = "minecraft:bundle_contents";

/// What one of `id` counts for in it, in hundredths of a coin: nothing for what it does not take.
fn price(id: &str, plain: bool) -> i128 {
    if plain && crate::arts::spendable(id) && crate::value::counts_alone(id) {
        (f64::from(crate::value::worth(id).coins) * 100.0).round() as i128
    } else {
        0
    }
}

/// What the things in it, by id, whether they are plain, and count, are worth together.
pub fn worth<'a>(inside: impl Iterator<Item = (&'a str, bool, u32)>) -> i128 {
    inside.map(|(id, plain, count)| price(id, plain) * i128::from(count)).sum()
}

/// How many more of `(id, plain)` go in, stacking to `most`, with `spare` places in stacks begun.
pub fn room<'a>(inside: impl Iterator<Item = (&'a str, bool, u32)>, stacks: usize, (id, plain): (&str, bool), most: u32, spare: u32) -> u32 {
    let each = price(id, plain);
    if each <= 0 {
        return 0;
    }
    let by_worth = u32::try_from((HOLDS - worth(inside)).max(0) / each).unwrap_or(u32::MAX);
    by_worth.min(spare + STACKS.saturating_sub(stacks) as u32 * most)
}

/// How full of them it is, 0 to 1.
pub fn full<'a>(inside: impl Iterator<Item = (&'a str, bool, u32)>) -> f32 {
    worth(inside) as f32 / HOLDS as f32
}

/// How full the purse is whose tooltip is being drawn.
static SHOWN: Mutex<Option<f32>> = Mutex::new(None);

pub fn show(full: Option<f32>) {
    if let Ok(mut s) = SHOWN.lock() {
        *s = full;
    }
}

pub fn take_shown() -> Option<f32> {
    SHOWN.lock().ok()?.take()
}

/// The bar under it, by worth.
pub struct Purse;

impl ItemPart for Purse {
    fn item_subscribed(&self) -> &'static [Option<HookId>] {
        &[Some(HookId::ItemBar)]
    }

    fn item_bar(&self, _: &dyn ClientHost, event: &mut ItemBarEvent<'_>) {
        let inside = inside(event.stack);
        let full = full(inside.iter().map(|(_, id, n)| (id.as_str(), true, *n)));
        *event.bar = (full > 0.0).then(|| ((1 + (full * 12.0) as i32).min(13), if full >= 1.0 { 0xFF5454 } else { 0x7087FF }));
    }
}

/// The first purse `p` has: its slot and itself.
pub fn of(host: &mut dyn ServerHost, p: PlayerRef) -> Option<(u32, ItemStack)> {
    p.inventory_slots(host).unwrap_or_default().into_iter().find(|(_, s)| s.item().id(host) == PURSE)
}

fn plain(t: &Tag) -> Option<(String, u32)> {
    let Tag::Compound(i) = t else { return None };
    let Some(Tag::String(id)) = i.get(&"id".into()) else { return None };
    // Enchanted, renamed or worn: not money.
    if i.get(&"components".into()).is_some() {
        return None;
    }
    let count = match i.get(&"count".into()) {
        Some(Tag::Int(n)) => u32::try_from(*n).ok()?,
        Some(Tag::Byte(n)) => u32::try_from(*n).ok()?,
        _ => 1,
    };
    Some((id.to_string().ok()?, count))
}

fn contents(c: &Compound) -> &[Tag] {
    match c.get(&CONTENTS.into()) {
        Some(Tag::List(items)) => items,
        _ => &[],
    }
}

/// The plain things in `purse`: where each is in it, what, and how many.
pub fn inside(purse: &ItemStack) -> Vec<(usize, String, u32)> {
    let Some(c) = purse.components() else { return Vec::new() };
    contents(c.as_nbt()).iter().enumerate().filter_map(|(i, t)| plain(t).map(|(id, n)| (i, id, n))).collect()
}

/// `c` with `(where, how many)` of each of `taken` gone.
fn less(c: &Compound, taken: &[(usize, u32)]) -> Compound {
    let left = contents(c).iter().enumerate().filter_map(|(i, t)| {
        let gone: u32 = taken.iter().filter(|x| x.0 == i).map(|x| x.1).sum();
        let (Tag::Compound(item), Some((_, count)), true) = (t, plain(t), gone > 0) else { return Some(t.clone()) };
        let mut item = item.clone();
        item.insert("count".into(), Tag::Int(count.checked_sub(gone).filter(|n| *n > 0)? as i32));
        Some(Tag::Compound(item))
    });
    let left: Vec<Tag> = left.collect();
    let mut c = c.clone();
    c.insert(CONTENTS.into(), Tag::List(left));
    c
}

/// How many of `id` one stack holds.
fn stacks_to(id: &str) -> u32 {
    match id {
        "minecraft:ender_pearl" => 16,
        "minecraft:saddle" => 1,
        _ if id.ends_with("_banner_pattern") || id.contains(":music_disc_") => 1,
        _ => 64,
    }
}

/// `c` with `count` more of `id` in it, the newest in front: the next out.
fn more(c: &Compound, id: &str, mut count: u32) -> Compound {
    let most = stacks_to(id);
    let mut all = contents(c).to_vec();
    while count > 0 {
        let begun = all.iter().position(|t| plain(t).is_some_and(|(i, n)| i == id && n < most));
        let has = begun.and_then(|i| plain(&all.remove(i))).map_or(0, |(_, n)| n);
        let part = count.min(most - has);
        let item: Compound = [("id".into(), Tag::String(id.into())), ("count".into(), Tag::Int((has + part) as i32))].into();
        all.insert(0, Tag::Compound(item));
        count -= part;
    }
    let mut c = c.clone();
    c.insert(CONTENTS.into(), Tag::List(all));
    c
}

/// How many more of `stack`, one of `id`, go in `purse`.
fn fits(purse: &ItemStack, stack: &ItemStack, id: &str) -> u32 {
    let bare = Compound::new();
    let all = contents(purse.components().map_or(&bare, |c| c.as_nbt()));
    let inside: Vec<(String, u32)> = all.iter().filter_map(plain).collect();
    let most = stacks_to(id);
    let spare = inside.iter().filter(|(i, _)| i == id).map(|(_, n)| most.saturating_sub(*n)).sum();
    let whole = stack.components().is_none() && !stack.is_damaged();
    room(inside.iter().map(|(i, n)| (i.as_str(), true, *n)), all.len(), (id, whole), most, spare)
}

fn put(purse: &mut ItemStack, id: &str, count: u32) -> bool {
    let new = more(purse.components().map_or(&Compound::new(), |c| c.as_nbt()), id, count);
    purse.set_components(new).is_ok()
}

/// A click with or on a purse: whether it was done here, by worth and not by the game's bundle rules.
pub fn click(event: &mut StackedOnOther<'_>, id: impl Fn(&ItemStack) -> Option<String>) -> bool {
    let is_purse = |s: &ItemStack| id(s).is_some_and(|i| i == PURSE);
    let (carried, clicked) = (event.carried.get().cloned(), event.clicked.item());
    match (carried, clicked, event.primary) {
        // The purse on a stack: what fits goes in.
        (Some(mut purse), Some(other), true) if is_purse(&purse) => {
            let Some(what) = id(&other) else { return true };
            let count = fits(&purse, &other, &what).min(other.count());
            let mut filled = purse.clone();
            if count > 0 && put(&mut filled, &what, count) && event.clicked.may_pickup() {
                if let Some(taken) = event.clicked.safe_take(other.count(), count)
                    && put(&mut purse, &what, taken.count())
                {
                    event.carried.set(Some(purse));
                }
            }
            true
        }
        // A stack on the purse.
        (Some(other), Some(mut purse), true) if is_purse(&purse) => {
            let Some(what) = id(&other) else { return true };
            let count = fits(&purse, &other, &what).min(other.count());
            if count > 0 && event.clicked.allow_modification() && put(&mut purse, &what, count) && event.clicked.safe_take(1, 1).is_some() {
                event.clicked.safe_insert(Some(purse), 1);
                event.carried.set(other.shrink(count));
            }
            true
        }
        // The purse on an empty slot, right click, takes a stack out as a bundle does; but what such a
        // slot refused the bundle would put back by its own weight, and lose.
        (Some(purse), None, false) if is_purse(&purse) => !event.clicked.may_place(&purse),
        _ => false,
    }
}

/// Takes those out of the purse in `slot`: false if it can't be done.
pub fn take(host: &mut dyn ServerHost, p: PlayerRef, (slot, mut purse): (u32, ItemStack), taken: &[(usize, u32)]) -> bool {
    let Some(left) = purse.components().map(|c| less(c.as_nbt(), taken)) else { return false };
    purse.set_components(left).is_ok() && p.set_inventory_slot(host, slot, Some(purse)).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, count: i32) -> Tag {
        Tag::Compound([("id".into(), Tag::String(id.into())), ("count".into(), Tag::Int(count))].into())
    }

    #[test]
    fn it_holds_by_worth_and_nothing_worthless() {
        let empty = || std::iter::empty();
        assert_eq!(room(empty(), 0, ("minecraft:dirt", true), 64, 0), 0);
        assert_eq!(room(empty(), 0, ("block_variety:compressed_dirt_6", true), 64, 0), 0);
        assert!(room(empty(), 0, ("block_variety:compressed_dirt_7", true), 64, 0) > 64);
        assert_eq!(room(empty(), 0, ("minecraft:diamond_sword", true), 1, 0), 0);
        assert_eq!(room(empty(), 0, ("minecraft:diamond", false), 64, 0), 0, "a named one");
        assert_eq!(room(empty(), 0, ("minecraft:netherite_ingot", true), 64, 0), 384);
        assert_eq!(room([("minecraft:netherite_ingot", true, 384)].into_iter(), 6, ("minecraft:diamond", true), 64, 0), 10);
        assert_eq!(room([("minecraft:iron_ingot", true, 60)].into_iter(), STACKS, ("minecraft:iron_ingot", true), 64, 4), 4);
    }

    #[test]
    fn only_what_is_spent_leaves_it() {
        let mut named = match item("minecraft:diamond", 1) { Tag::Compound(c) => c, _ => unreachable!() };
        named.insert("components".into(), Tag::Compound(Compound::new()));
        let c: Compound = [(CONTENTS.into(), Tag::List(vec![item("minecraft:gold_ingot", 9), item("minecraft:diamond", 3), Tag::Compound(named)]))].into();
        let left = less(&c, &[(0, 9), (1, 1)]);
        let now: Vec<_> = contents(&left).iter().map(plain).collect();
        assert_eq!(now, [Some(("minecraft:diamond".to_owned(), 2)), None], "the named one stays, and is no money");
        assert_eq!(contents(&less(&c, &[])).len(), 3);
    }

    #[test]
    fn it_fills_and_empties() {
        let c = more(&Compound::new(), "minecraft:diamond", 100);
        let held: Vec<_> = contents(&c).iter().filter_map(plain).collect();
        assert_eq!(held, [("minecraft:diamond".to_owned(), 36), ("minecraft:diamond".to_owned(), 64)]);
        // A stack begun is filled first.
        let c = more(&c, "minecraft:diamond", 30);
        assert_eq!(contents(&c).iter().filter_map(plain).map(|x| x.1).collect::<Vec<_>>(), [2, 64, 64]);
        assert_eq!(contents(&more(&c, "minecraft:saddle", 1)).len(), 4);
        assert_eq!(contents(&less(&c, &[(0, 2), (1, 64)])).len(), 1);
    }
}
