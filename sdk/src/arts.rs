//! Three more characters' spells on the Magic page, as asked for:
//! - Satori's Third Eye Sight: for a while she sees chests and mobs within 100 blocks and ores
//!   within 20, through walls. The server puts [`SIGHT_OPEN`] on her; [`crate::sight`] draws it.
//! - Yukari's Gap Pearl: free, on a short recharge. No arc: it flies straight where she looks, far.
//!   A mob in the way swaps places with her; otherwise she lands where it hits.
//! - Jo'on's Spend Wealth: her wealth levels come only from spending. Each cast spends what she
//!   carries for as many more levels as she can pay (up to five), and every level wears off a
//!   minute after the last cast. Only plain vanilla things, compressed blocks and Kappa Tech's
//!   alloys and upgrades can be spent: never dolls, other modded things, worn or held gear. Small
//!   change (dirt and the like) only once she carries enough of it ([`crate::value::COUNTS_FROM`]).
//!
//! Casting puts the spell's marker effect on the caster; [`crate::abilities`] sees it and calls
//! [`cast`] once.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use mod_api::{PlayerRef, ServerHost};

pub const SIGHT_SPELL: &str = "lunatic:third_eye_sight";
pub const WEALTH_SPELL: &str = "lunatic:spend_wealth";
pub const SPELLS: [&str; 45] = [
    TORNADO_SPELL, BARRAGE_SPELL, ORBS_SPELL, SPARK_SPELL, CHARGE_SPELL, QUEEN_SPELL,
    BUGS_SPELL,
    COPY_SPELL,
    UPDRAFT_SPELL,
    SIGHT_SPELL, WEALTH_SPELL, LEAP_SPELL, SHIELD_SPELL, JIANG_SHI_SPELL, FREEZE_SPELL, NIGHT_SPELL, DARK_SPELL, GAP_SPELL,
    BARRIER_SPELL, MEISTER_SPELL, TRAP_SPELL, MIST_SPELL, WINTER_SPELL, STEAL_SPELL, PURIFY_SPELL, NEEDLE_SPELL,
    TURN_SPELL, SEED_SPELL, TIME_SPELL, STOMP_SPELL, TSUNAMI_SPELL, BUTTERFLY_SPELL, TREE_SPELL, TWIN_SPELL, RAZE_SPELL,
    GATHER_SPELL, STORM_SPELL, FERAL_SPELL, POSSESSION_SPELL, TENKO_SPELL,
    SWIM_SPELL, FROG_SPELL, LAVA_SPELL, LIGHTNING_SPELL, RAIN_SPELL,
];

/// Yukari's, Remilia's, Flandre's and Letty's own danmaku: Touhou Items fires each when it sees its tag,
/// takes its cost and keeps its recharge.
pub const BARRIER_SPELL: &str = "lunatic:quadruple_barrier";
pub const TENKO_SPELL: &str = "lunatic:princess_tenko";
pub const MEISTER_SPELL: &str = "lunatic:scarlet_meister";
pub const TRAP_SPELL: &str = "lunatic:cranberry_trap";
pub const WINTER_SPELL: &str = "lunatic:winter_sign";
/// Patchouli's: Touhou Items copies the card of the enemy she looks at, for her Grimoire to cast.
pub const COPY_SPELL: &str = "lunatic:copy_spell_card";
/// Koakuma's.
pub const UPDRAFT_SPELL: &str = "lunatic:little_devils_updraft";
/// Seija's: Touhou Items fires the needles, and turns her and what they hit over.
pub const NEEDLE_SPELL: &str = "lunatic:reverse_needle";
pub const TURN_SPELL: &str = "lunatic:turnabout";
/// Nue's seeds, Sakuya's stopped time and Meiling's stomp, all in Touhou Items.
pub const SEED_SPELL: &str = "lunatic:unidentified_seeds";
pub const TIME_SPELL: &str = "lunatic:time_stop";
pub const STOMP_SPELL: &str = "lunatic:dragon_stomp";
/// Murasa's wave, and Yuyuko's butterflies and cherry tree, in Touhou Items too.
pub const TSUNAMI_SPELL: &str = "lunatic:tsunami";
pub const BUTTERFLY_SPELL: &str = "lunatic:resurrection_butterfly";
pub const TREE_SPELL: &str = "lunatic:cherry_tree";
/// Youmu's second sword, in Touhou Items too.
pub const TWIN_SPELL: &str = "lunatic:two_swords";
/// Yoshika's claws, in Touhou Items too.
pub const RAZE_SPELL: &str = "lunatic:poison_raze";
/// Wriggle's: more bugs about her, and those she has as danmaku, in Touhou Items too.
/// Wriggle's: her bugs sent home, or let come again (`/lunatic passive wriggle`, without being an
/// operator).
pub const BUGS_SPELL: &str = "lunatic:bugs_on_off";
/// Reimu's danmaku that her yin-yang orbs go out with, and the orbs kept away or let back; and
/// Marisa's beam. Touhou Items does the first and last.
pub const BARRAGE_SPELL: &str = "lunatic:yin_yang_barrage";
/// Nitori's: Touhou Items fills what she holds while she has the tag.
pub const CHARGE_SPELL: &str = "lunatic:hand_charge";
const CHARGE_TAG: &str = "thkaguyamod.nitori_charge";
/// Jo'on's: Touhou Items fires it.
pub const QUEEN_SPELL: &str = "lunatic:queen_of_bubble";
/// Jo'on's too, charged with her wealth: Touhou Items charges and fires it, reads her wealth level
/// from [`WEALTH_TAG`] while it is readied, and asks for the levels it used with [`TAKE_TAG`].
pub const TORNADO_SPELL: &str = "lunatic:golden_tornado";
const TORNADO_TAG: &str = "thkaguyamod.joon_tornado";
const WEALTH_TAG: &str = "lunatic.wealth.";
const TAKE_TAG: &str = "lunatic.wealth_take.";
pub const ORBS_SPELL: &str = "lunatic:orbs_on_off";
pub const SPARK_SPELL: &str = "lunatic:comet_spark";
pub const GATHER_SPELL: &str = "lunatic:gather_bugs";
pub const STORM_SPELL: &str = "lunatic:night_bug_storm";
/// Suwako's swim through the ground ([`crate::suwako`]) and stone frog, Tenshi's lava, and Iku's
/// lightning and rain, all done in Touhou Items.
pub const SWIM_SPELL: &str = "lunatic:ground_swim";
pub const FROG_SPELL: &str = "lunatic:frog_statue";
pub const LAVA_SPELL: &str = "lunatic:lava_eruption";
pub const LIGHTNING_SPELL: &str = "lunatic:lightning";
pub const RAIN_SPELL: &str = "lunatic:rain";
const LIGHTNING_TAG: &str = "thkaguyamod.iku_lightning";
/// Chen's two modes ([`crate::chen`]).
pub const FERAL_SPELL: &str = "lunatic:feral_mode";
pub const POSSESSION_SPELL: &str = "lunatic:possession_mode";
/// Junko's: Touhou Items steals the danmaku that goes past her and fires it, and says how it goes.
pub const STEAL_SPELL: &str = "lunatic:steal_danmaku";
pub const PURIFY_SPELL: &str = "lunatic:purify_danmaku";
/// Daiyousei's Fairy Mist ([`crate::mist`]).
pub const MIST_SPELL: &str = "lunatic:fairy_mist";

/// Rumia's Ambient Darkness ([`crate::dark`]).
pub const DARK_SPELL: &str = "lunatic:ambient_darkness";
/// Yukari's own gap, wherever she is: Yukari Gaps opens its travel screen on [`GAP_TAG`].
pub const GAP_SPELL: &str = "lunatic:open_gap";
pub const GAP_TAG: &str = "yukari_gap.open_here";

/// The vampires' Night Vision, on or off: on while the player has [`NIGHT_TAG`].
pub const NIGHT_SPELL: &str = "lunatic:vampire_night_vision";
pub const NIGHT_TAG: &str = "lunatic.vampire_night_vision";
const NIGHT_VISION: &str = "minecraft:night_vision";
/// Given again every second; under ten seconds left it would flicker.
const NIGHT_TICKS: i32 = 15 * 20;

/// Cirno's Freezing Danmaku: Touhou Items fires it and freezes what it hits, on [`FREEZE_FIRE_TAG`].
pub const FREEZE_SPELL: &str = "lunatic:freezing_danmaku";
pub const FREEZE_FIRE_TAG: &str = "thkaguyamod.cirno_fire";

/// Seiga's Jiang Shi Danmaku: Touhou Items fires it, pays for it and raises the jiang shi when it
/// sees [`JIANG_SHI_FIRE_TAG`].
pub const JIANG_SHI_SPELL: &str = "lunatic:jiang_shi_danmaku";
pub const JIANG_SHI_FIRE_TAG: &str = "thkaguyamod.seiga_fire";

/// Momiji's Wolf Shield: asks Gensokyo Flight for it with [`SHIELD_ASK_TAG`]; Flight pays its PE
/// and holds it.
pub const SHIELD_SPELL: &str = "lunatic:wolf_shield";
pub const SHIELD_ASK_TAG: &str = "gensokyo_flight.wolf_shield";

/// The rabbits' charged leap, on or off: off while the player has [`LEAP_OFF_TAG`] (Gensokyo
/// Flight reads it).
pub const LEAP_SPELL: &str = "lunatic:charged_leap";
pub const LEAP_OFF_TAG: &str = "gensokyo_flight.leap_off";

/// On Satori while she sees: the client draws what she sees while she has it.
pub const SIGHT_OPEN: &str = "lunatic:third_eye_open";
pub const SATORI: &str = "lunatic:komeiji_satori";
pub const YUKARI: &str = "lunatic:yakumo_yukari";
pub const JOON: &str = "lunatic:yorigami_joon";

/// How long she sees and the recharge from the cast, in ticks; an awake heart sees longer and
/// recharges sooner.
pub const SIGHT_TICKS: i32 = 30 * 20;
pub const SIGHT_RECHARGE: u64 = 90 * 20;
pub const AWAKE_SIGHT_TICKS: i32 = 45 * 20;


/// Coins each wealth level costs, in order (an awake heart: a fifth less), how long her levels
/// last after a cast, and the wait between casts, in ticks.
pub const LEVEL_COST: [f32; 5] = [40.0, 100.0, 250.0, 600.0, 1500.0];
pub const AWAKE_COST: f32 = 0.8;
pub const LEVELS: u8 = 5;
/// Past those, a level a cast for (VEXP, levels of experience), both: experience never stands in
/// for the VEXP. None is dearer than the shared rest lets anyone spend at once.
pub const HIGH_COST: [(f32, i32); 5] = [(4.0, 1), (6.0, 1), (8.0, 2), (10.0, 2), (10.0, 3)];
/// The last level is for an awake heart alone.
pub const TOP: u8 = LEVELS + HIGH_COST.len() as u8;
pub const POWER_TICKS: i32 = 60 * 20;
pub const AWAKE_POWER_TICKS: i32 = 75 * 20;
pub const WEALTH_RECHARGE: u64 = 10 * 20;
/// The power at each wealth level: (effect, amplifier). Each level also adds luck and melee damage
/// ([`crate::perks`]).
pub const POWER: [&[(&str, i32)]; TOP as usize] = [
    &[("minecraft:strength", 0), ("minecraft:speed", 0), ("minecraft:haste", 0)],
    &[("minecraft:strength", 1), ("minecraft:speed", 0), ("minecraft:haste", 1)],
    &[("minecraft:strength", 1), ("minecraft:speed", 1), ("minecraft:haste", 1), ("minecraft:resistance", 0)],
    &[("minecraft:strength", 2), ("minecraft:speed", 1), ("minecraft:haste", 1), ("minecraft:resistance", 0), ("minecraft:regeneration", 0)],
    &[("minecraft:strength", 2), ("minecraft:speed", 2), ("minecraft:haste", 2), ("minecraft:resistance", 1), ("minecraft:regeneration", 1)],
    &[("minecraft:strength", 3), ("minecraft:speed", 2), ("minecraft:haste", 2), ("minecraft:resistance", 1), ("minecraft:regeneration", 1)],
    &[("minecraft:strength", 3), ("minecraft:speed", 2), ("minecraft:haste", 3), ("minecraft:resistance", 1), ("minecraft:regeneration", 1)],
    &[("minecraft:strength", 4), ("minecraft:speed", 3), ("minecraft:haste", 3), ("minecraft:resistance", 2), ("minecraft:regeneration", 1)],
    &[("minecraft:strength", 4), ("minecraft:speed", 3), ("minecraft:haste", 4), ("minecraft:resistance", 2), ("minecraft:regeneration", 2)],
    &[("minecraft:strength", 5), ("minecraft:speed", 4), ("minecraft:haste", 4), ("minecraft:resistance", 2), ("minecraft:regeneration", 2)],
];
/// The modded things she may spend: Kappa Tech's upgrade materials.
pub const SPENDABLE_MODDED: [&str; 13] = [
    "kappa_tech:kappa_alloy", "kappa_tech:upgraded_kappa_alloy", "kappa_tech:giga_kappa_alloy",
    "kappa_tech:basic_pipe_upgrade", "kappa_tech:improved_pipe_upgrade", "kappa_tech:advanced_pipe_upgrade",
    "kappa_tech:ultimate_pipe_upgrade", "kappa_tech:infinity_pipe_upgrade",
    "kappa_tech:wood_to_iron_chest_upgrade", "kappa_tech:iron_to_gold_chest_upgrade", "kappa_tech:gold_to_diamond_chest_upgrade",
    "kappa_tech:diamond_to_obsidian_chest_upgrade", "kappa_tech:netherite_chest_upgrade",
];
/// Gear she never spends, by the end of its id or the whole id.
const GEAR_ENDS: [&str; 14] = [
    "_sword", "_pickaxe", "_axe", "_shovel", "_hoe", "_helmet", "_chestplate", "_leggings", "_boots", "_horse_armor", "bow", "_shulker_box", "_spear", "_head",
];
const GEAR: [&str; 9] = [
    "minecraft:elytra", "minecraft:trident", "minecraft:mace", "minecraft:shield", "minecraft:totem_of_undying", "minecraft:shulker_box",
    "minecraft:turtle_helmet", "minecraft:spyglass", "minecraft:recovery_compass",
];

/// Whether Jo'on may spend `id` (a plain stack, not worn or in her off hand).
pub fn spendable(id: &str) -> bool {
    if SPENDABLE_MODDED.contains(&id) {
        return true;
    }
    (id.starts_with("minecraft:") || id.starts_with("block_variety:compressed_"))
        && !GEAR.contains(&id)
        && !GEAR_ENDS.iter().any(|e| id.ends_with(e))
        && crate::value::worth(id).coins > 0.0
}

/// What the next `n` levels past `from` cost.
pub fn cost(from: u8, n: u8, awake: bool) -> f32 {
    let scale = if awake { AWAKE_COST } else { 1.0 };
    LEVEL_COST.iter().skip(from as usize).take(n as usize).sum::<f32>() * scale
}

/// How many levels past `from` `wealth` coins buy.
pub fn levels_for(wealth: f32, from: u8, awake: bool) -> u8 {
    (0..=LEVELS - from.min(LEVELS)).rev().find(|n| cost(from, *n, awake) <= wealth).unwrap_or(0)
}

/// When each player's spell is ready again (server tick), by (player, spell).
static READY: LazyLock<Mutex<HashMap<(u128, &'static str), u64>>> = LazyLock::new(Default::default);

fn waiting(p: PlayerRef, spell: &'static str, tick: u64) -> Option<u64> {
    if crate::all_mode::rested(p.uuid()) {
        return None;
    }
    let ready = READY.lock().ok()?.get(&(p.uuid(), spell)).copied()?;
    (tick < ready).then(|| (ready - tick).div_ceil(20))
}

fn recharge(p: PlayerRef, spell: &'static str, until: u64) {
    READY.lock().ok().map(|mut r| r.insert((p.uuid(), spell), until));
}

fn sound(host: &mut dyn ServerHost, p: PlayerRef, id: &str, pitch: f32) {
    let e = p.entity();
    if let (Some(level), Some(at)) = (e.level(host), e.position(host)) {
        level.play_sound(host, id, at, mod_api::SoundSource::Players, 1.0, pitch);
    }
}

fn vampire(character: Option<&str>) -> bool {
    matches!(character, Some("lunatic:remilia_scarlet" | "lunatic:flandre_scarlet"))
}

fn see_at_night(host: &mut dyn ServerHost, p: PlayerRef) {
    if let (Some(living), Some(key)) = (host.living(p.entity()), host.effect_key(NIGHT_VISION)) {
        living.add_effect(host, &mod_api::ActiveEffect::new(key, NIGHT_TICKS, 0, true, false, true));
    }
}

/// Every second: a vampire who has it on goes on seeing. For anyone else it is off.
pub fn night_tick(host: &mut dyn ServerHost, p: PlayerRef, character: Option<&str>) {
    if !p.entity().tags(host).unwrap_or_default().iter().any(|t| t == NIGHT_TAG) {
        return;
    }
    if vampire(character) || crate::all_mode::lent(p.uuid(), NIGHT_SPELL) {
        see_at_night(host, p);
    } else if character.is_some() {
        let _ = p.entity().remove_tag(host, NIGHT_TAG);
    }
}

/// `spell` newly cast by `p`, who plays `character`: what to tell her.
pub fn cast(host: &mut dyn ServerHost, p: PlayerRef, character: Option<&str>, spell: &str, tick: u64) -> String {
    let awake = crate::perks::awake(p.entity().id() as i32);
    match spell {
        FREEZE_SPELL => {
            if character != Some("lunatic:cirno") && !crate::all_mode::lent(p.uuid(), spell) {
                return "Only Cirno can cast this".to_owned();
            }
            let _ = p.entity().add_tag(host, FREEZE_FIRE_TAG);
            "Freezing Danmaku!".to_owned()
        }
        JIANG_SHI_SPELL => {
            if character != Some("lunatic:kaku_seiga") && !crate::all_mode::lent(p.uuid(), spell) {
                return "Only Seiga can cast this".to_owned();
            }
            let _ = p.entity().add_tag(host, JIANG_SHI_FIRE_TAG);
            "Jiang Shi Danmaku!".to_owned()
        }
        DARK_SPELL => {
            if character != Some(crate::dark::RUMIA) && !crate::all_mode::lent(p.uuid(), spell) {
                return "Only Rumia can cast this".to_owned();
            }
            if crate::dark::on(p.uuid()) {
                crate::dark::stop(p.uuid());
                recharge(p, DARK_SPELL, tick + crate::dark::REST);
                return "The darkness lifts".to_owned();
            }
            if let Some(left) = waiting(p, DARK_SPELL, tick) {
                return format!("Ambient Darkness recharging: {left}s");
            }
            if !crate::dark::start(host, p, awake, tick) {
                return String::new();
            }
            recharge(p, DARK_SPELL, tick + crate::dark::TICKS + crate::dark::REST);
            sound(host, p, "minecraft:entity.warden.heartbeat", 0.6);
            format!("Ambient Darkness for {}s: it hides you while you stay in it", crate::dark::TICKS / 20)
        }
        TORNADO_SPELL => {
            if character != Some(JOON) && !crate::all_mode::lent(p.uuid(), spell) {
                return "Only Jo'on can cast this".to_owned();
            }
            let entity = p.entity();
            if entity.tags(host).unwrap_or_default().iter().any(|t| t == TORNADO_TAG) {
                let _ = entity.remove_tag(host, TORNADO_TAG);
                return "The gold settles".to_owned();
            }
            let _ = entity.add_tag(host, TORNADO_TAG);
            String::new()
        }
        QUEEN_SPELL | BARRIER_SPELL | TENKO_SPELL | MEISTER_SPELL | TRAP_SPELL | WINTER_SPELL | UPDRAFT_SPELL => {
            let (who, name, tag, title) = match spell {
                QUEEN_SPELL => (JOON, "Jo'on", "thkaguyamod.joon_fire", "Queen of Bubble!"),
                BARRIER_SPELL => (YUKARI, "Yukari", "thkaguyamod.yukari_fire", "Quadruple Barrier!"),
                TENKO_SPELL => ("lunatic:yakumo_ran", "Ran", "thkaguyamod.ran_fire", "Princess Tenko -Illusion-!"),
                MEISTER_SPELL => ("lunatic:remilia_scarlet", "Remilia", "thkaguyamod.remilia_fire", "Scarlet Meister!"),
                UPDRAFT_SPELL => (crate::air::KOAKUMA, "Koakuma", "thkaguyamod.koakuma_fire", "Little Devil's Updraft!"),
                WINTER_SPELL => ("lunatic:letty_whiterock", "Letty", "thkaguyamod.letty_fire", "Winter Sign!"),
                _ => ("lunatic:flandre_scarlet", "Flandre", "thkaguyamod.flandre_fire", "Cranberry Trap!"),
            };
            if character != Some(who) && !crate::all_mode::lent(p.uuid(), spell) {
                return format!("Only {name} can cast this");
            }
            let _ = p.entity().add_tag(host, tag);
            title.to_owned()
        }
        STEAL_SPELL | PURIFY_SPELL => {
            if character != Some("lunatic:junko") && !crate::all_mode::lent(p.uuid(), spell) {
                return "Only Junko can cast this".to_owned();
            }
            let tag = if spell == STEAL_SPELL { "thkaguyamod.junko_steal" } else { "thkaguyamod.junko_fire" };
            let _ = p.entity().add_tag(host, tag);
            String::new()
        }
        NEEDLE_SPELL | TURN_SPELL => {
            if character != Some("lunatic:kijin_seija") && !crate::all_mode::lent(p.uuid(), spell) {
                return "Only Seija can cast this".to_owned();
            }
            let tag = if spell == NEEDLE_SPELL { "thkaguyamod.seija_fire" } else { "thkaguyamod.seija_turn" };
            let _ = p.entity().add_tag(host, tag);
            String::new()
        }
        BUGS_SPELL => {
            if character != Some("lunatic:wriggle_nightbug") && !crate::all_mode::lent(p.uuid(), spell) {
                return "Only Wriggle can cast this".to_owned();
            }
            crate::all_mode::bugs(p.uuid()).to_owned()
        }
        CHARGE_SPELL => {
            if character != Some("lunatic:kawashiro_nitori") && !crate::all_mode::lent(p.uuid(), spell) {
                return "Only Nitori can cast this".to_owned();
            }
            let entity = p.entity();
            if entity.tags(host).unwrap_or_default().iter().any(|t| t == CHARGE_TAG) {
                let _ = entity.remove_tag(host, CHARGE_TAG);
                return "Hand Charge off".to_owned();
            }
            let _ = entity.add_tag(host, CHARGE_TAG);
            "Hand Charge on: filling what you hold".to_owned()
        }
        ORBS_SPELL => {
            if character != Some("lunatic:hakurei_reimu") && !crate::all_mode::lent(p.uuid(), spell) {
                return "Only Reimu can cast this".to_owned();
            }
            crate::all_mode::orbs(p.uuid()).to_owned()
        }
        BARRAGE_SPELL | SPARK_SPELL => {
            let (who, name, tag) = if spell == BARRAGE_SPELL {
                ("lunatic:hakurei_reimu", "Reimu", "thkaguyamod.reimu_fire")
            } else {
                ("lunatic:kirisame_marisa", "Marisa", "thkaguyamod.marisa_spark")
            };
            if character != Some(who) && !crate::all_mode::lent(p.uuid(), spell) {
                return format!("Only {name} can cast this");
            }
            let _ = p.entity().add_tag(host, tag);
            String::new()
        }
        COPY_SPELL | SEED_SPELL | TIME_SPELL | STOMP_SPELL | TSUNAMI_SPELL | BUTTERFLY_SPELL | TREE_SPELL | TWIN_SPELL | RAZE_SPELL | GATHER_SPELL | STORM_SPELL => {
            let (who, name, tag) = match spell {
                COPY_SPELL => ("lunatic:patchouli_knowledge", "Patchouli", "thkaguyamod.patchouli_study"),
                SEED_SPELL => ("lunatic:houjuu_nue", "Nue", "thkaguyamod.nue_fire"),
                TIME_SPELL => ("lunatic:izayoi_sakuya", "Sakuya", "thkaguyamod.sakuya_time"),
                TSUNAMI_SPELL => ("lunatic:minamitsu_murasa", "Murasa", "thkaguyamod.murasa_fire"),
                BUTTERFLY_SPELL => ("lunatic:saigyouji_yuyuko", "Yuyuko", "thkaguyamod.yuyuko_fire"),
                RAZE_SPELL => (crate::undead::YOSHIKA, "Yoshika", "thkaguyamod.yoshika_fire"),
                GATHER_SPELL => ("lunatic:wriggle_nightbug", "Wriggle", "thkaguyamod.wriggle_gather"),
                STORM_SPELL => ("lunatic:wriggle_nightbug", "Wriggle", "thkaguyamod.wriggle_fire"),
                TWIN_SPELL => ("lunatic:konpaku_youmu", "Youmu", "thkaguyamod.youmu_twin"),
                TREE_SPELL => ("lunatic:saigyouji_yuyuko", "Yuyuko", "thkaguyamod.yuyuko_tree"),
                _ => ("lunatic:hong_meiling", "Meiling", "thkaguyamod.meiling_stomp"),
            };
            if character != Some(who) && !crate::all_mode::lent(p.uuid(), spell) {
                return format!("Only {name} can cast this");
            }
            let _ = p.entity().add_tag(host, tag);
            String::new()
        }
        SWIM_SPELL | FROG_SPELL | LAVA_SPELL | LIGHTNING_SPELL | RAIN_SPELL => {
            let (who, name, tag) = match spell {
                SWIM_SPELL => (crate::suwako::SUWAKO, "Suwako", ""),
                FROG_SPELL => (crate::suwako::SUWAKO, "Suwako", "thkaguyamod.suwako_frog"),
                LAVA_SPELL => ("lunatic:hinanawi_tenshi", "Tenshi", "thkaguyamod.tenshi_lava"),
                LIGHTNING_SPELL => ("lunatic:nagae_iku", "Iku", LIGHTNING_TAG),
                _ => ("lunatic:nagae_iku", "Iku", "thkaguyamod.iku_rain"),
            };
            if character != Some(who) && !crate::all_mode::lent(p.uuid(), spell) {
                return format!("Only {name} can cast this");
            }
            if spell == SWIM_SPELL {
                return crate::suwako::turn(host, p);
            }
            let entity = p.entity();
            if spell == LIGHTNING_SPELL && entity.tags(host).unwrap_or_default().iter().any(|t| t == LIGHTNING_TAG) {
                let _ = entity.remove_tag(host, LIGHTNING_TAG);
                return "The lightning fades".to_owned();
            }
            let _ = entity.add_tag(host, tag);
            if spell == LIGHTNING_SPELL { "Hold sneak to charge the lightning; let go to strike".to_owned() } else { String::new() }
        }
        FERAL_SPELL | POSSESSION_SPELL => {
            if character != Some(crate::chen::CHEN) && !crate::all_mode::lent(p.uuid(), spell) {
                return "Only Chen can cast this".to_owned();
            }
            let mode = if spell == FERAL_SPELL { crate::chen::Mode::Feral } else { crate::chen::Mode::Possessed };
            crate::chen::turn(host, p, mode)
        }
        MIST_SPELL => {
            if character != Some(crate::mist::DAIYOUSEI) && !crate::all_mode::lent(p.uuid(), spell) {
                return "Only Daiyousei can cast this".to_owned();
            }
            if let Some(left) = waiting(p, MIST_SPELL, tick) {
                return format!("Fairy Mist recharging: {left}s");
            }
            if !crate::mist::start(host, p, awake, tick) {
                return "The mist would not gather".to_owned();
            }
            recharge(p, MIST_SPELL, tick + crate::mist::TICKS + crate::mist::REST);
            if awake {
                format!("Fairy Mist for {}s: you can fly while you stay in it", crate::mist::TICKS / 20)
            } else {
                format!("Fairy Mist for {}s: stay in it", crate::mist::TICKS / 20)
            }
        }
        GAP_SPELL => {
            if character != Some(YUKARI) && !crate::all_mode::lent(p.uuid(), spell) {
                return "Only Yukari can cast this".to_owned();
            }
            let _ = p.entity().add_tag(host, GAP_TAG);
            "Opening a gap".to_owned()
        }
        NIGHT_SPELL => {
            if !vampire(character) && !crate::all_mode::lent(p.uuid(), spell) {
                return "Only a vampire can cast this".to_owned();
            }
            let entity = p.entity();
            if entity.tags(host).unwrap_or_default().iter().any(|t| t == NIGHT_TAG) {
                let _ = entity.remove_tag(host, NIGHT_TAG);
                if let (Some(living), Some(key)) = (host.living(entity), host.effect_key(NIGHT_VISION)) {
                    living.remove_effect(host, key);
                }
                "Night Vision off".to_owned()
            } else {
                let _ = entity.add_tag(host, NIGHT_TAG);
                see_at_night(host, p);
                "Night Vision on".to_owned()
            }
        }
        SHIELD_SPELL => {
            let _ = p.entity().add_tag(host, SHIELD_ASK_TAG);
            "Calling the Wolf Shield".to_owned()
        }
        LEAP_SPELL => {
            let entity = p.entity();
            let off = entity.tags(host).unwrap_or_default().iter().any(|t| t == LEAP_OFF_TAG);
            if off {
                let _ = entity.remove_tag(host, LEAP_OFF_TAG);
                "Charged Leap on: hold jump, let go to leap".to_owned()
            } else {
                let _ = entity.add_tag(host, LEAP_OFF_TAG);
                "Charged Leap off: jump is a plain jump".to_owned()
            }
        }
        SIGHT_SPELL => {
            if let Some(left) = waiting(p, SIGHT_SPELL, tick) {
                return format!("Third Eye recharging: {left}s");
            }
            let ticks = if awake { AWAKE_SIGHT_TICKS } else { SIGHT_TICKS };
            let (Some(living), Some(key)) = (host.living(p.entity()), host.effect_key(SIGHT_OPEN)) else { return String::new() };
            living.add_effect(host, &mod_api::ActiveEffect::new(key, ticks, 0, false, true, true));
            let again = if awake { SIGHT_RECHARGE * 4 / 5 } else { SIGHT_RECHARGE };
            recharge(p, SIGHT_SPELL, tick + again);
            sound(host, p, "minecraft:block.beacon.activate", 1.6);
            format!("Third Eye open: chests and mobs within 100, ores within 20, for {}s", ticks / 20)
        }
        _ => {
            if let Some(left) = waiting(p, WEALTH_SPELL, tick) {
                return format!("Spend Wealth recharging: {left}s");
            }
            let from = crate::perks::wealth_of(p.uuid());
            if from >= TOP {
                return format!("Wealth level {TOP}: the most there is");
            }
            if from + 1 == TOP && !awake {
                return format!("Wealth level {TOP} takes an awake heart");
            }
            let (bought, spent) = if from >= LEVELS {
                let (vexp, levels) = HIGH_COST[usize::from(from - LEVELS)];
                if !pay_high(host, p, vexp, levels) {
                    return format!("Wealth level {} takes {vexp:.0} VEXP that isn't resting, and {levels} experience levels", from + 1);
                }
                (1, format!("{vexp:.0} VEXP and {levels} levels"))
            } else if crate::all_mode::free(p.uuid()) {
                (1, "nothing".to_owned())
            } else {
                let Some((bought, spent)) = spend(host, p, from, awake) else {
                    return "You need Jo'on's Purse: only what is in it is spent".to_owned();
                };
                (bought, format!("{spent:.0} coins"))
            };
            if bought == 0 {
                return format!("Not enough in your purse: level {} costs {:.0} coins of valuables", from + 1, cost(from, 1, awake));
            }
            let level = from + bought;
            let ticks = if awake { AWAKE_POWER_TICKS } else { POWER_TICKS };
            crate::perks::set_wealth(p.uuid(), level, tick + ticks as u64);
            if let Some(living) = host.living(p.entity()) {
                for (effect, amp) in POWER[level as usize - 1] {
                    if let Some(key) = host.effect_key(effect) {
                        living.add_effect(host, &mod_api::ActiveEffect::new(key, ticks, *amp, false, true, true));
                    }
                }
            }
            recharge(p, WEALTH_SPELL, tick + WEALTH_RECHARGE);
            sound(host, p, "minecraft:entity.player.levelup", 0.8);
            format!("Spent {spent}: wealth level {level} for {}s", ticks / 20)
        }
    }
}

/// Each tick, for who has a use for wealth: takes the levels Golden Tornado used, and says how many
/// she has while it is readied.
pub fn wealth_tick(host: &mut dyn ServerHost, p: PlayerRef, tick: u64) {
    let entity = p.entity();
    let tags = entity.tags(host).unwrap_or_default();
    if !tags.iter().any(|t| t == TORNADO_TAG || t.starts_with(WEALTH_TAG) || t.starts_with(TAKE_TAG)) {
        return;
    }
    for tag in tags.iter().filter(|t| t.starts_with(TAKE_TAG)) {
        let _ = entity.remove_tag(host, tag);
        if let Ok(n) = tag[TAKE_TAG.len()..].parse() {
            lose(host, p, n, tick);
        }
    }
    let says = tags.iter().any(|t| t == TORNADO_TAG).then(|| format!("{WEALTH_TAG}{}", crate::perks::wealth_of(p.uuid())));
    for tag in tags.iter().filter(|t| t.starts_with(WEALTH_TAG) && Some(*t) != says.as_ref()) {
        let _ = entity.remove_tag(host, tag);
    }
    if let Some(says) = says.filter(|s| !tags.contains(s)) {
        let _ = entity.add_tag(host, &says);
    }
}

/// Takes `n` of her wealth levels: the power of those left, for as long as they had to go.
fn lose(host: &mut dyn ServerHost, p: PlayerRef, n: u8, tick: u64) {
    let Some((had, left, until)) = crate::perks::take_wealth(p.uuid(), n) else { return };
    let Some(living) = host.living(p.entity()) else { return };
    let power = |level: u8| level.checked_sub(1).map_or(&[][..], |i| POWER[usize::from(i)]);
    for (effect, amp) in power(had) {
        // One stronger than hers is from something else.
        if let Some(key) = host.effect_key(effect) && living.effect(host, key).is_some_and(|e| e.amplifier == *amp) {
            living.remove_effect(host, key);
        }
    }
    let ticks = until.saturating_sub(tick) as i32;
    for (effect, amp) in power(left) {
        if ticks > 0 && let Some(key) = host.effect_key(effect) {
            living.add_effect(host, &mod_api::ActiveEffect::new(key, ticks, *amp, false, true, true));
        }
    }
}

/// Takes `vexp` VEXP and `levels` of experience, both or neither; creative pays nothing.
fn pay_high(host: &mut dyn ServerHost, p: PlayerRef, vexp: f32, levels: i32) -> bool {
    if crate::all_mode::free(p.uuid()) || p.game_mode(host) == Some(mod_api::GameMode::Creative) {
        return true;
    }
    let Some(xp) = p.experience(host) else { return false };
    xp.level >= levels
        && crate::vexp::pay(host, p.uuid(), vexp / crate::vexp::VEXP_RATE)
        && p.set_experience_levels(host, xp.level - levels)
}

/// Takes what the levels past `from` cost out of `p`'s purse, as many as she can pay, cheapest things
/// first: the levels bought and the coins spent; none without a purse.
fn spend(host: &mut dyn ServerHost, p: PlayerRef, from: u8, awake: bool) -> Option<(u8, f32)> {
    let purse = crate::purse::of(host, p)?;
    let mut money: Vec<(usize, String, u32, f32)> = crate::purse::inside(&purse.1)
        .into_iter()
        .filter(|(_, id, _)| spendable(id))
        .map(|(i, id, count)| {
            let worth = crate::value::worth(&id).coins;
            (i, id, count, worth)
        })
        .filter(|m| m.3 > 0.0)
        .collect();
    let mut by: HashMap<String, f32> = HashMap::new();
    for (_, id, count, worth) in &money {
        *by.entry(id.clone()).or_default() += *count as f32 * worth;
    }
    money.retain(|(_, id, ..)| crate::value::counts_alone(id) || by.get(id).is_some_and(|c| *c >= crate::value::COUNTS_FROM));
    money.sort_by(|a, b| a.3.total_cmp(&b.3));
    let wealth: f32 = money.iter().map(|m| m.2 as f32 * m.3).sum();
    let bought = levels_for(wealth, from, awake);
    if bought == 0 {
        return Some((0, 0.0));
    }
    let mut owed = cost(from, bought, awake);
    let (mut spent, mut taken) = (0.0, Vec::new());
    for (i, _, count, worth) in money {
        if owed <= 0.0 {
            break;
        }
        let take = ((owed / worth).ceil() as u32).min(count);
        owed -= take as f32 * worth;
        spent += take as f32 * worth;
        taken.push((i, take));
    }
    Some(if crate::purse::take(host, p, purse, &taken) { (bought, spent) } else { (0, 0.0) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lots_and_looks() {
        assert_eq!((levels_for(0.0, 0, false), levels_for(39.0, 0, false), levels_for(40.0, 0, false), levels_for(140.0, 0, false), levels_for(99_999.0, 0, false)), (0, 0, 1, 2, 5));
        assert_eq!(levels_for(100.0, 1, false), 1);
        assert_eq!(levels_for(99_999.0, 5, false), 0);
        assert_eq!(cost(0, 1, true), 32.0);
        assert_eq!((POWER.len(), TOP), (10, 10));
        // The shared rest never refuses a level for its price alone.
        assert!(HIGH_COST.iter().all(|c| c.0 * 10.0 <= crate::vexp_rest::CAP_TENTHS as f32 && c.1 > 0));
        assert!(HIGH_COST.windows(2).all(|w| (w[0].0, w[0].1) < (w[1].0, w[1].1)));
        assert!(spendable("minecraft:diamond") && spendable("kappa_tech:kappa_alloy") && spendable("minecraft:gold_block"));
        assert!(!spendable("minecraft:diamond_sword") && !spendable("minecraft:elytra") && spendable("minecraft:dirt"));
        assert!(!spendable("alice_dolls:shanghai_doll") && !spendable("thkaguyamod:gohei") && !spendable("kappa_tech:kappa_drive"));
        assert!(SPELLS.iter().all(|s| s.starts_with("lunatic:")));
    }

    /// Without its effect a spell does nothing when it is cast.
    #[test]
    fn every_spell_has_its_effect() {
        let effects = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data/lunatic/horizon/mob_effect");
        let missing: Vec<_> = SPELLS.iter().filter(|s| !effects.join(format!("{}.json", &s[8..])).exists()).collect();
        assert!(missing.is_empty(), "{missing:?}");
    }
}
