//! A guard keeps to its village: it chooses its hostile, chases it no farther than the leash, walks back home, gives
//! up a target it cannot reach, faces the one it fights and patrols on night watch. The rules are in `rules::home`; this
//! file reads the world and writes the answer.
//!
//! The level tick runs after the mobs, so the path and the look set here are the ones a guard follows on its next
//! tick, whatever the villager brain chose (its fear of monsters, its look at the nearest player).

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use mod_api::{LevelRef, ServerHost};

use super::Seen;
use crate::config::Settings;
use crate::rules::home::{self, Aim, Chase, Foe, HomeParams, Ignored};
use crate::rules::{Village, distance};

/// The home of a guard: its village's centre and where the village's people stand, and whether it keeps watch
/// tonight (stays awake and patrols).
pub struct Home {
    pub centre: [f64; 3],
    pub villagers: Vec<[f64; 3]>,
    pub watch: bool,
}

/// The watchers of the last round, by level.
static WATCH: Mutex<Option<HashMap<LevelRef, Vec<u32>>>> = Mutex::new(None);

/// The guards of each level that lay down this night, and the night's count.
type Slept = (i64, HashSet<u32>);
static SLEPT: Mutex<Option<HashMap<LevelRef, Slept>>> = Mutex::new(None);

/// The guards of `level` that found no bed tonight: those that did not lie down by `rules::sleep::BED_SETTLE`.
fn bedless(host: &dyn ServerHost, level: LevelRef, seen: &[Seen], day_time: Option<i64>) -> Vec<u32> {
    let (Some(n), Some(t)) = (night(day_time), day_time) else {
        return Vec::new();
    };
    let into = t.rem_euclid(24_000) - 12_000;
    let mut all = SLEPT.lock().ok();
    let Some(map) = all.as_mut().map(|a| a.get_or_insert_with(HashMap::new)) else {
        return Vec::new();
    };
    let slept = map.entry(level).or_default();
    if slept.0 != n {
        *slept = (n, HashSet::new());
    }
    let mut out = Vec::new();
    for g in seen.iter().filter(|s| s.guard && s.alive && !s.baby) {
        let id = g.villager.id;
        if host.living(g.entity).and_then(|l| l.is_sleeping(host)).unwrap_or(false) {
            slept.1.insert(id);
        }
        if crate::rules::sleep::bedless(slept.1.contains(&id), into) {
            out.push(id);
        }
    }
    out
}

/// The home of each guard of `level`, by id. At night (`day_time`) some of each village's guards keep watch
/// (`rules::sleep::watchers`), chosen again each tick from the guards alive now; a guard that found no bed is one.
pub fn homes(
    host: &dyn ServerHost,
    level: LevelRef,
    seen: &[Seen],
    villages: &[Village],
    cfg: &Settings,
    day_time: Option<i64>,
) -> HashMap<u32, Home> {
    let mut out = HashMap::new();
    let was = WATCH
        .lock()
        .ok()
        .and_then(|mut w| w.as_mut()?.remove(&level))
        .unwrap_or_default();
    let bedless = bedless(host, level, seen, day_time);
    let mut now_watching = Vec::new();
    for v in villages.iter().filter(|v| !v.regular.is_empty()) {
        let guards: Vec<(u32, [f64; 3])> = v.guards.iter().map(|g| (g.id, g.pos)).collect();
        let watchers = night(day_time).map_or_else(Vec::new, |n| {
            crate::rules::sleep::watchers(&guards, &was, &bedless, cfg.sleeping_share, cfg.watch_radius, n)
        });
        now_watching.extend_from_slice(&watchers);
        for g in &v.guards {
            let villagers = v.regular.iter().map(|r| r.pos).collect();
            out.insert(
                g.id,
                Home {
                    centre: v.centre(),
                    villagers,
                    watch: watchers.contains(&g.id),
                },
            );
        }
    }
    if let Ok(mut w) = WATCH.lock() {
        w.get_or_insert_with(HashMap::new).insert(level, now_watching);
    }
    out
}

/// The count of the day when it is night at `day_time`, None by day.
pub fn night(day_time: Option<i64>) -> Option<i64> {
    let t = day_time?;
    (t.rem_euclid(24_000) >= 12_000).then(|| t.div_euclid(24_000))
}

/// What the mod keeps of one guard between ticks.
#[derive(Clone, Debug, Default)]
struct State {
    returning: bool,
    chase: Option<Chase>,
    /// The hostiles this guard gave up.
    ignored: Vec<Ignored>,
    next_patrol: i64,
    /// The target out of sight, and since when.
    unseen: Option<(u32, i64)>,
    /// Since when the guard has come no nearer home from outside the village.
    stuck: super::stuck::Watch,
    /// The path of the mod's own the guard walks (`rules::walk`).
    route: Option<super::walk::Route>,
}

static STATES: Mutex<Option<HashMap<LevelRef, HashMap<u32, State>>>> = Mutex::new(None);

use super::foes::{Hostile, creepers, scan};
use crate::rules::creeper;

/// How often the level is scanned for hostile mobs and the targets are chosen again, in ticks.
const SCAN_EVERY: i64 = 5;
/// A guard's walking pace home or on patrol, as a multiplier of its speed (a villager's own walk is 0.5 to 0.6).
const WALK: f64 = 0.6;
/// The hostiles of the last scan, by level.
static FOES: Mutex<Option<HashMap<LevelRef, Vec<Hostile>>>> = Mutex::new(None);

/// Whether a guard at `guard` can reach a hostile: not one that flies or hovers above its sword.
fn reachable(guard: [f64; 3], h: &Hostile, p: &HomeParams) -> bool {
    !home::out_of_reach(guard, h.foe.pos, h.on_ground, p)
}

/// Forgets the hostiles given up that moved or threaten someone, and those that died or were unloaded.
fn forget(st: &mut State, foes: &[Hostile], p: &HomeParams) {
    st.ignored.retain(|i| {
        foes.iter()
            .find(|h| h.id == i.id)
            .is_some_and(|h| home::still_ignored(i, h.foe.pos, h.foe.aim, p))
    });
}

/// Whether a hostile mob of the last scan stands within `radius` of `at`.
pub fn danger_near(level: LevelRef, at: [f64; 3], radius: f64) -> bool {
    FOES.lock().ok().is_some_and(|f| {
        f.as_ref()
            .and_then(|f| f.get(&level))
            .is_some_and(|list| list.iter().any(|h| home::flat(h.foe.pos, at) <= radius))
    })
}

/// One level tick of the guards' homes.
pub fn run(
    host: &mut dyn ServerHost,
    level: LevelRef,
    seen: &[Seen],
    homes: &HashMap<u32, Home>,
    night: Option<i64>,
    cfg: &Settings,
) {
    let Some(now) = level.game_time(host) else { return };
    if seen.is_empty() {
        return;
    }
    let day = night.is_none();
    let mut foes = FOES
        .lock()
        .ok()
        .and_then(|mut f| f.as_mut()?.remove(&level))
        .unwrap_or_default();
    let scanned = now % SCAN_EVERY == 0;
    if scanned {
        foes = scan(host, level, seen, cfg);
    }
    let mut states = STATES
        .lock()
        .ok()
        .and_then(|mut s| s.as_mut()?.remove(&level))
        .unwrap_or_default();
    let near = creepers(level);
    let mut kept = HashMap::new();
    for guard in seen.iter().filter(|s| s.guard && s.alive && !s.baby) {
        let id = guard.villager.id;
        let mut st = states.remove(&id).unwrap_or_default();
        let fallback = guard.remembered.map(|k| k.map(f64::from));
        let (centre, villagers, watch) = match homes.get(&id) {
            Some(h) => (h.centre, h.villagers.as_slice(), h.watch),
            None => (fallback.unwrap_or(guard.villager.pos), &[][..], false),
        };
        one(
            host,
            guard,
            &mut st,
            centre,
            villagers,
            &foes,
            &near,
            scanned,
            now,
            watch && !day,
            cfg,
        );
        kept.insert(id, st);
    }
    if let Ok(mut s) = STATES.lock() {
        s.get_or_insert_with(HashMap::new).insert(level, kept);
    }
    if let Ok(mut f) = FOES.lock() {
        f.get_or_insert_with(HashMap::new).insert(level, foes);
    }
}

#[allow(clippy::too_many_arguments)]
fn one(
    host: &mut dyn ServerHost,
    guard: &Seen,
    st: &mut State,
    centre: [f64; 3],
    villagers: &[[f64; 3]],
    foes: &[Hostile],
    near: &[creeper::Creeper],
    scanned: bool,
    now: i64,
    patrols: bool,
    cfg: &Settings,
) {
    let p = &cfg.home;
    let Some(mob) = host.mob(guard.entity) else { return };
    let Some(living) = host.living(guard.entity) else {
        return;
    };
    if living.is_sleeping(host).unwrap_or(false) {
        // a sleeper keeps no target: an old one would keep it from resting
        if mob.target(host).is_some() {
            let _ = mob.set_target(host, None);
        }
        st.chase = None;
        return;
    }
    let fighting = st.chase.is_some() || mob.target(host).is_some();
    if super::stuck::rescue(host, guard, &mut st.stuck, centre, fighting, now, cfg) {
        st.returning = false;
        return;
    }
    let pos = guard.villager.pos;
    // a creeper near: step back from it, in a fight too, and drop a target that would lead into it
    if let Some((to, run)) = creeper::flee(pos, near, cfg.creeper_avoid) {
        let _ = mob.set_target(host, None);
        st.chase = None;
        let _ = mob.move_to(host, to, if run { cfg.chase_speed } else { WALK });
        return;
    }
    st.returning = home::returning(pos, centre, st.returning, p);
    let target = mob.target(host).filter(|t| t.health(host).unwrap_or(0.0) > 0.0);
    if st.returning {
        if target.is_some() {
            let _ = mob.set_target(host, None);
        }
        st.chase = None;
        let _ = mob.move_to(host, centre, WALK);
        return;
    }
    if scanned {
        forget(st, foes, p);
    }
    let ignored = |id: u32| st.ignored.iter().any(|i| i.id == id);
    // the rank of the current target; a target that is no hostile of the list (a player who hit a villager) counts
    // as an urgent one while it is inside the leash
    let current = target.and_then(|t| {
        let tid = t.entity().id();
        if ignored(tid) {
            return None;
        }
        match foes.iter().find(|h| h.id == tid) {
            Some(h) if reachable(pos, h, p) && !creeper::too_near(h.foe.pos, near, cfg.creeper_avoid) => {
                home::rank(&h.foe, centre, villagers, p)
            }
            Some(_) => None,
            None => {
                let at = t.entity().position(host)?;
                (home::flat(at, centre) <= p.leash).then_some(0)
            }
        }
    });
    let mut target = target.filter(|_| current.is_some());
    if scanned {
        let sees = |h: &Hostile| living.has_line_of_sight(host, h.living.entity()).unwrap_or(false);
        let usable: Vec<&Hostile> = foes
            .iter()
            .filter(|h| !ignored(h.id) && reachable(pos, h, p) && home::may_choose(sees(h), h.foe.aim))
            .filter(|h| !creeper::too_near(h.foe.pos, near, cfg.creeper_avoid))
            .collect();
        let list: Vec<Foe> = usable.iter().map(|h| h.foe).collect();
        let best = home::choose(pos, centre, &list, villagers, p);
        if !home::keep(current, best.map(|b| b.1)) {
            target = best.map(|(i, _)| usable[i].living);
        }
    }
    if target != mob.target(host) {
        let _ = mob.set_target(host, target);
    }
    let Some(target) = target else {
        st.chase = None;
        idle(host, guard, st, centre, villagers, now, patrols, cfg);
        return;
    };
    let Some(at) = target.entity().position(host) else {
        return;
    };
    let tid = target.entity().id();
    let (chase, give_up) = home::chase(st.chase, tid, distance(at, pos), now, p);
    st.chase = Some(chase);
    // a target out of sight (behind a wall, in a cave under the village) is given up, unless it attacks someone
    let seen = living.has_line_of_sight(host, target.entity()).unwrap_or(false);
    let aim = foes.iter().find(|h| h.id == tid).map_or(Aim::Player, |h| h.foe.aim);
    let was = st.unseen.filter(|(id, _)| *id == tid).map(|(_, t)| t);
    let (since, lost) = home::lost_from_sight(seen, aim, pos[1], at[1], was, now);
    st.unseen = since.map(|t| (tid, t));
    // a target with no path that keeps off big drops (across a trench, in a pit) is given up as out of reach
    let walkable = give_up || lost || super::walk::go(host, guard, &mut st.route, at, cfg.chase_speed, now);
    if give_up || lost || !walkable {
        st.route = None;
        home::ignore(&mut st.ignored, Ignored { id: tid, pos: at });
        st.chase = None;
        let _ = mob.set_target(host, None);
        let _ = mob.stop(host);
        return;
    }
    if !seen {
        return;
    }
    // face the target it sees, not the player the villager brain looks at
    let eye = [at[0], at[1] + 1.5, at[2]];
    let _ = mob.look_at(host, eye);
    let (yaw, _) = home::look_angles([pos[0], pos[1] + 1.6, pos[2]], eye);
    let _ = guard.entity.set_head_yaw(host, yaw);
}

/// A guard with no target: back into the village when it strayed; on watch at night, a walk to one of its people now
/// and then. By day it lives as a villager does (the meeting point, gossip, idle walks), only kept inside the
/// village (the owner, 2026-12-09: no patrols by day).
#[allow(clippy::too_many_arguments)]
fn idle(
    host: &mut dyn ServerHost,
    guard: &Seen,
    st: &mut State,
    centre: [f64; 3],
    villagers: &[[f64; 3]],
    now: i64,
    patrols: bool,
    cfg: &Settings,
) {
    let Some(mob) = host.mob(guard.entity) else { return };
    let pos = guard.villager.pos;
    if home::strayed(pos, centre, &cfg.home) {
        if now >= st.next_patrol {
            let _ = mob.move_to(host, centre, WALK);
            st.next_patrol = now + 20;
        }
        return;
    }
    if !patrols || cfg.home.patrol == 0 || now < st.next_patrol {
        return;
    }
    let seed = (now as u64 / 20).wrapping_mul(0x9E37_79B9) ^ u64::from(guard.villager.id);
    if let Some(at) = home::patrol_point(villagers, seed) {
        // a point with no path that keeps off big drops is skipped: another is taken next time
        st.route = None;
        let _ = super::walk::go(host, guard, &mut st.route, at, WALK, now);
    }
    st.next_patrol = now + i64::from(cfg.home.patrol) + i64::from(guard.villager.id % 40);
}
