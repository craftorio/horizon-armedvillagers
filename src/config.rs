//! The settings: `armed_villagers.toml` (a `Server` config, read again when it changes). A key that is missing
//! keeps its default; a file that does not parse keeps the settings from before.

use std::sync::RwLock;

use crate::rules::Params;
use crate::rules::armour::{ArmourChances, Materials};
use crate::rules::care::CareParams;
use crate::rules::combat::{LevelMode, LevelParams};
use crate::rules::home::HomeParams;
use crate::rules::weapon::Weapons;

/// The file's name. A `Server` config: read by the side that runs the world.
pub const FILE: &str = "armed_villagers.toml";
/// The mod's namespace, the owner of the file.
pub const NAMESPACE: &str = "armed_villagers";

mod default;
pub use default::DEFAULT;

/// Everything a server owner may change.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub params: Params,
    pub breed_radius: f64,
    /// Ticks between two new guards of a village that lost some.
    pub refill: u32,
    pub guard_speed: f64,
    pub chase_speed: f64,
    /// A guard's max health (a villager's is 20).
    pub max_health: f64,
    /// Added to each blow of a guard, on top of its sword.
    pub attack_bonus: f64,
    /// A guard's attack knockback (a villager's is 0).
    pub knockback: f64,
    /// A guard with a shield blocks blows from its front.
    pub shield: bool,
    /// Guard levels from the distance to the world spawn.
    pub levels: LevelParams,
    /// A guard's home: whom it fights and how far it goes.
    pub home: HomeParams,
    pub alert_range: f64,
    pub wake_radius: f64,
    /// At most this share of a village's guards sleep at night; the others watch.
    pub sleeping_share: f64,
    /// At night a guard sleeps only with a watcher this close.
    pub watch_radius: f64,
    /// The species fought first: the villager hunters. Others are fought only while they attack (`rules::home::stance`).
    pub hunt_species: Vec<String>,
    /// The hostile species fought when near a villager or attacking.
    pub near_species: Vec<String>,
    /// Ticks a guard outside its village may come no nearer home before it is moved home; 0 turns it off.
    pub stuck: i64,
    /// A stuck guard is moved home only when no player within this range, in blocks, looks at it or the spot...
    pub seen_range: f64,
    /// ...within this many degrees of its look.
    pub view_angle: f64,
    /// The heal of a bread a guard eats (scaled as the rest is), and the ticks before it eats again.
    pub eat_heal: f32,
    pub eat_cooldown: i64,
    /// The chance a dead guard drops bread, and the most loaves.
    pub bread_chance: f64,
    pub bread_max: u32,
    /// A guard this near a creeper steps back from it, in blocks.
    pub creeper_avoid: f64,
    /// How near a villager a mob of `near_species` is fought, in blocks.
    pub near_villager: f64,
    /// The species never fought.
    pub never_species: Vec<String>,
    /// Which weapon a guard carries.
    pub weapons: Weapons,
    /// Which guards wear which armour.
    pub armour: ArmourChances,
    pub care: CareParams,
}

type Table = toml::Table;

fn value(file: &Table, defaults: &Table, section: &str, key: &str) -> Result<toml::Value, String> {
    file.get(section)
        .and_then(|s| s.get(key))
        .or_else(|| defaults.get(section).and_then(|s| s.get(key)))
        .cloned()
        .ok_or_else(|| format!("[{section}] {key} is missing"))
}

fn number(file: &Table, defaults: &Table, section: &str, key: &str, min: f64, max: f64) -> Result<f64, String> {
    let v = value(file, defaults, section, key)?;
    v.as_float()
        .or_else(|| v.as_integer().map(|n| n as f64))
        .filter(|n| (min..=max).contains(n))
        .ok_or_else(|| format!("[{section}] {key} must be a number from {min} to {max}"))
}

fn count(file: &Table, defaults: &Table, section: &str, key: &str, min: u32, max: u32) -> Result<u32, String> {
    let n = number(file, defaults, section, key, f64::from(min), f64::from(max))?;
    if n.fract() != 0.0 {
        return Err(format!("[{section}] {key} must be a whole number"));
    }
    Ok(n as u32)
}

/// A list of text values.
fn texts(file: &Table, defaults: &Table, section: &str, key: &str) -> Result<Vec<String>, String> {
    match value(file, defaults, section, key)? {
        toml::Value::Array(list) => list
            .iter()
            .map(|v| {
                v.as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| format!("[{section}] {key}: {v} is not text"))
            })
            .collect(),
        _ => Err(format!("[{section}] {key} must be a list")),
    }
}

fn levels(f: &Table, d: &Table) -> Result<LevelParams, String> {
    let mode = value(f, d, "levels", "mode")?;
    let mode = mode
        .as_str()
        .and_then(LevelMode::parse)
        .ok_or("[levels] mode must be \"auto\", \"distance\" or \"off\"")?;
    let min = count(f, d, "levels", "min", 0, 1000)?;
    let max = count(f, d, "levels", "max", 0, 1000)?;
    if max < min {
        return Err("[levels] max must not be below min".to_owned());
    }
    Ok(LevelParams {
        mode,
        blocks_per_level: number(f, d, "levels", "blocks_per_level", 1.0, 100_000.0)?,
        min,
        max,
        health: number(f, d, "levels", "health_per_level", 0.0, 1.0)?,
        damage: number(f, d, "levels", "damage_per_level", 0.0, 1.0)?,
        armour: number(f, d, "levels", "armour_per_level", 0.0, 5.0)?,
    })
}

fn home(f: &Table, d: &Table) -> Result<HomeParams, String> {
    let ticks = |key: &str, min: u32, max: u32| count(f, d, "home", key, min, max).map(|s| s * 20);
    let p = HomeParams {
        radius: number(f, d, "home", "radius", 4.0, 128.0)?,
        margin: number(f, d, "home", "margin", 0.0, 64.0)?,
        leash: number(f, d, "home", "leash", 4.0, 256.0)?,
        threat: number(f, d, "home", "threat", 0.0, 64.0)?,
        give_up: ticks("give_up_seconds", 1, 600)?,
        moved: number(f, d, "home", "moved", 0.0, 64.0)?,
        reach_above: number(f, d, "home", "reach_above", 0.0, 64.0)?,
        patrol: ticks("patrol_seconds", 0, 3600)?,
    };
    if p.leash < p.radius {
        return Err("[home] leash must not be below radius".to_owned());
    }
    Ok(p)
}

impl Settings {
    /// The settings of `text`, a TOML file as [`DEFAULT`]: a key it lacks keeps its default.
    pub fn parse(text: &str) -> Result<Self, String> {
        let file: Table = text.parse().map_err(|e: toml::de::Error| e.to_string())?;
        let defaults: Table = DEFAULT.parse().expect("the default config parses");
        let (f, d) = (&file, &defaults);
        let seconds = |key: &str, max: u32| count(f, d, "healing", key, 1, max).map(|s| s * 20);
        Ok(Settings {
            params: Params {
                guards: count(f, d, "guards", "guards", 0, 20)? as usize,
                villagers: count(f, d, "guards", "villagers", 1, 100)? as usize,
                village_radius: number(f, d, "guards", "village_radius", 4.0, 128.0)?,
                max_per_village: count(f, d, "guards", "max_per_village", 0, 100)? as usize,
                min_per_village: count(f, d, "guards", "min_per_village", 0, 100)? as usize,
            },
            breed_radius: number(f, d, "guards", "breed_radius", 0.0, 64.0)?,
            refill: count(f, d, "guards", "refill_seconds", 0, 100_000)? * 20,
            guard_speed: number(f, d, "guards", "speed_bonus", 0.0, 2.0)?,
            chase_speed: number(f, d, "guards", "chase_speed", 0.1, 4.0)?,
            max_health: number(f, d, "combat", "max_health", 1.0, 1024.0)?,
            attack_bonus: number(f, d, "combat", "attack_bonus", 0.0, 100.0)?,
            knockback: number(f, d, "combat", "knockback", 0.0, 5.0)?,
            shield: value(f, d, "combat", "shield")?
                .as_bool()
                .ok_or("[combat] shield must be true or false")?,
            levels: levels(f, d)?,
            home: home(f, d)?,
            alert_range: number(f, d, "alert", "range", 0.0, 128.0)?,
            wake_radius: number(f, d, "sleep", "wake_radius", 0.0, 128.0)?,
            sleeping_share: number(f, d, "sleep", "max_sleeping_share", 0.0, 1.0)?,
            watch_radius: number(f, d, "sleep", "watch_radius", 0.0, 128.0)?,
            hunt_species: texts(f, d, "enemies", "hunt_species")?,
            never_species: texts(f, d, "enemies", "never_species")?,
            near_species: texts(f, d, "enemies", "near_species")?,
            near_villager: number(f, d, "enemies", "near_villager", 0.0, 64.0)?,
            creeper_avoid: number(f, d, "enemies", "creeper_avoid", 0.0, 32.0)?,
            eat_heal: number(f, d, "healing", "eat_heal", 0.0, 1024.0)? as f32,
            eat_cooldown: i64::from(count(f, d, "healing", "eat_cooldown_seconds", 0, 3600)?) * 20,
            bread_chance: number(f, d, "drops", "bread_chance", 0.0, 1.0)?,
            bread_max: count(f, d, "drops", "bread_max", 0, 64)?,
            stuck: i64::from(count(f, d, "home", "stuck_seconds", 0, 3600)?) * 20,
            seen_range: number(f, d, "home", "seen_range", 0.0, 512.0)?,
            view_angle: number(f, d, "home", "view_angle", 0.0, 180.0)?,
            weapons: Weapons {
                sword: number(f, d, "weapons", "sword", 0.0, 1.0)?,
                axe: number(f, d, "weapons", "axe", 0.0, 1.0)?,
                axe_bonus: number(f, d, "weapons", "axe_bonus", 0.0, 100.0)?,
            },
            armour: ArmourChances {
                armoured: number(f, d, "armour", "armoured", 0.0, 1.0)?,
                slots: [
                    number(f, d, "armour", "head", 0.0, 1.0)?,
                    number(f, d, "armour", "chest", 0.0, 1.0)?,
                    number(f, d, "armour", "legs", 0.0, 1.0)?,
                    number(f, d, "armour", "feet", 0.0, 1.0)?,
                ],
                materials: Materials {
                    leather: number(f, d, "armour", "leather", 0.0, 1.0)?,
                    chainmail: number(f, d, "armour", "chainmail", 0.0, 1.0)?,
                    iron: number(f, d, "armour", "iron", 0.0, 1.0)?,
                },
            },
            care: CareParams {
                interval: seconds("interval_seconds", 600)?,
                cleric_range: number(f, d, "healing", "cleric_range", 0.0, 64.0)?,
                cleric_heal: number(f, d, "healing", "cleric_heal", 0.0, 100.0)? as f32,
                cleric_per_day: count(f, d, "healing", "cleric_heals_per_day", 0, 10_000)?,
                smith_range: number(f, d, "healing", "smith_range", 0.0, 64.0)?,
                smith_repair: count(f, d, "healing", "smith_repair", 0, 10_000)?,
                smith_per_day: count(f, d, "healing", "smith_repairs_per_day", 0, 10_000)?,
                rest_after: seconds("rest_after_seconds", 3600)?,
                rest_heal: number(f, d, "healing", "rest_heal", 0.0, 100.0)? as f32,
                rest_interval: seconds("rest_interval_seconds", 600)?,
            },
        })
    }
}

static SETTINGS: RwLock<Option<Settings>> = RwLock::new(None);

/// The settings in force.
pub fn settings() -> Settings {
    if let Some(s) = SETTINGS.read().unwrap_or_else(|poison| poison.into_inner()).as_ref() {
        return s.clone();
    }
    Settings::parse(DEFAULT).expect("the default config parses")
}

/// Takes the settings of `text`; on an error keeps the ones in force and says why.
pub fn load(text: &str) -> Result<(), String> {
    let settings = Settings::parse(text)?;
    *SETTINGS.write().unwrap_or_else(|poison| poison.into_inner()) = Some(settings);
    Ok(())
}

#[cfg(test)]
mod tests;
