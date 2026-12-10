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

/// The attributes of a node that a step reads.
#[derive(Clone, Copy)]
pub struct NodeInfo {
    pub z: i32,
    pub clear: u8,
    pub kind: Kind,
}

#[inline]
pub fn info(m: &Map, n: u32) -> Option<NodeInfo> {
    if n < m.cells {
        let r = m.rec[n as usize];
        if r.flags & crate::map::F_SOLID != 0 {
            return None;
        }
        Some(NodeInfo { z: r.z as i32, clear: r.clear, kind: Kind::Ground })
    } else {
        let e = &m.extras[(n - m.cells) as usize];
        Some(NodeInfo { z: e.z as i32, clear: e.clear, kind: e.kind })
    }
}

/// The ordinary step from node a to node b of a neighbouring cell, without the
/// corner check. Returns the time in ticks and whether the unit ducks.
#[inline]
pub fn plain_step(m: &Map, ct: &CostTable, a: u32, b: u32, u: UnitSpec, diag: bool) -> Option<(Fx, bool)> {
    let ia = info(m, a)?;
    plain_step_from(m, ct, ia, b, u, diag)
}

/// As `plain_step`, with the attributes of the source node already read.
#[inline]
pub fn plain_step_from(m: &Map, ct: &CostTable, ia: NodeInfo, b: u32, u: UnitSpec, diag: bool) -> Option<(Fx, bool)> {
    let (ib, surf) = if b < m.cells {
        let r = m.rec[b as usize];
        let f = r.flags;
        if f & crate::map::F_SOLID != 0 {
            return None;
        }
        let surf = if f & F_WATER != 0 {
            Surface::Water
        } else if f & F_MUD != 0 {
            Surface::Mud
        } else {
            Surface::Land
        };
        (NodeInfo { z: r.z as i32, clear: r.clear, kind: Kind::Ground }, surf)
    } else {
        let e = &m.extras[(b - m.cells) as usize];
        (NodeInfo { z: e.z as i32, clear: e.clear, kind: e.kind }, Surface::Land)
    };
    let dz = ib.z - ia.z;
    if !joins(ia.kind, ib.kind, dz) {
        return None;
    }
    let g = ia.clear.min(ib.clear);
    let k = if g == crate::map::SKY {
        0
    } else {
        match passing(u.soldiers, g) {
            Pass::Blocked => return None,
            Pass::Normal => 0,
            Pass::Duck(k) => k,
        }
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
/// `search` adds the expected waiting time at a ladder; the movement itself
/// uses the climbing time alone.
pub fn special_cost(m: &Map, ct: &CostTable, kind: SpecialKind, levels: i32, u: UnitSpec, search: bool) -> Option<Fx> {
    match kind {
        SpecialKind::Ladder { id, up } => {
            if u.soldiers > m.ladders[id as usize].max_soldiers || levels <= 0 {
                return None;
            }
            let own = ct.ladder(levels, up);
            if up && search {
                // Units queue at the foot (§5.6): each unit already planned to
                // climb adds one crossing, up and down, to the expected time.
                let cross = ct.ladder(levels, true).add(ct.ladder(levels, false));
                Some(own.add(cross.mul_int(m.ladder_planned[id as usize] as i64)))
            } else {
                Some(own)
            }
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
/// The order of the calls is fixed: the 4 orthogonal directions of NEIGH8, then
/// the 4 diagonal ones, floors in node order, then special edges in node order.
/// A diagonal step is allowed only if both orthogonal cells beside it can be
/// entered from a (no corner cutting); the orthogonal pass records this.
#[inline]
pub fn for_each_step(m: &Map, ct: &CostTable, a: u32, u: UnitSpec, mut f: impl FnMut(Step)) {
    let Some(ia) = info(m, a) else { return };
    let ca = m.cell_of(a);
    let (x, y) = m.xy(ca);
    // open[i]: some floor of the orthogonal neighbour i can be entered from a.
    let mut open = [false; 4];
    for (i, (dx, dy)) in NEIGH8.iter().enumerate() {
        let Some(nc) = m.cell(x + dx, y + dy) else { continue };
        let diag = i >= 4;
        if diag {
            // NEIGH8[0..4] = (1,0), (-1,0), (0,1), (0,-1).
            let ox = if *dx == 1 { 0 } else { 1 };
            let oy = if *dy == 1 { 2 } else { 3 };
            if !open[ox] || !open[oy] {
                continue;
            }
        }
        let (g, ex) = m.floors(nc);
        if g {
            if let Some((cost, duck)) = plain_step_from(m, ct, ia, nc, u, diag) {
                if !diag {
                    open[i] = true;
                }
                f(Step { to: nc, cost, ladder: None, duck });
            }
        }
        for b in ex {
            if let Some((cost, duck)) = plain_step_from(m, ct, ia, b, u, diag) {
                if !diag {
                    open[i] = true;
                }
                f(Step { to: b, cost, ladder: None, duck });
            }
        }
    }
    for s in m.specials_from(a) {
        if let Some(cost) = special_cost(m, ct, s.kind, s.levels, u, true) {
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
        if let Some(cost) = special_cost(m, ct, s.kind, s.levels, u, false) {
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
            if let Some(cost) = special_cost(m, ct, r.kind, r.levels, u, true) {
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
