use super::*;

#[test]
fn the_blow_is_the_sword_plus_the_bonus() {
    assert_eq!(blow(5.0, 0.0), 5.0);
    assert_eq!(blow(5.0, 3.0), 8.0);
    assert_eq!(blow(0.0, 3.0), 0.0, "a blow that does nothing stays nothing");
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
