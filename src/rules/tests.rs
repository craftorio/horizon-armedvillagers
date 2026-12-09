use super::*;

fn v(id: u32, key: Option<[i32; 3]>, pos: [f64; 3]) -> Villager {
    Villager { id, key, pos }
}

/// What one `arm` pass does to a mob's two selectors: append the goals the
/// kinds read back missing, as `server::arm` does through the host.
fn arm_once(goals: &mut Vec<&'static str>, targets: &mut Vec<&'static str>) {
    let missing = missing_goals(goals, targets);
    if missing.melee {
        goals.push(MELEE_GOAL);
    }
    if missing.hurt_by_target {
        targets.push(HURT_BY_TARGET_GOAL);
    }
    if missing.old_nearest_target {
        targets.retain(|t| *t != NEAREST_TARGET_GOAL);
    }
}

#[test]
fn repeated_arming_leaves_goal_counts_stable() {
    let mut goals: Vec<&'static str> = Vec::new();
    let mut targets: Vec<&'static str> = Vec::new();

    arm_once(&mut goals, &mut targets);
    assert_eq!((goals.len(), targets.len()), (1, 1));
    assert_eq!(missing_goals(&goals, &targets), MissingGoals::default());

    // The tick re-arms every live guard every tick: a thousand ticks must
    // not add a single goal. This is the regression the review asked for.
    for _ in 0..1000 {
        arm_once(&mut goals, &mut targets);
    }
    assert_eq!((goals.len(), targets.len()), (1, 1));
}

#[test]
fn a_reloaded_chunk_gets_its_goals_back() {
    // A chunk reload rebuilds both selectors empty, so arming adds them
    // once more rather than treating the guard as already armed.
    let mut goals: Vec<&'static str> = Vec::new();
    let mut targets: Vec<&'static str> = Vec::new();
    assert_eq!(
        missing_goals(&goals, &targets),
        MissingGoals {
            melee: true,
            hurt_by_target: true,
            old_nearest_target: false
        }
    );
    arm_once(&mut goals, &mut targets);
    arm_once(&mut goals, &mut targets);
    assert_eq!((goals.len(), targets.len()), (1, 1));
}

#[test]
fn a_guard_of_an_older_version_loses_its_nearest_target_goal() {
    let mut goals = vec![MELEE_GOAL];
    let mut targets = vec![NEAREST_TARGET_GOAL];
    arm_once(&mut goals, &mut targets);
    assert_eq!(goals, vec![MELEE_GOAL]);
    assert_eq!(targets, vec![HURT_BY_TARGET_GOAL]);
}

#[test]
fn a_remembered_key_round_trips_through_tags() {
    let tags = ["armed_villagers:guard", "gv:p:104", "gv:q:64", "gv:r:100"];
    assert_eq!(remembered_from_tags(tags), Some([104, 64, 100]));
}

#[test]
fn a_mixed_key_is_forgotten_rather_than_guessed() {
    // The old coordinate tags were never removed, so both villages were
    // readable at once. That is not a key; the guard is regrouped instead.
    let tags = ["gv:p:104", "gv:q:64", "gv:r:100", "gv:p:900"];
    assert_eq!(remembered_from_tags(tags), None);
    // A repeated identical value is still one key.
    let tags = ["gv:p:104", "gv:q:64", "gv:r:100", "gv:p:104"];
    assert_eq!(remembered_from_tags(tags), Some([104, 64, 100]));
}

#[test]
fn an_incomplete_or_unparsable_key_is_forgotten() {
    assert_eq!(remembered_from_tags(["gv:p:104", "gv:q:64"]), None);
    assert_eq!(remembered_from_tags(["gv:p:104", "gv:q:x", "gv:r:100"]), None);
    assert_eq!(remembered_from_tags(Vec::<&str>::new()), None);
    // Tags that are not key tags are ignored, not fatal.
    assert_eq!(remembered_from_tags(["armed_villagers:guard", "gv:heir"]), None);
}

#[test]
fn only_the_three_axis_tags_are_key_tags() {
    assert!(is_key_tag("gv:p:0"));
    assert!(is_key_tag("gv:q:-2147483648"));
    assert!(is_key_tag("gv:r:12"));
    assert!(!is_key_tag("gv:heir"));
    assert!(!is_key_tag("armed_villagers:guard"));
}

#[test]
fn one_guard_for_every_three_villagers() {
    let p = Params {
        min_per_village: 0,
        ..Params::default()
    };
    let counts = [
        (0, 0),
        (1, 1),
        (2, 1),
        (3, 1),
        (4, 2),
        (5, 2),
        (6, 2),
        (7, 3),
        (8, 3),
        (12, 4),
    ];
    for (villagers, guards) in counts {
        assert_eq!(guards_for(villagers, &p), guards, "{villagers} villagers");
    }
}

#[test]
fn the_ratio_follows_the_params() {
    let two_in_three = Params {
        guards: 2,
        villagers: 3,
        ..Params::default()
    };
    assert_eq!(guards_for(3, &two_in_three), 2);
    assert_eq!(guards_for(4, &two_in_three), 3);
    assert_eq!(guards_for(8, &two_in_three), 6);
    let none = Params {
        guards: 0,
        ..Params::default()
    };
    assert_eq!(guards_for(12, &none), 0);
}

#[test]
fn a_village_has_at_least_two_guards_and_at_most_eight() {
    let p = Params::default();
    assert_eq!(guards_for(0, &p), 0);
    assert_eq!(guards_for(1, &p), 2);
    assert_eq!(guards_for(3, &p), 2);
    assert_eq!(guards_for(9, &p), 3);
    assert_eq!(guards_for(18, &p), 6);
    assert_eq!(guards_for(24, &p), 8);
    assert_eq!(guards_for(30, &p), 8);
    // a village that has more keeps them: none are missing, none are added
    let mut village = Village::new([0, 64, 0], true);
    for i in 0..30 {
        village.add(v(i, None, [0.0; 3]));
    }
    village.guards = (100..110).map(|i| v(i, None, [0.0; 3])).collect();
    assert_eq!(village.missing(&p), 0);
}

#[test]
fn every_second_guard_carries_a_shield() {
    assert_eq!(off_hand(5), Some(SHIELD));
    assert_eq!(off_hand(4), None);
    assert_eq!((0..30).filter(|&id| off_hand(id).is_some()).count(), 15);
}

#[test]
fn neighbours_that_claimed_different_points_are_one_village() {
    let mut villages = vec![
        Village {
            key: [100, 64, 100],
            own: false,
            regular: vec![v(1, None, [100.0, 64.0, 100.0])],
            guards: vec![],
        },
        Village {
            key: [104, 64, 100],
            own: false,
            regular: vec![v(2, None, [104.0, 64.0, 100.0])],
            guards: vec![],
        },
        Village {
            key: [108, 64, 104],
            own: false,
            regular: vec![v(3, None, [108.0, 64.0, 104.0])],
            guards: vec![],
        },
        Village {
            key: [112, 64, 108],
            own: false,
            regular: vec![v(4, None, [112.0, 64.0, 108.0])],
            guards: vec![],
        },
    ];
    merge_neighbours(&mut villages, &Params::default());
    assert_eq!(villages.len(), 1);
    assert_eq!(villages[0].regular.len(), 4);
    assert_eq!(villages[0].missing(&Params::default()), 2);
}

#[test]
fn villages_apart_stay_apart() {
    let mut villages = vec![
        Village {
            key: [0, 64, 0],
            own: false,
            regular: vec![v(1, None, [0.0, 64.0, 0.0])],
            guards: vec![],
        },
        Village {
            key: [200, 64, 0],
            own: false,
            regular: vec![v(2, None, [200.0, 64.0, 0.0])],
            guards: vec![],
        },
    ];
    merge_neighbours(&mut villages, &Params::default());
    assert_eq!(villages.len(), 2);
}

#[test]
fn village_name_independent_of_mob_order() {
    let a = [104i32, 64, 100];
    let b = [100i32, 64, 100];
    let mk = |order: &[[i32; 3]]| {
        let mut vs: Vec<Village> = order.iter().map(|k| Village::new(*k, false)).collect();
        for (i, k) in order.iter().enumerate() {
            vs[i].add(v(i as u32 + 1, None, [k[0] as f64, k[1] as f64, k[2] as f64]));
        }
        merge_neighbours(&mut vs, &Params::default());
        vs[0].key
    };
    assert_eq!(mk(&[a, b]), mk(&[b, a]));
    assert_eq!(mk(&[a, b]), b);
}

#[test]
fn surplus_guard_lends_before_hiring() {
    let mut villages = vec![
        Village {
            key: [0, 64, 0],
            own: false,
            regular: (1..=6).map(|i| v(i, None, [(i - 1) as f64, 64.0, 0.0])).collect(),
            guards: (1000..1004).map(|i| v(i, None, [0.0, 64.0, 0.0])).collect(),
        },
        Village {
            key: [20, 64, 0],
            own: false,
            regular: (20..=25)
                .map(|i| v(i, None, [20.0 + (i - 20) as f64, 64.0, 0.0]))
                .collect(),
            guards: vec![],
        },
    ];
    let p = Params::default();
    rebalance(&mut villages, &p);
    assert_eq!(villages[0].guards.len(), 2);
    assert_eq!(villages[1].guards.len(), 2);
    assert_eq!(villages[0].missing(&p) + villages[1].missing(&p), 0);
}

#[test]
fn a_guard_walking_to_bed_still_belongs_to_its_village() {
    let mut villages = vec![Village::new([100, 64, 100], false), Village::new([400, 64, 100], false)];
    villages[0].add(v(1, None, [100.0, 64.0, 100.0]));
    villages[1].add(v(2, None, [400.0, 64.0, 100.0]));
    assert_eq!(
        village_for([140.0, 64.0, 100.0], Some([100, 64, 100]), &villages),
        Some(0)
    );
    assert_eq!(village_for([420.0, 64.0, 110.0], None, &villages), Some(1));
    assert_eq!(village_for([0.0, 0.0, 0.0], None, &[]), None);
}

#[test]
fn grouping_creates_expected_guard_shortage() {
    let regular: Vec<Villager> = (0..8)
        .map(|i| v(i, Some([100 + i as i32, 64, 100]), [100.0 + i as f64, 64.0, 100.0]))
        .collect();
    let villages = group_villages(regular, vec![], &|_| None, &Params::default());
    assert_eq!(villages.len(), 1);
    assert_eq!(villages[0].missing(&Params::default()), 3);
}

#[test]
fn a_new_guard_stands_where_a_villager_stands() {
    let mut village = Village::new([0, 64, 0], true);
    assert_eq!(spawn_point(&village, 0), village.centre());
    village.add(v(1, None, [4.0, 64.0, 0.0]));
    village.add(v(2, None, [-4.0, 70.0, 2.0]));
    assert_eq!(spawn_point(&village, 0), [4.0, 64.0, 0.0]);
    assert_eq!(spawn_point(&village, 1), [-4.0, 70.0, 2.0]);
    assert_eq!(spawn_point(&village, 2), [4.0, 64.0, 0.0]);
}
