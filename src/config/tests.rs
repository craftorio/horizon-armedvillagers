use super::*;

#[test]
fn the_example_is_the_default() {
    assert_eq!(include_str!("../../examples/armed_villagers.toml"), DEFAULT);
}

#[test]
fn the_default_is_the_plan() {
    let s = Settings::parse(DEFAULT).unwrap();
    assert_eq!((s.params.guards, s.params.villagers), (1, 3));
    assert_eq!(s.params, Params::default());
    assert_eq!(s.care, CareParams::default());
    assert_eq!(s.armour, crate::rules::armour::ArmourChances::default());
    assert_eq!(s.alert_range, 32.0);
    assert_eq!(s.wake_radius, 16.0);
    assert_eq!((s.breed_radius, s.guard_speed, s.chase_speed), (5.0, 0.62, 1.5));
    assert!(s.hostile_species.contains(&"minecraft:zombie".to_owned()));
    assert!(!s.hostile_species.contains(&"minecraft:creeper".to_owned()));
}

#[test]
fn mage_is_not_a_26_entity() {
    // `minecraft:mage` is not a vanilla entity of 26.x; the list must not name it.
    let s = Settings::parse(DEFAULT).unwrap();
    assert!(!s.hostile_species.iter().any(|id| id.ends_with(":mage")));
}

#[test]
fn uniforms_are_known_colours() {
    let s = Settings::parse(DEFAULT).unwrap();
    assert_eq!(s.uniforms, ["blue", "red", "green", "brown", "black"]);
    let one = Settings::parse("[look]\nuniforms = [\"red\"]\n").unwrap();
    assert_eq!(one.uniforms, ["red"]);
    assert!(Settings::parse("[look]\nuniforms = [\"pink\"]\n").is_err());
    assert!(Settings::parse("[look]\nuniforms = []\n").is_err());
}

#[test]
fn a_file_changes_only_what_it_names() {
    let s =
        Settings::parse("[guards]\nguards = 2\nvillagers = 5\n[enemies]\nhostile_species = [\"minecraft:zombie\"]\n")
            .unwrap();
    assert_eq!((s.params.guards, s.params.villagers), (2, 5));
    assert_eq!(s.hostile_species, vec!["minecraft:zombie".to_owned()]);
    assert_eq!(s.params.village_radius, 32.0);
    assert_eq!(s.care, CareParams::default());
}

#[test]
fn seconds_become_ticks() {
    let s = Settings::parse("[healing]\ninterval_seconds = 2\nrest_after_seconds = 5\n").unwrap();
    assert_eq!((s.care.interval, s.care.rest_after), (40, 100));
}

#[test]
fn a_bad_file_is_refused_with_the_reason() {
    assert!(Settings::parse("[guards\n").is_err());
    assert_eq!(
        Settings::parse("[guards]\nvillagers = 0\n").unwrap_err(),
        "[guards] villagers must be a number from 1 to 100"
    );
    assert_eq!(
        Settings::parse("[guards]\nguards = 1.5\n").unwrap_err(),
        "[guards] guards must be a whole number"
    );
    assert!(Settings::parse("[enemies]\nhostile_species = [3]\n").is_err());
    assert!(Settings::parse("[enemies]\nhostile_species = 3\n").is_err());
}

#[test]
fn a_bad_file_keeps_the_settings_in_force() {
    assert!(load("[guards]\nvillagers = 0\n").is_err());
    assert_eq!(settings().params.villagers, 3);
}
