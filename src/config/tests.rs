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
    assert_eq!((s.wake_radius, s.sleeping_share, s.watch_radius), (16.0, 0.6, 24.0));
    assert_eq!(s.refill, 24_000);
    assert_eq!((s.breed_radius, s.guard_speed, s.chase_speed), (5.0, 0.0, 0.5));
    assert_eq!(s.home, crate::rules::home::HomeParams::default());
    for gone in [
        "minecraft:phantom",
        "minecraft:enderman",
        "minecraft:creeper",
        "minecraft:spider",
    ] {
        assert!(!s.hostile_species.contains(&gone.to_owned()), "{gone}");
    }
    assert!(s.neutral_species.contains(&"minecraft:enderman".to_owned()));
    assert_eq!((s.max_health, s.attack_bonus, s.knockback), (24.0, 3.0, 0.5));
    assert!(s.shield);
    assert_eq!(s.levels, crate::rules::combat::LevelParams::default());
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

#[test]
fn a_bad_level_mode_or_band_is_refused() {
    assert!(Settings::parse("[levels]\nmode = \"always\"\n").is_err());
    assert!(Settings::parse("[levels]\nmin = 10\nmax = 5\n").is_err());
    let s = Settings::parse("[levels]\nmode = \"off\"\n").unwrap();
    assert_eq!(s.levels.mode, crate::rules::combat::LevelMode::Off);
}

#[test]
fn the_home_numbers_are_read_and_checked() {
    let s = Settings::parse("[home]\nradius = 24.0\nleash = 40.0\ngive_up_seconds = 3\npatrol_seconds = 0\n").unwrap();
    assert_eq!((s.home.radius, s.home.leash, s.home.margin), (24.0, 40.0, 8.0));
    assert_eq!((s.home.give_up, s.home.patrol), (60, 0));
    assert!(Settings::parse("[home]\nradius = 50.0\nleash = 40.0\n").is_err());
}
