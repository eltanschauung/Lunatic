//! Daiyousei's Fairy Mist: mist gathers where she calls it and stays there for a while. While she is in it she is quicker, her fairy
//! boost is stronger and can be used twice in the air, and with an awake heart she can fly in it
//! wherever it is: for no PE in Gensokyo, at the usual cost elsewhere (Gensokyo Flight sees [`FLY_TAG`]).

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, OnceLock};

use mod_api::{ActiveEffect, ParticleKey, ParticleOptions, PlayerRef, Registrar, ServerHost};

pub const DAIYOUSEI: &str = "lunatic:daiyousei";
/// On her while the mist lasts: her fairy boost reads it, on the server and on her own client.
pub const IN_MIST: &str = "lunatic:in_mist";
pub const FLY_TAG: &str = "gensokyo_flight.mist";
pub const TICKS: u64 = 45 * 20;
pub const REST: u64 = 45 * 20;
/// How far it reaches in blocks, up and down too.
pub const REACH: f64 = 18.4;
/// How long what it gives her holds, given again every half second.
const HOLD: i32 = 20;
/// Puffs around its edge.
const EDGE: usize = 12;
/// Big clouds each half second: around its edge at her height, over the whole of its outside, and low
/// down inside. Each hangs there for 4 to 6 seconds.
const BIG_EDGE: usize = 14;
const BIG_ROUND: usize = 8;
const BIG_LOW: i32 = 4;
/// No more of them this long before it lifts, so that they are gone with it.
const CLEARS: u64 = 5 * 20;
/// Slow Falling as it lifts, so that it doesn't drop her out of the sky.
const LANDING: i32 = 5 * 20;

static MIST: LazyLock<Mutex<HashMap<u128, Mist>>> = LazyLock::new(Default::default);
static CLOUD: OnceLock<ParticleKey> = OnceLock::new();
static BIG_CLOUD: OnceLock<ParticleKey> = OnceLock::new();

pub fn register(registrar: &mut dyn Registrar) {
    let _ = CLOUD.set(registrar.particle_key("minecraft:cloud"));
    let _ = BIG_CLOUD.set(registrar.particle_key("minecraft:campfire_cosy_smoke"));
}

fn give(host: &mut dyn ServerHost, p: PlayerRef, id: &str, ticks: i32, level: i32, icon: bool) {
    if let (Some(living), Some(key)) = (host.living(p.entity()), host.effect_key(id)) {
        living.add_effect(host, &ActiveEffect::new(key, ticks, level, false, false, icon));
    }
}

/// Where on a ball of 1 across its middle the `i`th cloud goes, each time somewhere new.
fn around(i: u64) -> [f64; 3] {
    let y = 1.0 - 2.0 * ((i as f64 * 0.754_877_666_2) % 1.0);
    let (r, a) = ((1.0 - y * y).max(0.0).sqrt(), i as f64 * 2.399_963_229_7);
    [r * a.cos(), y, r * a.sin()]
}

/// Where one was called, and until when.
#[derive(Clone, Debug)]
struct Mist {
    dimension: String,
    at: [f64; 3],
    until: u64,
    awake: bool,
    inside: bool,
}

impl Mist {
    fn holds(&self, dimension: &str, at: [f64; 3]) -> bool {
        self.dimension == dimension && (0..3).map(|i| (self.at[i] - at[i]).powi(2)).sum::<f64>() <= REACH * REACH
    }

    /// How far out its edge is at height `y`.
    fn edge(&self, y: f64) -> f64 {
        (REACH * REACH - (y - self.at[1]).powi(2)).max(0.0).sqrt()
    }
}

pub fn start(host: &mut dyn ServerHost, p: PlayerRef, awake: bool, tick: u64) -> bool {
    let e = p.entity();
    let (Some(dimension), Some(at)) = (e.level(host).map(|l| l.dimension_id().to_owned()), e.position(host)) else { return false };
    MIST.lock().is_ok_and(|mut m| {
        m.insert(p.uuid(), Mist { dimension, at, until: tick + TICKS, awake, inside: false });
        true
    })
}

fn leave(host: &mut dyn ServerHost, p: PlayerRef) {
    let entity = p.entity();
    let _ = entity.remove_tag(host, FLY_TAG);
    if entity.on_ground(host) == Some(false) {
        give(host, p, "minecraft:slow_falling", LANDING, 0, true);
    }
}

pub fn tick(host: &mut dyn ServerHost, players: &[(PlayerRef, Option<String>)], tick: u64) {
    let mists = MIST.lock().map(|m| m.clone()).unwrap_or_default();
    for (p, _) in players {
        let entity = p.entity();
        let Some(mist) = mists.get(&p.uuid()) else {
            // Left behind when she logged out in it.
            if tick % 20 == 0 && entity.tags(host).unwrap_or_default().iter().any(|t| t == FLY_TAG) {
                let _ = entity.remove_tag(host, FLY_TAG);
            }
            continue;
        };
        let alive = host.living(entity).and_then(|l| l.health(host)).is_some_and(|h| h > 0.0);
        if tick >= mist.until || !alive {
            if let Ok(mut m) = MIST.lock() {
                m.remove(&p.uuid());
            }
            if mist.inside {
                leave(host, *p);
            }
            continue;
        }
        let (Some(level), Some(at)) = (entity.level(host), entity.position(host)) else { continue };
        let inside = mist.holds(level.dimension_id(), at);
        if inside != mist.inside {
            if let Ok(mut m) = MIST.lock()
                && let Some(m) = m.get_mut(&p.uuid())
            {
                m.inside = inside;
            }
            if !inside {
                leave(host, *p);
            } else if mist.awake {
                let _ = entity.add_tag(host, FLY_TAG);
            }
        }
        if inside && (!mist.inside || tick % 10 == 0) {
            give(host, *p, IN_MIST, HOLD, 0, true);
            give(host, *p, "minecraft:speed", HOLD, 1, true);
        }
        if tick % 4 == 0
            && let (Some(level), Some(&key)) = (host.level(&mist.dimension), CLOUD.get())
        {
            let puff = ParticleOptions::simple(key);
            let c = mist.at;
            level.send_particles(host, &puff, None, [c[0], c[1] + 0.5, c[2]], [REACH * 0.4, 1.0, REACH * 0.4], 0.01, 12);
            // Its edge, at her own height, so that she sees how far she can go.
            let y = if inside { at[1] } else { c[1] };
            let r = mist.edge(y);
            for i in 0..EDGE {
                let a = std::f64::consts::TAU * (i as f64 + (tick / 4 % 5) as f64 / 5.0) / EDGE as f64;
                level.send_particles(host, &puff, None, [c[0] + r * a.cos(), y + 0.5, c[2] + r * a.sin()], [0.3, 0.3, 0.3], 0.0, 1);
            }
        }
        if tick % 10 == 0
            && tick + CLEARS < mist.until
            && let (Some(level), Some(&key)) = (host.level(&mist.dimension), BIG_CLOUD.get())
        {
            let big = ParticleOptions::simple(key);
            let c = mist.at;
            level.send_particles(host, &big, None, [c[0], c[1] + 0.3, c[2]], [REACH * 0.4, 0.2, REACH * 0.4], 0.0, BIG_LOW);
            let y = if inside { at[1] } else { c[1] };
            let r = mist.edge(y);
            for i in 0..BIG_EDGE {
                let a = std::f64::consts::TAU * (i as f64 + (tick / 10 % 7) as f64 / 7.0) / BIG_EDGE as f64;
                level.send_particles(host, &big, None, [c[0] + r * a.cos(), y + 1.0, c[2] + r * a.sin()], [0.3, 0.6, 0.3], 0.0, 1);
            }
            for i in 0..BIG_ROUND as u64 {
                let o = around(tick / 10 * BIG_ROUND as u64 + i);
                level.send_particles(host, &big, None, [0, 1, 2].map(|k| c[k] + REACH * o[k]), [0.3, 0.3, 0.3], 0.0, 1);
            }
        }
    }
    if tick % 200 == 0
        && let Ok(mut m) = MIST.lock()
    {
        m.retain(|_, mist| tick < mist.until + 40);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_stays_where_it_was_called() {
        let m = Mist { dimension: "minecraft:overworld".into(), at: [10.0, 64.0, 0.0], until: 5, awake: true, inside: true };
        assert!(m.holds("minecraft:overworld", [10.0, 64.0 + REACH - 0.1, 0.0]));
        assert!(!m.holds("minecraft:overworld", [10.0 + REACH + 0.1, 64.0, 0.0]));
        assert!(!m.holds("minecraft:the_nether", m.at));
        assert!((m.edge(64.0) - REACH).abs() < 1e-9);
        assert_eq!(m.edge(64.0 + REACH * 2.0), 0.0);
    }

    #[test]
    fn the_big_clouds_sit_on_its_outside() {
        for i in [0, 1, 7, 123_456_789] {
            assert!((around(i).iter().map(|v| v * v).sum::<f64>() - 1.0).abs() < 1e-9);
        }
        assert!((BIG_EDGE + BIG_ROUND + BIG_LOW as usize) * 13 < 400, "too many clouds at once");
    }

    #[test]
    fn what_it_gives_lasts_until_it_is_given_again() {
        assert!(HOLD > 10 && HOLD <= 20);
    }
}
