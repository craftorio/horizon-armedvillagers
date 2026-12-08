use super::*;
use crate::rules::{Params, Village, Villager};

const DAY: u32 = 24_000;

fn n(fresh: usize, convert: usize, start: i64) -> Due {
    Due { fresh, convert, start }
}

/// A guarded village of `people` living villagers and `guards` guards, as the server sees it.
fn village(people: usize, guards: usize) -> Village {
    let mut v = Village::new([0, 64, 0], true);
    let one = |id| Villager {
        id,
        key: Some([0, 64, 0]),
        pos: [0.0; 3],
    };
    v.regular = (0..people as u32).map(one).collect();
    v.guards = (100..100 + guards as u32).map(one).collect();
    v
}

#[test]
fn a_new_village_gets_all_its_guards_at_once() {
    assert_eq!(due(3, 3, 5, None, 100, DAY, false), n(3, 0, 100));
    assert_eq!(due(3, 5, 5, None, 100, DAY, true), n(3, 0, 100));
}

#[test]
fn a_new_village_of_workers_gets_no_guards() {
    assert_eq!(due(3, 3, 0, None, 100, DAY, false), n(0, 0, 100));
    // one villager without a job: one guard now, the rest wait for more
    assert_eq!(due(3, 3, 1, None, 100, DAY, false), n(1, 0, 100));
}

#[test]
fn a_worker_never_becomes_a_guard() {
    let people = [
        (1, false, true, Some("minecraft:farmer")),
        (2, false, true, Some("minecraft:cleric")),
        (3, false, true, Some("minecraft:armorer")),
    ];
    assert!(recruits(&people, 3).is_empty());
    let mixed = [
        (5, false, true, Some("minecraft:none")),
        (1, false, true, Some("minecraft:farmer")),
        (4, true, true, None),
        (9, false, true, Some("minecraft:nitwit")),
        (2, false, false, None),
        (7, false, true, None),
    ];
    // a nitwit first, then the lowest id; never the farmer, the baby or the dead one
    assert_eq!(recruits(&mixed, 9), vec![9, 5, 7]);
    assert_eq!(recruits(&mixed, 1), vec![9]);
}

#[test]
fn villagers_met_later_bring_their_guards_and_the_lost_ones_wait() {
    // 2 short, 1 of them for villagers that came in as their chunk loaded
    assert_eq!(due(2, 1, 2, Some(0), 100, DAY, false), n(1, 0, 0));
    assert_eq!(due(1, 0, 1, Some(0), DAY as i64, DAY, false), n(0, 1, DAY as i64));
}

#[test]
fn a_village_that_lost_guards_gets_one_a_day_and_none_in_a_fight() {
    // the timer starts when the mod first sees the village short
    let t = due(2, 0, 2, None, 1000, DAY, false);
    assert_eq!(t, n(0, 0, 1000));
    assert_eq!(due(2, 0, 2, Some(1000), 24_999, DAY, false), n(0, 0, 1000));
    // a day later: one guard, and the timer starts over
    assert_eq!(due(2, 0, 2, Some(1000), 25_000, DAY, false), n(0, 1, 25_000));
    // a hostile near: it waits, the timer keeps its start
    assert_eq!(due(2, 0, 2, Some(1000), 30_000, DAY, true), n(0, 0, 1000));
    assert_eq!(due(2, 0, 2, Some(1000), 30_020, DAY, false), n(0, 1, 30_020));
}

#[test]
fn a_full_village_keeps_its_timer_fresh() {
    // a village with all its guards: a guard lost later waits a whole day
    assert_eq!(due(0, 0, 3, Some(0), 90_000, DAY, false), n(0, 0, 90_000));
    assert_eq!(due(1, 0, 3, Some(90_000), 90_020, DAY, false), n(0, 0, 90_000));
}

#[test]
fn a_village_with_no_living_villagers_gets_no_guards() {
    let p = Params::default();
    let empty = village(0, 0);
    assert_eq!(empty.missing(&p), 0);
    assert_eq!(
        due(empty.missing(&p), 0, 0, Some(0), 10 * DAY as i64, DAY, false),
        n(0, 0, 10 * DAY as i64)
    );
    // only guards left: no new ones either
    assert_eq!(village(0, 2).missing(&p), 0);
}

#[test]
fn three_villagers_and_no_guards_get_one_after_the_interval() {
    let p = Params::default();
    let v = village(3, 0);
    assert_eq!(v.missing(&p), 1);
    assert_eq!(due(v.missing(&p), 0, 1, Some(0), 100, DAY, false), n(0, 0, 0));
    assert_eq!(
        due(v.missing(&p), 0, 1, Some(0), DAY as i64, DAY, false),
        n(0, 1, DAY as i64)
    );
}

#[test]
fn with_no_villager_free_to_take_up_arms_no_guard_comes() {
    // three farmers: the timer runs, but nobody becomes a guard until a villager without a job is there
    assert_eq!(due(1, 0, 0, Some(0), 5 * DAY as i64, DAY, false), n(0, 0, 0));
    assert_eq!(
        due(1, 0, 1, Some(0), 5 * DAY as i64, DAY, false),
        n(0, 1, 5 * DAY as i64)
    );
}

#[test]
fn only_a_grown_living_villager_without_a_job_is_a_candidate() {
    assert!(candidate(false, true, None));
    assert!(candidate(false, true, Some("minecraft:none")));
    assert!(candidate(false, true, Some("minecraft:nitwit")));
    assert!(!candidate(false, true, Some("minecraft:farmer")));
    assert!(!candidate(true, true, None));
    assert!(!candidate(false, false, None));
}
