// SPDX-License-Identifier: GPL-3.0-or-later
fn sync(game: &mut Game<'_>) {
    if game.remote.is_some() || !game.on("lunatic") || game.player.is_none() {
        return;
    }
    let uuid = game.native_acting_id();
    if let Some(player) = game.player(uuid) {
        // Touhou Items threw the Gap Pearl: its cooldown runs on the item, as an ender pearl's does.
        let thrown = player.entity().tags(game).unwrap_or_default();
        if let Some((tag, ticks)) = thrown.iter().find_map(|t| Some((t, t.strip_prefix("lunatic.pearl_thrown.")?.parse::<i32>().ok()?))) {
            let _ = player.entity().remove_tag(game, tag);
            game.add_cooldown(std::sync::Arc::from("lunatic:gap_pearl"), ticks.clamp(1, 1200));
        }
        // Starting mastery belongs to the selected character. Clear the effective
        // attachment while selection is pending, just as the spell ledger waits.
        if !game.character_choice_confirmed(uuid) {
            mod_lunatic::passive_spells::sync(game, player, None);
            return;
        }
        let character = game
            .character_for(uuid)
            .or_else(|| {
                game.lan_acting
                    .is_none()
                    .then_some(game.character.as_ref())
                    .flatten()
            })
            .map(|character| character.id.clone());
        let own = match character.as_deref() {
            Some("lunatic:yagokoro_eirin") => Some("lunatic:group_heal"),
            Some("lunatic:fujiwara_no_mokou") => Some("lunatic:fujiyama_volcano"),
            Some("lunatic:kudamaki_tsukasa") => Some("lunatic:lucky_rush"),
            Some("lunatic:komeiji_satori") => Some("lunatic:third_eye_sight"),
            Some("lunatic:yorigami_joon") => Some("lunatic:spend_wealth"),
            _ => None,
        };
        if let (Some(character), Some(spell)) = (character.as_deref(), own) {
            game.magic_grant_spell(uuid, character, spell);
        }
        if let Some(character @ ("lunatic:inaba_tewi" | "lunatic:reisen_udongein_inaba")) = character.as_deref() {
            game.magic_grant_spell(uuid, character, "lunatic:charged_leap");
        }
        if let Some(character @ "lunatic:inubashiri_momiji") = character.as_deref() {
            game.magic_grant_spell(uuid, character, "lunatic:wolf_shield");
        }
        if let Some(character @ ("lunatic:remilia_scarlet" | "lunatic:flandre_scarlet")) = character.as_deref() {
            game.magic_grant_spell(uuid, character, "lunatic:vampire_night_vision");
        }
        if let Some(character @ "lunatic:rumia") = character.as_deref() {
            game.magic_grant_spell(uuid, character, "lunatic:ambient_darkness");
        }
        if let Some(character @ "lunatic:kijin_seija") = character.as_deref() {
            game.magic_grant_spell(uuid, character, "lunatic:reverse_needle");
            game.magic_grant_spell(uuid, character, "lunatic:turnabout");
        }
        if let Some(character @ "lunatic:saigyouji_yuyuko") = character.as_deref() {
            game.magic_grant_spell(uuid, character, "lunatic:resurrection_butterfly");
            game.magic_grant_spell(uuid, character, "lunatic:cherry_tree");
        }
        if let Some(character @ "lunatic:wriggle_nightbug") = character.as_deref() {
            game.magic_grant_spell(uuid, character, "lunatic:gather_bugs");
            game.magic_grant_spell(uuid, character, "lunatic:night_bug_storm");
            game.magic_grant_spell(uuid, character, "lunatic:bugs_on_off");
        }
        if let Some(character @ "lunatic:hakurei_reimu") = character.as_deref() {
            game.magic_grant_spell(uuid, character, "lunatic:yin_yang_barrage");
            game.magic_grant_spell(uuid, character, "lunatic:orbs_on_off");
        }
        if let Some(character @ "lunatic:kawashiro_nitori") = character.as_deref() {
            game.magic_grant_spell(uuid, character, "lunatic:hand_charge");
        }
        if let Some(character @ "lunatic:kirisame_marisa") = character.as_deref() {
            game.magic_grant_spell(uuid, character, "lunatic:comet_spark");
        }
        if let Some(character @ "lunatic:chen") = character.as_deref() {
            game.magic_grant_spell(uuid, character, "lunatic:feral_mode");
            game.magic_grant_spell(uuid, character, "lunatic:possession_mode");
        }
        if let Some(character @ "lunatic:moriya_suwako") = character.as_deref() {
            game.magic_grant_spell(uuid, character, "lunatic:ground_swim");
            game.magic_grant_spell(uuid, character, "lunatic:frog_statue");
        }
        if let Some(character @ "lunatic:hinanawi_tenshi") = character.as_deref() {
            game.magic_grant_spell(uuid, character, "lunatic:lava_eruption");
        }
        if let Some(character @ "lunatic:nagae_iku") = character.as_deref() {
            game.magic_grant_spell(uuid, character, "lunatic:lightning");
            game.magic_grant_spell(uuid, character, "lunatic:rain");
        }
        if let Some(character @ "lunatic:yorigami_joon") = character.as_deref() {
            game.magic_grant_spell(uuid, character, "lunatic:golden_tornado");
        }
        if let Some(character @ "lunatic:junko") = character.as_deref() {
            game.magic_grant_spell(uuid, character, "lunatic:steal_danmaku");
            game.magic_grant_spell(uuid, character, "lunatic:purify_danmaku");
        }
        if let Some(character @ "lunatic:yakumo_yukari") = character.as_deref() {
            game.magic_grant_spell(uuid, character, "lunatic:open_gap");
        }
        let danmaku = match character.as_deref() {
            Some("lunatic:yakumo_yukari") => Some("lunatic:quadruple_barrier"),
            Some("lunatic:yorigami_joon") => Some("lunatic:queen_of_bubble"),
            Some("lunatic:yakumo_ran") => Some("lunatic:princess_tenko"),
            Some("lunatic:remilia_scarlet") => Some("lunatic:scarlet_meister"),
            Some("lunatic:flandre_scarlet") => Some("lunatic:cranberry_trap"),
            Some("lunatic:daiyousei") => Some("lunatic:fairy_mist"),
            Some("lunatic:koakuma") => Some("lunatic:little_devils_updraft"),
            Some("lunatic:patchouli_knowledge") => Some("lunatic:copy_spell_card"),
            Some("lunatic:letty_whiterock") => Some("lunatic:winter_sign"),
            Some("lunatic:houjuu_nue") => Some("lunatic:unidentified_seeds"),
            Some("lunatic:izayoi_sakuya") => Some("lunatic:time_stop"),
            Some("lunatic:hong_meiling") => Some("lunatic:dragon_stomp"),
            Some("lunatic:minamitsu_murasa") => Some("lunatic:tsunami"),
            Some("lunatic:konpaku_youmu") => Some("lunatic:two_swords"),
            Some("lunatic:miyako_yoshika") => Some("lunatic:poison_raze"),
            _ => None,
        };
        if let (Some(character), Some(spell)) = (character.as_deref(), danmaku) {
            game.magic_grant_spell(uuid, character, spell);
        }
        if let Some(character @ "lunatic:cirno") = character.as_deref() {
            game.magic_grant_spell(uuid, character, "lunatic:freezing_danmaku");
        }
        if let Some(character @ "lunatic:kaku_seiga") = character.as_deref() {
            game.magic_grant_spell(uuid, character, "lunatic:jiang_shi_danmaku");
        }
        // A book given every spell once (`/lunatic spell all`) gets those that came since.
        if let Some(character) = character.as_deref() {
            let all = &game.pack.magic_catalog.spells;
            let book = game.magic.actors.get(&uuid).filter(|a| a.writable && a.ledger.slots.iter().flatten().count() >= mod_lunatic::all_mode::NEARLY_ALL);
            let missing: Vec<String> = book.map(|a| all.keys().filter(|id| !a.ledger.contains(id)).cloned().collect()).unwrap_or_default();
            for id in missing {
                game.magic_grant_spell(uuid, character, &id);
                mod_lunatic::all_mode::lend_spell(uuid, &id);
            }
        }
        if mod_lunatic::passive_spells::sync(game, player, character.as_deref())
            && let Some(character) = character.as_deref()
        {
            game.magic_grant_spell(uuid, character, mod_lunatic::passive_spells::BROOM_MASTERY);
        }
    }
}
