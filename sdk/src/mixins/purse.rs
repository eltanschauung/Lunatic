// SPDX-License-Identifier: GPL-3.0-or-later
// Jo'on's Purse (`mod_lunatic::purse`) in the menus: it fills by what things are worth, where a
// bundle does by how many there are.
use ::mod_lunatic::purse;
use horizon_client::items::ItemStack;

fn is_purse(s: &ItemStack) -> bool {
    &*s.item == purse::PURSE
}

fn inside(p: &ItemStack) -> &[ItemStack] {
    p.data().map_or(&[], |d| &d.bundle_contents)
}

fn views(p: &ItemStack) -> impl Iterator<Item = (&str, bool, u32)> {
    inside(p).iter().map(|s| (&*s.item, s.data().is_none(), s.count))
}

/// A stack's tooltip is about to be drawn: how full it is, if it is a purse.
pub(in crate::game) fn shown(stack: &ItemStack) {
    purse::show(is_purse(stack).then(|| purse::full(views(stack))));
}
