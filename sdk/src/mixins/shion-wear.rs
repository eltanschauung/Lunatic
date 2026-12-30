// SPDX-License-Identifier: GPL-3.0-or-later
// Wear Unbreaking let through on what the acting player wears or uses: Shion's gets one more level.
fn shion_wear(value: u32, game: &mut Game<'_>, stack: &ItemStack, wearer: Wearer) -> u32 {
    use horizon_core::random::RandomSource as _;
    if value == 0 || wearer != Wearer::Player || game.remote.is_some() {
        return value;
    }
    let player = horizon_client::lan::playerdata::ints_uuid(game.acting_player_uuid());
    if !::mod_lunatic::twins::is_shion(player) {
        return value;
    }
    let share = ::mod_lunatic::twins::next_level(&stack.item, stack.enchantment_level("minecraft:unbreaking"));
    let mut left = 0;
    for _ in 0..value {
        if game.world.random.next_float() < share {
            left += 1;
        }
    }
    left
}
