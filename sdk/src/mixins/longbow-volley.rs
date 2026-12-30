// SPDX-License-Identifier: GPL-3.0-or-later
// How many arrows a bow looses and how far they fan: Eirin's Longbow, let go while sneaking, five.
fn longbow_volley(value: (usize, f32)) -> (usize, f32) {
    ::mod_lunatic::longbow::volley(value)
}
