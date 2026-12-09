use super::*;
use crate::rules::{Params, Village, Villager};

const DAY: u32 = 24_000;

fn n(count: usize, start: i64) -> Due {
    Due { count, start }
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
    assert_eq!(due(3, 3, None, 100, DAY, false), n(3, 100));
    assert_eq!(due(3, 5, None, 100, DAY, true), n(3, 100));
}

#[test]
fn villagers_met_later_bring_their_guards_and_the_lost_ones_wait() {
    assert_eq!(due(2, 1, Some(0), 100, DAY, false), n(1, 0));
    assert_eq!(due(1, 0, Some(0), DAY as i64, DAY, false), n(1, DAY as i64));
}

#[test]
fn a_village_that_lost_guards_gets_one_a_day_and_none_in_a_fight() {
    assert_eq!(due(2, 0, None, 1000, DAY, false), n(0, 1000));
    assert_eq!(due(2, 0, Some(1000), 24_999, DAY, false), n(0, 1000));
    assert_eq!(due(2, 0, Some(1000), 25_000, DAY, false), n(1, 25_000));
    assert_eq!(due(2, 0, Some(1000), 30_000, DAY, true), n(0, 1000));
    assert_eq!(due(2, 0, Some(1000), 30_020, DAY, false), n(1, 30_020));
}

#[test]
fn a_full_village_keeps_its_timer_fresh() {
    assert_eq!(due(0, 0, Some(0), 90_000, DAY, false), n(0, 90_000));
    assert_eq!(due(1, 0, Some(90_000), 90_020, DAY, false), n(0, 90_000));
}

/// The ratio alone, with no smallest count (`min_per_village = 0`), for the tests of the ratio and the pace.
fn ratio_only() -> Params {
    Params {
        min_per_village: 0,
        ..Params::default()
    }
}

#[test]
fn a_lone_villager_gets_two_new_guards_and_stays_a_villager() {
    let p = Params::default();
    assert_eq!(village(1, 0).missing(&p), 2);
    // its only villager is not armed: that would leave the village with nobody to guard
    assert_eq!(plan(1, 0, 1, 2, &p), (0, 2));
    // three without a job: two are armed, and the one left still has its two guards
    assert_eq!(plan(3, 0, 3, 2, &p), (2, 0));
}

#[test]
fn a_village_with_no_living_villagers_gets_no_guards() {
    let p = Params::default();
    assert_eq!(village(0, 0).missing(&p), 0);
    assert_eq!(due(0, 0, Some(0), 10 * DAY as i64, DAY, false).count, 0);
    assert_eq!(plan(0, 0, 0, 0, &p), (0, 0));
    // only guards left: no new ones either
    assert_eq!(village(0, 2).missing(&p), 0);
}

#[test]
fn three_villagers_and_no_guards_get_one_after_the_interval() {
    let p = ratio_only();
    let v = village(3, 0);
    assert_eq!(v.missing(&p), 1);
    assert_eq!(due(1, 0, Some(0), 100, DAY, false).count, 0);
    let d = due(1, 0, Some(0), DAY as i64, DAY, false);
    // three workers: a new villager is spawned
    assert_eq!(plan(3, 0, 0, d.count, &p), (0, 1));
}

#[test]
fn a_villager_without_a_job_is_armed_first() {
    let p = ratio_only();
    // three villagers, one without a job: it takes up arms, none is spawned
    assert_eq!(plan(3, 0, 1, 1, &p), (1, 0));
    // four villagers without a job: arming one leaves three, which need one guard; no more
    assert_eq!(plan(4, 0, 4, 2, &p), (1, 0));
    // six villagers, two free: arming both leaves four, which still want two guards
    assert_eq!(plan(6, 0, 2, 2, &p), (2, 0));
    // seven villagers, one free: arming it leaves six, which want two guards; the second is spawned
    assert_eq!(plan(7, 0, 1, 3, &p), (1, 1));
}

#[test]
fn a_village_has_two_to_eight_guards_whatever_its_size() {
    let p = Params::default();
    for (people, want) in [(1, 2), (3, 2), (9, 3), (18, 6), (24, 8), (30, 8)] {
        let v = village(people, 0);
        assert_eq!(v.missing(&p), want);
        let d = due(v.missing(&p), v.missing(&p), None, 0, DAY, false);
        let (armed, spawned) = plan(people, 0, 0, d.count, &p);
        assert_eq!(armed + spawned, want, "{people} villagers");
    }
    // a village at the cap, or past it, gets none
    assert_eq!(village(30, 8).missing(&p), 0);
    assert_eq!(village(30, 10).missing(&p), 0);
    assert_eq!(plan(30, 8, 3, 1, &p), (0, 0));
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
fn only_a_grown_living_villager_without_a_job_is_a_candidate() {
    assert!(candidate(false, true, None));
    assert!(candidate(false, true, Some("minecraft:none")));
    assert!(candidate(false, true, Some("minecraft:nitwit")));
    assert!(!candidate(false, true, Some("minecraft:farmer")));
    assert!(!candidate(true, true, None));
    assert!(!candidate(false, false, None));
}
