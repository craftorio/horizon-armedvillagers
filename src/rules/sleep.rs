//! Sleep and danger, as pure rules: a sleeping guard wakes, and stays awake, while a hostile mob is near it or near
//! its village (a radius of 0 turns it off). The host gathers the positions and applies the answer.

use super::distance;

/// How often a sleeping guard is looked at, in ticks. Waking each tick would only make the villager brain lay it
/// down again and again; a look every half second keeps the loop calm.
pub const LOOK_EVERY: i64 = 10;

/// The hostile mob nearest to the guard among those within `radius` of the guard or of a point of its village:
/// its index in `hostiles`, for a guard that wakes to fight. None when there is no danger.
pub fn nearest_danger(guard: [f64; 3], village: &[[f64; 3]], hostiles: &[[f64; 3]], radius: f64) -> Option<usize> {
    if radius <= 0.0 {
        return None;
    }
    hostiles
        .iter()
        .enumerate()
        .filter(|(_, h)| distance(**h, guard) <= radius || village.iter().any(|v| distance(**h, *v) <= radius))
        .min_by(|a, b| distance(*a.1, guard).total_cmp(&distance(*b.1, guard)))
        .map(|(i, _)| i)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn danger(guard: [f64; 3], village: &[[f64; 3]], hostiles: &[[f64; 3]], radius: f64) -> bool {
        nearest_danger(guard, village, hostiles, radius).is_some()
    }

    #[test]
    fn a_hostile_near_the_guard_is_danger() {
        assert!(danger([0.0; 3], &[], &[[10.0, 0.0, 0.0]], 16.0));
        assert!(!danger([0.0; 3], &[], &[[20.0, 0.0, 0.0]], 16.0));
    }

    #[test]
    fn a_hostile_near_the_village_is_danger() {
        let village = [[40.0, 0.0, 0.0]];
        assert!(danger([0.0; 3], &village, &[[50.0, 0.0, 0.0]], 16.0));
        assert!(!danger([0.0; 3], &village, &[[70.0, 0.0, 0.0]], 16.0));
    }

    #[test]
    fn no_hostile_or_radius_zero_is_calm() {
        assert!(!danger([0.0; 3], &[], &[], 16.0));
        assert!(!danger([0.0; 3], &[], &[[1.0, 0.0, 0.0]], 0.0));
    }

    #[test]
    fn the_nearest_hostile_to_the_guard_is_the_target() {
        let hostiles = [[12.0, 0.0, 0.0], [3.0, 0.0, 0.0], [90.0, 0.0, 0.0]];
        assert_eq!(nearest_danger([0.0; 3], &[], &hostiles, 16.0), Some(1));
        assert_eq!(nearest_danger([0.0; 3], &[], &[[90.0, 0.0, 0.0]], 16.0), None);
    }
}
