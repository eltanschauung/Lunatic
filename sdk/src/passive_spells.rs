// SPDX-License-Identifier: GPL-3.0-or-later
//! Read-only access to a player's character-granted passive spell levels.
use mod_api::{
    AttachmentCodec, AttachmentError, AttachmentType, Compound, Holder, Host, PlayerRef, Tag,
};
use std::{collections::BTreeMap, sync::OnceLock};

pub const BROOM_MASTERY: &str = "lunatic:broom_mastery";
const PASSIVES: &[&str] = &[BROOM_MASTERY];
type Levels = BTreeMap<String, u8>;

static LEVELS: AttachmentType<Levels> = AttachmentType {
    namespace: "lunatic",
    name: "passive_spells",
    default: Levels::new,
    codec: Some(AttachmentCodec {
        encode: |levels| {
            Ok(levels
                .iter()
                .map(|(id, &level)| (id.as_str().into(), Tag::Byte(level as i8)))
                .collect())
        },
        decode: |data: &Compound| {
            data.iter()
                .map(|(id, value)| {
                    let id = id.to_string().map_err(|_| AttachmentError::Decode)?;
                    match value {
                        Tag::Byte(level @ 1..=5) if is_passive(&id) => Ok((id, *level as u8)),
                        _ => Err(AttachmentError::Decode),
                    }
                })
                .collect()
        },
    }),
    copy_on_death: true,
    sync: true,
};

pub fn is_passive(id: &str) -> bool {
    PASSIVES.contains(&id)
}

/// Returns 0 if the player doesn't know this passive, or its level from 1 to 5.
/// The server publishes the same attachment to the client.
pub fn level(host: &mut dyn Host, player: PlayerRef, id: &str) -> u8 {
    let holder = Holder::Player(player.uuid());
    if let Ok(Some(value)) = LEVELS.with_decoded(host, holder, |levels| {
        levels.map(|levels| levels.get(id).copied().unwrap_or(0))
    }) {
        return value;
    }
    LEVELS
        .get_existing(host, holder)
        .ok()
        .flatten()
        .and_then(|levels| levels.get(id).copied())
        .unwrap_or(0)
}

fn known(character: &str) -> Option<&'static Levels> {
    static ROSTER: OnceLock<BTreeMap<String, Levels>> = OnceLock::new();
    ROSTER
        .get_or_init(|| {
            let roster: mod_api::serde_json::Value = mod_api::serde_json::from_str(include_str!(
                "../assets/lunatic/horizon/characters.json"
            ))
            .expect("Lunatic character catalog");
            roster["characters"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|entry| {
                    let id = entry["id"].as_str()?;
                    let starters = entry["starting_spells"].as_array()?;
                    let passives = entry["passive_spells"].as_object()?;
                    let levels: Levels = passives
                        .iter()
                        .filter_map(|(spell, value)| {
                            let level = value.as_u64()?;
                            (is_passive(spell)
                                && (1..=5).contains(&level)
                                && starters
                                    .iter()
                                    .any(|starter| starter.as_str() == Some(spell)))
                            .then(|| (spell.clone(), level as u8))
                        })
                        .collect();
                    (!levels.is_empty()).then(|| (id.to_owned(), levels))
                })
                .collect()
        })
        .get(character)
}

pub fn starting_level(character: &str, spell: &str) -> u8 {
    known(character)
        .and_then(|levels| levels.get(spell).copied())
        .unwrap_or(0)
}

pub fn sync(host: &mut dyn Host, player: PlayerRef, character: Option<&str>) {
    let holder = Holder::Player(player.uuid());
    let want = character.and_then(known);
    if LEVELS
        .with_decoded(host, holder, |stored| stored == want)
        .unwrap_or(false)
    {
        return;
    }
    if LEVELS.get_existing(host, holder).ok().flatten().as_ref() == want {
        return;
    }
    if let Some(levels) = want {
        let _ = LEVELS.set(host, holder, levels.clone());
    } else {
        let _ = LEVELS.remove(host, holder);
    }
}

pub fn numeral(level: u8) -> Option<&'static str> {
    level
        .checked_sub(1)
        .and_then(|i| ["I", "II", "III", "IV", "V"].get(i as usize).copied())
}
