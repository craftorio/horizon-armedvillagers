//! The numbers of a guard in a fight, as pure rules: the damage of its blow.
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

/// The health a guard keeps when its max health changes: the same share of it.
pub fn kept_health(health: f32, old_max: f32, new_max: f32) -> f32 {
    if old_max <= 0.0 {
        return new_max;
    }
    (health / old_max * new_max).clamp(0.0, new_max)
}

#[cfg(test)]
mod tests;
