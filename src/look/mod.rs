//! The guard look (OpenSpec changes `guard-look` and `look-villager-skin`): on the client a guard is drawn as a
//! villager of its village with arms at its sides, in the vanilla villager skin, its type layer and our clothing.
//!
//! The pre hook hides the villager's parts of each guard; a layer on the villager draws our model in their place.

use mod_api::{
    ClientHost, EquipmentRenderPart, EquipmentRenderSlot, Flow, RenderLivingPreEvent, RenderWornEquipmentEvent,
};

mod armour;
#[cfg(test)]
mod art;
mod cache;
mod draw;
pub mod face;
mod kept;
pub mod mark;
mod model;
mod passes;
mod pose;
mod worn;

pub use draw::register as register_layers;

/// The uniform colours we have a clothing texture for.
pub const UNIFORM_NAMES: [&str; 5] = {
    let u = passes::UNIFORMS;
    [u[0].0, u[1].0, u[2].0, u[3].0, u[4].0]
};

/// The entity type a guard is.
pub(crate) const VILLAGER: &str = "minecraft:villager";
/// The villager model's top parts; each takes its children (hat, hat rim, nose, jacket).
pub const VILLAGER_PARTS: [&str; 5] = ["head", "body", "arms", "right_leg", "left_leg"];
/// What the villager wears and holds, drawn by us for a guard.
const WORN: [EquipmentRenderSlot; 6] = [
    EquipmentRenderSlot::Head,
    EquipmentRenderSlot::Chest,
    EquipmentRenderSlot::Legs,
    EquipmentRenderSlot::Feet,
    EquipmentRenderSlot::MainHand,
    EquipmentRenderSlot::OffHand,
];

/// `render_living_pre`: a guard's villager parts are hidden; our layer draws the guard.
pub fn pre(event: &mut RenderLivingPreEvent<'_>) -> Flow {
    let e = event.entity;
    if e.kind != VILLAGER || e.baby || !cache::is_guard(e.id) {
        return Flow::Continue;
    }
    for name in VILLAGER_PARTS {
        let _ = event.hidden.hide_named(name);
    }
    Flow::Continue
}

/// `render_worn_equipment`: a guard's armour and held items are not drawn on the hidden villager.
pub fn worn(event: &mut RenderWornEquipmentEvent<'_>) {
    let e = event.entity;
    if e.kind != VILLAGER || e.baby || !cache::is_guard(e.id) {
        return;
    }
    for slot in WORN {
        event.equipment.hide(slot, EquipmentRenderPart::Base);
    }
}

/// `client_tick_post`: which of the villagers in view are guards.
pub fn client_tick(host: &mut dyn ClientHost) {
    kept::keep(host, &draw::EXTRA, || (model::bake(), armour::bake()));
    cache::tick(host);
}
