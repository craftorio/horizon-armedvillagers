//! The numbers of a guard in a fight, as pure rules: the damage of its blow and its shield.
//!
//! A villager has no attack-damage attribute, so a guard's blow is the sword's damage alone. The mod adds its own
//! bonus to each blow (`blow`), in the hit hook.

/// The damage of a guard's blow: what the game made of the sword (`base`), plus the config's bonus. A blow the game
/// made 0 (a cancelled one) stays 0.
pub fn blow(base: f32, attack_bonus: f64) -> f32 {
    if base <= 0.0 {
        return base;
    }
    (f64::from(base) + attack_bonus) as f32
}

/// Ticks after its own swing in which a guard's shield is down (the original Guard Villagers waits 8).
pub const SHIELD_OPEN: i64 = 10;

/// Whether a hit from `from` comes from the front of a victim at `at` that looks along `view`: vanilla's shield test
/// (`LivingEntity.isDamageSourceBlocked`), on the horizontal plane.
pub fn in_front(view: [f64; 3], at: [f64; 3], from: [f64; 3]) -> bool {
    let (dx, dz) = (from[0] - at[0], from[2] - at[2]);
    let len = (dx * dx + dz * dz).sqrt();
    if len < 1e-6 {
        return false;
    }
    view[0] * dx / len + view[2] * dz / len > 0.0
}

/// Whether a guard's shield is up at tick `now`: always, except for [`SHIELD_OPEN`] ticks after its last swing.
pub fn shield_up(now: i64, last_swing: Option<i64>) -> bool {
    last_swing.is_none_or(|t| now - t >= SHIELD_OPEN || now < t)
}

/// The health a guard keeps when its max health changes: the same share of it.
pub fn kept_health(health: f32, old_max: f32, new_max: f32) -> f32 {
    if old_max <= 0.0 {
        return new_max;
    }
    (health / old_max * new_max).clamp(0.0, new_max)
}

#[cfg(test)]
mod tests;
