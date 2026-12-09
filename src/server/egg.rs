//! The guard spawn egg used on a block (`rules::egg`): a villager steps out on the clicked face and carries the guard
//! tag, so it gets the usual kit. The engine's own egg use reads the type from the stack's own data only, which a
//! plain `/give` stack lacks, so the mod spawns it.

use mod_api::{
    EquipmentSlot, Flow, Hand, HostSide, InteractionResult, ItemStack, ServerHost, SpawnReason, UseItemOnBlockEvent,
    UsePhase,
};

use crate::rules::{self, egg};

/// `use_item_on_block`: the guard egg spawns a guard, on both sides the use succeeds.
pub fn use_on_block(host: HostSide<'_>, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
    if !matches!(event.phase, UsePhase::ItemAfterBlock) {
        return Flow::Continue;
    }
    let Some(stack) = event.click.stack else {
        return Flow::Continue;
    };
    let ours = match &host {
        HostSide::Server(h) => stack.item().id(&**h) == egg::ITEM,
        HostSide::Client(h) => stack.item().id(&**h) == egg::ITEM,
    };
    if !ours {
        return Flow::Continue;
    }
    if let HostSide::Server(h) = host {
        spawn(h, event, stack.clone());
    }
    event.cancelled = true;
    *event.cancellation_result = InteractionResult::Success;
    Flow::Cancel
}

fn spawn(host: &mut dyn ServerHost, event: &UseItemOnBlockEvent<'_>, mut stack: ItemStack) {
    let click = event.click;
    let Some(player) = host.player(click.player) else {
        return;
    };
    let Some(level) = player.level(&*host) else { return };
    let [x, y, z] = egg::spawn_block(click.pos, click.hit.face);
    let at = [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5];
    let Some(e) = level.spawn_mob(host, "minecraft:villager", at, SpawnReason::SpawnItemUse) else {
        return;
    };
    let _ = e.add_tag(host, rules::GUARD_TAG);
    if player.is_creative(&*host).unwrap_or(false) {
        return;
    }
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    let slot = if matches!(click.hand, Hand::Main) {
        EquipmentSlot::MainHand
    } else {
        EquipmentSlot::OffHand
    };
    let left = stack.count().saturating_sub(1);
    let rest = (left > 0 && stack.set_count(left).is_ok()).then_some(stack);
    let _ = living.set_equipment(host, slot, rest);
}
