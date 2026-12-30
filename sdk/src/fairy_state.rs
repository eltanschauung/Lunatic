// SPDX-License-Identifier: GPL-3.0-or-later
#[derive(Clone, Debug)]
pub struct Fairy {
    pub enabled: bool,
    pub racial_glider: bool,
    pub racial_glide_armor_blocked: bool,
    pub oni_ending: bool,
    pub used: bool,
    /// In Daiyousei's mist: a stronger boost, twice in the air.
    pub misty: bool,
    /// The second one is used.
    pub again: bool,
    pub previous_jump: bool,
    pub ascending: bool,
    pub slowfall: bool,
    pub parasol: bool,
    pub parasol_sent: Option<bool>,
    pub parasol_revision: u64,
    pub potion_slowfall: bool,
    pub previous_velocity: f64,
    pub size: f32,
    pub sound: Option<&'static str>,
    pub character_health: f32,
    pub kit_checked: Option<(String, i32)>,
}
impl Default for Fairy {
    fn default() -> Self {
        Self {
            enabled: false,
            racial_glider: false,
            racial_glide_armor_blocked: false,
            oni_ending: false,
            used: false,
            misty: false,
            again: false,
            previous_jump: false,
            ascending: false,
            slowfall: false,
            parasol: false,
            parasol_sent: None,
            parasol_revision: 0,
            potion_slowfall: false,
            previous_velocity: 0.0,
            size: 1.0,
            sound: None,
            character_health: 20.0,
            kit_checked: None,
        }
    }
}
#[derive(Clone, Copy)]
pub struct Input {
    pub jump: bool,
    pub grounded: bool,
    pub blocked: bool,
    pub velocity: f64,
}
impl Fairy {
    /// The boost's upward speed, in blocks a tick.
    pub fn lift(&self) -> f64 {
        if self.misty { 18.0 / 20.0 } else { 12.0 / 20.0 }
    }
    pub fn step(&mut self, input: Input) -> bool {
        let pressed = input.jump && !self.previous_jump;
        self.previous_jump = input.jump;
        if pressed && self.parasol {
            if input.grounded { self.used = false; self.again = false; }
            self.parasol = false;
            self.sound = Some("entity.fairy.cancel");
            self.previous_velocity = input.velocity;
            return false;
        }
        if !self.enabled || input.grounded || input.blocked {
            self.used = false;
            self.again = false;
            self.ascending = false;
            self.slowfall = false;
            self.previous_velocity = input.velocity;
            return false;
        }
        let boost = pressed && (!self.used || (self.misty && !self.again));
        if boost {
            self.again = self.used;
            self.used = true;
            self.slowfall = false;
            self.ascending = true;
            self.sound = Some("entity.fairy.jump");
        } else if pressed && self.slowfall {
            self.slowfall = false;
            self.ascending = false;
            self.sound = Some("entity.fairy.cancel");
        } else if self.ascending && input.velocity <= self.previous_velocity {
            self.ascending = false;
            self.slowfall = true;
        }
        self.previous_velocity = input.velocity + if boost { self.lift() } else { 0.0 };
        boost
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mist_gives_a_second_stronger_boost() {
        let air = |jump, velocity| Input { jump, grounded: false, blocked: false, velocity };
        for (misty, lift) in [(false, 0.6), (true, 0.9)] {
            let mut f = Fairy { enabled: true, misty, ..Fairy::default() };
            assert!(f.step(air(true, 0.1)));
            assert_eq!(f.lift(), lift);
            f.step(air(false, 0.0));
            assert!(f.slowfall);
            assert_eq!(f.step(air(true, -0.1)), misty, "the second only in the mist");
            f.step(air(false, -0.2));
            assert!(!f.step(air(true, -0.3)), "never a third");
            f.step(Input { jump: false, grounded: true, blocked: false, velocity: 0.0 });
            assert!(f.step(air(true, 0.1)), "again after landing");
        }
    }
}
