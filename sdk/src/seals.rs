//! Spell Seals: an empty spell card that takes one of the spells on the Magic page (a right click on
//! it there) and casts it from the hand. The game's Magic page casts it
//! (`mixins/magic-seal.rs`), so it needs, costs and recharges just what it does there: the spell
//! known to whoever uses the seal, and whatever else the spell asks for.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use mod_api::{Compound, HostSide, HostTransaction, InteractionResult, ItemPart, ItemPlace, ItemStack, ServerHost, Tag, Text, UseItemEvent};

pub const SEAL: &str = "lunatic:spell_seal";
/// The Magic page asks for a seal with a cast of this and the spell's path.
pub const ASKS: &str = "lunatic:seal/";
const BOUND: &str = "lunatic:sealed_spell";

/// The spells asked for with seals, by player, until their next tick.
static ASKED: LazyLock<Mutex<HashMap<u128, String>>> = LazyLock::new(Default::default);

/// The spell a request for a seal names.
pub fn asked_for(request: &str) -> Option<String> {
    request.strip_prefix(ASKS).map(|path| format!("lunatic:{path}"))
}

/// The spell `player` used a seal for since this was last asked.
pub fn take(player: u128) -> Option<String> {
    ASKED.lock().ok()?.remove(&player)
}

fn spell_in(components: &Compound) -> Option<String> {
    let Some(Tag::Compound(data)) = components.get(&"minecraft:custom_data".into()) else { return None };
    match data.get(&BOUND.into()) {
        Some(Tag::String(id)) => id.to_string().ok(),
        _ => None,
    }
}

fn spell_of(stack: &ItemStack) -> Option<String> {
    spell_in(stack.components()?.as_nbt())
}

/// What a seal with `spell` in it has: the spell, and its name on it.
fn with_spell(mut patch: Compound, spell: &str, name: &str) -> Compound {
    let mut data = match patch.get(&"minecraft:custom_data".into()) {
        Some(Tag::Compound(d)) => d.clone(),
        _ => Compound::default(),
    };
    data.insert(BOUND.into(), Tag::String(spell.into()));
    patch.insert("minecraft:custom_data".into(), Tag::Compound(data));
    patch.insert("minecraft:item_name".into(), Tag::String(format!("Spell Seal: {name}").as_str().into()));
    patch
}

/// What a seal has once its spell is taken off it: nothing of it left.
fn without_spell(mut patch: Compound) -> Compound {
    let custom = "minecraft:custom_data";
    if let Some(Tag::Compound(mut data)) = patch.remove(&custom.into()) {
        data.remove(&BOUND.into());
        if !data.is_empty() {
            patch.insert(custom.into(), Tag::Compound(data));
        }
    }
    patch.remove(&"minecraft:item_name".into());
    patch
}

/// Which of the seals `player` carries takes the spell, by what each holds, in the order they are
/// looked at (`hands` of them in hand), and whether it is taken off that one: off a seal that has it
/// already, else into the first empty one, else over what the one in hand holds.
fn which(seals: &[Option<String>], hands: usize, spell: &str) -> Option<(usize, bool)> {
    let at = |want: Option<&str>| seals.iter().position(|s| s.as_deref() == want);
    at(Some(spell)).map(|i| (i, true)).or_else(|| at(None).or((hands > 0).then_some(0)).map(|i| (i, false)))
}

/// Takes `spell` off the seal of `player`'s that has it, or else puts it in one: an empty one in
/// their hand or carried, or else the one in their hand.
pub fn bind(host: &mut dyn ServerHost, player: u128, spell: &str, name: &str) -> String {
    let hands = [mod_api::Hand::Main, mod_api::Hand::Off].map(|hand| ItemPlace::PlayerHand { player, hand });
    let is_seal = |host: &dyn ServerHost, s: &ItemStack| s.item().id(host) == SEAL;
    let mut held = 0;
    let mut seals = Vec::new();
    for (i, place) in hands.into_iter().chain((0..36).map(|slot| ItemPlace::PlayerSlot { player, slot })).enumerate() {
        if let Some(s) = place.stack(host).filter(|s| is_seal(host, s)) {
            held += usize::from(i < 2);
            seals.push((place, spell_of(&s)));
        }
    }
    let holds: Vec<Option<String>> = seals.iter().map(|(_, s)| s.clone()).collect();
    let Some((at, off)) = which(&holds, held, spell) else { return "You need an empty Spell Seal".into() };
    let (place, _) = seals.swap_remove(at);
    let done = host.transaction(|host, tx| {
        place
            .edit(host, tx, |s| {
                let patch = s.components().map(|c| c.as_nbt().clone()).unwrap_or_default();
                let _ = s.set_components(if off { without_spell(patch) } else { with_spell(patch, spell, name) });
            })
            .then_some(())
            .ok_or(())
    });
    if done.is_err() {
        return "The seal wouldn't take it".into();
    }
    if let Some(e) = host.player(player).map(|p| p.entity())
        && let (Some(level), Some(at)) = (e.level(host), e.position(host))
    {
        level.play_sound(host, "minecraft:block.enchantment_table.use", at, mod_api::SoundSource::Players, 0.8, if off { 0.8 } else { 1.4 });
    }
    if off { format!("Unsealed: {name}") } else { format!("Sealed: {name}") }
}

/// Tells `player`, over their hotbar.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: String) {
    if let Some(p) = host.player(player) {
        let _ = p.action_bar(host, Text::literal(text));
    }
}

pub struct Seal;

impl ItemPart for Seal {
    fn item_subscribed(&self) -> &'static [Option<mod_api::HookId>] {
        &[Some(mod_api::HookId::UseItem)]
    }

    fn use_item(&self, host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        let place = ItemPlace::PlayerHand { player: event.player, hand: event.hand };
        let Some(spell) = place.stack(host).as_ref().and_then(spell_of) else {
            tell(host, event.player, "Right-click a spell on your Magic page to seal it".into());
            return Some(InteractionResult::Fail);
        };
        if let Ok(mut asked) = ASKED.lock() {
            asked.insert(event.player, spell);
        }
        Some(InteractionResult::Success)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asking_again_takes_it_off() {
        let (rain, wave) = (Some("rain".to_owned()), Some("wave".to_owned()));
        assert_eq!(which(&[None], 1, "rain"), Some((0, false)));
        assert_eq!(which(&[rain.clone()], 0, "rain"), Some((0, true)), "the same one, wherever it is");
        assert_eq!(which(&[wave.clone(), None], 1, "rain"), Some((1, false)), "an empty one before a full one");
        assert_eq!(which(&[wave.clone()], 1, "rain"), Some((0, false)), "over the one in hand");
        assert_eq!(which(&[wave], 0, "rain"), None);
        assert_eq!(which(&[], 0, "rain"), None);
        let bare = without_spell(with_spell(Compound::default(), "lunatic:rain", "Rain"));
        assert!(bare.is_empty() && spell_in(&bare).is_none());
    }

    #[test]
    fn a_seal_keeps_its_spell() {
        let one = with_spell(Compound::default(), "lunatic:rain", "Rain");
        assert_eq!(spell_in(&one).as_deref(), Some("lunatic:rain"));
        assert_eq!(spell_in(&with_spell(one, "lunatic:tsunami", "Tsunami")).as_deref(), Some("lunatic:tsunami"));
        assert_eq!(spell_in(&Compound::default()), None);
        assert_eq!((asked_for("lunatic:seal/rain").as_deref(), asked_for("lunatic:rain")), (Some("lunatic:rain"), None));
    }
}
