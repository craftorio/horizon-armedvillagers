//! The numbers of a guard in a fight, as pure rules: its level from where its village stands, what a level adds,
//! the damage of its blow and its shield.
//!
//! A villager has no attack-damage attribute, so a guard's blow is the sword's damage alone. The mod adds its own
//! bonus to each blow (`blow`), in the hit hook, and the level grows that blow as Craftorio Ascension grows a
//! hostile mob's.

/// How guards get a level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LevelMode {
    /// From the distance to the world spawn, only when Craftorio Ascension is loaded (its mobs have levels then).
    Auto,
    /// From the distance to the world spawn, always.
    Distance,
    /// Never: every guard is level 0.
    Off,
}

impl LevelMode {
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "auto" => Some(Self::Auto),
            "distance" => Some(Self::Distance),
            "off" => Some(Self::Off),
            _ => None,
        }
    }

    /// Whether levels are on, with Ascension loaded or not.
    pub fn on(self, ascension: bool) -> bool {
        match self {
            Self::Auto => ascension,
            Self::Distance => true,
            Self::Off => false,
        }
    }
}

/// The level rule and what a level adds, from the config.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LevelParams {
    pub mode: LevelMode,
    /// One level for each this many blocks from the world spawn (Ascension's distance factor).
    pub blocks_per_level: f64,
    pub min: u32,
    pub max: u32,
    /// Share of the max health added for each level.
    pub health: f64,
    /// Share of the blow added for each level.
    pub damage: f64,
    /// Armour points added for each level.
    pub armour: f64,
}

impl Default for LevelParams {
    fn default() -> Self {
        Self {
            mode: LevelMode::Auto,
            blocks_per_level: 128.0,
            min: 1,
            max: 60,
            health: 0.04,
            damage: 0.03,
            armour: 0.08,
        }
    }
}

/// The level of a guard at `pos`, with the world spawn at `spawn`: the minimum plus one for each
/// `blocks_per_level` horizontal blocks, kept in the band. 0 when levels are off.
pub fn level(pos: [f64; 3], spawn: [f64; 3], on: bool, p: &LevelParams) -> u32 {
    if !on || p.blocks_per_level <= 0.0 {
        return 0;
    }
    let d = ((pos[0] - spawn[0]).powi(2) + (pos[2] - spawn[2]).powi(2)).sqrt();
    let raw = f64::from(p.min) + (d / p.blocks_per_level).floor();
    (raw.min(f64::from(p.max)) as u32).max(p.min)
}

/// What a level adds to a guard.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LevelBonus {
    /// Added to the max health, as a share of it (`AddMultipliedBase`).
    pub health: f64,
    /// The blow is multiplied by `1 + damage`.
    pub damage: f64,
    /// Armour points added.
    pub armour: f64,
}

pub fn bonus(level: u32, p: &LevelParams) -> LevelBonus {
    let l = f64::from(level);
    LevelBonus {
        health: p.health * l,
        damage: p.damage * l,
        armour: p.armour * l,
    }
}

/// The damage of a guard's blow: what the game made of the sword (`base`), plus the config's bonus, grown by the
/// level. A blow the game made 0 (a cancelled one) stays 0.
pub fn blow(base: f32, attack_bonus: f64, level_damage: f64) -> f32 {
    if base <= 0.0 {
        return base;
    }
    ((f64::from(base) + attack_bonus) * (1.0 + level_damage)) as f32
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

/// The health a guard keeps when its max health changes: the same share of it, as Ascension keeps a mob's.
pub fn kept_health(health: f32, old_max: f32, new_max: f32) -> f32 {
    if old_max <= 0.0 {
        return new_max;
    }
    (health / old_max * new_max).clamp(0.0, new_max)
}

#[cfg(test)]
mod tests;
