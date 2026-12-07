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
mod kept;
pub mod mark;
mod model;
mod pose;
mod worn;

pub use draw::register as register_layers;

/// The villager types that have a biome texture (`assets/armed_villagers/textures/entity/guard/<type>.png`).
const VARIANTS: [&str; 7] = ["desert", "jungle", "plains", "savanna", "snow", "swamp", "taiga"];

/// The guard's texture for villager type `variant`: the original's base with its biome layer merged in (the
/// original's `GuardVariantLayer`); plains for a type with none.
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
    kept::keep(host, &draw::EXTRA, || {
        (model::layer(true, true).bake_root(), armour::bake())
    });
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
