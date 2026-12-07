//! The settings: `armed_villagers.toml` (a `Server` config, read again when it changes). A key that is missing
//! keeps its default; a file that does not parse keeps the settings from before.

use std::sync::RwLock;

use crate::rules::Params;
use crate::rules::armour::ArmourChances;
use crate::rules::care::CareParams;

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
    pub guard_speed: f64,
    pub chase_speed: f64,
    pub alert_range: f64,
    pub wake_radius: f64,
    pub hostile_species: Vec<String>,
    /// The uniform colours a village may take (`look::passes::UNIFORMS` names).
    pub uniforms: Vec<String>,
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

/// The uniform colours of the file: at least one, each a colour we have a texture for.
fn uniforms(file: &Table, defaults: &Table) -> Result<Vec<String>, String> {
    let list = texts(file, defaults, "look", "uniforms")?;
    let known = crate::look::UNIFORM_NAMES;
    if let Some(bad) = list.iter().find(|c| !known.contains(&c.as_str())) {
        return Err(format!("[look] uniforms: {bad} is not one of {}", known.join(", ")));
    }
    if list.is_empty() {
        return Err("[look] uniforms must name at least one colour".to_owned());
    }
    Ok(list)
}

impl Settings {
    /// The settings of `text`, a TOML file as [`DEFAULT`]: a key it lacks keeps its default.
    pub fn parse(text: &str) -> Result<Self, String> {
        let file: Table = text.parse().map_err(|e: toml::de::Error| e.to_string())?;
        let defaults: Table = DEFAULT.parse().expect("the default config parses");
        let (f, d) = (&file, &defaults);
        let species = texts(f, d, "enemies", "hostile_species")?;
        let seconds = |key: &str, max: u32| count(f, d, "healing", key, 1, max).map(|s| s * 20);
        Ok(Settings {
            params: Params {
                guards: count(f, d, "guards", "guards", 0, 20)? as usize,
                villagers: count(f, d, "guards", "villagers", 1, 100)? as usize,
                village_radius: number(f, d, "guards", "village_radius", 4.0, 128.0)?,
            },
            breed_radius: number(f, d, "guards", "breed_radius", 0.0, 64.0)?,
            guard_speed: number(f, d, "guards", "speed_bonus", 0.0, 2.0)?,
            chase_speed: number(f, d, "guards", "chase_speed", 0.1, 4.0)?,
            alert_range: number(f, d, "alert", "range", 0.0, 128.0)?,
            wake_radius: number(f, d, "sleep", "wake_radius", 0.0, 128.0)?,
            hostile_species: species,
            uniforms: uniforms(f, d)?,
            armour: ArmourChances {
                armoured: number(f, d, "armour", "armoured", 0.0, 1.0)?,
                slots: [
                    number(f, d, "armour", "head", 0.0, 1.0)?,
                    number(f, d, "armour", "chest", 0.0, 1.0)?,
                    number(f, d, "armour", "legs", 0.0, 1.0)?,
                    number(f, d, "armour", "feet", 0.0, 1.0)?,
                ],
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
