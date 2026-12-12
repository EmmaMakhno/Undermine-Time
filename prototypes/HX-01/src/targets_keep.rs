//! A changed target rule of task HX-24, for a question to the owner
//! (`docs/measurements/hex-targets.md`, group 2). A unit keeps its target of the previous tick
//! while that target's centre lies within the unit's range (GDD §10.2); otherwise it finds the
//! nearest unit of another player within range, of equally near units the one with the lowest
//! identifier, as the rule of group 1 does. The changed rule also ends a target when it dies or
//! stops being visible (§10.6); the scenario has no deaths and no sight, so neither end occurs.
use crate::targets::NONE;
use crate::targets2::{in_range, Blocks8, StepSets};
use crate::units::Unit;
use alloc::vec::Vec;

/// Method K. `out` holds the targets of the previous tick (or anything, with `first` set) and
/// receives those of this tick. Returns the number of searches made.
pub fn keep(units: &[Unit], blocks: &Blocks8, first: bool, width: i32, height: i32, out: &mut Vec<u32>) -> u32 {
    if first {
        out.clear();
        out.resize(units.len(), NONE);
    }
    let mut n = 0;
    for i in 0..units.len() {
        let t = out[i];
        if t != NONE && in_range(&units[i], &units[t as usize]) {
            continue;
        }
        out[i] = blocks.search(units, i, width, height);
        n += 1;
    }
    n
}

/// Method KA: method K, with a unit that had no target in the previous tick searching only if
/// it stepped in this tick or a unit of another player stepped in a block of its search
/// rectangle (`StepSets` on 8-blocks). Otherwise no unit of another player can have come
/// within its range, so the search would again find none. Gives the same targets as K.
pub fn keep_changed(units: &[Unit], blocks: &Blocks8, sets: &StepSets, stepped: &[bool], first: bool, width: i32, height: i32, out: &mut Vec<u32>) -> u32 {
    if first {
        out.clear();
        out.resize(units.len(), NONE);
    }
    let mut n = 0;
    for i in 0..units.len() {
        let t = out[i];
        if t != NONE {
            if in_range(&units[i], &units[t as usize]) {
                continue;
            }
        } else if !first && !stepped[i] && !sets.enemy_stepped(&units[i], width, height) {
            continue;
        }
        out[i] = blocks.search(units, i, width, height);
        n += 1;
    }
    n
}
