//! Which steps a unit may take, and what each step costs in ticks.

use crate::fixed::Fx;
use crate::map::{Kind, Map, SpecialKind, F_MUD, F_WATER, NEIGH8};
use crate::rules::{passing, CostTable, Pass, Surface, STEP_LEVELS_MAX};

/// What the search needs to know of a unit.
#[derive(Clone, Copy, Debug)]
pub struct UnitSpec {
    pub player: u8,
    pub soldiers: u8,
}

/// A step that a unit may take.
#[derive(Clone, Copy, Debug)]
pub struct Step {
    pub to: u32,
    pub cost: Fx,
    /// Ladder number if the step is on a ladder.
    pub ladder: Option<u16>,
    /// True if the unit ducks on this step (§5.5).
    pub duck: bool,
}

/// Whether two floors of neighbouring cells join, by their kinds and levels.
/// Ground and tunnel floors join at a step of at most 1 level (§10.5, §6.1).
/// Wall tops and gate tops join each other at a step of at most 1 level (§5.1).
/// A wall top joins the ground only at the same level: the ground is then a soil
/// ramp up to the wall's height (§6.4). Tower interiors join only by special edges.
#[inline]
fn joins(ka: Kind, kb: Kind, dz: i32) -> bool {
    use Kind::*;
    match (ka, kb) {
        (Ground | Tunnel, Ground | Tunnel) => dz.abs() <= STEP_LEVELS_MAX,
        (WallTop | GateTop, WallTop | GateTop) => dz.abs() <= STEP_LEVELS_MAX,
        (Ground, WallTop | GateTop) | (WallTop | GateTop, Ground) => dz == 0,
        _ => false,
    }
}

/// The ordinary step from node a to node b of a neighbouring cell, without the
/// corner check. Returns the time in ticks and whether the unit ducks.
#[inline]
pub fn plain_step(m: &Map, ct: &CostTable, a: u32, b: u32, u: UnitSpec, diag: bool) -> Option<(Fx, bool)> {
    if !m.exists(b) || !m.exists(a) {
        return None;
    }
    let dz = m.z(b) - m.z(a);
    if !joins(m.kind(a), m.kind(b), dz) {
        return None;
    }
    let g = m.clear(a).min(m.clear(b));
    let k = match passing(u.soldiers, g) {
        Pass::Blocked => return None,
        Pass::Normal => 0,
        Pass::Duck(k) => k,
    };
    let surf = if b < m.cells {
        let f = m.flags[b as usize];
        if f & F_WATER != 0 {
            Surface::Water
        } else if f & F_MUD != 0 {
            Surface::Mud
        } else {
            Surface::Land
        }
    } else {
        Surface::Land
    };
    Some((ct.step(diag, surf, dz, k), k > 0))
}

/// Whether some floor of cell c can be entered from node a by an orthogonal step.
#[inline]
fn cell_open_from(m: &Map, ct: &CostTable, a: u32, c: u32, u: UnitSpec) -> bool {
    let (g, ex) = m.floors(c);
    if g && plain_step(m, ct, a, c, u, false).is_some() {
        return true;
    }
    ex.into_iter().any(|n| plain_step(m, ct, a, n, u, false).is_some())
}

/// The cost of a special edge for unit u, or None if u may not use it.
#[inline]
pub fn special_cost(m: &Map, ct: &CostTable, kind: SpecialKind, levels: i32, u: UnitSpec) -> Option<Fx> {
    match kind {
        SpecialKind::Ladder { id, up } => {
            if u.soldiers > m.ladders[id as usize].max_soldiers || levels <= 0 {
                return None;
            }
            Some(ct.ladder(levels, up))
        }
        SpecialKind::Tower { owner } => {
            if owner != u.player {
                return None;
            }
            Some(ct.tower(levels))
        }
    }
}

/// Calls f for every step that unit u may take from node a.
/// The order of the calls is fixed: the 8 directions of NEIGH8, floors in
/// node order, then special edges in node order.
#[inline]
pub fn for_each_step(m: &Map, ct: &CostTable, a: u32, u: UnitSpec, mut f: impl FnMut(Step)) {
    let ca = m.cell_of(a);
    let (x, y) = m.xy(ca);
    for (i, (dx, dy)) in NEIGH8.iter().enumerate() {
        let Some(nc) = m.cell(x + dx, y + dy) else { continue };
        let diag = i >= 4;
        let (g, ex) = m.floors(nc);
        let mut try_node = |b: u32| {
            if let Some((cost, duck)) = plain_step(m, ct, a, b, u, diag) {
                if diag {
                    // No corner cutting: both orthogonal cells must be open from a.
                    let c1 = m.cell(x + dx, y).unwrap();
                    let c2 = m.cell(x, y + dy).unwrap();
                    if !cell_open_from(m, ct, a, c1, u) || !cell_open_from(m, ct, a, c2, u) {
                        return;
                    }
                }
                f(Step { to: b, cost, ladder: None, duck });
            }
        };
        if g {
            try_node(nc);
        }
        for b in ex {
            try_node(b);
        }
    }
    for s in m.specials_from(a) {
        if let Some(cost) = special_cost(m, ct, s.kind, s.levels, u) {
            let ladder = match s.kind {
                SpecialKind::Ladder { id, .. } => Some(id),
                _ => None,
            };
            f(Step { to: s.to, cost, ladder, duck: false });
        }
    }
}

/// The step from a to b for unit u if it is allowed now.
pub fn step_between(m: &Map, ct: &CostTable, a: u32, b: u32, u: UnitSpec) -> Option<Step> {
    let mut out = None;
    // Special edges first: a ladder or tower step between the two nodes.
    if let Some(s) = m.special_between(a, b) {
        if let Some(cost) = special_cost(m, ct, s.kind, s.levels, u) {
            let ladder = match s.kind {
                SpecialKind::Ladder { id, .. } => Some(id),
                _ => None,
            };
            return Some(Step { to: b, cost, ladder, duck: false });
        }
    }
    let (xa, ya) = m.xy(m.cell_of(a));
    let (xb, yb) = m.xy(m.cell_of(b));
    let (dx, dy) = (xb - xa, yb - ya);
    if dx.abs() > 1 || dy.abs() > 1 || (dx == 0 && dy == 0) {
        return None;
    }
    let diag = dx != 0 && dy != 0;
    if let Some((cost, duck)) = plain_step(m, ct, a, b, u, diag) {
        if diag {
            let c1 = m.cell(xa + dx, ya).unwrap();
            let c2 = m.cell(xa, ya + dy).unwrap();
            if !cell_open_from(m, ct, a, c1, u) || !cell_open_from(m, ct, a, c2, u) {
                return None;
            }
        }
        out = Some(Step { to: b, cost, ladder: None, duck });
    }
    out
}

/// Calls f(u_node, cost of the step u_node -> b) for every node from which unit
/// u may step to b: the reverse graph, used by the shared route field.
pub fn for_each_pred(m: &Map, ct: &CostTable, b: u32, u: UnitSpec, mut f: impl FnMut(u32, Fx)) {
    let cb = m.cell_of(b);
    let (x, y) = m.xy(cb);
    for (dx, dy) in NEIGH8.iter() {
        let Some(nc) = m.cell(x + dx, y + dy) else { continue };
        let (g, ex) = m.floors(nc);
        if g {
            if let Some(s) = step_between_plain(m, ct, nc, b, u) {
                f(nc, s);
            }
        }
        for a in ex {
            if let Some(s) = step_between_plain(m, ct, a, b, u) {
                f(a, s);
            }
        }
    }
    // Special edges come in pairs; the reverse of b -> a is a -> b.
    for s in m.specials_from(b) {
        if let Some(r) = m.special_between(s.to, b) {
            if let Some(cost) = special_cost(m, ct, r.kind, r.levels, u) {
                f(s.to, cost);
            }
        }
    }
}

#[inline]
fn step_between_plain(m: &Map, ct: &CostTable, a: u32, b: u32, u: UnitSpec) -> Option<Fx> {
    let (xa, ya) = m.xy(m.cell_of(a));
    let (xb, yb) = m.xy(m.cell_of(b));
    let (dx, dy) = (xb - xa, yb - ya);
    let diag = dx != 0 && dy != 0;
    let (cost, _) = plain_step(m, ct, a, b, u, diag)?;
    if diag {
        let c1 = m.cell(xa + dx, ya).unwrap();
        let c2 = m.cell(xa, ya + dy).unwrap();
        if !cell_open_from(m, ct, a, c1, u) || !cell_open_from(m, ct, a, c2, u) {
            return None;
        }
    }
    Some(cost)
}
