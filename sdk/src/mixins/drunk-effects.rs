// SPDX-License-Identifier: GPL-3.0-or-later
use horizon_client::effects::{EffectInstance, PlayerEffects};

// Only redirect the visual readers. Keep the actual effect list, packets,
// save data and HUD untouched. An equally strong vanilla effect wins ties.
pub(super) fn key(effects: &PlayerEffects, name: &'static str) -> &'static str {
    let vanilla = match name {
        "darkness" => "darkness",
        "nausea" => "nausea",
        _ => return name,
    };
    let Some(drunk) = effects.get("lunatic:drunk") else {
        return vanilla;
    };
    let priority = |e: &EffectInstance| {
        (
            e.amplifier,
            if e.duration == -1 {
                i32::MAX
            } else {
                e.duration
            },
        )
    };
    if effects
        .get(vanilla)
        .is_some_and(|e| priority(e) >= priority(drunk))
    {
        vanilla
    } else {
        "lunatic:drunk"
    }
}
