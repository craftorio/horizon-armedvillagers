//! A guard that cannot get where it should is moved home (the owner, 2026-12-09), after `[home] stuck_seconds` in
//! one of two ways: outside the home radius and its margin, not fighting, it came no nearer home; or, anywhere, it
//! is penned in (`rules::pen`: a fenced farm, a pit). It is moved only when no player sees it or the spot
//! (`rules::view`), and never asleep, riding or on a lead.

/// A guard gets nearer home by more than this, in blocks, for it to count as progress.
pub const PROGRESS: f64 = 2.0;
/// How far from the village centre a spot to stand on is looked for, in blocks.
const RING: [f64; 3] = [2.0, 4.0, 6.0];

/// Since when a guard outside its village has made no progress home, and the nearest it came.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stuck {
    pub best: f64,
    pub since: i64,
}

/// The stuck record after one look: none while the guard is inside the village (`outside` false) or fights; a new
/// one when it got nearer home by more than [`PROGRESS`].
pub fn track(was: Option<Stuck>, distance: f64, outside: bool, fighting: bool, now: i64) -> Option<Stuck> {
    if !outside || fighting {
        return None;
    }
    match was {
        Some(s) if distance >= s.best - PROGRESS => Some(s),
        _ => Some(Stuck {
            best: distance,
            since: now,
        }),
    }
}

/// What keeps a guard from being moved home now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hold {
    pub sleeping: bool,
    pub riding: bool,
    pub leashed: bool,
    /// A player is within `teleport_unseen_radius` of the guard or of the spot.
    pub watched: bool,
}

/// Since when a guard has been penned in: kept while it still is, None once it is not.
pub fn penned(was: Option<i64>, penned: bool, now: i64) -> Option<i64> {
    penned.then(|| was.unwrap_or(now))
}

/// Whether a guard is moved home at `now`: it came no nearer home since `stuck`, or it has been penned in since
/// `penned`, for `after` ticks, and nothing holds it.
pub fn due(stuck: Option<Stuck>, penned: Option<i64>, now: i64, after: i64, hold: Hold) -> bool {
    let long = |since: i64| now - since >= after;
    after > 0
        && (stuck.is_some_and(|s| long(s.since)) || penned.is_some_and(long))
        && !(hold.sleeping || hold.riding || hold.leashed || hold.watched)
}

/// The columns tried for a spot near the village centre, nearest first, all within `radius`.
pub fn columns(centre: [f64; 3], radius: f64) -> Vec<[i32; 2]> {
    let mut out = vec![[centre[0].floor() as i32, centre[2].floor() as i32]];
    for r in RING.iter().filter(|r| **r <= radius) {
        for k in 0..8 {
            let a = f64::from(k) * std::f64::consts::FRAC_PI_4;
            out.push([
                (centre[0] + r * a.cos()).floor() as i32,
                (centre[2] + r * a.sin()).floor() as i32,
            ]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const AFTER: i64 = 1200;

    #[test]
    fn a_guard_that_comes_no_nearer_home_is_stuck_from_the_first_look() {
        let s = track(None, 40.0, true, false, 100);
        assert_eq!(s, Some(Stuck { best: 40.0, since: 100 }));
        // moving about in its pit, 1.5 blocks nearer, is no progress
        assert_eq!(track(s, 38.5, true, false, 500), s);
        // 2.5 blocks nearer is: the time starts again
        assert_eq!(track(s, 37.5, true, false, 500), Some(Stuck { best: 37.5, since: 500 }));
    }

    #[test]
    fn inside_the_village_or_in_a_fight_a_guard_is_not_stuck() {
        let s = track(None, 40.0, true, false, 100);
        assert_eq!(track(s, 30.0, false, false, 200), None);
        assert_eq!(track(s, 40.0, true, true, 200), None);
    }

    #[test]
    fn a_stuck_guard_is_moved_after_the_time_when_nobody_watches() {
        let s = Some(Stuck { best: 40.0, since: 100 });
        assert!(!due(s, None, 100 + AFTER - 1, AFTER, Hold::default()));
        assert!(due(s, None, 100 + AFTER, AFTER, Hold::default()));
        assert!(!due(None, None, 100 + AFTER, AFTER, Hold::default()));
        // 0 turns it off
        assert!(!due(s, None, 100 + AFTER, 0, Hold::default()));
    }

    #[test]
    fn a_guard_penned_in_the_village_is_moved_after_the_time() {
        let p = penned(None, true, 100);
        assert_eq!(p, Some(100));
        assert_eq!(penned(p, true, 900), Some(100));
        assert!(due(None, p, 100 + AFTER, AFTER, Hold::default()));
        assert!(!due(None, p, 100 + AFTER - 1, AFTER, Hold::default()));
        // out of the pen, the time starts again
        assert_eq!(penned(p, false, 900), None);
    }

    #[test]
    fn a_watched_sleeping_riding_or_leashed_guard_waits() {
        let s = Some(Stuck { best: 40.0, since: 0 });
        for hold in [
            Hold {
                watched: true,
                ..Hold::default()
            },
            Hold {
                sleeping: true,
                ..Hold::default()
            },
            Hold {
                riding: true,
                ..Hold::default()
            },
            Hold {
                leashed: true,
                ..Hold::default()
            },
        ] {
            assert!(!due(s, Some(0), AFTER, AFTER, hold), "{hold:?}");
        }
    }

    #[test]
    fn spots_are_tried_from_the_centre_out_and_stay_in_the_village() {
        let c = columns([100.5, 64.0, -20.5], 32.0);
        assert_eq!(c[0], [100, -21]);
        assert_eq!(c.len(), 25);
        assert!(
            c.iter()
                .all(|p| (f64::from(p[0]) - 100.5).hypot(f64::from(p[1]) + 20.5) <= 7.0)
        );
        // a small village gets only the rings that fit
        assert_eq!(columns([0.0, 64.0, 0.0], 3.0).len(), 9);
    }
}
