//! The look's client setting: `armed_villagers-client.toml` (a `Client` config, read when the game starts).
//! `[look] enabled = false` draws guards as plain villagers (design D11).

use std::sync::atomic::{AtomicBool, Ordering};

/// The file's name.
pub const FILE: &str = "armed_villagers-client.toml";

/// The file written when there is none.
pub const DEFAULT: &str = r#"# Armed Villagers, this computer only. The game reads this file when it starts.

[look]
# draw guards as the guards of Guard Villagers; false draws them as plain villagers (for a slow computer)
enabled = true
"#;

static ENABLED: AtomicBool = AtomicBool::new(true);

/// Whether guards get their own look.
pub fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

/// `[look] enabled` of `text`: true when the file or the key is missing.
pub fn parse(text: &str) -> Result<bool, String> {
    let file: toml::Table = text.parse().map_err(|e: toml::de::Error| e.to_string())?;
    match file.get("look").and_then(|l| l.get("enabled")) {
        None => Ok(true),
        Some(toml::Value::Boolean(b)) => Ok(*b),
        Some(_) => Err("[look] enabled must be true or false".to_owned()),
    }
}

/// Takes the setting of `text`; on an error keeps the one in force and says why.
pub fn load(text: &str) -> Result<(), String> {
    ENABLED.store(parse(text)?, Ordering::Relaxed);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_turns_the_look_on() {
        assert_eq!(parse(DEFAULT), Ok(true));
        assert_eq!(parse(""), Ok(true));
    }

    #[test]
    fn false_turns_it_off_and_a_bad_value_is_refused() {
        assert_eq!(parse("[look]\nenabled = false\n"), Ok(false));
        assert!(parse("[look]\nenabled = 1\n").is_err());
        assert!(parse("[look\n").is_err());
    }
}
