//! Character items with a use of their own: Kaguya's Hourai Elixir (five seconds of Resistance V,
//! then a long recharge) and Patchouli's Grimoire: a use, and
//! Touhou Items fires its danmaku ([`TOME_FIRE_TAG`]); a sneaking use asks for a card
//! ([`TOME_CARD_TAG`]).

use mod_api::{HostSide, InteractionResult, ItemPart, ServerHost, Text, UseItemEvent};

pub const ELIXIR: &str = "lunatic:hourai_elixir";
pub const TOME: &str = "lunatic:patchouli_grimoire";
pub const ALICE_TOME: &str = "lunatic:alice_grimoire";
const KAGUYA: &str = "lunatic:houraisan_kaguya";
const PATCHOULI: &str = "lunatic:patchouli_knowledge";
const ALICE: &str = "lunatic:alice_margatroid";
pub const TOME_FIRE_TAG: &str = "thkaguyamod.tome_fire";
pub const TOME_CARD_TAG: &str = "thkaguyamod.tome_card";
/// Alice Dolls': on a player who may call a phantom doll now; the call once paid; and, when they
/// may not, how long is left.
pub const PHANTOM_READY_TAG: &str = "alice_dolls.phantom_ready";
pub const PHANTOM_TAG: &str = "alice_dolls.summon_phantom";
pub const PHANTOM_WHEN_TAG: &str = "alice_dolls.phantom_when";
/// What a phantom doll costs: levels (or twice that of VEXP, first) and exhaustion (four is a food
/// point, saturation first).
pub const PHANTOM_LEVELS: f32 = 0.5;
pub const PHANTOM_EXHAUSTION: f32 = 8.0;
pub const ELIXIR_TICKS: i32 = 100;
pub const ELIXIR_RECHARGE: i32 = 20 * 60 * 10;

fn is(host: &dyn ServerHost, player: u128, who: &str) -> bool {
    let _ = host;
    crate::all_mode::has(player, who) || crate::characters::of(player).as_deref() == Some(who)
}

pub struct Elixir;

impl ItemPart for Elixir {
    fn item_subscribed(&self) -> &'static [Option<mod_api::HookId>] {
        &[Some(mod_api::HookId::UseItem)]
    }

    fn use_item(&self, host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        let player = host.player(event.player)?;
        if !is(host, event.player, KAGUYA) {
            let _ = player.action_bar(host, Text::literal("Only Kaguya can drink this"));
            return Some(InteractionResult::Fail);
        }
        let rested = crate::all_mode::rested(event.player);
        if !rested && player.has_item_cooldown(host, ELIXIR).unwrap_or(false) {
            return Some(InteractionResult::Fail);
        }
        if let (Some(living), Some(key)) = (host.living(player.entity()), host.effect_key("minecraft:resistance")) {
            living.add_effect(host, &mod_api::ActiveEffect::new(key, ELIXIR_TICKS, 4, false, true, true));
        }
        let _ = player.set_item_cooldown(host, ELIXIR, if rested { 20 } else { ELIXIR_RECHARGE });
        if let (Some(level), Some(at)) = (player.entity().level(host), player.entity().position(host)) {
            level.play_sound(host, "minecraft:entity.generic.drink", at, mod_api::SoundSource::Players, 1.0, 1.2);
        }
        let _ = player.action_bar(host, Text::literal("Hourai Elixir: nothing can touch you for 5 seconds"));
        Some(InteractionResult::Success)
    }
}

pub struct Tome;

impl ItemPart for Tome {
    fn item_subscribed(&self) -> &'static [Option<mod_api::HookId>] {
        &[Some(mod_api::HookId::UseItem)]
    }

    fn use_item(&self, host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        let player = host.player(event.player)?;
        if !is(host, event.player, PATCHOULI) {
            let _ = player.action_bar(host, Text::literal("Only Patchouli can read this"));
            return Some(InteractionResult::Fail);
        }
        if player.entity().is_crouching(host).unwrap_or(false) {
            let _ = player.entity().add_tag(host, TOME_CARD_TAG);
            return Some(InteractionResult::Success);
        }
        let _ = player.entity().add_tag(host, TOME_FIRE_TAG);
        Some(InteractionResult::Success)
    }
}

/// Takes `levels` of experience: the level and progress left, or None when there is too little.
/// `need` is what the present level takes.
pub fn after_paying(level: i32, progress: f32, need: i32, levels: f32) -> Option<(i32, i32)> {
    let need = need.max(1) as f32;
    let have = progress * need;
    let cost = (levels * need).ceil().max(1.0);
    if have >= cost {
        Some((level, (have - cost).round() as i32))
    } else if level > 0 {
        Some((level - 1, (have + need - cost).max(0.0) as i32))
    } else {
        None
    }
}

pub(crate) fn pay(host: &mut dyn ServerHost, player: mod_api::PlayerRef, levels: f32) -> bool {
    if crate::vexp::pay(host, player.uuid(), levels) {
        return true;
    }
    let Some(xp) = player.experience(host) else { return false };
    let need = player.xp_needed_for_next_level(host).unwrap_or(7);
    let Some((level, points)) = after_paying(xp.level, xp.progress, need, levels) else { return false };
    (level == xp.level || player.set_experience_levels(host, level)) && player.set_experience_points(host, points)
}

/// Alice's Grimoire: a use fires as Patchouli's does; a sneaking use calls one of Alice Dolls'
/// phantom dolls, for a little experience (VEXP first) and food.
pub struct AliceTome;

impl ItemPart for AliceTome {
    fn item_subscribed(&self) -> &'static [Option<mod_api::HookId>] {
        &[Some(mod_api::HookId::UseItem)]
    }

    fn use_item(&self, host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        let player = host.player(event.player)?;
        if !is(host, event.player, ALICE) {
            let _ = player.action_bar(host, Text::literal("Only Alice can read this"));
            return Some(InteractionResult::Fail);
        }
        let me = player.entity();
        if !me.is_crouching(host).unwrap_or(false) {
            let _ = me.add_tag(host, TOME_FIRE_TAG);
            return Some(InteractionResult::Success);
        }
        let tags = me.tags(host).unwrap_or_default();
        if tags.iter().any(|t| t == PHANTOM_TAG) {
            return Some(InteractionResult::Success);
        }
        if !tags.iter().any(|t| t == PHANTOM_READY_TAG) {
            let _ = me.add_tag(host, PHANTOM_WHEN_TAG);
            return Some(InteractionResult::Fail);
        }
        if player.is_creative(host) != Some(true) && !crate::all_mode::free(event.player) {
            if !pay(host, player, PHANTOM_LEVELS) {
                let _ = player.action_bar(host, Text::literal("Needs experience or VEXP"));
                return Some(InteractionResult::Fail);
            }
            crate::wear::wear(host, player, event.hand, 5);
            let _ = player.add_exhaustion(host, PHANTOM_EXHAUSTION);
        }
        let _ = me.remove_tag(host, PHANTOM_READY_TAG);
        let _ = me.add_tag(host, PHANTOM_TAG);
        Some(InteractionResult::Success)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn experience_is_taken_across_a_level() {
        assert_eq!(after_paying(5, 0.75, 20, 0.5), Some((5, 5)));
        assert_eq!(after_paying(5, 0.25, 20, 0.5), Some((4, 15)));
        assert_eq!(after_paying(0, 0.25, 20, 0.5), None);
    }
}
