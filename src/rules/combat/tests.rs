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
