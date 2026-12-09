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

#[cfg(test)]
mod tests {
    use super::*;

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
