use super::*;

const P: HomeParams = HomeParams {
    radius: 32.0,
    margin: 8.0,
    leash: 48.0,
    threat: 8.0,
    give_up: 100,
    moved: 1.5,
    reach_above: 2.5,
    patrol: 400,
};
const HOME: [f64; 3] = [0.0, 64.0, 0.0];

fn at(x: f64, z: f64) -> [f64; 3] {
    [x, 64.0, z]
}

fn foe(x: f64, aim: Aim) -> Foe {
    Foe {
        pos: at(x, 0.0),
        aim,
        neutral: false,
    }
}

fn neutral(x: f64, aim: Aim) -> Foe {
    Foe {
        neutral: true,
        ..foe(x, aim)
    }
}

#[test]
fn a_hostile_far_outside_the_village_is_left_alone() {
    // 50 blocks out, past the area and the leash
    assert_eq!(rank(&foe(50.0, Aim::Other), HOME, &[], &P), None);
    // 45 blocks out: inside the leash, but outside the area and harming nobody
    assert_eq!(rank(&foe(45.0, Aim::Other), HOME, &[], &P), None);
    // even one that hunts a villager is not chased past the leash
    assert_eq!(rank(&foe(60.0, Aim::Villager), HOME, &[], &P), None);
}

#[test]
fn a_hostile_in_the_area_or_the_margin_is_fought() {
    assert_eq!(rank(&foe(20.0, Aim::Other), HOME, &[], &P), Some(2));
    assert_eq!(rank(&foe(39.0, Aim::Other), HOME, &[], &P), Some(2));
}

#[test]
fn a_hostile_that_threatens_someone_is_fought_up_to_the_leash() {
    assert_eq!(rank(&foe(45.0, Aim::Villager), HOME, &[], &P), Some(0));
    assert_eq!(rank(&foe(45.0, Aim::Guard), HOME, &[], &P), Some(2));
    assert_eq!(rank(&foe(45.0, Aim::Other), HOME, &[at(40.0, 0.0)], &P), Some(1));
}

#[test]
fn the_ground_distance_counts_not_the_height() {
    let high = Foe {
        pos: [30.0, 100.0, 0.0],
        aim: Aim::Other,
        neutral: false,
    };
    assert_eq!(rank(&high, HOME, &[], &P), Some(2));
}

#[test]
fn a_hostile_at_a_villager_comes_before_the_nearest_one() {
    let foes = [foe(3.0, Aim::Other), foe(25.0, Aim::Villager), foe(15.0, Aim::Other)];
    assert_eq!(choose(HOME, HOME, &foes, &[], &P), Some((1, 0)));
}

#[test]
fn a_hostile_near_a_villager_comes_before_one_near_the_guard() {
    let foes = [foe(3.0, Aim::Other), foe(25.0, Aim::Other)];
    assert_eq!(choose(HOME, HOME, &foes, &[at(28.0, 0.0)], &P), Some((1, 1)));
}

#[test]
fn among_equals_the_nearest_to_the_guard_wins() {
    let foes = [foe(-20.0, Aim::Other), foe(10.0, Aim::Other)];
    assert_eq!(choose(at(5.0, 0.0), HOME, &foes, &[], &P), Some((1, 2)));
    assert_eq!(choose(at(-15.0, 0.0), HOME, &foes, &[], &P), Some((0, 2)));
    assert_eq!(choose(HOME, HOME, &[foe(60.0, Aim::Other)], &[], &P), None);
}

#[test]
fn a_guard_switches_only_for_a_more_urgent_hostile() {
    assert!(keep(Some(2), Some(2)));
    assert!(keep(Some(1), Some(2)));
    assert!(!keep(Some(2), Some(0)));
    assert!(keep(Some(2), None));
    assert!(!keep(None, Some(2)));
}

#[test]
fn a_guard_past_the_leash_walks_back_into_the_village() {
    assert!(!returning(at(40.0, 0.0), HOME, false, &P));
    assert!(returning(at(49.0, 0.0), HOME, false, &P));
    // once walking back, it goes on until it is within half the radius
    assert!(returning(at(30.0, 0.0), HOME, true, &P));
    assert!(!returning(at(15.0, 0.0), HOME, true, &P));
}

#[test]
fn an_idle_guard_out_of_the_village_has_strayed() {
    assert!(!strayed(at(20.0, 20.0), HOME, &P));
    assert!(strayed(at(30.0, 30.0), HOME, &P));
}

#[test]
fn a_guard_gives_up_a_target_it_cannot_get_nearer_to() {
    let (c, gave) = chase(None, 7, 10.0, 0, &P);
    assert!(!gave);
    // it gets nearer: the clock starts over
    let (c, gave) = chase(Some(c), 7, 8.0, 60, &P);
    assert!(!gave && c.since == 60);
    // it stays at 8 blocks (across water) for 100 ticks
    let (c, gave) = chase(Some(c), 7, 8.2, 120, &P);
    assert!(!gave);
    assert!(chase(Some(c), 7, 7.9, 160, &P).1);
    // a new target is a new chase
    assert!(!chase(Some(c), 9, 8.0, 500, &P).1);
}

#[test]
fn a_patrol_point_lies_beside_a_villager() {
    assert_eq!(patrol_point(&[], 3), None);
    let v = [at(10.0, 0.0), at(-10.0, 5.0)];
    for seed in 0..40 {
        let p = patrol_point(&v, seed).unwrap();
        assert!(v.iter().any(|v| (flat(*v, p) - 3.0).abs() < 1e-9));
    }
}

#[test]
fn the_look_angles_follow_minecraft() {
    let (yaw, pitch) = look_angles(at(0.0, 0.0), at(0.0, 5.0));
    assert!(yaw.abs() < 1e-4 && pitch.abs() < 1e-4, "south is yaw 0");
    let (yaw, _) = look_angles(at(0.0, 0.0), at(-5.0, 0.0));
    assert!((yaw - 90.0).abs() < 1e-4, "west is yaw 90");
    let (_, pitch) = look_angles([0.0, 0.0, 0.0], [0.0, 5.0, 5.0]);
    assert!((pitch + 45.0).abs() < 1e-4, "up is a negative pitch");
}

#[test]
fn a_hostile_given_up_is_passed_over_until_it_moves() {
    let i = Ignored {
        id: 3,
        pos: at(12.0, 0.0),
    };
    // it stays where it was: passed over, however near the guard comes, for ever
    assert!(still_ignored(&i, at(12.0, 0.0), Aim::Other, &P));
    assert!(still_ignored(&i, at(13.0, 0.5), Aim::Other, &P));
    // it moves 2 blocks: taken again
    assert!(!still_ignored(&i, at(12.0, 2.0), Aim::Other, &P));
    // it comes down from its pillar
    assert!(!still_ignored(&i, [12.0, 61.0, 0.0], Aim::Other, &P));
    // it attacks a villager or a guard: taken again
    assert!(!still_ignored(&i, at(12.0, 0.0), Aim::Villager, &P));
    assert!(!still_ignored(&i, at(12.0, 0.0), Aim::Guard, &P));
}

#[test]
fn the_list_of_hostiles_given_up_stays_small() {
    let mut list = Vec::new();
    for id in 0..40 {
        ignore(&mut list, Ignored { id, pos: HOME });
    }
    assert_eq!(list.len(), IGNORED_MAX);
    assert_eq!(list[0].id, 40 - IGNORED_MAX as u32, "the oldest go first");
    // the same mob again is one entry, moved to the end
    ignore(
        &mut list,
        Ignored {
            id: 30,
            pos: at(1.0, 0.0),
        },
    );
    assert_eq!(list.len(), IGNORED_MAX);
    assert_eq!(list.last().unwrap().pos, at(1.0, 0.0));
}

#[test]
fn a_flier_above_the_sword_is_out_of_reach() {
    let guard = at(0.0, 0.0);
    assert!(out_of_reach(guard, [0.0, 70.0, 0.0], false, &P));
    assert!(
        !out_of_reach(guard, [0.0, 66.0, 0.0], false, &P),
        "a jump is within reach"
    );
    // on the ground (a pillar, a roof): the chase decides
    assert!(!out_of_reach(guard, [0.0, 70.0, 0.0], true, &P));
}

#[test]
fn a_neutral_mob_is_fought_only_while_it_attacks_someone() {
    // an enderman walking through the village is left alone
    assert_eq!(rank(&neutral(5.0, Aim::Other), HOME, &[at(5.0, 0.0)], &P), None);
    // one that attacks a villager, a guard or a player in the village is fought
    assert_eq!(rank(&neutral(20.0, Aim::Villager), HOME, &[], &P), Some(0));
    assert_eq!(rank(&neutral(20.0, Aim::Guard), HOME, &[], &P), Some(2));
    assert_eq!(rank(&neutral(20.0, Aim::Player), HOME, &[], &P), Some(2));
    // a player's fight outside the village is not the guards'
    assert_eq!(rank(&neutral(45.0, Aim::Player), HOME, &[], &P), None);
    // a hostile one that attacks a player counts as any hostile
    assert_eq!(rank(&foe(20.0, Aim::Player), HOME, &[], &P), Some(2));
}
