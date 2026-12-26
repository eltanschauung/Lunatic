// Called only after pvp_land accepted the strike, before the weapon wears.
fn hit(game: &mut crate::game::Game<'_>, dealt: &super::lan_pvp::Dealt) {
    crate::game::koishi_knife::record(game, dealt.id as u32);
}
