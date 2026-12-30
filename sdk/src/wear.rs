//! What the characters are given wears with use but never breaks: at the last of its durability it
//! does nothing until repaired (an anvil, or Mending). The gun and the knives have a charge of their
//! own, and the pearl has no end. The powers Touhou Items gives the weapons wear them there.

use mod_api::{Flow, Hand, Host, HostTransaction, ItemPart, ItemPlace, ItemStack, PlayerRef, ServerHost, Text};

/// Worn by the game or by this mod; the rest of [`KEPT`] is Touhou Items' to cap.
const OURS: [&str; 9] = [
    "lunatic:hauchiwa_fan",
    "lunatic:ibuki_gourd",
    "lunatic:koishi_knife",
    "lunatic:koishi_phone",
    "lunatic:lampad_torch",
    "lunatic:miko_stick",
    "lunatic:purification_rod",
    "lunatic:wall_passing_chisel",
    "lunatic:yuuka_parasol",
];
const THEIRS: [&str; 12] = [
    "lunatic:alice_grimoire",
    "lunatic:iku_ribbon",
    "lunatic:kogasa_parasol",
    "lunatic:momiji_scimitar",
    "lunatic:murasa_anchor",
    "lunatic:nue_trident",
    "lunatic:patchouli_grimoire",
    "lunatic:ran_shikigami_card",
    "lunatic:roukanken",
    "lunatic:suwako_iron_ring",
    "lunatic:tenshi_keystone_drill",
    "lunatic:yuyuko_fan",
];
pub const WORN_OUT: &str = "Worn out: repair it on an anvil";

pub fn kept(item: &str) -> bool {
    OURS.contains(&item) || THEIRS.contains(&item)
}

/// Whether `item`, worn by `damage` of `most`, has nothing left in it.
pub fn spent(item: &str, damage: u32, most: u32) -> bool {
    kept(item) && most > 1 && damage + 1 >= most
}

/// The damage after `by` more: one short of breaking at the most.
pub fn after(damage: u32, by: u32, most: u32) -> u32 {
    damage.saturating_add(by).min(most.saturating_sub(1)).max(damage)
}

pub fn is_spent(host: &dyn Host, stack: &ItemStack) -> bool {
    if crate::longbow::marked(stack) {
        return host.max_damage(stack.item()).is_some_and(|m| stack.damage() + 1 >= m);
    }
    let id = stack.item().id(host);
    kept(&id) && host.max_damage(stack.item()).is_some_and(|m| spent(&id, stack.damage(), m))
}

/// Wear on what `player` holds in `hand`, for what this mod does with it.
pub fn wear(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand, by: u32) {
    let place = ItemPlace::PlayerHand { player: player.uuid(), hand };
    let Some(stack) = place.stack(host).filter(|s| kept(&s.item().id(host))) else { return };
    let Some(most) = host.max_damage(stack.item()) else { return };
    let damage = after(stack.damage(), by, most);
    let _ = host.transaction(|host, tx| place.edit(host, tx, |s| s.set_damage(damage)).then_some(()).ok_or(()));
}

/// From `attack_entity`: a blow with a spent one does nothing.
pub fn stays_blow(host: &mut dyn ServerHost) -> bool {
    let Some(player) = host.players().acting_player() else { return false };
    let held = (ItemPlace::PlayerHand { player: player.uuid(), hand: Hand::Main }).stack(host);
    if !held.is_some_and(|s| !crate::longbow::marked(&s) && is_spent(host, &s)) {
        return false;
    }
    let _ = player.action_bar(host, Text::literal(WORN_OUT));
    true
}

/// On each of [`OURS`], and on the bow for Eirin's.
pub struct Kept;

#[mod_api::horizon_part]
impl ItemPart for Kept {
    fn damage_item(&self, host: &mut dyn ServerHost, event: &mut mod_api::DamageItemEvent<'_>) -> Flow {
        if !crate::longbow::marked(event.stack) && !kept(&event.stack.item().id(host)) {
            return Flow::Continue;
        }
        let Some(most) = host.max_damage(event.stack.item()) else { return Flow::Continue };
        event.amount = event.amount.min(most.saturating_sub(1).saturating_sub(event.stack.damage()) as i32);
        if event.amount <= 0 { Flow::Cancel } else { Flow::Continue }
    }
}

pub fn register(registrar: &mut dyn mod_api::Registrar) {
    for id in OURS.into_iter().chain(["minecraft:bow"]) {
        let key = registrar.item_key(id);
        registrar.item_part(key, Kept);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_point_stays_and_disables() {
        assert_eq!((after(0, 3, 250), after(248, 5, 250), after(249, 1, 250)), (3, 249, 249));
        assert!(spent("lunatic:yuuka_parasol", 249, 250) && !spent("lunatic:yuuka_parasol", 248, 250));
        assert!(!spent("lunatic:reisen_gun", 63, 64) && !spent("minecraft:iron_sword", 250, 250));
    }

    #[test]
    fn every_one_of_them_has_durability_and_a_repair() {
        for id in OURS.into_iter().chain(THEIRS) {
            let file = format!("{}/data/lunatic/horizon/item/{}.json", env!("CARGO_MANIFEST_DIR"), id.split_once(':').unwrap().1);
            let text = std::fs::read_to_string(&file).unwrap();
            for part in ["minecraft:max_damage", "minecraft:repairable"] {
                assert!(text.contains(part), "{id} has no {part}");
            }
        }
    }
}
