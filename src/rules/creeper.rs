//! Guards keep away from creepers (the owner, 2026-12-09): they never fight one, and a guard within
//! `[enemies] creeper_avoid` blocks of one steps back from it, in a fight too, and runs when it is about to blow up.

use super::distance;

/// A creeper swells when its target is this near (vanilla's `SwellGoal`), in blocks.
pub const SWELL_RANGE: f64 = 3.0;
/// How far past the avoid distance a guard steps back, in blocks.
const MARGIN: f64 = 3.0;

/// A creeper as the guards see it: where it stands, and whether it is about to blow up (its target is within
/// [`SWELL_RANGE`]; the mod API does not read the swell itself).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Creeper {
    pub pos: [f64; 3],
    pub swelling: bool,
}

/// Where a guard at `guard` steps to, away from the nearest creeper within `avoid` blocks, and whether it runs
/// (the creeper swells or stands within [`SWELL_RANGE`]). None when no creeper is that near.
pub fn flee(guard: [f64; 3], creepers: &[Creeper], avoid: f64) -> Option<([f64; 3], bool)> {
    let c = creepers
        .iter()
        .map(|c| (c, distance(c.pos, guard)))
        .filter(|(_, d)| *d <= avoid)
        .min_by(|a, b| a.1.total_cmp(&b.1))?;
    let (creeper, d) = c;
    let (dx, dz) = (guard[0] - creeper.pos[0], guard[2] - creeper.pos[2]);
    let flat = dx.hypot(dz);
    let (ux, uz) = if flat < 1e-3 {
        (1.0, 0.0)
    } else {
        (dx / flat, dz / flat)
    };
    let away = avoid + MARGIN;
    let to = [creeper.pos[0] + ux * away, guard[1], creeper.pos[2] + uz * away];
    Some((to, creeper.swelling || d <= SWELL_RANGE))
}

/// Whether a target at `target` stands too near a creeper to be fought: going for it would lead into the creeper.
pub fn too_near(target: [f64; 3], creepers: &[Creeper], avoid: f64) -> bool {
    creepers.iter().any(|c| distance(c.pos, target) <= avoid)
}

#[cfg(test)]
mod tests {
    use super::*;

    const AT: [f64; 3] = [0.0, 64.0, 0.0];

    fn creeper(x: f64, swelling: bool) -> Creeper {
        Creeper {
            pos: [x, 64.0, 0.0],
            swelling,
        }
    }

    #[test]
    fn a_guard_steps_back_from_a_near_creeper() {
        // a creeper 4 blocks east: the guard walks west, to 9 blocks from it
        let (to, run) = flee(AT, &[creeper(4.0, false)], 6.0).unwrap();
        assert!((to[0] - (4.0 - 9.0)).abs() < 1e-9 && to[2].abs() < 1e-9);
        assert!(!run);
        // none within 6 blocks: nothing to do
        assert_eq!(flee(AT, &[creeper(7.0, false)], 6.0), None);
    }

    #[test]
    fn a_guard_runs_from_a_swelling_or_very_near_creeper() {
        assert!(flee(AT, &[creeper(5.0, true)], 6.0).unwrap().1);
        assert!(flee(AT, &[creeper(2.0, false)], 6.0).unwrap().1);
    }

    #[test]
    fn the_nearest_creeper_is_the_one_fled_from() {
        let (to, _) = flee(AT, &[creeper(5.0, false), creeper(-3.0, false)], 6.0).unwrap();
        // away from the one 3 blocks west: east
        assert!(to[0] > 0.0);
    }

    #[test]
    fn a_target_beside_a_creeper_is_not_fought() {
        assert!(too_near([10.0, 64.0, 0.0], &[creeper(13.0, false)], 6.0));
        assert!(!too_near([10.0, 64.0, 0.0], &[creeper(20.0, false)], 6.0));
    }
}
