//! A guard's eating pose (change `guard-eating`), a pure function of the frame. Vanilla has no third-person pose
//! for eating, so the arm with the bread takes the angles of vanilla's horn pose (`HumanoidModel`, `TOOT_HORN`:
//! the item raised to the mouth, turned in toward it), and it bobs in vanilla's first-person eating rhythm
//! (`ItemInHandRenderer.applyEatTransform`: `|cos(t / 4 * PI)|`, a beat every 4 ticks until 80% of the use).

use std::f32::consts::PI;

use super::pose::Poses;
use crate::rules::eat::EAT_TICKS;

/// `HumanoidModel`'s horn pose: the arm's pitch below the head's (85 degrees) and its turn in toward the mouth
/// (30 degrees).
const HORN_PITCH: f32 = 1.483_529_8;
const HORN_YAW: f32 = PI / 6.0;
/// The guard's hand comes this much lower than the horn's, so the bread is at the mouth under the big nose and not
/// before the eyes (seen in game, 2026-12-09).
const MOUTH_DROP: f32 = 0.25;
/// The head's pitch is clamped as the horn pose clamps it.
const HEAD_LIMIT: f32 = 1.2;
/// How far the arm lifts and the head nods on a beat, in radians.
const ARM_BOB: f32 = 0.18;
const HEAD_BOB: f32 = 0.08;
/// The share of the meal that bobs (vanilla: 0.8).
const BOB_UNTIL: f32 = 0.8;
/// Ticks the arm takes to come up to the mouth, and to go back when the meal is eaten.
pub const BLEND_IN: f32 = 3.0;
pub const BLEND_OUT: f32 = 5.0;

/// The bob `ticks` into a meal, 0 to 1.
pub fn bob(ticks: f32) -> f32 {
    if ticks < 0.0 || ticks >= BOB_UNTIL * EAT_TICKS as f32 {
        return 0.0;
    }
    (ticks / 4.0 * PI).cos().abs()
}

/// How far the eating pose is in at `now` (0 to 1, eased) of a meal begun at `start` and, when it was eaten, ended
/// at `end`, and the ticks since it began. No meal: 0.
pub fn weight(start: Option<f32>, end: Option<f32>, now: f32) -> (f32, f32) {
    let Some(s) = start else { return (0.0, 0.0) };
    let ticks = (now - s).max(0.0);
    let into = (ticks / BLEND_IN).clamp(0.0, 1.0);
    let out = end.map_or(1.0, |e| 1.0 - ((now - e) / BLEND_OUT).clamp(0.0, 1.0));
    let t = into.min(out);
    (t * t * (3.0 - 2.0 * t), ticks)
}

fn mix(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * t
}

/// Puts the eating pose over `p` by `w` (0 to 1), `ticks` into the meal: the main (right) arm raises the bread to the
/// mouth and bobs, the head nods with it. The other arm keeps its shield.
pub fn apply(p: &mut Poses, w: f32, ticks: f32) {
    if w <= 0.0 {
        return;
    }
    let b = bob(ticks);
    let pitch = p.head.x_rot.clamp(-HEAD_LIMIT, HEAD_LIMIT) - HORN_PITCH + MOUTH_DROP - ARM_BOB * b;
    let yaw = p.head.y_rot - HORN_YAW;
    let arm = &mut p.right_arm;
    arm.x_rot = mix(arm.x_rot, pitch, w);
    arm.y_rot = mix(arm.y_rot, yaw, w);
    arm.z_rot = mix(arm.z_rot, 0.0, w);
    p.head.x_rot += HEAD_BOB * b * w;
}

#[cfg(test)]
mod tests {
    use super::super::pose::{self, Frame, LOW, REST};
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn the_bob_beats_every_4_ticks_and_stops_near_the_end() {
        for k in 0..6 {
            let t = k as f32 * 4.0;
            assert!(close(bob(t), 1.0), "a beat at {t}");
            assert!(close(bob(t + 2.0), 0.0), "a rest at {}", t + 2.0);
        }
        assert_eq!(bob(25.6), 0.0);
        assert_eq!(bob(30.0), 0.0);
        assert_eq!(bob(-1.0), 0.0);
    }

    #[test]
    fn the_pose_blends_in_holds_and_blends_back() {
        assert_eq!(weight(None, None, 50.0), (0.0, 0.0));
        let (w, t) = weight(Some(10.0), None, 10.0);
        assert!(close(w, 0.0) && close(t, 0.0));
        assert!(weight(Some(10.0), None, 11.5).0 > 0.3);
        assert!(close(weight(Some(10.0), None, 13.0).0, 1.0));
        assert!(close(weight(Some(10.0), None, 30.0).1, 20.0));
        // eaten at 42: back over BLEND_OUT ticks
        assert!(close(weight(Some(10.0), Some(42.0), 42.0).0, 1.0));
        let mid = weight(Some(10.0), Some(42.0), 44.5).0;
        assert!(mid > 0.1 && mid < 0.9, "{mid}");
        assert!(close(weight(Some(10.0), Some(42.0), 47.0).0, 0.0));
    }

    fn eating(w: f32, ticks: f32, head_pitch: f32) -> Poses {
        pose::pose(&Frame {
            main_item: true,
            off_item: true,
            head_pitch,
            eat: w,
            eat_ticks: ticks,
            ..Frame::default()
        })
    }

    #[test]
    fn the_bread_arm_rises_to_the_mouth_with_the_horn_angles() {
        // a rest between two beats: no bob
        let p = eating(1.0, 2.0, 0.0);
        assert!(
            close(p.right_arm.x_rot, MOUTH_DROP - HORN_PITCH),
            "{}",
            p.right_arm.x_rot
        );
        assert!(close(p.right_arm.y_rot, -HORN_YAW));
        assert!(close(p.right_arm.z_rot, 0.0));
        // it follows the head's pitch, within the horn's limit
        let down = eating(1.0, 2.0, 30.0);
        assert!(close(
            down.right_arm.x_rot,
            30f32.to_radians() + MOUTH_DROP - HORN_PITCH
        ));
        let far = eating(1.0, 2.0, 89.0);
        assert!(close(far.right_arm.x_rot, HEAD_LIMIT + MOUTH_DROP - HORN_PITCH));
    }

    #[test]
    fn a_beat_lifts_the_arm_and_nods_the_head() {
        let rest = eating(1.0, 2.0, 0.0);
        let beat = eating(1.0, 4.0, 0.0);
        assert!(close(beat.right_arm.x_rot, rest.right_arm.x_rot - ARM_BOB));
        assert!(close(beat.head.x_rot, rest.head.x_rot + HEAD_BOB));
    }

    #[test]
    fn the_shield_hand_and_the_legs_do_not_eat() {
        let calm = eating(0.0, 0.0, 0.0);
        let eat = eating(1.0, 4.0, 0.0);
        assert_eq!(eat.left_arm, calm.left_arm);
        assert_eq!(eat.right_leg, calm.right_leg);
        assert_eq!(eat.body, REST.body);
    }

    #[test]
    fn no_meal_is_the_weapon_pose_and_half_is_between() {
        let calm = eating(0.0, 0.0, 0.0);
        assert!((calm.right_arm.x_rot - LOW).abs() < 0.1);
        let half = eating(0.5, 2.0, 0.0);
        let full = eating(1.0, 2.0, 0.0);
        assert!(half.right_arm.x_rot < calm.right_arm.x_rot && half.right_arm.x_rot > full.right_arm.x_rot);
    }
}
