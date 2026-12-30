//! Koakuma's wings: she glides, rides a rocket and moves in the air a tenth faster. (Her heart
//! flight's speed is Gensokyo Flight's.)

use std::collections::HashSet;
use std::sync::{LazyLock, Mutex};

pub const KOAKUMA: &str = "lunatic:koakuma";
pub const FASTER: f64 = 1.1;
/// A walker's push in the air is 0.02, or 0.026 sprinting; more than this is flight's.
const WALKING: f32 = 0.03;

/// Players with such wings, by entity id: told each tick, on the client and the server.
static WINGED: LazyLock<Mutex<HashSet<i32>>> = LazyLock::new(Default::default);

pub fn set(entity: i32, winged: bool) {
    if let Ok(mut w) = WINGED.lock() {
        if winged {
            w.insert(entity);
        } else {
            w.remove(&entity);
        }
    }
}

fn winged(entity: i32) -> bool {
    WINGED.lock().is_ok_and(|w| w.contains(&entity))
}

/// The gravity of a glide. All else in it goes with the speed, so a tenth more gravity is the same
/// glide a tenth faster, as steep as before.
pub fn glide_gravity(entity: i32, gravity: f64) -> f64 {
    if winged(entity) { gravity * FASTER } else { gravity }
}

/// What to add along the look before a rocket's push: that push is `look * 0.85 + velocity / 2`.
pub fn rocket(entity: i32) -> f64 {
    if winged(entity) { 0.85 * (FASTER - 1.0) * 2.0 } else { 0.0 }
}

/// The push of the movement keys in the air.
pub fn walking(entity: u32, speed: f32) -> f32 {
    if speed <= WALKING && winged(entity as i32) { speed * FASTER as f32 } else { speed }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Vanilla's glide straight ahead (x, y), looking `pitch` degrees down.
    fn glide(entity: i32, pitch: f64, rocket_on: bool) -> [f64; 2] {
        let (sin, cos) = pitch.to_radians().sin_cos();
        let mut v = [0.5, 0.0];
        for _ in 0..3000 {
            if rocket_on {
                let more = rocket(entity);
                v = [v[0] + cos * more, v[1] - sin * more];
                v = [v[0] * 0.5 + cos * 0.85, v[1] * 0.5 - sin * 0.85];
            }
            let (h, lift) = (v[0], cos * cos);
            v[1] += glide_gravity(entity, 0.08) * (lift * 0.75 - 1.0);
            if v[1] < 0.0 {
                let up = v[1] * -0.1 * lift;
                v = [v[0] + up, v[1] + up];
            }
            if sin < 0.0 {
                let up = h * -sin * 0.04;
                v = [v[0] - up, v[1] + up * 3.2];
            }
            v[0] += (h - v[0]) * 0.1;
            v = [v[0] * 0.99, v[1] * 0.98];
        }
        v
    }

    #[test]
    fn koakuma_glides_a_tenth_faster_and_no_steeper() {
        set(77, true);
        for pitch in [0.0, 10.0, 40.0] {
            for rocket_on in [false, true] {
                let (hers, others) = (glide(77, pitch, rocket_on), glide(78, pitch, rocket_on));
                for i in 0..2 {
                    assert!((hers[i] - others[i] * 1.1).abs() < 1e-6, "{pitch} {rocket_on} {hers:?} {others:?}");
                }
            }
        }
        assert!((walking(77, 0.02) - 0.022).abs() < 1e-6);
        assert_eq!(walking(77, 0.08), 0.08);
        assert_eq!(walking(78, 0.02), 0.02);
        set(77, false);
        assert_eq!(rocket(77), 0.0);
    }
}
