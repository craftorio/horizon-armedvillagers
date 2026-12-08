//! The guard's trees kept by the game (change `look-villager-skin`, design D9): the body and the four armour trees
//! (vanilla's zombie villager layers) are handed to the game once, in a client tick, and drawn by handle with the poses of each frame
//! (`BlockEntityDrawContext::kept_model`), so a frame does not send the trees as JSON. If the game refuses to keep
//! them, the mod logs it once and draws with `model_part`, as before.

use std::sync::Mutex;

use mod_api::{ClientHost, Identifier, KeptModel, ModelPart, PartOverride, PartPose};

use super::armour;
use super::pose::Poses;

/// A kept tree's parts that a draw poses or hides: each one's path, index and kept pose.
#[derive(Clone, Debug, PartialEq)]
pub struct Parts(Vec<(&'static str, u32, PartPose)>);

/// The parts whose pose comes from [`Poses`].
const POSED: [&str; 6] = ["head", "body", "right_arm", "left_arm", "right_leg", "left_leg"];

fn pose_of(p: &Poses, path: &str) -> Option<PartPose> {
    Some(match path {
        "head" => p.head,
        "body" => p.body,
        "right_arm" => p.right_arm,
        "left_arm" => p.left_arm,
        "right_leg" => p.right_leg,
        "left_leg" => p.left_leg,
        _ => return None,
    })
}

/// The pose of the part at `path` in `tree`.
fn kept_pose(tree: &ModelPart, path: &str) -> Option<PartPose> {
    let mut part = tree;
    for name in path.split('/') {
        part = part.get_child(name)?;
    }
    Some(part.store_pose())
}

impl Parts {
    /// The top parts of `tree` and the `extra` parts (paths a draw may hide) that it has.
    pub fn of(tree: &ModelPart, extra: &[&'static str]) -> Self {
        let paths = POSED.iter().chain(extra);
        Self(
            paths
                .filter_map(|path| Some((*path, tree.part_index(path)?, kept_pose(tree, path)?)))
                .collect(),
        )
    }

    /// The overrides of one draw: each top part at its pose in `poses`, each other part at its kept pose, shown
    /// unless `hidden` names it.
    pub fn overrides(&self, poses: &Poses, hidden: &[&str]) -> Vec<PartOverride> {
        self.0
            .iter()
            .map(|(path, index, kept)| {
                let pose = pose_of(poses, path).unwrap_or(*kept);
                PartOverride::new(*index, pose, !hidden.contains(path))
            })
            .collect()
    }
}

/// A tree the game keeps, and its parts.
#[derive(Clone, Debug)]
pub struct Kept {
    pub model: KeptModel,
    pub parts: Parts,
}

/// The trees that this mod keeps, by name: the body, then the armour of each slot.
#[derive(Clone, Debug)]
pub struct Handles {
    pub body: Kept,
    /// None when the game has no armour layers to bake: guards go without armour.
    pub armour: Option<[Kept; 4]>,
}

enum State {
    /// Not asked yet.
    Waiting,
    Ready(Handles),
    /// The game refused; the draws use `model_part`, with these armour trees (None: no armour).
    Refused(Option<Box<[ModelPart; 4]>>),
}

static STATE: Mutex<State> = Mutex::new(State::Waiting);

fn keep_one(host: &mut dyn ClientHost, name: &str, tree: &ModelPart, extra: &[&'static str]) -> Result<Kept, String> {
    let id = Identifier::parse(&format!("armed_villagers:{name}")).map_err(|e| format!("{name}: {e}"))?;
    let model = host.keep_model(&id, tree).map_err(|e| format!("{name}: {e}"))?;
    Ok(Kept {
        model,
        parts: Parts::of(tree, extra),
    })
}

/// `client_tick_post`, once: bakes the armour trees from the game's layers and hands them and the body tree that
/// `body` makes (with the `extra` parts a draw may hide) to the game.
pub fn keep(host: &mut dyn ClientHost, extra: &[&'static str], body: impl FnOnce() -> ModelPart) {
    let mut state = STATE.lock().unwrap_or_else(|p| p.into_inner());
    if !matches!(*state, State::Waiting) {
        return;
    }
    let body = body();
    let armour = match armour::bake(&*host) {
        Ok(trees) => Some(trees),
        Err(why) => {
            eprintln!("armed_villagers: no armour is drawn on guards ({why})");
            None
        }
    };
    let kept = (|| -> Result<Handles, String> {
        let body = keep_one(host, "guard_body", &body, extra)?;
        let armour = match &armour {
            Some(trees) => {
                let mut kept = Vec::with_capacity(4);
                for (i, tree) in trees.iter().enumerate() {
                    kept.push(keep_one(host, &format!("guard_armour_{i}"), tree, &[])?);
                }
                Some(<[Kept; 4]>::try_from(kept).map_err(|_| "four armour trees".to_owned())?)
            }
            None => None,
        };
        Ok(Handles { body, armour })
    })();
    *state = match kept {
        Ok(handles) => State::Ready(handles),
        Err(why) => {
            eprintln!("armed_villagers: the game did not keep the guard model ({why}); drawing it each frame");
            State::Refused(armour.map(Box::new))
        }
    };
}

/// The armour trees to draw each frame, once the game refused to keep the models.
pub fn fallback_armour() -> Option<[ModelPart; 4]> {
    match &*STATE.lock().unwrap_or_else(|p| p.into_inner()) {
        State::Refused(trees) => trees.as_deref().cloned(),
        _ => None,
    }
}

/// The kept trees, once the game keeps them.
pub fn handles() -> Option<Handles> {
    match &*STATE.lock().unwrap_or_else(|p| p.into_inner()) {
        State::Ready(h) => Some(h.clone()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::super::pose::REST;
    use super::*;

    #[test]
    fn each_posed_part_takes_its_pose_and_extras_their_kept_pose() {
        let tree = super::super::model::bake();
        let parts = Parts::of(&tree, &["body/coat", "head/hat", "nope"]);
        assert_eq!(parts.0.len(), 8);
        let mut poses = REST;
        poses.head = PartPose::rotation(0.3, 0.0, 0.0);
        let list = parts.overrides(&poses, &["body/coat"]);
        let head = list
            .iter()
            .find(|o| o.index == tree.part_index("head").unwrap())
            .unwrap();
        assert_eq!((head.pose, head.visible), (poses.head, true));
        let coat = list
            .iter()
            .find(|o| o.index == tree.part_index("body/coat").unwrap())
            .unwrap();
        assert!(!coat.visible);
        assert_eq!(coat.pose, kept_pose(&tree, "body/coat").unwrap());
        let hat = list.iter().find(|o| o.index == tree.part_index("head/hat").unwrap());
        assert!(hat.unwrap().visible);
    }
}
