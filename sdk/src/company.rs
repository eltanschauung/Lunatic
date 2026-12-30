// SPDX-License-Identifier: GPL-3.0-or-later
//! What Touhou Items says of a player's bugs and orbs (its `company.rs`), for the spell screen. Without
//! that mod there is nothing.
use mod_api::{AttachmentCodec, AttachmentError, AttachmentType, Compound, Tag};

/// Of the bugs, and of the orbs.
pub type Lines = (String, String);

pub static COMPANY: AttachmentType<(String, String)> = AttachmentType {
    namespace: "thkaguyamod",
    name: "company",
    default: <(String, String)>::default,
    codec: Some(AttachmentCodec { encode, decode }),
    copy_on_death: false,
    sync: true,
};

fn encode((bugs, orbs): &Lines) -> Result<Compound, AttachmentError> {
    Ok([("bugs".into(), Tag::String(bugs.as_str().into())), ("orbs".into(), Tag::String(orbs.as_str().into()))].into())
}

fn decode(data: &Compound) -> Result<Lines, AttachmentError> {
    let text = |key: &str| match data.get(&key.into()) {
        Some(Tag::String(s)) => Ok(s.to_string_lossy()),
        _ => Err(AttachmentError::Decode),
    };
    Ok((text("bugs")?, text("orbs")?))
}

/// Whether there is something to tell under `spell`.
pub fn told(spell: &str) -> bool {
    matches!(spell, crate::arts::BUGS_SPELL | crate::arts::ORBS_SPELL)
}

/// What to add under `spell`, a line each; `none` when there is nothing to tell of.
pub fn under(spell: &str, lines: Option<Lines>) -> Vec<String> {
    let (bugs, orbs) = lines.unwrap_or_default();
    let (text, none) = match spell {
        crate::arts::BUGS_SPELL => (bugs, "No bugs with you now"),
        crate::arts::ORBS_SPELL => (orbs, "Orbs: none with you now"),
        _ => return Vec::new(),
    };
    if text.is_empty() { vec![none.to_owned()] } else { text.split('\n').map(str::to_owned).collect() }
}
