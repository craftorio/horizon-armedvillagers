use super::*;

const SPAWN: [f64; 3] = [0.0, 64.0, 0.0];

#[test]
fn a_guard_near_the_spawn_is_level_one_and_one_far_away_is_higher() {
    let p = LevelParams::default();
    assert_eq!(level([10.0, 70.0, 10.0], SPAWN, true, &p), 1);
    assert_eq!(level([1000.0, 70.0, 0.0], SPAWN, true, &p), 8);
    assert_eq!(level([0.0, 70.0, 2000.0], SPAWN, true, &p), 16);
}

#[test]
fn the_level_counts_only_the_horizontal_distance_and_stays_in_the_band() {
    let p = LevelParams::default();
    assert_eq!(level([0.0, -50.0, 0.0], SPAWN, true, &p), 1);
    assert_eq!(level([100_000.0, 70.0, 0.0], SPAWN, true, &p), 60);
}

#[test]
fn levels_off_give_level_zero() {
    let p = LevelParams::default();
    assert_eq!(level([5000.0, 70.0, 0.0], SPAWN, false, &p), 0);
    let none = LevelParams {
        blocks_per_level: 0.0,
        ..p
    };
    assert_eq!(level([5000.0, 70.0, 0.0], SPAWN, true, &none), 0);
}

#[test]
fn auto_turns_levels_on_only_with_ascension() {
    assert!(LevelMode::Auto.on(true));
    assert!(!LevelMode::Auto.on(false));
    assert!(LevelMode::Distance.on(false));
    assert!(!LevelMode::Off.on(true));
    assert_eq!(LevelMode::parse("auto"), Some(LevelMode::Auto));
    assert_eq!(LevelMode::parse("loud"), None);
}

#[test]
fn a_level_adds_what_ascension_adds_to_a_hostile_mob() {
    let b = bonus(10, &LevelParams::default());
    assert!((b.health - 0.4).abs() < 1e-9);
    assert!((b.damage - 0.3).abs() < 1e-9);
    assert!((b.armour - 0.8).abs() < 1e-9);
    assert_eq!(bonus(0, &LevelParams::default()), LevelBonus::default());
}

#[test]
fn the_blow_is_the_sword_plus_the_bonus_grown_by_the_level() {
    assert_eq!(blow(5.0, 0.0, 0.0), 5.0);
    assert_eq!(blow(5.0, 1.0, 0.0), 6.0);
    assert!((blow(5.0, 1.0, 0.3) - 7.8).abs() < 1e-5);
    assert_eq!(blow(0.0, 1.0, 0.3), 0.0, "a blow that does nothing stays nothing");
}

#[test]
fn health_keeps_its_share_when_the_max_changes() {
    assert_eq!(kept_health(10.0, 20.0, 28.0), 14.0);
    assert_eq!(kept_health(20.0, 20.0, 16.0), 16.0);
    assert_eq!(kept_health(5.0, 0.0, 20.0), 20.0);
}

#[test]
fn a_blow_from_the_front_meets_the_shield_and_one_from_behind_does_not() {
    let view = [0.0, 0.0, 1.0];
    let at = [0.0, 64.0, 0.0];
    assert!(in_front(view, at, [0.5, 64.0, 2.0]));
    assert!(!in_front(view, at, [0.0, 64.0, -2.0]));
    assert!(
        !in_front(view, at, [2.0, 64.0, 0.0]),
        "from the side, square: not blocked"
    );
    assert!(!in_front(view, at, at), "no direction, no block");
}

#[test]
fn the_shield_is_down_just_after_a_swing() {
    assert!(shield_up(100, None));
    assert!(!shield_up(105, Some(100)));
    assert!(shield_up(110, Some(100)));
    assert!(
        shield_up(50, Some(100)),
        "a clock that went back (another level) does not keep it down"
    );
}
