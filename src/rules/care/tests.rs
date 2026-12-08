use super::*;

const P: CareParams = CareParams {
    interval: 80,
    cleric_range: 8.0,
    cleric_heal: 4.0,
    cleric_per_day: 3,
    smith_range: 8.0,
    smith_repair: 25,
    smith_per_day: 2,
    rest_after: 600,
    rest_heal: 1.0,
    rest_interval: 200,
};

fn hurt_near_cleric() -> Near {
    Near {
        hurt: true,
        cleric: true,
        ..Near::default()
    }
}

#[test]
fn a_hurt_guard_near_a_cleric_is_healed_each_round() {
    let mut l = Ledger::default();
    l.hurt(1, 100);
    assert_eq!(l.plan(1, 100, hurt_near_cleric(), &P).cleric_heal, 4.0);
    // the next round is not due yet
    assert!(l.plan(1, 150, hurt_near_cleric(), &P).is_none());
    assert_eq!(l.plan(1, 180, hurt_near_cleric(), &P).cleric_heal, 4.0);
}

#[test]
fn no_cleric_or_no_hurt_means_no_heal() {
    let mut l = Ledger::default();
    l.hurt(1, 100);
    let far = Near {
        hurt: true,
        ..Near::default()
    };
    assert!(l.plan(1, 100, far, &P).is_none());
    let whole = Near {
        cleric: true,
        ..Near::default()
    };
    assert!(l.plan(1, 100, whole, &P).is_none());
}

#[test]
fn a_cleric_heals_a_guard_only_so_often_in_a_day() {
    let mut l = Ledger::default();
    let mut healed = 0;
    for round in 0..10 {
        if l.plan(1, 100 + round * 80, hurt_near_cleric(), &P).cleric_heal > 0.0 {
            healed += 1;
        }
    }
    assert_eq!(healed, 3);
    // the next day the limit is new
    assert_eq!(l.plan(1, DAY_TICKS + 5, hurt_near_cleric(), &P).cleric_heal, 4.0);
}

#[test]
fn limits_are_for_each_guard() {
    let mut l = Ledger::default();
    for round in 0..5 {
        l.plan(1, 100 + round * 80, hurt_near_cleric(), &P);
    }
    assert_eq!(l.plan(2, 600, hurt_near_cleric(), &P).cleric_heal, 4.0);
}

#[test]
fn a_smith_repairs_damaged_gear_with_its_own_limit() {
    let mut l = Ledger::default();
    let at_smith = Near {
        smith: true,
        gear_damaged: true,
        ..Near::default()
    };
    assert_eq!(l.plan(1, 100, at_smith, &P).smith_repair, 25);
    assert_eq!(l.plan(1, 180, at_smith, &P).smith_repair, 25);
    assert!(l.plan(1, 260, at_smith, &P).is_none());
    let sound = Near {
        smith: true,
        ..Near::default()
    };
    assert!(l.plan(2, 100, sound, &P).is_none());
}

#[test]
fn cleric_and_smith_work_in_the_same_round() {
    let mut l = Ledger::default();
    let both = Near {
        hurt: true,
        cleric: true,
        smith: true,
        gear_damaged: true,
    };
    let care = l.plan(1, 100, both, &P);
    assert_eq!((care.cleric_heal, care.smith_repair), (4.0, 25));
}

#[test]
fn a_guard_rests_only_after_a_quiet_while() {
    let mut l = Ledger::default();
    let hurt = Near {
        hurt: true,
        ..Near::default()
    };
    l.hurt(1, 1000);
    assert!(l.plan(1, 1300, hurt, &P).is_none());
    assert!(l.plan(1, 1599, hurt, &P).is_none());
    assert_eq!(l.plan(1, 1600, hurt, &P).rest_heal, 1.0);
    // the next rest heal waits for its interval
    assert!(l.plan(1, 1700, hurt, &P).is_none());
    assert_eq!(l.plan(1, 1800, hurt, &P).rest_heal, 1.0);
    // a new hit starts the quiet again
    l.hurt(1, 1900);
    assert!(l.plan(1, 2400, hurt, &P).is_none());
}

#[test]
fn a_guard_not_hurt_for_ten_seconds_heals_to_full() {
    // only a hurt in the last 10 s stops the rest: a target, its own blows, sleep or the watch do not (the care
    // books know nothing of them); the default heals 1 each 4 seconds after 10 quiet seconds, 20 health in 80 s
    let d = CareParams::default();
    let calm = Near {
        hurt: true,
        ..Near::default()
    };
    let mut l = Ledger::default();
    l.hurt(1, 0);
    let mut health = 4.0;
    let mut t = 0;
    while health < 24.0 {
        t += 20;
        health += l.plan(1, t, calm, &d).rest_heal;
    }
    assert_eq!(t, 200 + 19 * 80);
}

#[test]
fn a_whole_guard_does_not_rest() {
    let mut l = Ledger::default();
    assert!(l.plan(1, 5000, Near::default(), &P).is_none());
}

#[test]
fn the_ledger_forgets_guards_that_are_gone() {
    let mut l = Ledger::default();
    l.plan(1, 100, hurt_near_cleric(), &P);
    l.plan(2, 100, hurt_near_cleric(), &P);
    l.retain(&[2]);
    assert_eq!(l.guards.len(), 1);
    assert!(l.guards.contains_key(&2));
}

#[test]
fn repair_never_goes_below_zero_damage() {
    assert_eq!(repaired(100, 25), 75);
    assert_eq!(repaired(10, 25), 0);
}

#[test]
fn the_smith_professions() {
    assert!(is_smith("minecraft:toolsmith"));
    assert!(is_smith("minecraft:weaponsmith"));
    assert!(is_smith("minecraft:armorer"));
    assert!(!is_smith("minecraft:cleric"));
    assert!(!is_smith("minecraft:farmer"));
}

#[test]
fn guards_within_range_answer_nearest_first() {
    let guards = [(1, [10.0, 64.0, 0.0]), (2, [3.0, 64.0, 0.0]), (3, [90.0, 64.0, 0.0])];
    assert_eq!(alerted([0.0, 64.0, 0.0], &guards, 32.0), vec![2, 1]);
    assert!(alerted([0.0, 64.0, 0.0], &guards, 0.0).is_empty());
    assert!(alerted([0.0, 64.0, 0.0], &[], 32.0).is_empty());
}

#[test]
fn rest_grows_with_the_levelled_max_health() {
    assert_eq!(rest_amount(1.0, 24.0, 24.0), 1.0);
    assert_eq!(rest_amount(1.0, 48.0, 24.0), 2.0);
    // a lower max (a config of less health) never rests slower than the setting
    assert_eq!(rest_amount(1.0, 20.0, 24.0), 1.0);
}
