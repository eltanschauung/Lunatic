// SPDX-License-Identifier: GPL-3.0-or-later
// Spell Seals (`mod_lunatic::seals`): a right click on a spell of the Magic page puts it in one, and
// a seal used casts its spell as the page does, once whoever used it may.
use super::{Game, HudBatch, Kind, Request};
use ::mod_lunatic::{passive_spells::is_passive, seals};

/// A press on the Magic page: whether it was a right click on a spell.
pub(in crate::game) fn press(game: &mut Game<'_>, right: bool) -> bool {
    if !right || !game.magic.ui.ready {
        return false;
    }
    let Some(renderer) = game.renderer.as_ref() else { return false };
    let batch = HudBatch::new([renderer.config.width, renderer.config.height], game.settings.gui_scale_inputs());
    let spell = game.magic_slot_at(&batch).and_then(|slot| game.magic.ui.inventory.ledger.slots.get(slot).cloned().flatten());
    let Some(path) = spell.as_deref().filter(|id| !is_passive(id)).and_then(|id| id.strip_prefix("lunatic:")) else { return false };
    game.magic_request(Request::Cast { id: format!("{}{path}", seals::ASKS) });
    true
}

/// Before the acting player's spells.
pub(in crate::game) fn serve(game: &mut Game<'_>) {
    if game.remote.is_some() || game.pack.magic_catalog.page.is_none() || game.player.is_none() {
        return;
    }
    let player = game.native_acting_id();
    forget_gone(game, player);
    serve_seals(game, player);
    end_bat(game, player);
}

/// Spells there were once: a book that has one gets its place back.
const GONE: [&str; 3] = ["lunatic:gap_pearl", "lunatic:remilia_bat_cancel", "lunatic:flandre_bat_cancel"];

fn forget_gone(game: &mut Game<'_>, player: u128) {
    let gone = |slot: &Option<String>| slot.as_deref().is_some_and(|id| GONE.contains(&id));
    let has = |a: &super::Actor| a.writable && a.ledger.slots.iter().any(gone);
    if !game.magic.actors.get(&player).is_some_and(has) {
        return;
    }
    let Some(mut actor) = game.magic.actors.remove(&player) else { return };
    actor.ledger.slots.iter_mut().filter(|s| gone(s)).for_each(|s| *s = None);
    actor.ledger.revision = actor.ledger.revision.wrapping_add(1);
    game.magic_save(&actor.ledger);
    game.magic_update(player, &actor, false, None, None);
    game.magic.actors.insert(player, actor);
}

/// Bat Transformation cast by a bat turns them back, for nothing.
fn end_bat(game: &mut Game<'_>, player: u128) {
    if !game.magic.actors.get(&player).is_some_and(|a| a.bat.is_some()) {
        return;
    }
    let spells = &game.pack.magic_catalog.spells;
    let Some(queue) = game.magic.requests.get_mut(&player) else { return };
    let before = queue.len();
    queue.retain(|r| !matches!(r, Request::Cast { id } if spells.get(id).is_some_and(|s| s.kind == Kind::Bat)));
    if queue.len() == before {
        return;
    }
    let Some(mut actor) = game.magic.actors.remove(&player) else { return };
    if let Some(form) = actor.bat.take() {
        game.bat_finish(player, form);
    }
    game.magic_update(player, &actor, true, None, None);
    game.magic.actors.insert(player, actor);
}

/// What they asked of their seals.
fn serve_seals(game: &mut Game<'_>, player: u128) {
    let mut wanted = Vec::new();
    if let Some(queue) = game.magic.requests.get_mut(&player) {
        queue.retain(|request| match request {
            Request::Cast { id } => match seals::asked_for(id) {
                Some(spell) => {
                    wanted.push(spell);
                    false
                }
                None => true,
            },
            _ => true,
        });
    }
    let knows = |game: &Game<'_>, spell: &str| game.magic.actors.get(&player).is_some_and(|actor| actor.writable && actor.ledger.contains(spell));
    for id in wanted {
        let name = game.pack.magic_catalog.spells.get(&id).filter(|s| !is_passive(&s.id)).map(|s| s.name.clone());
        let text = match name {
            Some(name) if knows(game, &id) => seals::bind(game, player, &id, &name),
            _ => "You don't have that spell".into(),
        };
        seals::tell(game, player, text);
    }
    let Some(id) = seals::take(player) else { return };
    let spell = game.pack.magic_catalog.spells.get(&id).cloned();
    let refused = match spell {
        Some(spell) if knows(game, &id) && !is_passive(&id) => {
            let (active, bat) = game.magic.actors.get(&player).map_or((false, false), |a| (a.active.is_some(), a.bat.is_some()));
            if bat && spell.kind == Kind::Bat {
                None
            } else if active || bat {
                Some("Finish your current spell first.".to_owned())
            } else {
                game.magic_cost_error(&spell)
            }
        }
        _ => Some("You don't have the spell in this seal".to_owned()),
    };
    match refused {
        Some(why) => seals::tell(game, player, why),
        None => {
            let queue = game.magic.requests.entry(player).or_default();
            if queue.len() < 4 {
                queue.push_back(Request::Cast { id });
            }
        }
    }
}
