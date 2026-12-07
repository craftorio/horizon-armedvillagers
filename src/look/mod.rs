//! The guard look (OpenSpec change `guard-look`): on the client a guard is drawn as the original Guard Villagers'
//! guard instead of a villager.
//!
//! Spike S1: the pre hook hides the villager's parts of each guard and draws one cube in its place.

use mod_api::{
    ClientHost, CubeFace, EquipmentRenderPart, EquipmentRenderSlot, Flow, RenderLivingPreEvent,
    RenderWornEquipmentEvent,
};

mod cache;
pub mod mark;

/// The sprite of the guard's base texture (`assets/armed_villagers/textures/entity/guard/guard.png`).
pub const SPRITE: &str = "armed_villagers:entity/guard/guard";
/// The entity type a guard is.
const VILLAGER: &str = "minecraft:villager";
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

/// `render_living_pre`: a guard's villager parts are hidden and the cube is drawn.
pub fn pre(event: &mut RenderLivingPreEvent<'_>) -> Flow {
    let e = event.entity;
    if e.kind != VILLAGER || e.baby {
        return Flow::Continue;
    }
    if cache::guard(e.id).is_none() {
        return Flow::Continue;
    }
    for name in VILLAGER_PARTS {
        let _ = event.hidden.hide_named(name);
    }
    let face = Some(CubeFace::new(SPRITE));
    event
        .draw
        .cube([-5.0, 0.0, -5.0], [5.0, 28.0, 5.0], [face; 6], 0xFF_FFFF);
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
    cache::tick(host);
}
