//! Moves home a guard that cannot get where it should (`rules::stuck`): one that comes no nearer home from outside
//! the village, or one penned in anywhere (`rules::pen`), when no player sees it or the spot (`rules::view`).

use std::collections::HashMap;

use mod_api::{BlockShapeKind, ClipBlock, ClipFluid, LeashHolder, LevelRef, ServerHost};

use super::Seen;
use crate::config::Settings;
use crate::rules::home::flat;
use crate::rules::pen;
use crate::rules::stuck::{self, Hold, Stuck};
use crate::rules::view::{self, Viewer};

/// How far above and below the centre's height a spot is looked for, in blocks.
const HEIGHT: i32 = 6;
/// How often a guard is checked for a pen, in ticks (each guard on its own tick).
const PEN_EVERY: i64 = 200;
/// A column no walk reaches: the walk from a spot must pass the cell limit to count as open.
const NOWHERE: [i32; 2] = [i32::MAX, i32::MAX];

/// What the mod keeps of a guard for this rule.
#[derive(Clone, Copy, Debug, Default)]
pub struct Watch {
    stuck: Option<Stuck>,
    penned: Option<i64>,
    /// After a move home: the spot, and until when the guard is kept there (its brain may still want to walk
    /// back to where it was stuck; the mod API cannot clear that).
    settle: Option<([f64; 3], i64)>,
}

/// How long a guard moved home is kept near its spot, in ticks.
const SETTLE: i64 = 200;
/// The pace a guard is walked back to its spot at.
const WALK: f64 = 0.6;

/// Whether a guard can stand at a block, read from the level and kept in `cache`.
pub fn stand(host: &dyn ServerHost, level: LevelRef, cache: &mut HashMap<[i32; 3], bool>, p: [i32; 3]) -> bool {
    *cache.entry(p).or_insert_with(|| {
        let shape = |q: [i32; 3]| {
            let state = level.block_state(host, q)?;
            let boxes = level.block_shape(host, state, q, BlockShapeKind::Collision)?;
            Some((boxes, state.block().id(host).to_string()))
        };
        let free = |q: [i32; 3]| shape(q).is_some_and(|(b, id)| pen::free(b.is_empty(), &id));
        let ground = shape([p[0], p[1] - 1, p[2]])
            .filter(|(b, _)| !b.is_empty())
            .map(|(b, _)| b.iter().map(|x| x[4]).fold(0.0, f64::max));
        pen::standable(ground, free(p), free([p[0], p[1] + 1, p[2]]))
    })
}

/// Keeps the watch of a guard up to date and moves it home when it is due. True when it was moved.
pub fn rescue(
    host: &mut dyn ServerHost,
    guard: &Seen,
    w: &mut Watch,
    centre: [f64; 3],
    fighting: bool,
    now: i64,
    cfg: &Settings,
) -> bool {
    if cfg.stuck <= 0 {
        return false;
    }
    let (e, pos) = (guard.entity, guard.villager.pos);
    let Some(level) = e.level(host) else { return false };
    if let Some((spot, until)) = w.settle {
        if now >= until {
            w.settle = None;
        } else if now % 20 == 0
            && flat(pos, spot) > 3.0
            && let Some(mob) = host.mob(e)
        {
            let _ = mob.move_to(host, spot, WALK);
        }
    }
    let d = flat(pos, centre);
    w.stuck = stuck::track(w.stuck, d, d > cfg.home.radius + cfg.home.margin, fighting, now);
    if (now + i64::from(guard.villager.id)) % PEN_EVERY == 0 {
        let start = [
            pos[0].floor() as i32,
            (pos[1] + 0.01).floor() as i32,
            pos[2].floor() as i32,
        ];
        let home = [centre[0].floor() as i32, centre[2].floor() as i32];
        let mut cache = HashMap::new();
        let first = stand(host, level, &mut cache, start);
        let open = !first || pen::open(start, home, &mut |p| stand(host, level, &mut cache, p));
        w.penned = stuck::penned(w.penned, !fighting && !open, now);
    }
    if !stuck::due(w.stuck, w.penned, now, cfg.stuck, Hold::default()) {
        return false;
    }
    let Some(spot) = spot(host, level, centre, cfg.home.radius / 2.0) else {
        return false;
    };
    let hold = Hold {
        sleeping: host.living(e).is_some_and(|l| l.is_sleeping(host).unwrap_or(false)),
        riding: e.vehicle(host).is_some(),
        leashed: !matches!(e.leash_holder(host), None | Some(LeashHolder::Unleashed)),
        watched: seen(host, level, [pos[0], pos[1] + 1.5, pos[2]], cfg) || seen(host, level, spot, cfg),
    };
    if !stuck::due(w.stuck, w.penned, now, cfg.stuck, hold) || !e.teleport_to(host, spot, None) {
        return false;
    }
    if let Some(mob) = host.mob(e) {
        let _ = mob.stop(host);
    }
    *w = Watch {
        settle: Some((spot, now + SETTLE)),
        ..Watch::default()
    };
    true
}

/// Whether a player of the level sees `at`: very near it, or looking at it with no block between.
fn seen(host: &dyn ServerHost, level: LevelRef, at: [f64; 3], cfg: &Settings) -> bool {
    level.online_players(host).unwrap_or_default().into_iter().any(|p| {
        let e = p.entity();
        let (Some(eye), Some(look)) = (e.eye_position(host), e.view_vector(host)) else {
            return false;
        };
        let v = Viewer { eye, look };
        view::too_near(&v, at)
            || (view::in_cone(&v, at, cfg.seen_range, cfg.view_angle)
                && level
                    .clip(host, eye, at, ClipBlock::Collider, ClipFluid::None)
                    .is_none_or(|hit| hit.miss))
    })
}

/// An open spot to stand on near `centre`, nearest first: not in a pen. None when there is none.
fn spot(host: &dyn ServerHost, level: LevelRef, centre: [f64; 3], radius: f64) -> Option<[f64; 3]> {
    let cy = centre[1].floor() as i32;
    let mut cache = HashMap::new();
    for [x, z] in stuck::columns(centre, radius) {
        for dy in 0..=2 * HEIGHT {
            // from the centre's height out: 0, +1, -1, +2, -2...
            let y = cy + if dy % 2 == 0 { -dy / 2 } else { dy / 2 + 1 };
            let p = [x, y, z];
            if stand(host, level, &mut cache, p) {
                if pen::open(p, NOWHERE, &mut |q| stand(host, level, &mut cache, q)) {
                    return Some([f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5]);
                }
                break;
            }
        }
    }
    None
}
