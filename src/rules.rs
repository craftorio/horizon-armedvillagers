//! Pure, host-free rules for Armed Villagers.
//!
//! Everything here is plain data so it can be tested without a game host. The
//! host-facing code in `server.rs` gathers the world into snapshots, calls these
//! rules, then writes the answers back through the mod API.

pub mod care;
pub mod sleep;

/// The numbers of village grouping, from the config. The ratio is `guards` guards for every `villagers` villagers
/// of a village, rounded up: 1 for 3 gives 2 guards for 4 villagers. Guards are added on top, never taken from
/// the village. The rest of the config (speed, ranges, species) is read by the host code, not by these rules.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Params {
    pub guards: usize,
    pub villagers: usize,
    /// How far a guard may be from the villagers of its village, in blocks.
    pub village_radius: f64,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            guards: 1,
            villagers: 3,
            village_radius: 32.0,
        }
    }
}

/// Whether the engine gives a ranged attack goal, so archers may exist. One place decides it: it is false now.
/// A future engine goal (`RangedCrossbowAttack`, put off in craftorio-launcher `docs/horizon-fork.md`) turns
/// archers on: return true here (or ask the engine) and `role_of` gives every third guard a crossbow. Until then
/// a crossbow guard would only have melee goals, so no guard gets one.
pub const fn ranged_goal_available() -> bool {
    false
}

pub const SWORD: &str = "minecraft:iron_sword";
pub const SHIELD: &str = "minecraft:shield";
pub const CROSSBOW: &str = "minecraft:crossbow";
pub const HELMET: &str = "minecraft:iron_helmet";
pub const CHESTPLATE: &str = "minecraft:iron_chestplate";
pub const LEGGINGS: &str = "minecraft:iron_leggings";
pub const BOOTS: &str = "minecraft:iron_boots";
#[allow(dead_code)]
pub const SHIELD_TAG: &str = "armed_villagers:shield";
#[allow(dead_code)]
pub const ARCHER_TAG: &str = "armed_villagers:archer";
pub const GUARD_TAG: &str = "armed_villagers:guard";

/// The tag prefix each axis of a remembered village point is stored under.
pub const KEY_PREFIXES: [&str; 3] = ["gv:p:", "gv:q:", "gv:r:"];

/// Whether a tag holds one axis of a remembered village point.
pub fn is_key_tag(tag: &str) -> bool {
    KEY_PREFIXES.iter().any(|prefix| tag.starts_with(prefix))
}

/// The village point a guard remembers, read back from its tags.
///
/// One value per axis. None when an axis is absent, unparsable, or carries
/// two different values: a mixed key would point the guard at a village it
/// was never in, so forgetting the key and letting the guard be regrouped by
/// proximity is the safer answer.
pub fn remembered_from_tags<'a>(tags: impl IntoIterator<Item = &'a str>) -> Option<[i32; 3]> {
    let mut axes: [Option<i32>; 3] = [None; 3];
    for tag in tags {
        let Some(axis) = KEY_PREFIXES.iter().position(|prefix| tag.starts_with(prefix)) else {
            continue;
        };
        let value = tag[KEY_PREFIXES[axis].len()..].parse::<i32>().ok()?;
        if axes[axis].is_some_and(|seen| seen != value) {
            return None;
        }
        axes[axis] = Some(value);
    }
    Some([axes[0]?, axes[1]?, axes[2]?])
}

/// The goal kinds a guard needs: one on the goal selector, two target goals.
pub const MELEE_GOAL: &str = "melee_attack";
pub const HURT_BY_TARGET_GOAL: &str = "hurt_by_target";
pub const NEAREST_TARGET_GOAL: &str = "nearest_target";

/// Which guard goals a mob's selectors are still missing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MissingGoals {
    pub melee: bool,
    pub hurt_by_target: bool,
    pub nearest_target: bool,
}

/// Which guard goals to install, given the kinds already in each selector.
///
/// The host appends on every `add_goal` (`GoalSelector.addGoal`), so re-adding
/// each level tick would grow both selectors without bound. Reading the kinds
/// back makes arming idempotent: a guard that already has them gets nothing,
/// and a guard whose chunk reloaded (fresh selectors) gets them once more.
pub fn missing_goals(goals: &[&str], targets: &[&str]) -> MissingGoals {
    MissingGoals {
        melee: !goals.contains(&MELEE_GOAL),
        hurt_by_target: !targets.contains(&HURT_BY_TARGET_GOAL),
        nearest_target: !targets.contains(&NEAREST_TARGET_GOAL),
    }
}

/// Guards a village of `regular` villagers gets: `ceil(n * guards / villagers)`.
pub fn guards_for(regular: usize, p: &Params) -> usize {
    (regular * p.guards).div_ceil(p.villagers.max(1))
}

/// The role a guard id plays. With archers on, one in three is an archer; of the others, half carry a shield and
/// half only a sword. With archers off (now), every guard carries a sword and every second one a shield too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Archer,
    Shield,
    Sword,
}

pub fn role_of(id: u32) -> Role {
    role_for(id, ranged_goal_available())
}

/// `role_of` with the ranged answer given, so both cases are testable.
pub fn role_for(id: u32, ranged: bool) -> Role {
    if ranged && id.is_multiple_of(3) {
        Role::Archer
    } else if id % 2 == 1 {
        Role::Shield
    } else {
        Role::Sword
    }
}

/// The item ids a guard wears and holds for its role.
pub fn loadout(id: u32) -> ([&'static str; 4], &'static str, Option<&'static str>) {
    let armor = [HELMET, CHESTPLATE, LEGGINGS, BOOTS];
    match role_of(id) {
        Role::Archer => (armor, CROSSBOW, None),
        Role::Shield => (armor, SWORD, Some(SHIELD)),
        Role::Sword => (armor, SWORD, None),
    }
}

pub fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// The block a villager stands on, used as a stable village name when it has
/// claimed no bed, home or meeting point.
pub fn block_of(pos: [f64; 3]) -> [i32; 3] {
    [pos[0].floor() as i32, pos[1].floor() as i32, pos[2].floor() as i32]
}

/// One villager, as the grouping rules see it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Villager {
    pub id: u32,
    /// The point it claimed (bed / home / meeting), when known.
    pub key: Option<[i32; 3]>,
    pub pos: [f64; 3],
}

/// A village: its regular people and the guards among them.
#[derive(Clone, Debug)]
pub struct Village {
    pub key: [i32; 3],
    pub own: bool,
    pub regular: Vec<Villager>,
    pub guards: Vec<Villager>,
}

impl Village {
    pub fn new(key: [i32; 3], own: bool) -> Self {
        Self {
            key,
            own,
            regular: Vec::new(),
            guards: Vec::new(),
        }
    }

    pub fn add(&mut self, v: Villager) {
        self.regular.push(v);
    }

    /// The middle of the ground its regular villagers stand on.
    pub fn centre(&self) -> [f64; 3] {
        let n = self.regular.len().max(1) as f64;
        let mut c = [0.0; 3];
        for v in &self.regular {
            for axis in 0..3 {
                c[axis] += v.pos[axis] / n;
            }
        }
        c
    }

    /// Fold another village in. A claimed point names it and wins over a group
    /// of villagers merely standing together; between two of the same kind the
    /// lower point wins, so the name never depends on mob iteration order.
    pub fn absorb(&mut self, other: &Village) {
        if (self.own && !other.own) || (self.own == other.own && other.key < self.key) {
            self.key = other.key;
            self.own = other.own;
        }
        self.regular.extend(other.regular.iter().copied());
        self.guards.extend(other.guards.iter().copied());
    }

    pub fn missing(&self, p: &Params) -> usize {
        guards_for(self.regular.len(), p).saturating_sub(self.guards.len())
    }

    pub fn surplus(&self, p: &Params) -> usize {
        self.guards.len().saturating_sub(guards_for(self.regular.len(), p))
    }

    fn nearest_guard_to(&self, pos: [f64; 3]) -> Option<usize> {
        let mut best: Option<(usize, f64)> = None;
        for (i, g) in self.guards.iter().enumerate() {
            let d = distance(g.pos, pos);
            if best.is_none_or(|(_, bd)| d < bd) {
                best = Some((i, d));
            }
        }
        best.map(|(i, _)| i)
    }
}

/// Fold villages whose people stand within a village radius into one.
pub fn merge_neighbours(villages: &mut Vec<Village>, p: &Params) {
    loop {
        let mut pair = None;
        for i in 0..villages.len() {
            for j in i + 1..villages.len() {
                if distance(villages[i].centre(), villages[j].centre()) <= p.village_radius {
                    pair = Some((i, j));
                    break;
                }
            }
            if pair.is_some() {
                break;
            }
        }
        let Some((i, j)) = pair else { return };
        let other = villages.remove(j);
        villages[i].absorb(&other);
    }
}

/// Move surplus guards into villages that are short, nearest pair first.
pub fn rebalance(villages: &mut [Village], p: &Params) {
    loop {
        let mut best: Option<(f64, usize, usize, usize)> = None;
        for (from, a) in villages.iter().enumerate() {
            if a.surplus(p) == 0 {
                continue;
            }
            for (to, b) in villages.iter().enumerate() {
                if from == to || b.missing(p) == 0 {
                    continue;
                }
                let Some(i) = a.nearest_guard_to(b.centre()) else {
                    continue;
                };
                let d = distance(a.guards[i].pos, b.centre());
                if best.is_none_or(|(bd, _, _, _)| d < bd) {
                    best = Some((d, from, to, i));
                }
            }
        }
        let Some((_, from, to, i)) = best else { return };
        let guard = villages[from].guards.remove(i);
        villages[to].guards.push(guard);
    }
}

/// The village a guard belongs to: the one whose name it remembers, else the
/// nearest however far. A guard is never allowed to belong to nothing.
pub fn village_for(pos: [f64; 3], remembered: Option<[i32; 3]>, villages: &[Village]) -> Option<usize> {
    if let Some(key) = remembered
        && let Some(i) = villages.iter().position(|v| v.key == key)
    {
        return Some(i);
    }
    let mut best: Option<(usize, f64)> = None;
    for (i, village) in villages.iter().enumerate() {
        let d = distance(pos, village.centre());
        if best.is_none_or(|(_, bd)| d < bd) {
            best = Some((i, d));
        }
    }
    best.map(|(i, _)| i)
}

/// Build the village list from a flat list of adult villagers and guards.
pub fn group_villages(
    regular: Vec<Villager>,
    guards: Vec<Villager>,
    remembered: &dyn Fn(u32) -> Option<[i32; 3]>,
    p: &Params,
) -> Vec<Village> {
    let mut villages: Vec<Village> = Vec::new();
    let mut homeless: Vec<Villager> = Vec::new();
    for v in regular {
        match v.key {
            Some(key) => {
                if let Some(village) = villages.iter_mut().find(|x| x.key == key) {
                    village.add(v);
                } else {
                    let mut new = Village::new(key, false);
                    new.add(v);
                    villages.push(new);
                }
            }
            None => homeless.push(v),
        }
    }
    let nearest = |pos: [f64; 3], list: &[Village], only_own: bool| -> Option<usize> {
        let mut best: Option<(usize, f64)> = None;
        for (i, village) in list.iter().enumerate() {
            if only_own && !village.own {
                continue;
            }
            let d = distance(pos, village.centre());
            if d <= p.village_radius && best.is_none_or(|(_, bd)| d < bd) {
                best = Some((i, d));
            }
        }
        best.map(|(i, _)| i)
    };
    for v in homeless {
        if let Some(i) = nearest(v.pos, &villages, false).or_else(|| nearest(v.pos, &villages, true)) {
            villages[i].add(v);
        } else {
            let mut new = Village::new(block_of(v.pos), true);
            new.add(v);
            villages.push(new);
        }
    }
    merge_neighbours(&mut villages, p);

    for g in guards {
        if let Some(i) = village_for(g.pos, remembered(g.id), &villages) {
            villages[i].guards.push(g);
        }
    }
    rebalance(&mut villages, p);
    villages
}

/// Where the `n`th new guard of a village stands: beside its people.
pub fn spawn_point(village: &Village, n: usize) -> [f64; 3] {
    let angle = n as f64 * std::f64::consts::TAU / 6.0;
    let c = village.centre();
    [c[0] + angle.cos() * 2.0, c[1] + 1.0, c[2] + angle.sin() * 2.0]
}

#[cfg(test)]
mod tests;
