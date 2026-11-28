// SPDX-License-Identifier: GPL-3.0-or-later
//! Wall traversal adapted from Arcadian Dream by Maxmani and contributors.
use super::lunatic_orbs::{GameLunaticRuntimeExt as _, send_to_server};
use super::lunatic_races::GameLunaticRacesExt as _;
use super::{Game, Hit};
use horizon_client::first_person::Hand;
use mod_api::{
    AttachedItems, AttachmentCodec, AttachmentError, AttachmentType, Compound, Holder, Host,
    HostTransaction, ITEM_STACKS, ItemPlace, ItemResource, PlayerRef, ResourceHandler, SoundSource,
    StackList, Tag,
};

pub(super) const ITEM: &str = "lunatic:wall_passing_chisel";
pub(super) const REQUEST: &str = "lunatic:use_head_chisel";
const RANGE: i32 = 16;
const HEAD: usize = 1;

// Curios Horizon's public attachment schema. A missing attachment means no equipped chisel.
static ACCESSORIES: AttachmentType<StackList<ItemResource>> = AttachmentType {
    namespace: "curios_horizon",
    name: "accessories",
    default: Vec::new,
    codec: Some(ITEM_STACKS),
    copy_on_death: true,
    sync: true,
};
static ENABLED: AttachmentType<u16> = AttachmentType {
    namespace: "curios_horizon",
    name: "enabled",
    default: || 0,
    codec: Some(AttachmentCodec {
        encode: |mask| Ok([("enabled".into(), Tag::Int(i32::from(*mask)))].into()),
        decode: |data: &Compound| match data.get(&"enabled".into()) {
            Some(Tag::Int(mask)) if (0..512).contains(mask) => Ok(*mask as u16),
            _ => Err(AttachmentError::Decode),
        },
    }),
    copy_on_death: true,
    sync: true,
};

#[derive(Clone, Copy)]
pub(super) enum Source {
    Held(mod_api::Hand),
    Head,
}

pub(super) trait Chisel {
    fn use_chisel(&mut self, hit: Hit, source: Source) -> bool;
    fn head_chisel(&mut self, client: bool) -> bool;
}

impl Chisel for Game<'_> {
    fn use_chisel(&mut self, hit: Hit, source: Source) -> bool {
        if !self.on("lunatic")
            || self.spectator()
            || !self.lunatic_has_race("taoist")
            || self.magic_is_bat()
            || hit.inside
            || !self.may_use_on(hit.pos)
        {
            return false;
        }
        let uuid = self.native_acting_id();
        let Some(player) = self.player(uuid) else {
            return false;
        };
        let Some(level) = player.level(self) else {
            return false;
        };
        let stack = match source {
            Source::Held(hand) => ItemPlace::PlayerHand {
                player: player.uuid(),
                hand,
            }
            .stack(self),
            Source::Head => head_stack(self, player),
        };
        let Some(stack) = stack.filter(|stack| stack.item().id(self) == ITEM) else {
            return false;
        };
        let mut destination = None;
        for distance in 0..=RANGE {
            let pos = std::array::from_fn(|axis| hit.pos[axis] - hit.face[axis] * distance);
            if !level.is_loaded(self, pos) {
                break;
            }
            let Some(block) = level.block(self, pos).map(|key| key.id(self)) else {
                break;
            };
            if matches!(block.as_str(), "minecraft:obsidian" | "minecraft:bedrock") {
                break;
            }
            if is_air(&block) {
                if distance > 0
                    && level
                        .block(self, [pos[0], pos[1] + 1, pos[2]])
                        .is_some_and(|key| is_air(&key.id(self)))
                {
                    destination = Some((pos, distance));
                }
                break;
            }
        }
        let Some((pos, distance)) = destination else {
            return false;
        };
        let at = [
            f64::from(pos[0]) + 0.5,
            f64::from(pos[1]),
            f64::from(pos[2]) + 0.5,
        ];
        if !self.border.contains(at[0], at[2]) {
            return false;
        }
        let creative = self.creative;
        let cost = i32::from(distance > 3) + i32::from(distance > 10);
        let food = self.player_food(player).map_or(0, |food| food.level);
        if !creative && food < cost {
            self.lunatic_notice("Not enough hunger.");
            return false;
        }
        let Ok(()) = self.transaction(|host, tx| {
            if !creative {
                let item = ItemResource::of(&stack);
                let damage = stack.damage().saturating_add(1);
                let broke = damage >= host.max_damage(stack.item()).unwrap_or(u32::MAX);
                let mut worn = stack.clone();
                worn.set_damage(damage);
                let worn = ItemResource::of(&worn);
                let (taken, returned) = match source {
                    Source::Held(hand) => {
                        let place = ItemPlace::PlayerHand {
                            player: player.uuid(),
                            hand,
                        };
                        let taken = place.extract(host, tx, &item, 1) == 1;
                        let returned = broke || (taken && place.insert(host, tx, &worn, 1) == 1);
                        (taken, returned)
                    }
                    Source::Head => {
                        let items = accessories(player).ok_or(())?;
                        let taken = items.extract(host, tx, HEAD, &item, 1) == 1;
                        let returned =
                            broke || (taken && items.insert(host, tx, HEAD, &worn, 1) == 1);
                        (taken, returned)
                    }
                };
                if !taken || !returned {
                    return Err(());
                }
            }
            player
                .entity()
                .teleport_to(host, at, None)
                .then_some(())
                .ok_or(())
        }) else {
            return false;
        };
        if !creative && cost > 0 {
            self.player_set_food_level(player, food - cost);
        }
        level.play_sound(
            self,
            "minecraft:entity.item_frame.remove_item",
            at,
            SoundSource::Players,
            1.0,
            1.0,
        );
        true
    }

    fn head_chisel(&mut self, client: bool) -> bool {
        if self.spectator()
            || !self.lunatic_has_race("taoist")
            || self.magic_is_bat()
            || self.entity_targeted()
        {
            return false;
        }
        let Some(hit) = self.pick() else { return false };
        if client {
            let Some(player) = self.local_player() else {
                return false;
            };
            return head_stack(self, player).is_some_and(|stack| stack.item().id(self) == ITEM)
                && send_to_server(self, REQUEST, &[]).is_ok();
        }
        self.use_chisel(hit, Source::Head)
    }
}

fn is_air(id: &str) -> bool {
    matches!(
        id,
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
    )
}

fn accessories(player: PlayerRef) -> Option<AttachedItems> {
    AttachedItems::new(&ACCESSORIES, Holder::Player(player.uuid()), 9, 1, |_| true)
}

fn head_stack(host: &mut dyn Host, player: PlayerRef) -> Option<mod_api::ItemStack> {
    let holder = Holder::Player(player.uuid());
    let mask = ENABLED.get_existing(host, holder).ok()??;
    if mask & (1 << HEAD) == 0 {
        return None;
    }
    let items = ACCESSORIES.get_existing(host, holder).ok()??;
    let (item, count) = items.get(HEAD)?.as_ref()?;
    item.to_stack(*count)
}

pub(super) fn local_fallback(
    game: &mut Game<'_>,
    used: horizon_client::Result<Option<Hand>>,
) -> horizon_client::Result<Option<Hand>> {
    if matches!(&used, Ok(None)) && game.guest_use.is_none() && game.head_chisel(false) {
        return Ok(Some(Hand::Main));
    }
    used
}
