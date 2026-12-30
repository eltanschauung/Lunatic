//! Suwako: she falls softer, and her Ground Swim (Touhou Items swims her; this is the switch).

use mod_api::{AttributeModifier, AttributeOperation, Identifier, ModifierLifetime, PlayerRef, ServerHost};

pub const SUWAKO: &str = "lunatic:moriya_suwako";
/// While she has it on.
const SWIM_TAG: &str = "thkaguyamod.suwako_dive";
/// Of fall damage, taken off.
const FALL: f64 = 0.15;
const FALL_STAT: &str = "minecraft:fall_damage_multiplier";
const FALL_ID: &str = "lunatic:suwako_fall";

/// The spell: on, or off if it is on.
pub fn turn(host: &mut dyn ServerHost, p: PlayerRef) -> String {
    let entity = p.entity();
    if entity.tags(host).unwrap_or_default().iter().any(|t| t == SWIM_TAG) {
        let _ = entity.remove_tag(host, SWIM_TAG);
        "Ground Swim off".to_owned()
    } else {
        let _ = entity.add_tag(host, SWIM_TAG);
        "Ground Swim on".to_owned()
    }
}

/// Once a second.
pub fn tick(host: &mut dyn ServerHost, players: &[(PlayerRef, Option<String>)]) {
    let Some(id) = Identifier::parse_namespaced(FALL_ID) else { return };
    for (p, character) in players {
        let hers = character.as_deref() == Some(SUWAKO);
        let entity = p.entity();
        if !hers && character.is_some() && !crate::all_mode::lent(p.uuid(), crate::arts::SWIM_SPELL) && entity.tags(host).unwrap_or_default().iter().any(|t| t == SWIM_TAG) {
            let _ = entity.remove_tag(host, SWIM_TAG);
        }
        let Some(living) = host.living(entity) else { continue };
        let soft = hers || crate::all_mode::has(p.uuid(), SUWAKO);
        let has = living.attribute_modifiers(host, FALL_STAT).unwrap_or_default().iter().any(|m| m.id == id);
        if soft && !has {
            let m = AttributeModifier::new(id.clone(), -FALL, AttributeOperation::AddMultipliedTotal);
            let _ = living.replace_attribute_modifier(host, FALL_STAT, m, ModifierLifetime::Transient);
        } else if !soft && has {
            let _ = living.remove_attribute_modifier(host, FALL_STAT, &id);
        }
    }
}
