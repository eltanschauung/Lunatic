// SPDX-License-Identifier: GPL-3.0-or-later
use crate::game::lunatic_parasol::GameLunaticParasolFloatExt as _;
use crate::game::lunatic_orbs::GameLunaticRuntimeExt as _;
use crate::game::character_sync::lunatic_join_identity::GameLunaticJoinIdentityExt as _;
use crate::game::lunatic_yuuka::GameLunaticYuukaExt as _;
use crate::game::lunatic_fairy_motion::PlayerMotionLunaticFairyMotionExt as _;
// Server-approved catalog traits and world-persistent starting kits.
use super::Game;
use horizon_client::characters::Character;
use horizon_core::random::RandomSource;
use horizon_core::nbt::Tag;
use serde::{Deserialize, Serialize};

thread_local! {
    pub(super) static GIVING_STARTER_KIT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

const KIT_KEY: &str = "lunatic:starting_kits";
#[derive(Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Kits {
    #[serde(default)]
    initialized: bool,
    #[serde(default)]
    character: Option<String>,
    #[serde(default)]
    deaths: Option<i32>,
    awarded: Vec<String>,
    /// Own items they were given or already had (`starters`).
    #[serde(default)]
    offered: Vec<String>,
    pending: Vec<Stack>,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Stack {
    item: String,
    count: u32,
    #[serde(default)]
    enchantments: std::collections::BTreeMap<String, u32>,
}
/// The item ids in what mods keep on a player: worn trinkets among them.
fn kept_ids(tag: &Tag, out: &mut Vec<String>) {
    match tag {
        Tag::String(s) => out.extend(s.to_string().ok().filter(|s| s.contains(':'))),
        Tag::List(list) => list.iter().for_each(|t| kept_ids(t, out)),
        Tag::Compound(map) => map.iter().for_each(|(_, t)| kept_ids(t, out)),
        _ => {}
    }
}

pub(super) const YUUKA: &str = "lunatic:kazami_yuuka";

fn lunatic_acting_uuid(game: &Game<'_>) -> Option<u128> {
    game.lan_acting_uuid
        .or_else(|| game.remote.as_ref().map(|remote| remote.profile()))
        .or_else(|| game.level.player_uuid.map(horizon_client::lan::playerdata::ints_uuid))
}

pub(super) fn lunatic_all_acting(game: &Game<'_>) -> bool {
    lunatic_acting_uuid(game).is_some_and(::mod_lunatic::all_mode::is)
}

/// The passives of a character or a race, lent by `/lunatic passive`.
fn lunatic_borrows(game: &Game<'_>, who: &str) -> bool {
    lunatic_acting_uuid(game).is_some_and(|id| ::mod_lunatic::all_mode::borrows(id, who))
}

impl GameLunaticRacesExt for Game<'_> {
     fn lunatic_has_race(&self, race: &str) -> bool {
        self.on("lunatic")
            && (lunatic_all_acting(self)
                || lunatic_borrows(self, race)
                || super::lunatic_tooltip_data::acting_character(self).is_some_and(|c| c.has_race(race)))
    }
     fn lunatic_is_character(&self, id: &str) -> bool {
        self.on("lunatic")
            && (lunatic_all_acting(self)
                || lunatic_borrows(self, id)
                || super::lunatic_tooltip_data::acting_character(self).is_some_and(|c| c.id == id))
    }
     fn lunatic_crow_tengu(&self) -> bool {
        self.lunatic_has_race("crow_tengu")
    }
     fn lunatic_racial_glider(&self) -> bool {
        self.lunatic_crow_tengu() || self.lunatic_has_race("devil")
    }
     fn lunatic_fan_boost(&mut self, stack: &crate::items::ItemStack) -> bool {
        const FAN: &str = "lunatic:hauchiwa_fan";
        if stack.item.as_ref() != FAN
            || self.remote.is_some()
            || !self.lunatic_has_race("tengu")
            || self.spectator()
            || !self.player.as_ref().is_some_and(|p| {
                ((p.fall_flying && !p.lunatic_fairy().racial_glide_armor_blocked) || p.flying)
                    && !p.health.dead_or_dying()
            })
            || self.cooldowns.is_on_cooldown(FAN)
        {
            return false;
        }
        let cost = super::lunatic_tooltip_data::action_xp_cost(self, FAN, false).unwrap_or(0.0);
        if !super::lunatic_point_item::pay_levels(self, cost) {
            return false;
        }
        // Gliding: the normal duration-1, explosion-free rocket, attached to this player, every 20 s.
        // Flying (Gensokyo Flight's heart, or creative): a gust the way she looks, half a quick
        // boost's push, every 6 s.
        // Item use owns the arm swing; normal item damage handles fan wear/breakage.
        if self.player.as_ref().is_some_and(|p| p.fall_flying) {
            let at = self.player.as_ref().unwrap().position;
            let at = horizon_core::geometry::Vec3::new(at.x, at.y, at.z);
            let item = crate::items::ItemStack::new("minecraft:firework_rocket", 1);
            let mut rocket = self.new_rocket(at, &item, true, &mut horizon_client::random_source::entity());
            rocket.owner = Some(crate::mobs::Who::Player);
            rocket.guest = self.lan_acting;
            self.rockets.push(rocket);
            let rested = ::mod_lunatic::all_mode::rested(self.native_acting_id());
            self.add_cooldown(std::sync::Arc::from(FAN), if rested { 10 } else { 400 });
        } else {
            const FLIGHT_PUSH: f64 = 1.6;
            if let Some((_, dir)) = self.aim()
                && let Some(p) = self.player.as_mut()
            {
                let v = p.velocity;
                p.velocity = horizon_core::geometry::Vec3::new(
                    v.x + dir[0] * FLIGHT_PUSH,
                    v.y + dir[1] * FLIGHT_PUSH,
                    v.z + dir[2] * FLIGHT_PUSH,
                );
            }
            let rested = ::mod_lunatic::all_mode::rested(self.native_acting_id());
            self.add_cooldown(std::sync::Arc::from(FAN), if rested { 10 } else { 120 });
        }
        if !self.creative {
            let loss = self.wear(stack, 5);
            let max = self.items().get(FAN).map_or(250, |i| i.max_damage);
            if let Some(held) = self.held_mut().as_mut() {
                held.damage = ::mod_lunatic::wear::after(held.damage, loss, max);
            }
        }
        if let (Some(player), Some(name)) = (self.lan_acting_uuid, self.lan_acting_name.clone()) {
            self.native_player_elytra_boost(player, &name);
        }
        true
    }

    fn lunatic_character(&self, id: u128) -> Option<&Character> {
        if !self.on("lunatic") {
            return None;
        }
        self.character_for(id).or_else(|| {
            (self.remote.is_none() && self.lan_acting.is_none())
                .then_some(self.character.as_ref())
                .flatten()
        })
    }
     fn lunatic_character_body(&mut self) {
        if self.player.is_none() {
            return;
        }
        let id = match self.remote.as_ref() {
            Some(remote) => remote.profile(),
            None => self.native_acting_id(),
        };
        let (size, health, hunger, fairy, racial_glider) =
            self.lunatic_character(id).map_or((1.0, 20.0, 20, false, false), |c| {
                (c.size, c.health, c.hunger, c.has_race("fairy"), c.has_race("crow_tengu") || c.has_race("devil"))
            });
        let lent = |who: &str| ::mod_lunatic::all_mode::borrows(id, who);
        let fairy = fairy || lent("fairy");
        let racial_glider = racial_glider || lent("crow_tengu") || lent("devil");
        let winged = lent(::mod_lunatic::air::KOAKUMA) || self.lunatic_character(id).is_some_and(|c| c.id == ::mod_lunatic::air::KOAKUMA);
        let potion = self.potions.effects.get("slow_falling").is_some();
        let misty = self.potions.effects.get(::mod_lunatic::mist::IN_MIST).is_some();
        if let Some(p) = self.player.as_mut() {
            ::mod_lunatic::air::set(p.entity_id, winged);
            p.lunatic_character_body(size, fairy, potion, racial_glider);
            if p.lunatic_fairy().misty != misty {
                p.lunatic_edit_fairy(|state| state.misty = misty);
            }
            // A temporary form owns its hunger cap. Food packets already contain
            // the authoritative amount, so only the server scales it on a race change.
            if p.form_dimensions.is_none() {
                if self.remote.is_some() {
                    p.health.food.max_food = hunger;
                    p.health.food.food = p.health.food.food.min(hunger);
                } else {
                    p.health.food.set_capacity(hunger);
                }
            }
            let has = p.attributes.key("minecraft:max_health").and_then(|key|
                p.attributes.has_modifier(Some(key), "lunatic:character_health").ok()).unwrap_or(false);
            if p.lunatic_fairy().character_health != health || has != (health != 20.0) {
                let _ = p.set_modifier("minecraft:max_health", "lunatic:character_health",
                    f64::from(health) - 20.0, "add_value", health != 20.0);
                p.lunatic_edit_fairy(|state| state.character_health = health);
            }
        }
    }
     fn lunatic_guest_races(&mut self, conn: u32) {
        let Some(g) = self.lan.as_ref().and_then(|host| host.hub.guest(conn)) else {
            return;
        };
        let jump = g.input & 16 != 0;
        // The input arrives with the first jump's move; remember that it left
        // the ground so the normal jump never consumes the airborne boost.
        let grounded = if g.moves.is_empty() {
            g.on_ground
        } else {
            g.moves_from_ground
        };
        self.as_guest(conn, |game| {
            game.lunatic_character_body();
            if let Some(p) = game.player.as_mut() {
                p.lunatic_fairy_step(jump, grounded);
            }
        });
    }
     fn lunatic_race_tick(&mut self) {
        if !self.on("lunatic") || self.remote.is_some() {
            return;
        }
        self.lunatic_character_body();
        self.lunatic_phone_effect();
        self.lunatic_parasol_tick();
        self.lunatic_yuuka_spell();
        self.lunatic_parasol_publish();
        if let Some(event) = self
            .player
            .as_mut()
            .and_then(|p| p.lunatic_edit_fairy(|state| state.sound.take()))
            && let Some(at) = self.eye_position()
        {
            self.lunatic_sound(
                event,
                horizon_core::geometry::Vec3::new(at[0], at[1], at[2]),
                if event.ends_with("jump") { 0.6 } else { 0.55 },
            );
        }
        let id = self.native_acting_id();
        let deaths = self.stats.get("custom", "minecraft:deaths");
        let Some(character) = self.lunatic_character(id) else { return; };
        if !self.lunatic_character_confirmed(id) { return; }
        let Some(p) = self.player.as_ref() else {
            return;
        };
        if p.health.dead_or_dying()
            || self.spectator()
            || p.lunatic_fairy().kit_checked.as_ref()
                .is_some_and(|(previous, count)| previous == &character.id && *count == deaths)
        {
            return;
        }
        // Clone only when a kit needs resolving, never on ordinary player ticks.
        let character = Some(character.clone());
        if self
            .level
            .player_extra
            .as_ref()
            .is_some_and(|t| !matches!(t, Tag::Compound(_)))
        {
            self.player
                .as_mut()
                .unwrap()
                .lunatic_edit_fairy(|state| state.kit_checked = Some((character.as_ref().unwrap().id.clone(), deaths)));
            return;
        }
        // Stored in the existing player NBT, saved together with inventory.
        // Unknown/malformed data is preserved and never treated as a fresh kit.
        let raw = self
            .level
            .player_extra
            .as_ref()
            .and_then(|t| t.get(KIT_KEY));
        let mut kits: Kits = match raw {
            None => Kits::default(),
            Some(Tag::String(s)) => match s
                .to_string()
                .ok()
                .and_then(|text| serde_json::from_str(&text).ok())
            {
                Some(kits) => kits,
                None => {
                    self.player
                        .as_mut()
                        .unwrap()
                        .lunatic_edit_fairy(|state| state.kit_checked = Some((character.as_ref().unwrap().id.clone(), deaths)));
                    return;
                }
            },
            Some(_) => {
                self.player
                    .as_mut()
                    .unwrap()
                    .lunatic_edit_fairy(|state| state.kit_checked = Some((character.as_ref().unwrap().id.clone(), deaths)));
                return;
            }
        };
        let current = &character.as_ref().unwrap().id;
        // Old saves recorded their first awarded character; adopt it as a safe
        // migration baseline. Empty/unknown legacy histories are not destructive.
        let previous = kits.character.as_ref().or_else(|| kits.awarded.last());
        let switched = previous.is_some_and(|previous| previous != current);
        if switched {
            kits.offered.clear();
            let expired: Vec<_> = self.potions.effects.list.iter()
                .filter(|effect| effect.id.starts_with("lunatic:"))
                .filter_map(|effect| effect.registry_index)
                .collect();
            for index in expired {
                self.remove_player_effects(Some(index));
            }
            for slot in self.inventory.iter_mut().chain(self.armor.iter_mut())
                .chain(std::iter::once(&mut self.offhand)) {
                if slot.as_ref().is_some_and(|item| item.enchantments().iter()
                    .any(|(name, level)| name.as_ref() == "lunatic:soulbound" && *level > 0)) {
                    *slot = None;
                }
            }
            kits.pending.retain(|stack| stack.enchantments.get("lunatic:soulbound").copied().unwrap_or(0) == 0);
            self.apply_equipment();
        }
        let identity_changed = kits.character.as_ref() != Some(current);
        kits.character = Some(current.clone());
        let respawned = kits.deaths.is_some_and(|previous| deaths > previous);
        let mut changed = kits.deaths != Some(deaths) || identity_changed;
        kits.deaths = Some(deaths);
        if respawned {
            kits.initialized = false;
            kits.awarded.clear();
            kits.pending.clear();
        }
        let roll_kit = !kits.initialized || switched || respawned;
        if roll_kit {
            kits.initialized = true;
            changed = true;
            // Switching characters may grant a new kit after the old Soulbound
            // stacks are removed. Large retained inventories do not gain another kit.
            kits.pending.clear();
            if self.inventory.iter().flatten().count() < 12
                && let Some(character) = &character
            {
                for entry in &character.starting_items {
                    let choices: Vec<_> = if entry.choices.is_empty() {
                        vec![entry.item.as_str()]
                    } else {
                        entry.choices.iter().map(String::as_str).collect()
                    };
                    let choices: Vec<_> = choices
                        .into_iter()
                        .filter(|item| self.items().get(item).is_some())
                        .collect();
                    if choices.is_empty() {
                        continue;
                    }
                    let min = entry.min_count.unwrap_or(entry.count).clamp(1, 1024);
                    let max = entry.max_count.unwrap_or(entry.count).clamp(min, 1024);
                    for _ in 0..entry.rolls.min(64) {
                        let index = self
                            .world
                            .random
                            .next_int_bound(choices.len() as i32)
                            .unwrap_or(0) as usize;
                        let count = min
                            + self
                                .world
                                .random
                                .next_int_bound((max - min + 1) as i32)
                                .unwrap_or(0) as u32;
                        kits.pending.push(Stack {
                            item: choices[index].to_owned(),
                            count,
                            enchantments: entry.enchantments.clone(),
                        });
                    }
                }
                kits.awarded.push(character.id.clone());
            }
        }
        // Items added since they chose their character, or left out of a kit for want of room.
        if let Some(character) = &character {
            let mut carried: Vec<String> = self.inventory.iter().chain(self.armor.iter())
                .chain(std::iter::once(&self.offhand)).flatten()
                .map(|item| item.item.to_string()).collect();
            carried.extend(kits.pending.iter().map(|stack| stack.item.clone()));
            if let Some(kept) = self.level.player_extra.as_ref()
                .and_then(|t| t.get(horizon_mod_runtime::attachments::ATTACHMENTS_KEY)) {
                kept_ids(kept, &mut carried);
            }
            let own: Vec<_> = character.starting_items.iter()
                .filter(|entry| entry.choices.is_empty()
                    && ::mod_lunatic::starters::own(&entry.item, entry.max_count.unwrap_or(entry.count))
                    && self.items().get(&entry.item).is_some())
                .collect();
            let before = kits.offered.len();
            let give = ::mod_lunatic::starters::missing(own.iter().map(|entry| entry.item.as_str()), &carried, &mut kits.offered);
            changed |= kits.offered.len() != before;
            for entry in own.iter().filter(|entry| give.contains(&entry.item.as_str())) {
                kits.pending.push(Stack { item: entry.item.clone(), count: 1, enchantments: entry.enchantments.clone() });
            }
        }
        for stack in &mut kits.pending {
            // Removed items are skipped, including an item removed since the kit was rolled.
            if self.items().get(&stack.item).is_none() {
                stack.count = 0;
                changed = true;
                continue;
            }
            let mut item = crate::items::ItemStack::new(stack.item.as_str(), stack.count);
            for (enchantment, level) in &stack.enchantments {
                item.enchant(enchantment, *level);
            }
            let given = self.player(id).is_some_and(|player| {
                GIVING_STARTER_KIT.with(|giving| {
                    let previous = giving.replace(true);
                    let result = self.player_give_stack(player, item);
                    giving.set(previous);
                    result.is_ok()
                })
            });
            let left = if given { 0 } else { stack.count };
            changed |= left != stack.count;
            stack.count = left;
        }
        kits.pending.retain(|s| s.count > 0);
        if changed {
            if self.level.player_extra.is_none() {
                self.level.player_extra = Some(Tag::Compound(Default::default()));
            }
            if let Some(Tag::Compound(map)) = &mut self.level.player_extra {
                map.insert(
                    KIT_KEY.into(),
                    Tag::String(
                        serde_json::to_string(&kits)
                            .expect("kit serializes")
                            .as_str()
                            .into(),
                    ),
                );
            }
        }
        if kits.pending.is_empty() {
            self.player
                .as_mut()
                .unwrap()
                .lunatic_edit_fairy(|state| state.kit_checked = Some((character.as_ref().unwrap().id.clone(), deaths)));
        }
    }
}

pub trait GameLunaticRacesExt {
    fn lunatic_has_race(&self, race: &str) -> bool;
    fn lunatic_is_character(&self, id: &str) -> bool;
    fn lunatic_crow_tengu(&self) -> bool;
    fn lunatic_racial_glider(&self) -> bool;
    fn lunatic_fan_boost(&mut self, stack: &crate::items::ItemStack) -> bool;
    fn lunatic_character(&self, id: u128) -> Option<&Character>;
    fn lunatic_character_body(&mut self);
    fn lunatic_guest_races(&mut self, conn: u32);
    fn lunatic_race_tick(&mut self);
}
