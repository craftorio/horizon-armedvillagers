//! Care for a hurt guard, as pure rules: a cleric's heal, a smith's repair and a slow rest, each with a timer and
//! a limit for each game day. Times are game ticks; the host gathers who stands near whom and applies the answer.

use std::collections::HashMap;

/// The length of a game day in ticks.
pub const DAY_TICKS: i64 = 24_000;

/// The numbers of care, from the config.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CareParams {
    /// Ticks between two care rounds of one guard.
    pub interval: u32,
    pub cleric_range: f64,
    pub cleric_heal: f32,
    pub cleric_per_day: u32,
    pub smith_range: f64,
    /// Durability a smith gives back in one round, to each piece of gear.
    pub smith_repair: u32,
    pub smith_per_day: u32,
    /// Ticks without a hit before a guard rests.
    pub rest_after: u32,
    pub rest_heal: f32,
    pub rest_interval: u32,
}

impl Default for CareParams {
    fn default() -> Self {
        Self {
            interval: 80,
            cleric_range: 8.0,
            cleric_heal: 4.0,
            cleric_per_day: 12,
            smith_range: 8.0,
            smith_repair: 25,
            smith_per_day: 12,
            rest_after: 200,
            rest_heal: 1.0,
            rest_interval: 80,
        }
    }
}

/// What one guard has: how much of its day's care is used and when each timer last ran.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Record {
    day: i64,
    cleric_used: u32,
    smith_used: u32,
    last_round: Option<i64>,
    last_rest: Option<i64>,
    last_hurt: Option<i64>,
}

/// What a guard stands near, read by the host for one round.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Near {
    pub hurt: bool,
    pub cleric: bool,
    pub smith: bool,
    pub gear_damaged: bool,
}

/// What to do for one guard now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Care {
    /// Health from a cleric (hearts shown); 0 when none.
    pub cleric_heal: f32,
    /// Durability from a smith for each damaged piece; 0 when none.
    pub smith_repair: u32,
    /// Health from rest; 0 when none.
    pub rest_heal: f32,
}

impl Care {
    pub fn is_none(&self) -> bool {
        self.cleric_heal == 0.0 && self.smith_repair == 0 && self.rest_heal == 0.0
    }
}

/// The care books of all guards.
#[derive(Debug, Default)]
pub struct Ledger {
    guards: HashMap<u32, Record>,
}

fn due(last: Option<i64>, now: i64, every: u32) -> bool {
    last.is_none_or(|t| now - t >= i64::from(every))
}

impl Ledger {
    /// A guard was hurt at `now`: its rest starts over.
    pub fn hurt(&mut self, id: u32, now: i64) {
        self.guards.entry(id).or_default().last_hurt = Some(now);
    }

    /// When guard `id` was last hurt.
    pub fn last_hurt(&self, id: u32) -> Option<i64> {
        self.guards.get(&id).and_then(|r| r.last_hurt)
    }

    /// Forget guards that are not in `alive`.
    pub fn retain(&mut self, alive: &[u32]) {
        self.guards.retain(|id, _| alive.contains(id));
    }

    /// The care a guard gets at tick `now`; the limits and timers move on.
    pub fn plan(&mut self, id: u32, now: i64, near: Near, p: &CareParams) -> Care {
        let day = now.div_euclid(DAY_TICKS);
        let r = self.guards.entry(id).or_default();
        if r.day != day {
            *r = Record {
                day,
                last_round: r.last_round,
                last_rest: r.last_rest,
                last_hurt: r.last_hurt,
                ..Record::default()
            };
        }
        let mut care = Care::default();
        if due(r.last_round, now, p.interval) {
            let mut acted = false;
            if near.hurt && near.cleric && r.cleric_used < p.cleric_per_day {
                r.cleric_used += 1;
                care.cleric_heal = p.cleric_heal;
                acted = true;
            }
            if near.gear_damaged && near.smith && r.smith_used < p.smith_per_day {
                r.smith_used += 1;
                care.smith_repair = p.smith_repair;
                acted = true;
            }
            // The timer runs only when a round did something, so a guard that walks up to a cleric is healed at
            // once, not up to a round later.
            if acted {
                r.last_round = Some(now);
            }
        }
        let rested = r.last_hurt.is_none_or(|t| now - t >= i64::from(p.rest_after));
        // only damage taken stops the rest (the owner, 2026-12-09): not a target, the guard's own blows, sleep or the
        // watch
        if near.hurt && rested && due(r.last_rest, now, p.rest_interval) {
            care.rest_heal = p.rest_heal;
            r.last_rest = Some(now);
        }
        care
    }
}

/// The health one rest gives: `rest_heal` for a guard of the base max health, and as much more as a level raised
/// its max (a guard of twice the health heals twice as fast), so a far guard rests back to full as quickly.
pub fn rest_amount(rest_heal: f32, max: f32, base: f64) -> f32 {
    rest_heal * (f64::from(max) / base).max(1.0) as f32
}

/// How much durability to give back to a piece with `damage` taken: no more than it has lost.
pub fn repaired(damage: u32, amount: u32) -> u32 {
    damage.saturating_sub(amount)
}

/// The professions whose villagers heal guards, and the ones whose villagers repair their gear.
pub const CLERIC: &str = "minecraft:cleric";
pub const SMITHS: [&str; 3] = ["minecraft:toolsmith", "minecraft:weaponsmith", "minecraft:armorer"];

pub fn is_smith(profession: &str) -> bool {
    SMITHS.contains(&profession)
}

/// The guards that answer a hit on a villager at `at`: those within `range`, nearest first. A range of 0 turns the
/// alert off.
pub fn alerted(at: [f64; 3], guards: &[(u32, [f64; 3])], range: f64) -> Vec<u32> {
    if range <= 0.0 {
        return Vec::new();
    }
    let mut near: Vec<(f64, u32)> = guards
        .iter()
        .map(|&(id, pos)| (super::distance(at, pos), id))
        .filter(|&(d, _)| d <= range)
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.into_iter().map(|(_, id)| id).collect()
}

#[cfg(test)]
mod tests;
