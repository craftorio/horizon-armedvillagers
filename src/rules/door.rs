//! Doors on a guard's way (the owner, 2026-12-09). Vanilla villagers open doors with their brain's `InteractWithDoor`,
//! which works only on a path the brain walks itself. A guard the mod walks (`move_to`, the mod's own paths) bumps
//! into a closed door and stands there. So the mod opens a door just ahead of a walking guard and closes the doors it
//! opened once the guard has gone through, as vanilla does (`InteractWithDoor`, `DoorBlock.setOpen`).

/// How far ahead of a guard a door is opened, and how far away it must be before the door is closed behind it, in
/// blocks (vanilla opens a door on the path within 1.5 blocks).
pub const REACH: f64 = 1.5;
/// A guard further than this from a door it opened forgets it (vanilla: 3 blocks), and leaves it as it is.
pub const FORGET: f64 = 4.0;

/// Whether a block is a door a mob opens (`minecraft:mob_interactable_doors`: the wooden and the copper doors).
pub fn mob_door(id: &str) -> bool {
    id.ends_with("_door") && id != "minecraft:iron_door"
}

/// The sound of door `id` opening or closing (`BlockSetType`).
pub fn sound(id: &str, open: bool) -> String {
    let kind = if id.contains("copper") {
        "copper_door"
    } else if id.contains("cherry") {
        "cherry_wood_door"
    } else if id.contains("bamboo") {
        "bamboo_wood_door"
    } else if id.contains("crimson") || id.contains("warped") {
        "nether_wood_door"
    } else {
        "wooden_door"
    };
    format!("minecraft:block.{kind}.{}", if open { "open" } else { "close" })
}

/// The state text `state` with its `open` property set to `open`; None when it has no such property.
pub fn with_open(state: &str, open: bool) -> Option<String> {
    let (old, new) = if open {
        ("open=false", "open=true")
    } else {
        ("open=true", "open=false")
    };
    if state.contains(new) {
        return Some(state.to_owned());
    }
    state.contains(old).then(|| state.replacen(old, new, 1))
}

fn centre(c: [i32; 3]) -> [f64; 3] {
    [f64::from(c[0]) + 0.5, f64::from(c[1]), f64::from(c[2]) + 0.5]
}

fn flat(a: [f64; 3], b: [f64; 3]) -> f64 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}

/// The cells a guard at `pos` walking toward `wanted` passes in the next [`REACH`] blocks, at its feet's height:
/// where a door would stop it. None when it does not walk (the wish is under a fifth of a block away).
pub fn ahead(pos: [f64; 3], wanted: [f64; 3]) -> Vec<[i32; 3]> {
    let d = flat(pos, wanted);
    if d < 0.2 {
        return Vec::new();
    }
    let y = (pos[1] + 0.01).floor() as i32;
    let mut out: Vec<[i32; 3]> = Vec::new();
    // every quarter block up to REACH, the last one short of it
    for k in 0..6 {
        let t = f64::from(k) * REACH / 6.0;
        let p = [
            pos[0] + (wanted[0] - pos[0]) / d * t,
            pos[2] + (wanted[2] - pos[2]) / d * t,
        ];
        let c = [p[0].floor() as i32, y, p[1].floor() as i32];
        if !out.contains(&c) {
            out.push(c);
        }
    }
    out
}

/// What becomes of a door a guard opened: kept open while the guard is in it, near it or about to pass it; closed
/// once the guard has gone [`REACH`] blocks past it; forgotten when the guard is far (it was moved, or ran).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Behind {
    Keep,
    Close,
    Forget,
}

pub fn behind(door: [i32; 3], pos: [f64; 3], ahead: &[[i32; 3]]) -> Behind {
    let d = flat(pos, centre(door));
    if d > FORGET || (pos[1] - f64::from(door[1])).abs() > 2.0 {
        Behind::Forget
    } else if ahead.contains(&door) || d < REACH {
        Behind::Keep
    } else {
        Behind::Close
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wooden_and_copper_doors_open_and_iron_does_not() {
        assert!(mob_door("minecraft:oak_door"));
        assert!(mob_door("minecraft:waxed_copper_door"));
        assert!(!mob_door("minecraft:iron_door"));
        assert!(!mob_door("minecraft:oak_trapdoor"));
        assert!(!mob_door("minecraft:oak_fence_gate"));
    }

    #[test]
    fn each_door_sounds_as_its_set_type() {
        assert_eq!(sound("minecraft:oak_door", true), "minecraft:block.wooden_door.open");
        assert_eq!(
            sound("minecraft:spruce_door", false),
            "minecraft:block.wooden_door.close"
        );
        assert_eq!(
            sound("minecraft:cherry_door", true),
            "minecraft:block.cherry_wood_door.open"
        );
        assert_eq!(
            sound("minecraft:warped_door", true),
            "minecraft:block.nether_wood_door.open"
        );
        assert_eq!(
            sound("minecraft:exposed_copper_door", false),
            "minecraft:block.copper_door.close"
        );
    }

    #[test]
    fn only_the_open_property_changes() {
        let closed = "minecraft:oak_door[facing=east,half=lower,hinge=left,open=false,powered=false]";
        let open = "minecraft:oak_door[facing=east,half=lower,hinge=left,open=true,powered=false]";
        assert_eq!(with_open(closed, true).as_deref(), Some(open));
        assert_eq!(with_open(open, false).as_deref(), Some(closed));
        assert_eq!(with_open(open, true).as_deref(), Some(open));
        assert_eq!(with_open("minecraft:stone", true), None);
    }

    #[test]
    fn the_cells_ahead_lead_toward_the_wish() {
        // walking east from the middle of a block: its own cell and the next one, at the feet
        let a = ahead([10.5, 64.0, 3.5], [20.5, 64.0, 3.5]);
        assert_eq!(a.first(), Some(&[10, 64, 3]));
        assert!(a.contains(&[11, 64, 3]));
        assert!(!a.contains(&[12, 64, 3]), "{a:?}");
        // a wish just past a door: the door's cell is ahead
        assert!(ahead([10.5, 64.0, 3.5], [11.5, 64.0, 3.5]).contains(&[11, 64, 3]));
        assert!(ahead([10.5, 64.0, 3.5], [10.55, 64.0, 3.5]).is_empty(), "standing");
    }

    #[test]
    fn a_door_is_closed_once_the_guard_is_through() {
        let door = [11, 64, 3];
        let next = [[11, 64, 3], [12, 64, 3]];
        assert_eq!(behind(door, [10.6, 64.0, 3.5], &next), Behind::Keep, "about to pass");
        assert_eq!(behind(door, [11.5, 64.0, 3.5], &[]), Behind::Keep, "in the doorway");
        assert_eq!(
            behind(door, [13.2, 64.0, 3.5], &[[13, 64, 3]]),
            Behind::Close,
            "through"
        );
        assert_eq!(behind(door, [20.5, 64.0, 3.5], &[]), Behind::Forget, "far");
    }
}
