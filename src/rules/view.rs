//! Whether a player may see a point: within `[home] seen_range`, inside a cone of `view_angle` degrees around its
//! look, or very near it (behind its shoulder too). The block ray is cast by the server.

use super::distance;

/// A player this near a point sees it whichever way it looks, in blocks.
pub const NEAR: f64 = 4.0;

/// A player's eyes and the unit vector it looks along.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewer {
    pub eye: [f64; 3],
    pub look: [f64; 3],
}

/// Whether `at` is within [`NEAR`] of the viewer.
pub fn too_near(v: &Viewer, at: [f64; 3]) -> bool {
    distance(v.eye, at) <= NEAR
}

/// Whether `at` is within `range` of the viewer and less than `angle` degrees off its look.
pub fn in_cone(v: &Viewer, at: [f64; 3], range: f64, angle: f64) -> bool {
    let d = [at[0] - v.eye[0], at[1] - v.eye[1], at[2] - v.eye[2]];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    let look = (v.look[0] * v.look[0] + v.look[1] * v.look[1] + v.look[2] * v.look[2]).sqrt();
    if len > range || look < 1e-9 {
        return false;
    }
    if len < 1e-9 {
        return true;
    }
    let cos = (d[0] * v.look[0] + d[1] * v.look[1] + d[2] * v.look[2]) / (len * look);
    cos > angle.to_radians().cos()
}

#[cfg(test)]
mod tests {
    use super::*;

    const V: Viewer = Viewer {
        eye: [0.0, 65.6, 0.0],
        look: [1.0, 0.0, 0.0],
    };

    #[test]
    fn a_point_ahead_is_in_view_and_one_behind_is_not() {
        assert!(in_cone(&V, [20.0, 64.0, 0.0], 64.0, 60.0));
        assert!(!in_cone(&V, [-20.0, 64.0, 0.0], 64.0, 60.0));
        // to the side: 90 degrees off
        assert!(!in_cone(&V, [0.0, 64.0, 20.0], 64.0, 60.0));
    }

    #[test]
    fn the_cone_is_view_angle_wide_each_way() {
        // 45 degrees off is in, 70 is out
        assert!(in_cone(&V, [10.0, 65.6, 10.0], 64.0, 60.0));
        let a = 70f64.to_radians();
        assert!(!in_cone(&V, [10.0 * a.cos(), 65.6, 10.0 * a.sin()], 64.0, 60.0));
    }

    #[test]
    fn a_point_past_the_range_is_not_seen() {
        assert!(!in_cone(&V, [70.0, 65.6, 0.0], 64.0, 60.0));
    }

    #[test]
    fn a_player_very_near_sees_behind_its_shoulder() {
        assert!(too_near(&V, [-3.0, 65.0, 0.0]));
        assert!(!too_near(&V, [-6.0, 65.0, 0.0]));
    }
}
