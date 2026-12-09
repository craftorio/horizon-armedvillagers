//! A guard eats bread (the owner, 2026-12-09): when its rest starts (no damage for `rest_after`) and it misses at
//! least the bread's heal, it eats one, with infinite bread, as a witch drinks: the bread in its main hand, the use
//! of the item for [`EAT_TICKS`], then the heal at once and its weapon back. Damage while it eats stops it. Then the
//! slow rest tops it up. Not again within `eat_cooldown`.

/// How long a guard eats, in ticks (a player's bread: 1.6 s).
pub const EAT_TICKS: i64 = 32;

/// Whether a guard starts to eat now: not hurt for `rest_after` ticks, missing at least `heal`, and not eaten for
/// `cooldown` ticks.
#[allow(clippy::too_many_arguments)]
pub fn starts(
    health: f32,
    max: f32,
    heal: f32,
    last_hurt: Option<i64>,
    rest_after: i64,
    last_eat: Option<i64>,
    cooldown: i64,
    now: i64,
) -> bool {
    heal > 0.0
        && max - health >= heal
        && last_hurt.is_none_or(|t| now - t >= rest_after)
        && last_eat.is_none_or(|t| now - t >= cooldown)
}

/// How a meal begun at `started` goes on at `now`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Meal {
    Eating,
    /// Eaten: the heal is due.
    Done,
    /// Hurt while it ate: no heal.
    Stopped,
}

pub fn meal(started: i64, now: i64, last_hurt: Option<i64>) -> Meal {
    if last_hurt.is_some_and(|t| t >= started) {
        Meal::Stopped
    } else if now - started >= EAT_TICKS {
        Meal::Done
    } else {
        Meal::Eating
    }
}

/// Ticks of a meal with no crumbs yet (vanilla: `consumeTicks * 0.21875`, 7 of a bread's 32).
const QUIET_TICKS: i64 = 7;
/// Crumbs on each beat of a meal, and when it is eaten (vanilla `triggerItemUseEffects` and `completeUsingItem`).
pub const BEAT_CRUMBS: usize = 5;
pub const END_CRUMBS: usize = 16;

/// Whether the crumbs and the eating sound are due `elapsed` ticks into a meal: vanilla's
/// `Consumable.shouldEmitParticlesAndSounds`, a beat every 4 ticks after the first 7.
pub fn beat(elapsed: i64) -> bool {
    elapsed > QUIET_TICKS && elapsed < EAT_TICKS && (EAT_TICKS - elapsed) % 4 == 0
}

/// A small random source for the crumbs and the sound (splitmix64): the guest has no game random here.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed)
    }

    /// 0 to 1.
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// The eating sound's volume and pitch (vanilla `Consumable.emit`): 0.5 or 1, and `1 + (r1 - r2) * 0.2`.
pub fn sound(rng: &mut Rng) -> (f32, f32) {
    let volume = if rng.next() < 0.5 { 0.5 } else { 1.0 };
    let pitch = 1.0 + (rng.next() - rng.next()) * 0.2;
    (volume, pitch as f32)
}

/// `Vec3.xRot(a)` and then `.yRot(b)`.
fn turn(v: [f64; 3], a: f64, b: f64) -> [f64; 3] {
    let (c, s) = (a.cos(), a.sin());
    let [x, y, z] = [v[0], v[1] * c + v[2] * s, v[2] * c - v[1] * s];
    let (c, s) = (b.cos(), b.sin());
    [x * c + z * s, y, z * c - x * s]
}

/// A crumb: where it starts and how it flies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crumb {
    pub at: [f64; 3],
    pub motion: [f64; 3],
}

/// `count` crumbs before the mouth of an eater with eyes at `eye`, facing `yaw` and `pitch` (degrees), as vanilla's
/// `LivingEntity.spawnItemParticles`: a little below the eyes, 0.6 ahead, flying up and out.
pub fn crumbs(rng: &mut Rng, eye: [f64; 3], yaw: f32, pitch: f32, count: usize) -> Vec<Crumb> {
    let (a, b) = (-f64::from(pitch).to_radians(), -f64::from(yaw).to_radians());
    (0..count)
        .map(|_| {
            let v = [(rng.next() - 0.5) * 0.1, rng.next() * 0.1 + 0.1, 0.0];
            let v = turn(v, a, b);
            let y = -rng.next() * 0.6 - 0.3;
            let p = turn([(rng.next() - 0.5) * 0.3, y, 0.6], a, b);
            Crumb {
                at: [eye[0] + p[0], eye[1] + p[1], eye[2] + p[2]],
                motion: [v[0], v[1] + 0.05, v[2]],
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crumbs_and_sound_come_every_4_ticks_after_the_first_7() {
        let beats: Vec<i64> = (0..=EAT_TICKS).filter(|&t| beat(t)).collect();
        assert_eq!(beats, [8, 12, 16, 20, 24, 28]);
    }

    #[test]
    fn the_sound_is_vanillas_volume_and_pitch() {
        let mut rng = Rng::new(7);
        let mut volumes = std::collections::HashSet::new();
        for _ in 0..200 {
            let (v, p) = sound(&mut rng);
            volumes.insert((v * 2.0) as i32);
            assert!((0.8..=1.2).contains(&p), "{p}");
        }
        assert_eq!(volumes.len(), 2, "both 0.5 and 1");
    }

    #[test]
    fn crumbs_fall_from_before_the_mouth_where_the_eater_faces() {
        let eye = [10.0, 65.5, -4.0];
        let mut rng = Rng::new(3);
        // yaw 0 faces south (+z), 90 west (-x)
        for c in crumbs(&mut rng, eye, 0.0, 0.0, 20) {
            assert!((c.at[2] - eye[2] - 0.6).abs() < 1e-9, "{c:?}");
            assert!((c.at[0] - eye[0]).abs() <= 0.15);
            assert!((-0.9..=-0.3).contains(&(c.at[1] - eye[1])));
            assert!(c.motion[1] > 0.1, "they fly up");
        }
        for c in crumbs(&mut rng, eye, 90.0, 0.0, 20) {
            assert!((c.at[0] - eye[0] + 0.6).abs() < 1e-9, "{c:?}");
        }
        assert_eq!(crumbs(&mut rng, eye, 0.0, 0.0, END_CRUMBS).len(), 16);
    }

    const REST: i64 = 200;
    const COOL: i64 = 600;

    #[test]
    fn a_guard_missing_a_breads_heal_eats_when_its_rest_starts() {
        // 24 max, 10 health, bread 6: it eats once not hurt for 10 s
        assert!(starts(10.0, 24.0, 6.0, Some(0), REST, None, COOL, 200));
        assert!(!starts(10.0, 24.0, 6.0, Some(0), REST, None, COOL, 199));
        // missing exactly 6 eats; missing less only rests
        assert!(starts(18.0, 24.0, 6.0, None, REST, None, COOL, 0));
        assert!(!starts(18.5, 24.0, 6.0, None, REST, None, COOL, 0));
    }

    #[test]
    fn a_guard_eats_again_only_after_the_cooldown() {
        assert!(!starts(2.0, 24.0, 6.0, None, REST, Some(1000), COOL, 1599));
        assert!(starts(2.0, 24.0, 6.0, None, REST, Some(1000), COOL, 1600));
    }

    #[test]
    fn a_meal_takes_its_time_and_damage_stops_it() {
        assert_eq!(meal(100, 131, None), Meal::Eating);
        assert_eq!(meal(100, 132, None), Meal::Done);
        assert_eq!(meal(100, 120, Some(110)), Meal::Stopped);
        // a hit before it began does not stop it
        assert_eq!(meal(100, 132, Some(90)), Meal::Done);
    }

    #[test]
    fn no_bread_heal_no_eating() {
        assert!(!starts(1.0, 24.0, 0.0, None, REST, None, COOL, 0));
    }
}
