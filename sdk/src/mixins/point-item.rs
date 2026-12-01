// SPDX-License-Identifier: GPL-3.0-or-later
use super::Game;
use crate::game::lunatic_orbs::GameLunaticRuntimeExt as _;
use horizon_client::items::ItemStack;

pub(super) fn use_point(game: &mut Game<'_>, stack: &ItemStack) -> bool {
    let levels = match stack.item.as_ref() {
        "arcadiandream:power_item" => 0.25,
        "arcadiandream:big_power_item" => 3.0,
        _ => return false,
    };
    if !game.on("lunatic") || game.spectator() || game.magic_is_bat() {
        return false;
    }
    if game.remote.is_none() {
        let old = game.experience.level;
        let (sound, volume) = if old >= 15 {
            ("lunatic:item.point_item.capped", 0.5)
        } else {
            change_levels(game, levels);
            game.consume_held();
            game.swing_arm();
            if game.experience.level / 5 > old / 5 {
                ("lunatic:item.point_item.bonus", 0.5)
            } else {
                ("lunatic:item.point_item.use", 0.3)
            }
        };
        let id = game.native_acting_id();
        if let Some(player) = game.player(id) {
            game.player_play_sound(player, sound, mod_api::SoundSource::Master, volume, 1.0);
        }
    }
    true
}

pub(super) fn change_levels(game: &mut Game<'_>, delta: f32) {
    let old = game.experience.level;
    let progress = game.experience.progress + delta;
    let crossed = (progress + 1e-6).floor() as i32;
    game.experience.add_levels(crossed);
    game.experience.progress = (progress - crossed as f32).max(0.0);
    game.native_player_level_changed(old);
}
