//! What an operator is lent beyond their own character: `/lunatic all on|off`, every character's
//! abilities and passives at once; `/lunatic passive <whose>`, one character's or race's; and
//! `/lunatic spell <spell>`, which anyone may cast who was given it. Their body and size stay their
//! own. Kept as player tags so they last; the game's character and race checks read [`has`].
use mod_api::{PlayerRef, ServerHost};
use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex};

pub const TAG: &str = "lunatic.all_characters";
/// Followed by a character's id without its `lunatic:`, or a race's.
const PASSIVE: &str = "lunatic.passive.";
/// Followed by a character's id: their own passives turned off by whoever is them. Touhou Items
/// reads Wriggle's.
const PASSIVE_OFF: &str = "lunatic.passive_off.";
const WRIGGLE: &str = "wriggle_nightbug";
const REIMU: &str = "hakurei_reimu";
const MARISA: &str = "kirisame_marisa";
/// Whose own passives can be turned off by whoever has them.
const OWN_OFF: [(&str, &str, &str); 3] = [(REIMU, "Reimu's orbs", "reimu"), (MARISA, "Marisa's bombs", "marisa"), (WRIGGLE, "Wriggle's bugs", "wriggle")];
/// Followed by a spell's id without its `lunatic:`. Gone with a change of character, as the spell is.
const SPELL: &str = "lunatic.lent_spell.";

/// Whose passives can be lent (the last five are races), and what they are.
pub const PASSIVES: &[(&str, &str, &str)] = &[
    (REIMU, "Reimu", "yin-yang orbs that gather the blows she takes, with an awake heart"),
    (MARISA, "Marisa", "bombs fire her danmaku, and the Comet Spark with an awake heart"),
    ("inaba_tewi", "Tewi", "Jump Boost, Luck and an extra heart"),
    ("reisen_udongein_inaba", "Reisen", "jumps a little higher; danmaku hits harder and stuns"),
    ("houraisan_kaguya", "Kaguya", "heals by herself, fast"),
    ("fujiwara_no_mokou", "Mokou", "heals by herself; melee hits burn"),
    ("inubashiri_momiji", "Momiji", "swords do 2 more damage"),
    ("yorigami_shion", "Shion", "stronger the poorer; misfortune danmaku; Unbreaking +1"),
    ("yorigami_joon", "Jo'on", "wealth, and Fortune +1"),
    ("yakumo_yukari", "Yukari", "can throw Gap Pearls"),
    ("junko", "Junko", "purity, and danmaku charged further"),
    ("hong_meiling", "Meiling", "fists as hard as an iron sword"),
    ("konpaku_youmu", "Youmu", "shrugs off the first hits; her sword arts"),
    ("kochiya_sanae", "Sanae", "smashes with a Miko Stick, as a mace"),
    ("kudamaki_tsukasa", "Tsukasa", "lucky hits; can throw her draught"),
    ("tatara_kogasa", "Kogasa", "surprise attacks; what she crafts lasts longer"),
    ("chen", "Chen", "surprise attacks do 10% more"),
    ("ibaraki_kasen", "Kasen", "her drinks and their strength"),
    ("miyako_yoshika", "Yoshika", "undead, and refuses to die once"),
    ("wriggle_nightbug", "Wriggle", "bugs that guard and sting"),
    (crate::perks::MURASA, "Murasa", "holds her breath four times as long"),
    ("rumia", "Rumia", "raw meat feeds her well"),
    ("kazami_yuuka", "Yuuka", "melee strength and knockback"),
    ("moriya_suwako", "Suwako", "15% less fall damage"),
    ("koakuma", "Koakuma", "glides on her wings"),
    ("yagokoro_eirin", "Eirin", "can draw her longbow"),
    ("fairy", "Fairies", "fairy flight"),
    ("oni", "Oni", "drinks from an oni's gourd"),
    ("tengu", "Tengu", "boosts with a tengu fan"),
    ("crow_tengu", "Crow tengu", "glides"),
    ("devil", "Devils", "glides"),
];

/// `/lunatic cost off`: nothing costs the player anything. Touhou Items, Gensokyo Flight and Alice
/// Dolls read both tags too.
const FREE: &str = "lunatic.no_cost";
/// `/lunatic recharge off`: nothing has to recharge.
const RESTED: &str = "lunatic.no_recharge";

enum Ask {
    All(bool),
    Lend(String, bool),
    /// None of anyone's passives.
    None,
}

/// What each player is lent now: the ends of their tags of each kind.
#[derive(Default)]
struct Lent {
    all: bool,
    free: bool,
    rested: bool,
    passives: HashSet<String>,
    off: HashSet<String>,
    spells: HashSet<String>,
}

static NOW: LazyLock<Mutex<HashMap<u128, Lent>>> = LazyLock::new(Default::default);
static ASKED: LazyLock<Mutex<Vec<(u128, Ask)>>> = LazyLock::new(Default::default);
/// Whom each player was last.
static WAS: LazyLock<Mutex<HashMap<u128, String>>> = LazyLock::new(Default::default);

fn short(id: &str) -> &str {
    id.strip_prefix("lunatic:").unwrap_or(id)
}

fn read(player: u128, f: impl FnOnce(&Lent) -> bool) -> bool {
    NOW.lock().is_ok_and(|n| n.get(&player).is_some_and(f))
}

fn change(player: u128, ask: Ask, f: impl FnOnce(&mut Lent)) {
    if let Ok(mut n) = NOW.lock() {
        f(n.entry(player).or_default());
    }
    if let Ok(mut a) = ASKED.lock() {
        a.push((player, ask));
    }
}

/// Whether `player` has every character's abilities now.
pub fn is(player: u128) -> bool {
    read(player, |l| l.all)
}

/// Whether `player` is lent the passives of `who`, a character's id or a race, by name.
pub fn borrows(player: u128, who: &str) -> bool {
    read(player, |l| l.passives.contains(short(who)))
}

/// Whether `player` has the passives of `who` without being them.
pub fn has(player: u128, who: &str) -> bool {
    is(player) || borrows(player, who)
}

/// Whether `player` may cast `spell`, whoever they are.
pub fn lent(player: u128, spell: &str) -> bool {
    read(player, |l| l.all || l.spells.contains(short(spell)))
}

/// Whether nothing costs `player` anything.
pub fn free(player: u128) -> bool {
    read(player, |l| l.free)
}

/// Whether nothing `player` does has to recharge.
pub fn rested(player: u128) -> bool {
    read(player, |l| l.rested)
}

/// `/lunatic cost on|off [all]` and `/lunatic recharge on|off [all]`, for `player` or everyone
/// online: what to tell them.
pub fn switch(player: u128, recharge: bool, asked: &str) -> Result<String, String> {
    let what = if recharge { "recharge" } else { "cost" };
    let words = asked.split_whitespace().map(str::to_lowercase).collect::<Vec<_>>();
    let (word, everyone) = match words.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [w] => (w, false),
        [w, "all"] => (w, true),
        _ => ("", false),
    };
    let off = match word {
        "off" => true,
        "on" => false,
        _ => return Err(format!("Usage: /lunatic {what} <on|off> [all]")),
    };
    let who: Vec<u128> = if everyone { NOW.lock().map(|n| n.keys().copied().collect()).unwrap_or_default() } else { vec![player] };
    for p in &who {
        let tag = if recharge { RESTED } else { FREE };
        change(*p, Ask::Lend(tag.to_owned(), off), |l| if recharge { l.rested = off } else { l.free = off });
    }
    let whose = if everyone { format!(" for everyone online ({})", who.len()) } else { String::new() };
    Ok(match (recharge, off) {
        (true, true) => format!("Recharges off{whose}: abilities and spells are ready at once"),
        (true, false) => format!("Recharges on{whose}"),
        (false, true) => format!("Costs off{whose}: no experience, VEXP, PE, FE or food"),
        (false, false) => format!("Costs on{whose}"),
    })
}

/// The command: `player` turns everything on or off. Takes effect at once, and on their tag next tick.
pub fn ask(player: u128, on: bool) {
    change(player, Ask::All(on), |l| l.all = on);
}

/// `/lunatic spell`: `spell` is in `player`'s book now.
/// So many spells in one book, and it was given them all.
pub const NEARLY_ALL: usize = 38;

pub fn lend_spell(player: u128, spell: &str) {
    let id = short(spell).to_owned();
    change(player, Ask::Lend(format!("{SPELL}{id}"), true), |l| {
        l.spells.insert(id);
    });
}

/// Whether `player` has the passives of `id` without borrowing them.
fn yours(player: u128, id: &str) -> bool {
    is(player) || crate::characters::of(player).is_some_and(|c| short(&c) == id)
}

/// `/lunatic passive`: on or off for the one asked, or `off` or `list`. What to tell them.
pub fn passive(player: u128, asked: &str) -> Result<String, String> {
    let asked = asked.trim().to_lowercase();
    let list = || PASSIVES.iter().map(|(id, name, what)| format!("{id} ({name}: {what})")).collect::<Vec<_>>().join("\n");
    match asked.as_str() {
        "list" => return Ok(format!("Passives:\n{}", list())),
        "off" => {
            change(player, Ask::None, |l| l.passives.clear());
            let own: String = OWN_OFF
                .iter()
                .filter(|(id, ..)| yours(player, id) && !read(player, |l| l.off.contains(*id)))
                .map(|(_, what, word)| format!(". {what} are your own: /lunatic passive {word} turns them off"))
                .collect();
            return Ok(format!("You have only your own passives{own}"));
        }
        _ => {}
    }
    let found = PASSIVES.iter().find(|(id, name, _)| *id == short(&asked) || name.to_lowercase() == asked);
    let Some((id, name, what)) = found else {
        let known: Vec<&str> = PASSIVES.iter().map(|p| p.1).collect();
        return Err(format!("No passive \"{asked}\". Passives: {}. Also: list, off", known.join(", ")));
    };
    if yours(player, id) {
        // Some can be sent away by whose they are too.
        if !OWN_OFF.iter().any(|o| o.0 == *id) {
            let why = if is(player) { "/lunatic all is on, and has everyone's passives" } else { "They are your own character's" };
            return Err(format!("{name}'s passives stay on. {why}"));
        }
        let off = !read(player, |l| l.off.contains(*id));
        change(player, Ask::Lend(format!("{PASSIVE_OFF}{id}"), off), |l| {
            if off {
                l.off.insert((*id).to_owned());
            } else {
                l.off.remove(*id);
            }
        });
        return Ok(format!("{name}'s passives {}: {what}", if off { "off" } else { "on" }));
    }
    let on = !borrows(player, id);
    change(player, Ask::Lend(format!("{PASSIVE}{id}"), on), |l| {
        if on {
            l.passives.insert((*id).to_owned());
        } else {
            l.passives.remove(*id);
        }
    });
    if on && read(player, |l| l.off.contains(*id)) {
        change(player, Ask::Lend(format!("{PASSIVE_OFF}{id}"), false), |l| {
            l.off.remove(*id);
        });
    }
    Ok(format!("{name}'s passives {}: {what}", if on { "on" } else { "off" }))
}

fn toggled(player: u128, id: &str) -> bool {
    let _ = passive(player, id);
    read(player, |l| !l.off.contains(id)) && (yours(player, id) || borrows(player, id))
}

/// Reimu's orbs, off or on again: what to tell her.
pub fn orbs(player: u128) -> &'static str {
    if toggled(player, REIMU) { "Orbs on: they circle you while your heart is awake" } else { "Orbs off: they go away" }
}

/// Wriggle's bugs, off or on again: what to tell her.
pub fn bugs(player: u128) -> &'static str {
    if toggled(player, WRIGGLE) { "Bugs on: they come to you again" } else { "Bugs off: they go home" }
}

/// Each tick: asked changes onto the tags, and what each is lent read back from them.
pub(crate) fn tick(host: &mut dyn ServerHost, players: &[PlayerRef]) {
    let asked: Vec<(u128, Ask)> = ASKED.lock().map(|mut a| std::mem::take(&mut *a)).unwrap_or_default();
    for (uuid, ask) in asked {
        let Some(p) = players.iter().find(|p| p.uuid() == uuid) else { continue };
        let tags = p.entity().tags(host).unwrap_or_default();
        let (tag, on) = match ask {
            Ask::All(on) => (TAG.to_owned(), on),
            Ask::Lend(tag, on) => (tag, on),
            Ask::None => {
                for t in tags.iter().filter(|t| t.starts_with(PASSIVE)) {
                    let _ = p.entity().remove_tag(host, t);
                }
                continue;
            }
        };
        let tagged = tags.contains(&tag);
        if on && !tagged {
            let _ = p.entity().add_tag(host, &tag);
        } else if !on && tagged {
            let _ = p.entity().remove_tag(host, &tag);
        }
    }
    let mut now = HashMap::new();
    for p in players {
        let mut tags = p.entity().tags(host).unwrap_or_default();
        if let Some(character) = crate::characters::of(p.uuid()) {
            let was = WAS.lock().ok().and_then(|mut w| w.insert(p.uuid(), character.clone()));
            if was.is_some_and(|w| w != character) {
                for t in tags.iter().filter(|t| t.starts_with(SPELL)) {
                    let _ = p.entity().remove_tag(host, t);
                }
                tags.retain(|t| !t.starts_with(SPELL));
            }
        }
        now.insert(p.uuid(), of(&tags));
    }
    if let Ok(mut n) = NOW.lock() {
        *n = now;
    }
}

fn of(tags: &[String]) -> Lent {
    let ends = |kind: &str| tags.iter().filter_map(|t| t.strip_prefix(kind)).map(str::to_owned).collect();
    let has = |tag: &str| tags.iter().any(|t| t == tag);
    Lent { all: has(TAG), free: has(FREE), rested: has(RESTED), passives: ends(PASSIVE), off: ends(PASSIVE_OFF), spells: ends(SPELL) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_passive_is_lent_alone() {
        let me = 0xA11;
        assert!(passive(me, " Reisen ").unwrap().contains("on"));
        assert!(has(me, "lunatic:reisen_udongein_inaba") && !has(me, "lunatic:inaba_tewi") && !is(me));
        assert!(passive(me, "oni").is_ok() && borrows(me, "oni"));
        assert!(passive(me, "reisen_udongein_inaba").unwrap().contains("off"));
        assert!(!has(me, "lunatic:reisen_udongein_inaba") && borrows(me, "oni"));
        assert!(passive(me, "off").is_ok() && !borrows(me, "oni"));
        assert!(passive(me, "nobody").is_err());
    }

    #[test]
    fn wriggles_own_bugs_turn_off_and_on() {
        let me = 0xA14;
        ask(me, true);
        assert!(passive(me, "wriggle").unwrap().contains("off"));
        assert!(read(me, |l| l.off.contains(WRIGGLE)));
        assert!(passive(me, "wriggle").unwrap().contains("on:"));
        assert!(!read(me, |l| l.off.contains(WRIGGLE)));
        assert!(passive(me, "chen").is_err());
        assert!(orbs(me).contains("off") && read(me, |l| l.off.contains(REIMU)) && orbs(me).contains("on:"));
        assert!(bugs(me).contains("off") && read(me, |l| l.off.contains(WRIGGLE)));
        assert!(bugs(me).contains("on:") && !read(me, |l| l.off.contains(WRIGGLE)));
        // One only lent the spell calls them and sends them home as well.
        assert!(bugs(0xA15).contains("on:") && borrows(0xA15, WRIGGLE));
        assert!(bugs(0xA15).contains("off") && !borrows(0xA15, WRIGGLE));
    }

    #[test]
    fn costs_and_recharges_turn_off_apart() {
        let me = 0xA13;
        assert!(switch(me, true, "off").is_ok() && rested(me) && !free(me));
        assert!(switch(me, false, " OFF ").is_ok() && free(me));
        assert!(switch(me, true, "on").is_ok() && !rested(me) && free(me));
        assert!(switch(me, false, "").is_err() && switch(me, false, "off now please").is_err() && free(me));
        let l = of(&["lunatic.no_recharge".into()]);
        assert!(l.rested && !l.free && !l.all);
    }

    #[test]
    fn a_lent_spell_is_no_passive() {
        let me = 0xA12;
        lend_spell(me, "lunatic:freezing_danmaku");
        assert!(lent(me, "lunatic:freezing_danmaku") && !lent(me, "lunatic:jiang_shi_danmaku"));
        assert!(!has(me, "lunatic:cirno"));
        let l = of(&["lunatic.passive.chen".into(), "lunatic.lent_spell.rain".into(), "other".into()]);
        assert!(!l.all && l.passives.contains("chen") && l.spells.contains("rain"));
    }

    #[test]
    fn every_passive_is_someones() {
        let characters = include_str!("../assets/lunatic/horizon/characters.json");
        for (i, (id, ..)) in PASSIVES.iter().enumerate() {
            let known = if i < PASSIVES.len() - 5 { format!("\"lunatic:{id}\"") } else { (*id).to_owned() };
            assert!(characters.contains(&known), "{id}");
        }
    }
}
