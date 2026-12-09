//! A dead guard may drop bread (the owner, 2026-12-09): `[drops] bread_chance` for 1 to `bread_max` loaves, and a
//! player's Looting adds 0 to its level more, as vanilla's mob drops do (`enchanted_count_increase`).

/// How many loaves a dead guard drops, from three rolls: `roll` (0 to 1) against `chance`, `count` (0 to
/// `max` - 1) more loaves past the first, and `extra` (0 to `looting`) from Looting.
pub fn bread(chance: f64, max: u32, roll: f64, count: u32, looting: u32, extra: u32) -> u32 {
    if max == 0 || roll >= chance {
        return 0;
    }
    1 + count.min(max - 1) + extra.min(looting)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_the_guards_drop_one_or_two_loaves() {
        assert_eq!(bread(0.5, 2, 0.49, 0, 0, 0), 1);
        assert_eq!(bread(0.5, 2, 0.49, 1, 0, 0), 2);
        assert_eq!(bread(0.5, 2, 0.5, 1, 0, 0), 0);
        // the count never passes the max
        assert_eq!(bread(0.5, 2, 0.1, 7, 0, 0), 2);
    }

    #[test]
    fn looting_adds_up_to_its_level() {
        assert_eq!(bread(0.5, 2, 0.1, 1, 3, 3), 5);
        assert_eq!(bread(0.5, 2, 0.1, 1, 3, 9), 5);
        assert_eq!(bread(0.5, 2, 0.9, 1, 3, 3), 0);
    }

    #[test]
    fn no_bread_when_turned_off() {
        assert_eq!(bread(0.0, 2, 0.0, 1, 0, 0), 0);
        assert_eq!(bread(1.0, 0, 0.0, 1, 0, 0), 0);
    }
}
