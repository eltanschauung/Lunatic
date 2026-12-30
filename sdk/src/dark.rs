//! Rumia's Ambient Darkness: as the old mod's Rumia went about in a ball of it, but far wider. It
//! stays where she called it, and hides her only while she is in it. She sees through it from
//! inside, her screen only tinted. Everyone else in it is blinded,
//! and mobs see no player who is in it, nor any player while they are in it themselves. From outside
//! it is a black ball.
//!
//! The server keeps who is dark and tells the players of that level; the client draws.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, LazyLock, Mutex};

use mod_api::{
    ClientHost, DrawContext, IPayloadContext, IPayloadHandler, PayloadBytes, PayloadHandleError, PayloadId, PlayerRef, ServerHost,
    WorldDepth, WorldDrawContext, WorldQuad, WorldRenderView,
};

pub const RUMIA: &str = "lunatic:rumia";
pub const CHANNEL: &str = "lunatic:darkness";
pub const MOST_BYTES: usize = 64 * BYTES;

/// How far it reaches in blocks (an awake heart: farther), how long it lasts, and the wait after.
pub const REACH: f64 = 16.0;
pub const AWAKE_REACH: f64 = 20.0;
pub const TICKS: u64 = 30 * 20;
pub const REST: u64 = 60 * 20;
const BLIND_TICKS: i32 = 60;
/// What it doesn't hide players from: the bosses, and the Warden, who never saw.
const UNBLINDED: [&str; 3] = ["minecraft:ender_dragon", "minecraft:wither", "minecraft:warden"];

#[derive(Clone, Debug)]
struct Dark {
    entity: u32,
    dimension: String,
    at: [f64; 3],
    reach: f64,
    until: u64,
}

static DARK: LazyLock<Mutex<HashMap<u128, Dark>>> = LazyLock::new(Default::default);
/// Players in a darkness, and mobs in one, by entity id.
static HIDDEN: LazyLock<Mutex<HashSet<u32>>> = LazyLock::new(Default::default);
static BLINDED: LazyLock<Mutex<HashSet<u32>>> = LazyLock::new(Default::default);
/// Who was last told there is some darkness in their level.
static TOLD: LazyLock<Mutex<HashSet<u128>>> = LazyLock::new(Default::default);

fn within(centre: [f64; 3], at: [f64; 3], reach: f64) -> bool {
    (0..3).map(|i| (centre[i] - at[i]).powi(2)).sum::<f64>() <= reach * reach
}

/// Whether `player` is dark now.
pub fn on(player: u128) -> bool {
    DARK.lock().is_ok_and(|d| d.contains_key(&player))
}

pub fn start(host: &dyn ServerHost, p: PlayerRef, awake: bool, tick: u64) -> bool {
    let e = p.entity();
    let (Some(level), Some(at)) = (e.level(host), e.position(host)) else { return false };
    let dark = Dark {
        entity: e.id(),
        dimension: level.dimension_id().to_owned(),
        at,
        reach: if awake { AWAKE_REACH } else { REACH },
        until: tick + TICKS,
    };
    DARK.lock().is_ok_and(|mut d| d.insert(p.uuid(), dark).is_none())
}

pub fn stop(player: u128) {
    if let Ok(mut d) = DARK.lock() {
        d.remove(&player);
    }
}

/// From the targeting hooks: a player with entity id `player`, looked for by mob `mob` of `kind`,
/// isn't seen.
pub fn unseen(player: u32, mob: Option<u32>, kind: Option<&str>) -> bool {
    if kind.is_some_and(|k| UNBLINDED.contains(&k)) {
        return false;
    }
    HIDDEN.lock().is_ok_and(|h| h.contains(&player)) || mob.is_some_and(|m| BLINDED.lock().is_ok_and(|b| b.contains(&m)))
}

fn blind(host: &mut dyn ServerHost, e: mod_api::EntityRef) {
    if let (Some(living), Some(key)) = (host.living(e), host.effect_key("minecraft:blindness")) {
        living.add_effect(host, &mod_api::ActiveEffect::new(key, BLIND_TICKS, 0, true, false, true));
    }
}

/// Each server tick.
pub fn tick(host: &mut dyn ServerHost, players: &[(PlayerRef, Option<String>)], tick: u64) {
    let mut all = DARK.lock().map(|d| d.clone()).unwrap_or_default();
    if all.is_empty() && TOLD.lock().is_ok_and(|t| t.is_empty()) {
        return;
    }
    let mut at = Vec::new();
    for (p, _) in players {
        let e = p.entity();
        let (Some(level), Some(pos)) = (e.level(host), e.position(host)) else { continue };
        at.push((*p, e.id(), level.dimension_id().to_owned(), pos));
    }
    all.retain(|player, d| {
        let Some((p, id, ..)) = at.iter().find(|(p, ..)| p.uuid() == *player) else { return false };
        let alive = host.living(p.entity()).and_then(|l| l.health(host)).is_some_and(|h| h > 0.0) && p.is_spectator(host) != Some(true);
        d.entity = *id;
        alive && tick < d.until
    });
    // Who was dark but isn't now, though they never stopped it themselves; and nobody new.
    if let Ok(mut d) = DARK.lock() {
        d.retain(|player, _| all.contains_key(player));
    }
    let covered = |dimension: &str, pos: [f64; 3]| all.values().any(|d| d.dimension == dimension && within(d.at, pos, d.reach));
    if let Ok(mut h) = HIDDEN.lock() {
        *h = at.iter().filter(|(_, _, dim, pos)| covered(dim, *pos)).map(|(_, id, ..)| *id).collect();
    }
    if tick % 10 == 0 {
        let of: HashMap<u32, u128> = at.iter().map(|(p, id, ..)| (*id, p.uuid())).collect();
        let mut blinded = HashSet::new();
        for d in all.values() {
            let Some(level) = host.level(&d.dimension) else { continue };
            let r = d.reach;
            let near = level.entities_in(host, d.at.map(|v| v - r), d.at.map(|v| v + r)).unwrap_or_default();
            for e in near {
                if host.living(e).is_none() || !e.position(host).is_some_and(|p| within(d.at, p, r)) {
                    continue;
                }
                if let Some(player) = of.get(&e.id()) {
                    // Those who are dark themselves see through it.
                    if !all.contains_key(player) {
                        blind(host, e);
                    }
                    continue;
                }
                let kind = e.kind(host).map(|k| k.id(host)).unwrap_or_default();
                if kind == "minecraft:armor_stand" || UNBLINDED.contains(&kind.as_str()) {
                    continue;
                }
                blinded.insert(e.id());
                blind(host, e);
            }
        }
        // Whoever goes for a player it can't see now loses them.
        for id in &blinded {
            let Some(mob) = host.entity(*id).and_then(|e| host.mob(e)) else { continue };
            if mob.target(host).is_some_and(|t| of.contains_key(&t.entity().id())) {
                mob.set_target(host, None);
                mob.set_brain_target(host, None);
            }
        }
        if let Ok(mut b) = BLINDED.lock() {
            *b = blinded;
        }
    }
    let told = TOLD.lock().map(|t| t.clone()).unwrap_or_default();
    let mut now = HashSet::new();
    for (p, _, dimension, _) in &at {
        let here: Vec<&Dark> = all.values().filter(|d| d.dimension == *dimension).take(64).collect();
        if here.is_empty() && !told.contains(&p.uuid()) {
            continue;
        }
        if !here.is_empty() {
            now.insert(p.uuid());
        }
        let _ = p.send_payload(host, &PayloadId(CHANNEL.into()), PayloadBytes(encode(&here)));
    }
    if let Ok(mut t) = TOLD.lock() {
        *t = now;
    }
}

pub fn clear() {
    DARK.lock().ok().map(|mut d| d.clear());
    HIDDEN.lock().ok().map(|mut h| h.clear());
    BLINDED.lock().ok().map(|mut b| b.clear());
    TOLD.lock().ok().map(|mut t| t.clear());
}

// ---- The client's side ----

/// A darkness as the client is told it: whose (entity id), where, and how far.
const BYTES: usize = 32;

fn encode(all: &[&Dark]) -> Vec<u8> {
    let mut out = Vec::with_capacity(all.len() * BYTES);
    for d in all {
        out.extend(d.entity.to_le_bytes());
        for v in d.at {
            out.extend(v.to_le_bytes());
        }
        out.extend((d.reach as f32).to_le_bytes());
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Ball {
    entity: u32,
    was: [f64; 3],
    at: [f64; 3],
    reach: f64,
    /// Client ticks since the server last spoke of it.
    age: u32,
}

fn decode(bytes: &[u8]) -> Vec<Ball> {
    let f = |b: &[u8]| f64::from_le_bytes(b.try_into().unwrap_or_default());
    bytes
        .chunks_exact(BYTES)
        .map(|b| {
            let at = [f(&b[4..12]), f(&b[12..20]), f(&b[20..28])];
            Ball {
                entity: u32::from_le_bytes(b[..4].try_into().unwrap_or_default()),
                was: at,
                at,
                reach: f64::from(f32::from_le_bytes(b[28..].try_into().unwrap_or_default())),
                age: 0,
            }
        })
        .filter(|b| b.at.iter().all(|v| v.is_finite()) && b.reach.is_finite() && b.reach > 0.0 && b.reach <= 64.0)
        .collect()
}

static BALLS: Mutex<Vec<Ball>> = Mutex::new(Vec::new());

fn receive(bytes: &[u8]) {
    let mut new = decode(bytes);
    let Ok(mut balls) = BALLS.lock() else { return };
    for b in &mut new {
        if let Some(old) = balls.iter().find(|o| o.entity == b.entity && within(o.at, b.at, 8.0)) {
            b.was = old.at;
        }
    }
    *balls = new;
}

pub struct Told;

impl IPayloadHandler for Told {
    fn handle(&self, bytes: PayloadBytes, _: &mut dyn IPayloadContext) -> Result<(), PayloadHandleError> {
        if bytes.0.len() <= MOST_BYTES {
            receive(&bytes.0);
        }
        Ok(())
    }
}

pub fn handler() -> Arc<Told> {
    Arc::new(Told)
}

/// One not heard of for a second is over: she left, or this player did.
pub fn client_tick() {
    if let Ok(mut balls) = BALLS.lock() {
        balls.iter_mut().for_each(|b| b.age += 1);
        balls.retain(|b| b.age <= 20);
    }
}

pub fn client_clear() {
    if let Ok(mut balls) = BALLS.lock() {
        balls.clear();
    }
}

const BLACK: u32 = 0x00_0000;
/// Three shells, so the edge is soft and the middle all but solid.
const SHELLS: [(f64, u32); 3] = [(1.0, 0x90), (0.95, 0xB0), (0.88, 0xE0)];
const AROUND: usize = 24;
const UP: usize = 12;

fn shell(quads: &mut Vec<WorldQuad>, at: [f64; 3], r: f64, alpha: u32) {
    let point = |i: usize, j: usize| {
        let a = std::f64::consts::TAU * i as f64 / AROUND as f64;
        let b = std::f64::consts::PI * (j as f64 / UP as f64 - 0.5);
        [at[0] + r * b.cos() * a.cos(), at[1] + r * b.sin(), at[2] + r * b.cos() * a.sin()]
    };
    for j in 0..UP {
        for i in 0..AROUND {
            quads.push(WorldQuad::new([point(i, j), point(i + 1, j), point(i + 1, j + 1), point(i, j + 1)], alpha << 24 | BLACK, WorldDepth::Tested));
        }
    }
}

/// The balls, for whoever is outside them.
pub fn draw(host: &dyn ClientHost, view: &WorldRenderView, draw: &mut dyn WorldDrawContext) {
    let balls = BALLS.lock().map(|b| b.clone()).unwrap_or_default();
    for b in &balls {
        let t = f64::from(view.partial_tick.clamp(0.0, 1.0));
        let at = [0, 1, 2].map(|i| b.was[i] + (b.at[i] - b.was[i]) * t + if i == 1 { 1.0 } else { 0.0 });
        if within(at, view.camera, b.reach) {
            continue;
        }
        let mut quads = Vec::with_capacity(SHELLS.len() * AROUND * UP);
        for (part, alpha) in SHELLS.iter().rev() {
            shell(&mut quads, at, b.reach * part, *alpha);
        }
        let _ = draw.quads(&quads);
    }
}

/// The colour laid over the screen of player `me` at `at`: a tint for one in her own, near black
/// for anyone else in it, thinning at the edge.
fn over(balls: &[Ball], me: u32, at: [f64; 3]) -> Option<u32> {
    if balls.iter().any(|b| b.entity == me && within(b.at, at, b.reach)) {
        return Some(0x5014_0020);
    }
    let deep = balls
        .iter()
        .map(|b| b.reach - (0..3).map(|i| (b.at[i] - at[i]).powi(2)).sum::<f64>().sqrt())
        .fold(0.0, f64::max);
    (deep > 0.0).then(|| ((f64::from(0xD0) * (deep / 2.0).min(1.0)) as u32) << 24 | BLACK)
}

pub fn draw_over(host: &dyn ClientHost, draw: &mut dyn DrawContext) {
    let Ok(balls) = BALLS.lock() else { return };
    if balls.is_empty() {
        return;
    }
    let Some(me) = host.local_player().map(|p| p.entity()) else { return };
    let Some(at) = me.position(host) else { return };
    if let Some(argb) = over(&balls, me.id(), at) {
        let [w, h] = draw.size();
        draw.fill([0.0, 0.0, w, h], argb);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_darkness_crosses_to_the_client() {
        let d = Dark { entity: 9, dimension: "minecraft:overworld".into(), at: [1.5, -20.0, 3e6], reach: REACH, until: 5 };
        let balls = decode(&encode(&[&d, &d]));
        assert_eq!(balls.len(), 2);
        assert_eq!(balls[0], Ball { entity: 9, was: d.at, at: d.at, reach: 16.0, age: 0 });
        assert!(decode(&[0; 31]).is_empty());
    }

    #[test]
    fn she_is_tinted_others_are_blacked_out() {
        let ball = Ball { entity: 9, was: [0.0; 3], at: [0.0; 3], reach: 16.0, age: 0 };
        let alpha = |me, at| over(&[ball], me, at).map(|c| c >> 24);
        assert_eq!(alpha(9, [0.0; 3]), Some(0x50));
        assert_eq!(alpha(9, [17.0, 0.0, 0.0]), None, "she has left it");
        assert_eq!(alpha(1, [3.0, 0.0, 0.0]), Some(0xD0));
        assert_eq!(alpha(1, [15.0, 0.0, 0.0]), Some(0x68));
        assert_eq!(alpha(1, [17.0, 0.0, 0.0]), None);
    }

    #[test]
    fn mobs_see_no_player_in_it_and_none_from_in_it() {
        HIDDEN.lock().unwrap().insert(501);
        BLINDED.lock().unwrap().insert(601);
        assert!(unseen(501, Some(600), Some("minecraft:zombie")));
        assert!(unseen(502, Some(601), Some("minecraft:zombie")));
        assert!(!unseen(502, Some(600), Some("minecraft:zombie")));
        assert!(!unseen(501, Some(700), Some("minecraft:warden")));
    }
}
