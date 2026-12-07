//! The guard look (OpenSpec change `guard-look`): on the client a guard is drawn as the original Guard Villagers'
//! guard instead of a villager.
//!
//! The pre hook hides the villager's parts of each guard; a layer on the villager draws our model in their place.

use mod_api::{
    ClientHost, EquipmentRenderPart, EquipmentRenderSlot, Flow, RenderLivingPreEvent, RenderWornEquipmentEvent,
};

mod armour;
mod cache;
mod draw;
pub mod mark;
mod model;
mod pose;
pub mod settings;
mod worn;

pub use draw::register as register_layers;

/// The sprite of the guard's base texture (`assets/armed_villagers/textures/entity/guard/guard.png`).
pub const SPRITE: &str = "armed_villagers:entity/guard/guard";
/// The villager types that have a biome texture (`assets/armed_villagers/textures/entity/guard/<type>.png`).
const VARIANTS: [&str; 7] = ["desert", "jungle", "plains", "savanna", "snow", "swamp", "taiga"];

/// The sprite of the biome texture drawn over the base for villager type `variant`; plains for a type with none
/// (the original's `GuardVariantLayer`).
pub fn variant_sprite(variant: &str) -> String {
    let v = if VARIANTS.contains(&variant) { variant } else { "plains" };
    format!("armed_villagers:entity/guard/{v}")
}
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
    if e.kind != VILLAGER || e.baby || !settings::enabled() {
        return Flow::Continue;
    }
    if !cache::is_guard(e.id) {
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
    if e.kind != VILLAGER || e.baby || !settings::enabled() || !cache::is_guard(e.id) {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_type_has_its_biome_texture_and_others_get_plains() {
        assert_eq!(variant_sprite("snow"), "armed_villagers:entity/guard/snow");
        assert_eq!(variant_sprite("taiga"), "armed_villagers:entity/guard/taiga");
        assert_eq!(variant_sprite("mymod:moon"), "armed_villagers:entity/guard/plains");
        assert_eq!(variant_sprite(""), "armed_villagers:entity/guard/plains");
    }
}
