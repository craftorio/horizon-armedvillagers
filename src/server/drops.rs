//! A dead guard may drop bread (`rules::drops`).

use mod_api::{ItemDrop, ItemStack, LivingDropsEvent, ServerHost, Tag};

use crate::config;
use crate::rules::{self, drops};

/// The level of Looting on the weapon of the player who dealt the killing blow; 0 without one.
fn looting(host: &dyn ServerHost, causing: i32) -> u32 {
    let Some(id) = u32::try_from(causing).ok().filter(|id| *id != 0) else {
        return 0;
    };
    let Some(player) = host
        .players()
        .server_players()
        .into_iter()
        .find(|p| p.entity().id() == id)
    else {
        return 0;
    };
    let Some(weapon) = host.living(player.entity()).and_then(|l| l.weapon_item(host)) else {
        return 0;
    };
    let Some(comps) = weapon.components() else { return 0 };
    let Some(Tag::Compound(e)) = comps.as_nbt().get(&"minecraft:enchantments".into()).cloned() else {
        return 0;
    };
    let levels = match e.get(&"levels".into()) {
        Some(Tag::Compound(l)) => l.clone(),
        _ => e,
    };
    match levels.get(&"minecraft:looting".into()) {
        Some(Tag::Int(n)) => u32::try_from(*n).unwrap_or(0),
        _ => 0,
    }
}

/// `living_drops`: bread for a dead guard.
pub fn run(host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    if event.kind != "minecraft:villager" {
        return;
    }
    let Some(e) = host.entity(event.entity) else { return };
    if !e.tags(&*host).unwrap_or_default().iter().any(|t| t == rules::GUARD_TAG) {
        return;
    }
    let cfg = config::settings();
    let loot = looting(&*host, event.source.causing);
    let Some(level) = e.level(&*host) else { return };
    let rolls = level.with_random(host, |r| {
        use mod_api::RandomSource;
        (
            f64::from(r.next_float()),
            r.next_int_bound(cfg.bread_max.max(1) as i32).unwrap_or(0) as u32,
            r.next_int_bound(loot as i32 + 1).unwrap_or(0) as u32,
        )
    });
    let Some((roll, count, extra)) = rolls else { return };
    let n = drops::bread(cfg.bread_chance, cfg.bread_max, roll, count, loot, extra);
    let Some(items) = super::ITEMS.get() else { return };
    if n > 0 {
        let at = e.position(&*host).unwrap_or([0.0; 3]);
        let Some(stack) = ItemStack::new(items.bread, n) else {
            return;
        };
        event
            .drops
            .push(ItemDrop::new(stack, [at[0], at[1] + 0.5, at[2]], [0.0, 0.2, 0.0], 10));
    }
}
