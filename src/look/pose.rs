//! The guard's pose each frame (design D4), a pure function: our own code of vanilla's humanoid motion
//! (`HumanoidModel.setupAnim`: head, walk, idle sway, an item in a hand, the attack swing) and our own weapon pose:
//! the sword held low at rest, up and ready in a fight, and a swing that winds up overhead and strikes down (in the
//! spirit of vanilla's vindicator, with angles of our own). Death, sleep and upside down come from the model frame.
//! The eating pose goes over it (`eating`).

use std::f32::consts::PI;

use mod_api::PartPose;

/// What the pose is made from.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Frame {
    /// The head's turn from the body and its pitch, in degrees.
    pub head_yaw: f32,
    pub head_pitch: f32,
    /// The walk cycle: how far the legs have swung, and how fast (0 to 1).
    pub walk_pos: f32,
    pub walk_speed: f32,
    /// Ticks lived, for the idle sway.
    pub age: f32,
    /// The swing of the main arm, 0 to 1; 0 when it does not swing.
    pub attack: f32,
    pub aggressive: bool,
    /// An item in each hand.
    pub main_item: bool,
    pub off_item: bool,
    /// Asleep in a bed: the arms lie at the sides, no item is raised, nothing sways.
    pub sleeping: bool,
    /// How far the eating pose is in (0 to 1, `eating::weight`), and the ticks since the meal began.
    pub eat: f32,
    pub eat_ticks: f32,
}

/// The poses of the six top parts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Poses {
    pub head: PartPose,
    pub body: PartPose,
    pub right_arm: PartPose,
    pub left_arm: PartPose,
    pub right_leg: PartPose,
    pub left_leg: PartPose,
}

/// The rest pose, as the model is built (`model.rs`).
pub const REST: Poses = Poses {
    head: PartPose::offset(0.0, 1.0, 0.0),
    body: PartPose::ZERO,
    right_arm: PartPose::offset(-5.0, 2.0, 0.0),
    left_arm: PartPose::offset(5.0, 2.0, 0.0),
    right_leg: PartPose::offset(-1.9, 12.0, 0.0),
    left_leg: PartPose::offset(1.9, 12.0, 0.0),
};

const DEG: f32 = PI / 180.0;

/// `AnimationUtils.bobModelPart`: the slow sway of an arm.
fn bob(arm: &mut PartPose, age: f32, scale: f32) {
    arm.z_rot += scale * ((age * 0.09).cos() * 0.05 + 0.05);
    arm.x_rot += scale * (age * 0.067).sin() * 0.05;
}

/// The weapon arm's pitch while the weapon rests: held low, a little forward of the side (radians; a negative pitch
/// lifts the arm forward).
pub const LOW: f32 = -0.2;
/// The weapon arm's pitch while the guard is in a fight and not swinging: the sword up in front, ready.
pub const READY: f32 = -1.2;
/// How high the arm goes to wind up a swing, and where the strike ends (the arm nearly down again).
const WIND_UP: f32 = -1.75;
const STRIKE: f32 = -0.05;
/// The swing's three beats, as shares of its time: the wind-up ends, the strike lands.
const WIND_END: f32 = 0.25;
const STRIKE_AT: f32 = 0.55;

/// `smoothstep`: 0 to 1 with soft ends.
fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn mix(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * ease(t)
}

/// The pitch of the arm that holds the weapon (design D4): low at rest, up in front in a fight, and in a swing at
/// progress `swing` (0 to 1) it winds up overhead, strikes down and comes back to where it started.
pub fn weapon_pitch(aggressive: bool, swing: f32) -> f32 {
    let base = if aggressive { READY } else { LOW };
    if swing <= 0.0 || swing >= 1.0 {
        return base;
    }
    if swing < WIND_END {
        mix(base, WIND_UP, swing / WIND_END)
    } else if swing < STRIKE_AT {
        mix(WIND_UP, STRIKE, (swing - WIND_END) / (STRIKE_AT - WIND_END))
    } else {
        mix(STRIKE, base, (swing - STRIKE_AT) / (1.0 - STRIKE_AT))
    }
}

/// How far the sword leans toward the ground in the hand while it rests, in degrees; it stands upright in a fight.
pub const REST_TILT: f32 = 35.0;

/// The lean of the weapon in the hand for an arm at `pitch` (from [`weapon_pitch`]): [`REST_TILT`] at rest and less
/// the higher the arm is raised, none at [`READY`] and above.
pub fn weapon_tilt(pitch: f32) -> f32 {
    REST_TILT * ((pitch - READY) / (LOW - READY)).clamp(0.0, 1.0)
}

/// The pitch of the off hand's arm in a fight: held forward to carry a shield.
const GUARDING: f32 = -0.7;

/// The pose of `f`.
pub fn pose(f: &Frame) -> Poses {
    let mut p = REST;
    if f.sleeping {
        return p;
    }
    p.head.y_rot = f.head_yaw * DEG;
    p.head.x_rot = f.head_pitch * DEG;
    let swing = f.walk_pos * 0.6662;
    p.right_arm.x_rot = (swing + PI).cos() * f.walk_speed;
    p.left_arm.x_rot = swing.cos() * f.walk_speed;
    p.right_leg.x_rot = swing.cos() * 1.4 * f.walk_speed;
    p.left_leg.x_rot = (swing + PI).cos() * 1.4 * f.walk_speed;
    // an arm that holds something does not swing as wide as an empty one
    if f.main_item {
        p.right_arm.x_rot *= if f.aggressive { 0.0 } else { 0.4 };
    }
    if f.off_item {
        p.left_arm.x_rot = if f.aggressive {
            GUARDING
        } else {
            p.left_arm.x_rot * 0.4 + LOW
        };
    }
    if f.attack > 0.0 {
        attack(&mut p, f);
    }
    if f.main_item {
        p.right_arm.x_rot += weapon_pitch(f.aggressive, f.attack);
    }
    bob(&mut p.right_arm, f.age, 1.0);
    bob(&mut p.left_arm, f.age, -1.0);
    super::eating::apply(&mut p, f.eat, f.eat_ticks);
    p
}

/// The body's turn and the arms' reach in a swing at progress `f.attack`, as a person puts the weight behind a blow.
/// The weapon arm's pitch is [`weapon_pitch`]; an empty hand lifts and falls as one punch.
fn attack(p: &mut Poses, f: &Frame) {
    let t = f.attack;
    let turn = (t.sqrt() * PI * 2.0).sin() * 0.2;
    p.body.y_rot = turn;
    p.right_arm.z = turn.sin() * 5.0;
    p.right_arm.x = -turn.cos() * 5.0;
    p.left_arm.z = -turn.sin() * 5.0;
    p.left_arm.x = turn.cos() * 5.0;
    p.right_arm.y_rot += turn * 3.0;
    p.left_arm.y_rot += turn;
    p.left_arm.x_rot += turn;
    p.right_arm.z_rot += (t * PI).sin() * -0.4;
    if !f.main_item {
        let eased = 1.0 - (1.0 - t).powi(4);
        let dip = (t * PI).sin() * -(p.head.x_rot - 0.7) * 0.75;
        p.right_arm.x_rot -= (eased * PI).sin() * 1.2 + dip;
    }
}

/// Ticks a swing lasts (`LivingEntity.getCurrentSwingDuration` with no effects).
pub const SWING_TICKS: f32 = 6.0;

/// The swing's progress at `now` (ticks with the partial tick) of a swing that started at `start`; 0 when there is
/// none or it is over.
pub fn swing_progress(start: Option<f32>, now: f32) -> f32 {
    match start {
        Some(s) if now >= s && now - s < SWING_TICKS => (now - s) / SWING_TICKS,
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    #[test]
    fn a_sleeper_lies_in_the_rest_pose_whatever_it_holds() {
        let asleep = Frame {
            sleeping: true,
            head_yaw: 30.0,
            walk_pos: 2.0,
            walk_speed: 1.0,
            age: 77.0,
            aggressive: true,
            main_item: true,
            off_item: true,
            attack: 0.5,
            ..Frame::default()
        };
        assert_eq!(pose(&asleep), REST);
    }

    #[test]
    fn standing_still_is_the_rest_pose_but_for_the_sway() {
        let p = pose(&Frame::default());
        assert_eq!(p.head, REST.head);
        assert_eq!(p.right_leg, REST.right_leg);
        assert_eq!(p.left_leg, REST.left_leg);
        assert!(close(p.right_arm.z_rot, 0.1) && close(p.left_arm.z_rot, -0.1));
        assert!(close(p.right_arm.x_rot, 0.0));
    }

    #[test]
    fn the_legs_swing_opposite_and_the_arms_against_them() {
        let p = pose(&Frame {
            walk_pos: 1.0,
            walk_speed: 1.0,
            age: 0.0,
            ..Frame::default()
        });
        assert!(close(p.right_leg.x_rot, -p.left_leg.x_rot));
        assert!(p.right_leg.x_rot > 0.0);
        assert!(p.right_arm.x_rot < 0.0 && p.left_arm.x_rot > 0.0);
    }

    #[test]
    fn the_head_follows_its_turn_and_pitch() {
        let p = pose(&Frame {
            head_yaw: 90.0,
            head_pitch: -45.0,
            ..Frame::default()
        });
        assert!(close(p.head.y_rot, PI / 2.0) && close(p.head.x_rot, -PI / 4.0));
    }

    fn armed(aggressive: bool, attack: f32) -> Frame {
        Frame {
            main_item: true,
            aggressive,
            attack,
            ..Frame::default()
        }
    }

    #[test]
    fn a_calm_guard_holds_its_sword_low_and_a_fighting_one_raises_it() {
        assert!(close(weapon_pitch(false, 0.0), LOW));
        assert!(close(weapon_pitch(true, 0.0), READY));
        // the arm's pitch is the weapon's plus the idle sway of the arm
        let low = pose(&armed(false, 0.0)).right_arm.x_rot;
        let ready = pose(&armed(true, 0.0)).right_arm.x_rot;
        assert!((low - LOW).abs() < 0.1 && (ready - READY).abs() < 0.1, "{low} {ready}");
        assert!(ready < low);
    }

    #[test]
    fn a_guard_without_a_weapon_never_raises_an_arm() {
        let unarmed = Frame {
            aggressive: true,
            ..Frame::default()
        };
        assert!(pose(&unarmed).right_arm.x_rot.abs() < 0.1);
    }

    #[test]
    fn a_swing_winds_up_overhead_then_strikes_down_and_returns() {
        for aggressive in [false, true] {
            let base = weapon_pitch(aggressive, 0.0);
            let top = weapon_pitch(aggressive, WIND_END);
            let hit = weapon_pitch(aggressive, STRIKE_AT);
            assert!(close(top, WIND_UP) && close(hit, STRIKE));
            assert!(top < base, "the wind-up lifts the arm above where it was");
            assert!(hit > top + 1.0, "the strike brings it down");
            assert!(
                (weapon_pitch(aggressive, 0.999) - base).abs() < 0.01,
                "it ends where it began"
            );
            for i in 1..100 {
                let v = weapon_pitch(aggressive, i as f32 / 100.0);
                assert!((WIND_UP - 1e-4..=0.0).contains(&v), "{v} is out of range");
            }
        }
    }

    #[test]
    fn the_wind_up_rises_and_the_strike_falls_without_a_jump() {
        let mut last = weapon_pitch(true, 0.0);
        for i in 1..=100 {
            let v = weapon_pitch(true, i as f32 / 100.0);
            assert!((v - last).abs() < 0.2, "a jump at {i}: {last} to {v}");
            if i <= 25 {
                assert!(v <= last + 1e-5, "rising at {i}");
            } else if i <= 55 {
                assert!(v >= last - 1e-5, "falling at {i}");
            }
            last = v;
        }
    }

    #[test]
    fn the_sword_leans_when_low_and_stands_when_raised() {
        assert!(close(weapon_tilt(LOW), REST_TILT));
        assert!(close(weapon_tilt(READY), 0.0));
        assert!(close(weapon_tilt(WIND_UP), 0.0));
        let half = weapon_tilt((LOW + READY) / 2.0);
        assert!(half > 0.0 && half < REST_TILT);
        assert!(weapon_tilt(STRIKE) <= REST_TILT);
    }

    #[test]
    fn the_off_hand_carries_a_shield_forward_only_in_a_fight() {
        let mut f = armed(false, 0.0);
        f.off_item = true;
        let calm = pose(&f).left_arm.x_rot;
        f.aggressive = true;
        let fight = pose(&f).left_arm.x_rot;
        assert!(fight < calm - 0.2, "{calm} {fight}");
    }

    #[test]
    fn a_swing_turns_the_body_and_ends() {
        let p = pose(&Frame {
            attack: 0.1,
            ..Frame::default()
        });
        assert!(p.body.y_rot > 0.0);
        assert_eq!(swing_progress(None, 10.0), 0.0);
        assert_eq!(swing_progress(Some(10.0), 13.0), 0.5);
        assert_eq!(swing_progress(Some(10.0), 16.0), 0.0);
        assert_eq!(swing_progress(Some(10.0), 9.0), 0.0);
    }
}
