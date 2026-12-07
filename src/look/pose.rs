//! The guard's pose each frame (design D4), a pure function: our own code of vanilla's humanoid motion
//! (`HumanoidModel.setupAnim`: head, walk, idle sway, an item in a hand, the attack swing) and the original's raised
//! weapon while aggressive (`GuardModel.holdWeaponHigh`). Death, sleep and upside down come from the model frame.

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

/// The pose of `f`.
pub fn pose(f: &Frame) -> Poses {
    let mut p = REST;
    p.head.y_rot = f.head_yaw * DEG;
    p.head.x_rot = f.head_pitch * DEG;
    let swing = f.walk_pos * 0.6662;
    p.right_arm.x_rot = (swing + PI).cos() * f.walk_speed;
    p.left_arm.x_rot = swing.cos() * f.walk_speed;
    p.right_leg.x_rot = swing.cos() * 1.4 * f.walk_speed;
    p.left_leg.x_rot = (swing + PI).cos() * 1.4 * f.walk_speed;
    // `ArmPose.ITEM`: an arm that holds something is held a little forward.
    if f.main_item {
        p.right_arm.x_rot = p.right_arm.x_rot * 0.5 - PI / 10.0;
    }
    if f.off_item {
        p.left_arm.x_rot = p.left_arm.x_rot * 0.5 - PI / 10.0;
    }
    if f.attack > 0.0 {
        attack(&mut p, f.attack);
    }
    bob(&mut p.right_arm, f.age, 1.0);
    bob(&mut p.left_arm, f.age, -1.0);
    if f.aggressive && f.main_item && f.attack <= 0.0 {
        p.right_arm.x_rot = -1.8;
    }
    p
}

/// `HumanoidModel.setupAttackAnimation` for a right-handed swing at progress `t` (0 to 1).
fn attack(p: &mut Poses, t: f32) {
    let turn = (t.sqrt() * PI * 2.0).sin() * 0.2;
    p.body.y_rot = turn;
    p.right_arm.z = turn.sin() * 5.0;
    p.right_arm.x = -turn.cos() * 5.0;
    p.left_arm.z = -turn.sin() * 5.0;
    p.left_arm.x = turn.cos() * 5.0;
    p.right_arm.y_rot += turn;
    p.left_arm.y_rot += turn;
    p.left_arm.x_rot += turn;
    let eased = 1.0 - (1.0 - t).powi(4);
    let lift = (eased * PI).sin();
    let dip = (t * PI).sin() * -(p.head.x_rot - 0.7) * 0.75;
    p.right_arm.x_rot -= lift * 1.2 + dip;
    p.right_arm.y_rot += turn * 2.0;
    p.right_arm.z_rot += (t * PI).sin() * -0.4;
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

    #[test]
    fn an_aggressive_guard_raises_its_weapon_but_not_while_it_swings() {
        let calm = Frame {
            main_item: true,
            ..Frame::default()
        };
        let angry = Frame {
            aggressive: true,
            ..calm
        };
        assert!(close(pose(&angry).right_arm.x_rot, -1.8));
        assert!(!close(pose(&calm).right_arm.x_rot, -1.8));
        let swinging = Frame { attack: 0.5, ..angry };
        assert!(!close(pose(&swinging).right_arm.x_rot, -1.8));
        let unarmed = Frame {
            main_item: false,
            ..angry
        };
        assert!(!close(pose(&unarmed).right_arm.x_rot, -1.8));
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
