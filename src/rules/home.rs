//! A guard's home, as pure rules: which hostile mob it fights, how far it may chase, when it walks back, when it
//! gives up a target it cannot reach and where it patrols. The host gathers the positions and applies the answer.
//!
//! Each guard belongs to a village. Its home is the village's centre (the middle of where its villagers stand). A
//! guard fights only a hostile inside the village area (the home radius plus a margin), one that attacks a villager
//! or a guard, or one near a villager; and never one past the leash. A guard past the leash drops its target and
//! walks back until it is well inside the village.

/// The numbers of a guard's home, from the config.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HomeParams {
    /// The village area around the home point, in blocks.
    pub radius: f64,
    /// A hostile this far outside the area still counts as inside.
    pub margin: f64,
    /// A guard never fights farther than this from home; past it, it walks back.
    pub leash: f64,
    /// A hostile this close to a villager threatens it.
    pub threat: f64,
    /// Ticks a guard may chase without getting closer before it gives the target up.
    pub give_up: u32,
    /// A target given up is taken again when it moves this many blocks from where it stood.
    pub moved: f64,
    /// A hostile in the air this many blocks above a guard is out of its sword's reach (a phantom).
    pub reach_above: f64,
    /// Ticks between two patrol walks of a guard on watch at night; 0 turns patrols off.
    pub patrol: u32,
}

impl Default for HomeParams {
    fn default() -> Self {
        Self {
            radius: 32.0,
            margin: 8.0,
            leash: 48.0,
            threat: 8.0,
            give_up: 100,
            moved: 1.5,
            reach_above: 2.5,
            patrol: 400,
        }
    }
}

/// The distance on the ground plane: a village on a hill is as wide as one on a plain.
pub fn flat(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// Whom a hostile mob attacks, as far as the guard cares.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Aim {
    /// A villager that is not a guard.
    Villager,
    /// A guard.
    Guard,
    /// A player.
    Player,
    /// Anyone else, or nobody.
    #[default]
    Other,
}

/// A hostile mob as the rules see it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Foe {
    pub pos: [f64; 3],
    pub aim: Aim,
    /// A mob that is neutral until provoked (an enderman, a spider, a wolf): fought only while it attacks a villager,
    /// a guard or a player, never first.
    pub neutral: bool,
}

/// How urgent a hostile is for a guard of the village at `home`, lower first: 0 attacks a villager, 1 stands near
/// one, 2 is in the village area or attacks a guard. None: not this village's business (outside the area and
/// harming nobody, or past the leash), or a neutral mob that attacks nobody of the village.
pub fn rank(foe: &Foe, home: [f64; 3], villagers: &[[f64; 3]], p: &HomeParams) -> Option<u8> {
    let from_home = flat(foe.pos, home);
    if from_home > p.leash {
        return None;
    }
    if foe.neutral {
        return match foe.aim {
            Aim::Villager => Some(0),
            Aim::Guard => Some(2),
            Aim::Player => (from_home <= p.radius + p.margin).then_some(2),
            Aim::Other => None,
        };
    }
    if foe.aim == Aim::Villager {
        return Some(0);
    }
    if villagers.iter().any(|v| flat(*v, foe.pos) <= p.threat) {
        return Some(1);
    }
    if foe.aim == Aim::Guard || from_home <= p.radius + p.margin {
        return Some(2);
    }
    None
}

/// The hostile a guard at `guard` should fight: the most urgent, and among equals the nearest to the guard. Its
/// index in `foes` and its rank.
pub fn choose(
    guard: [f64; 3],
    home: [f64; 3],
    foes: &[Foe],
    villagers: &[[f64; 3]],
    p: &HomeParams,
) -> Option<(usize, u8)> {
    foes.iter()
        .enumerate()
        .filter_map(|(i, f)| rank(f, home, villagers, p).map(|r| (i, r, flat(f.pos, guard))))
        .min_by(|a, b| a.1.cmp(&b.1).then(a.2.total_cmp(&b.2)))
        .map(|(i, r, _)| (i, r))
}

/// Whether a guard keeps the target of rank `current` (None: the target is not a valid one any more) when the best
/// choice now has rank `best`. A guard switches only for a more urgent hostile, so it does not dither between two.
pub fn keep(current: Option<u8>, best: Option<u8>) -> bool {
    match (current, best) {
        (None, _) => false,
        (Some(_), None) => true,
        (Some(c), Some(b)) => c <= b,
    }
}

/// Whether a guard at `guard` walks home: it starts past the leash, and keeps walking until it is within half the
/// home radius.
pub fn returning(guard: [f64; 3], home: [f64; 3], was: bool, p: &HomeParams) -> bool {
    let d = flat(guard, home);
    d > p.leash || (was && d > p.radius / 2.0)
}

/// Whether an idle guard is out of the village and should walk back in.
pub fn strayed(guard: [f64; 3], home: [f64; 3], p: &HomeParams) -> bool {
    flat(guard, home) > p.radius
}

/// The chase of one target: the nearest the guard came and when it last got nearer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chase {
    pub target: u32,
    pub best: f64,
    pub since: i64,
}

/// One tick of a chase of `target` at distance `d`: the new record, and whether the guard gives up (it has not got
/// nearer by half a block for `give_up` ticks, as when the target stands across water or a wall).
pub fn chase(was: Option<Chase>, target: u32, d: f64, now: i64, p: &HomeParams) -> (Chase, bool) {
    let fresh = Chase {
        target,
        best: d,
        since: now,
    };
    let Some(c) = was.filter(|c| c.target == target) else {
        return (fresh, false);
    };
    if d < c.best - 0.5 {
        return (fresh, false);
    }
    (c, now - c.since >= i64::from(p.give_up))
}

/// A hostile a guard gave up: it is passed over until it moves or threatens someone (the owner, 2026-12-08: no
/// timeout; a mob stuck in a hole stays passed over).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ignored {
    pub id: u32,
    /// Where it stood when the guard gave it up.
    pub pos: [f64; 3],
}

/// Whether a guard still passes over a hostile it gave up, now that it stands at `at` and aims at `aim`. It takes
/// the hostile again when it attacks a villager or a guard, or moves `moved` blocks from where it stood (it left
/// the water or came down from its pillar). The guard's own steps change nothing: a mob that stays where it is
/// stays passed over, however near the guard walks. A mob that died or was unloaded is dropped by the host.
pub fn still_ignored(i: &Ignored, at: [f64; 3], aim: Aim, p: &HomeParams) -> bool {
    aim == Aim::Other && super::distance(at, i.pos) <= p.moved
}

/// The most hostiles one guard passes over; the oldest is forgotten first.
pub const IGNORED_MAX: usize = 16;

/// Adds `new` to a guard's list of hostiles it passes over, keeping the list within [`IGNORED_MAX`].
pub fn ignore(list: &mut Vec<Ignored>, new: Ignored) {
    list.retain(|i| i.id != new.id);
    if list.len() >= IGNORED_MAX {
        list.remove(0);
    }
    list.push(new);
}

/// Whether a hostile at `foe` flies out of the reach of a guard at `guard` (on the ground it is never out of reach:
/// the chase finds whether a path leads to it).
pub fn out_of_reach(guard: [f64; 3], foe: [f64; 3], on_ground: bool, p: &HomeParams) -> bool {
    !on_ground && foe[1] - guard[1] > p.reach_above
}

/// A patrol point for an idle guard: beside one of the village's people, chosen by `seed`, a few blocks off.
pub fn patrol_point(villagers: &[[f64; 3]], seed: u64) -> Option<[f64; 3]> {
    if villagers.is_empty() {
        return None;
    }
    let v = villagers[(seed % villagers.len() as u64) as usize];
    let angle = (seed / 7 % 8) as f64 * std::f64::consts::TAU / 8.0;
    Some([v[0] + angle.cos() * 3.0, v[1], v[2] + angle.sin() * 3.0])
}

/// The yaw and pitch, in degrees as Minecraft counts them, of a look from `from` to `to`.
pub fn look_angles(from: [f64; 3], to: [f64; 3]) -> (f32, f32) {
    let (dx, dy, dz) = (to[0] - from[0], to[1] - from[1], to[2] - from[2]);
    let yaw = dz.atan2(dx).to_degrees() - 90.0;
    let pitch = -dy.atan2((dx * dx + dz * dz).sqrt()).to_degrees();
    (yaw as f32, pitch as f32)
}

/// How long, in ticks, a guard keeps a target it cannot see before it gives it up.
pub const UNSEEN_MAX: i64 = 40;
/// How far below a guard's feet a target it cannot see is given up at once (a monster in a cave under the
/// village), in blocks.
pub const BELOW: f64 = 3.0;

/// Whether a guard may choose a hostile: it sees it, or the hostile attacks one of the village's people now.
/// The mod API can start a path but cannot tell whether a path reaches the target, so sight stands in for it: a
/// monster behind a wall or under the ground is not chosen (the owner, 2026-12-09).
pub fn may_choose(seen: bool, aim: Aim) -> bool {
    seen || aim != Aim::Other
}

/// Whether a guard gives up its target now because it cannot see it, and since when it has not seen it. A target
/// that attacks one of the village's people is kept (the give-up of [`chase`] still holds); another is given up
/// after [`UNSEEN_MAX`] ticks out of sight, or at once when it is out of sight more than [`BELOW`] blocks below the
/// guard's feet.
pub fn lost_from_sight(
    seen: bool,
    aim: Aim,
    feet: f64,
    foe_y: f64,
    unseen_since: Option<i64>,
    now: i64,
) -> (Option<i64>, bool) {
    if seen || aim != Aim::Other {
        return (None, false);
    }
    let since = unseen_since.unwrap_or(now);
    (Some(since), feet - foe_y > BELOW || now - since >= UNSEEN_MAX)
}

/// How a guard treats a mob of a species (the owner, 2026-12-09: by what vanilla's mobs hunt).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stance {
    /// A villager hunter (the zombies, the raiders): fought first.
    Hunt,
    /// A hostile that does not hunt villagers (a skeleton, a witch...): fought when it comes near a villager or
    /// attacks someone of the village.
    Near,
    /// Any other mob (the neutral ones, the mobs of other mods): fought only while it attacks someone of the village.
    OnAttack,
    /// Never fought (a creeper would blow up in the village; golems are on the village's side).
    Never,
}

/// The stance toward a mob of `kind`, from the lists of the settings; villagers and players are never fought.
pub fn stance(kind: &str, hunt: &[String], near: &[String], never: &[String]) -> Stance {
    let has = |list: &[String]| list.iter().any(|k| k == kind);
    if matches!(kind, "minecraft:villager" | "minecraft:player") || has(never) {
        Stance::Never
    } else if has(hunt) {
        Stance::Hunt
    } else if has(near) {
        Stance::Near
    } else {
        Stance::OnAttack
    }
}

/// Whether a mob of `stance` counts as a foe now, and if so whether it counts only by whom it attacks (`Some(true)`,
/// as a neutral one) or by where it is too (`Some(false)`). `by_villager` is true when it stands within
/// `[enemies] near_villager` of a villager or a guard.
pub fn counts(stance: Stance, aim: Aim, by_villager: bool) -> Option<bool> {
    match stance {
        Stance::Hunt => Some(false),
        Stance::Near if by_villager => Some(false),
        Stance::Near | Stance::OnAttack => (aim != Aim::Other).then_some(true),
        Stance::Never => None,
    }
}

#[cfg(test)]
mod tests;
