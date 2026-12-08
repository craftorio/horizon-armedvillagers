//! Sleep and danger, as pure rules: a sleeping guard wakes, and stays awake, while a hostile mob is near it or near
//! its village (a radius of 0 turns it off). The host gathers the positions and applies the answer.

use super::distance;
use super::home::flat;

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

/// The guards of one village that keep watch tonight (stay awake and patrol); `guards` are their ids and places,
/// `was` the watchers of the last round, `night` the count of the day.
///
/// A guard may sleep only when a watcher stands within `radius` of it, so each group of guards keeps one awake
/// (the owner, 2026-12-08). The watchers of the last round are kept first, and one of them stops watching only
/// when another watcher stands within 0.8 of the radius (so two guards do not trade the watch each round); the
/// others take the watch in the order of their ids, turned by one each night, when no watcher is within the
/// radius. On top of that, at most `share` of the guards sleep (rounded down), and at least one watches: when too
/// few watch, more are woken in the same order. A watcher that died or left is not in `guards`, so a sleeper near
/// its place takes the watch on the next round.
///
/// The guards in `bedless` found no bed tonight: they watch whatever the rest is, and count as watchers.
pub fn watchers(
    guards: &[(u32, [f64; 3])],
    was: &[u32],
    bedless: &[u32],
    share: f64,
    radius: f64,
    night: i64,
) -> Vec<u32> {
    let n = guards.len();
    if n == 0 {
        return Vec::new();
    }
    let mut order: Vec<(u32, [f64; 3])> = guards.to_vec();
    order.sort_unstable_by_key(|g| g.0);
    order.rotate_left(night.rem_euclid(n as i64) as usize);
    // the watchers of the last round first, each group in the order above
    order.sort_by_key(|g| !was.contains(&g.0));
    let mut chosen: Vec<(u32, [f64; 3])> = order.iter().copied().filter(|g| bedless.contains(&g.0)).collect();
    for &(id, pos) in &order {
        if chosen.iter().any(|w| w.0 == id) {
            continue;
        }
        let reach = if was.contains(&id) { radius * 0.8 } else { radius };
        if !chosen.iter().any(|w| flat(w.1, pos) <= reach) {
            chosen.push((id, pos));
        }
    }
    let sleeping = ((n as f64 * share.clamp(0.0, 1.0)).floor() as usize).min(n - 1);
    for &g in &order {
        if chosen.len() >= n - sleeping {
            break;
        }
        if !chosen.iter().any(|w| w.0 == g.0) {
            chosen.push(g);
        }
    }
    chosen.into_iter().map(|w| w.0).collect()
}

/// Ticks into the night after which a guard that has not lain down has no bed (villagers are in bed by then).
pub const BED_SETTLE: i64 = 1_200;

/// Whether a guard has no bed tonight: it has not slept this night, and the night is `into` ticks old.
pub fn bedless(slept: bool, into: i64) -> bool {
    !slept && into >= BED_SETTLE
}

/// How often, in ticks, a guard lets go of the bed it claimed, by day.
pub const RELEASE_EVERY: i64 = 10;

/// Whether a guard lets go of its bed now. A guard keeps no bed: villagers breed by day and only with a bed no
/// villager claims for the baby, so a guard that kept one would stop its village from growing (the owner,
/// 2026-12-09). By day, every [`RELEASE_EVERY`] ticks, a guard that does not fight lets go of its claim; at night
/// it may claim a bed that no villager holds (a villager's bed is never free to take) and sleep in it.
pub fn release_bed(night: bool, now: i64, fighting: bool) -> bool {
    !night && !fighting && now.rem_euclid(RELEASE_EVERY) == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_guard_lets_go_of_its_bed_by_day_only() {
        assert!(release_bed(false, 20, false));
        assert!(!release_bed(false, 21, false));
        // at night it may sleep in it; in a fight it is not near a bed, and is let go of later
        assert!(!release_bed(true, 20, false));
        assert!(!release_bed(false, 20, true));
    }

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

    fn line(n: u32, step: f64) -> Vec<(u32, [f64; 3])> {
        (1..=n).map(|i| (i, [f64::from(i) * step, 64.0, 0.0])).collect()
    }

    #[test]
    fn at_most_the_share_sleeps_and_one_always_watches() {
        // all together: only the share counts
        let awake = |n: u32| watchers(&line(n, 0.5), &[], &[], 0.6, 24.0, 0).len();
        assert_eq!(awake(1), 1);
        assert_eq!(awake(2), 1);
        assert_eq!(awake(3), 2);
        assert_eq!(awake(5), 2);
        assert_eq!(awake(10), 4);
        assert!(watchers(&[], &[], &[], 0.6, 24.0, 0).is_empty());
        // a share of 1 still leaves one awake, a share of 0 keeps all awake
        assert_eq!(watchers(&line(2, 0.5), &[], &[], 1.0, 24.0, 0).len(), 1);
        assert_eq!(watchers(&line(2, 0.5), &[], &[], 0.0, 24.0, 0).len(), 2);
    }

    #[test]
    fn each_group_far_apart_keeps_its_own_watcher() {
        // guards 1 and 2 at the west end, 3 and 4 at the east end, 60 blocks apart
        let g = [
            (1, [0.0, 64.0, 0.0]),
            (2, [3.0, 64.0, 0.0]),
            (3, [60.0, 64.0, 0.0]),
            (4, [62.0, 64.0, 0.0]),
        ];
        let w = watchers(&g, &[], &[], 1.0, 24.0, 0);
        assert_eq!(w, vec![1, 3]);
    }

    #[test]
    fn the_watch_is_stable_and_turns_each_night() {
        let g = line(5, 1.0);
        assert_eq!(watchers(&g, &[], &[], 0.6, 24.0, 0), vec![1, 2]);
        assert_eq!(watchers(&g, &[], &[], 0.6, 24.0, 1), vec![2, 3]);
        assert_eq!(watchers(&g, &[], &[], 0.6, 24.0, 4), vec![5, 1]);
        // the same night, the same watchers, round after round
        let first = watchers(&g, &[], &[], 0.6, 24.0, 2);
        assert_eq!(watchers(&g, &first, &[], 0.6, 24.0, 2), first);
    }

    #[test]
    fn a_watcher_stays_until_another_is_well_inside_its_radius() {
        let a = (1, [0.0, 64.0, 0.0]);
        let b = (2, [22.0, 64.0, 0.0]);
        // 22 blocks apart, both watched last round: both stay (22 > 0.8 x 24)
        assert_eq!(watchers(&[a, b], &[1, 2], &[], 1.0, 24.0, 0), vec![1, 2]);
        // 18 blocks apart: one is enough
        let b = (2, [18.0, 64.0, 0.0]);
        assert_eq!(watchers(&[a, b], &[1, 2], &[], 1.0, 24.0, 0), vec![1]);
        // a sleeper 22 blocks from the watcher stays asleep
        assert_eq!(watchers(&[a, (2, [22.0, 64.0, 0.0])], &[1], &[], 1.0, 24.0, 0), vec![1]);
    }

    #[test]
    fn a_guard_without_a_bed_watches_and_lets_others_sleep() {
        assert!(!bedless(false, 600));
        assert!(bedless(false, 1_200));
        assert!(!bedless(true, 5_000));
        // guard 3 found no bed: it watches, and 1 and 2 near it sleep
        let g = [(1, [0.0, 64.0, 0.0]), (2, [2.0, 64.0, 0.0]), (3, [4.0, 64.0, 0.0])];
        assert_eq!(watchers(&g, &[], &[3], 1.0, 24.0, 0), vec![3]);
    }

    #[test]
    fn a_sleeper_takes_the_watch_when_its_watcher_is_gone() {
        let g = [(1, [0.0, 64.0, 0.0]), (2, [2.0, 64.0, 0.0]), (3, [4.0, 64.0, 0.0])];
        let w = watchers(&g, &[], &[], 1.0, 24.0, 0);
        assert_eq!(w, vec![1]);
        // guard 1 is killed
        assert_eq!(watchers(&g[1..], &w, &[], 1.0, 24.0, 0), vec![2]);
        // guard 1 walked 40 blocks off: it watches there, and 2 takes the watch here
        let moved = [(1, [40.0, 64.0, 0.0]), g[1], g[2]];
        assert_eq!(watchers(&moved, &w, &[], 1.0, 24.0, 0), vec![1, 2]);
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
