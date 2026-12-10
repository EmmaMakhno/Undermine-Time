//! The walkable graph: cells, floors and special edges.
//!
//! A node is a place where a unit stands. Node `c` for `c < cells` is the ground
//! floor of cell `c`. Nodes from `cells` upward are extra floors: wall tops, gate
//! tops, tower interiors and tunnel floors. Every number is a whole number.

use crate::rng::Rng;

pub const NONE: u32 = u32::MAX;
/// Clearance of a floor under open sky.
pub const SKY: u8 = 255;
pub const LEVEL_MIN: i8 = -7;
pub const LEVEL_MAX: i8 = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Ground,
    WallTop,
    GateTop,
    Tower,
    Tunnel,
}

/// Cell flags.
pub const F_SOLID: u8 = 1; // wall or tower: no ground floor
pub const F_WATER: u8 = 2;
pub const F_MUD: u8 = 4;
pub const F_GATE: u8 = 8;
pub const F_PROTECTED: u8 = 16; // terrain changes never touch it
pub const F_SPECIAL: u8 = 32; // some node of the cell has special edges
pub const F_EXTRA: u8 = 64; // the cell has extra floors

#[derive(Clone, Copy, Debug)]
pub struct Extra {
    pub cell: u32,
    pub z: i8,
    pub clear: u8,
    pub kind: Kind,
    pub owner: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpecialKind {
    /// Ladder number; up is true when the step goes from the ground to the wall top.
    Ladder { id: u16, up: bool },
    /// Tower step, usable by the tower's owner only.
    Tower { owner: u8 },
}

#[derive(Clone, Copy, Debug)]
pub struct Special {
    pub from: u32,
    pub to: u32,
    pub kind: SpecialKind,
    /// Levels climbed or descended.
    pub levels: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct Ladder {
    /// Largest unit, in soldiers, that climbs it (§5.6: 3 or 6).
    pub max_soldiers: u8,
}

#[derive(Clone, Copy, Debug)]
pub struct Gate {
    pub cell: u32,
    pub height: u8,
    pub state: GateState,
}

/// State of a gate (§5.5). A gate closes in T_close = 3 s and opens in
/// T_open = T_close / 3 = 1 s. A unit passes a gate that is open or closing; a
/// closing gate shuts at the end of its closing time. A unit does not pass a gate
/// that is closed or opening; an opening gate lets units pass once it is fully open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GateState {
    Open,
    /// Ticks of closing time left. The count pauses while a unit is in the opening.
    Closing(u16),
    Closed,
    /// Ticks of opening time left.
    Opening(u16),
}

/// T_close = 3 s = 60 ticks of 50 ms (§5.5, `spec/F1`: 20 ticks per second).
pub const GATE_CLOSE_TICKS: u16 = 60;
/// T_open = T_close / 3 = 1 s = 20 ticks (§5.5).
pub const GATE_OPEN_TICKS: u16 = GATE_CLOSE_TICKS / 3;

/// The ground data of one cell in one word, so that a step reads one load:
/// level, clearance and flags.
#[derive(Clone, Copy, Debug, Default)]
pub struct CellRec {
    pub z: i8,
    pub clear: u8,
    pub flags: u8,
}

pub struct Map {
    pub side: u32,
    /// log2(side) when side is a power of two.
    pub shift: Option<u32>,
    pub cells: u32,
    /// Copy of ground_z, ground_clear and flags; `set_z` and `set_clear` keep it equal.
    pub rec: Vec<CellRec>,
    pub ground_z: Vec<i8>,
    /// Clearance of the ground floor: SKY, a gate height, or 0 for a closed gate.
    pub ground_clear: Vec<u8>,
    pub flags: Vec<u8>,
    pub ext_start: Vec<u32>,
    pub extras: Vec<Extra>,
    /// Special edges sorted by `from`.
    pub specials: Vec<Special>,
    pub ladders: Vec<Ladder>,
    /// Units whose current route climbs each ladder and that have not climbed it
    /// yet. The route search adds their crossing time to the ladder's cost.
    pub ladder_planned: Vec<u32>,
    pub gates: Vec<Gate>,
    /// Centre cell of each player's base.
    pub bases: Vec<(i32, i32)>,
    pub base_z: Vec<i8>,
}

impl Map {
    #[inline]
    pub fn node_count(&self) -> u32 {
        self.cells + self.extras.len() as u32
    }
    #[inline]
    pub fn cell_of(&self, n: u32) -> u32 {
        if n < self.cells {
            n
        } else {
            self.extras[(n - self.cells) as usize].cell
        }
    }
    #[inline]
    pub fn xy(&self, c: u32) -> (i32, i32) {
        match self.shift {
            Some(sh) => ((c & (self.side - 1)) as i32, (c >> sh) as i32),
            None => ((c % self.side) as i32, (c / self.side) as i32),
        }
    }
    pub fn set_z(&mut self, c: u32, z: i8) {
        self.ground_z[c as usize] = z;
        self.rec[c as usize].z = z;
    }
    pub fn set_clear(&mut self, c: u32, g: u8) {
        self.ground_clear[c as usize] = g;
        self.rec[c as usize].clear = g;
    }
    #[inline]
    pub fn cell(&self, x: i32, y: i32) -> Option<u32> {
        if x < 0 || y < 0 || x >= self.side as i32 || y >= self.side as i32 {
            None
        } else {
            Some(y as u32 * self.side + x as u32)
        }
    }
    #[inline]
    pub fn z(&self, n: u32) -> i32 {
        if n < self.cells {
            self.ground_z[n as usize] as i32
        } else {
            self.extras[(n - self.cells) as usize].z as i32
        }
    }
    #[inline]
    pub fn clear(&self, n: u32) -> u8 {
        if n < self.cells {
            self.ground_clear[n as usize]
        } else {
            self.extras[(n - self.cells) as usize].clear
        }
    }
    #[inline]
    pub fn kind(&self, n: u32) -> Kind {
        if n < self.cells {
            Kind::Ground
        } else {
            self.extras[(n - self.cells) as usize].kind
        }
    }
    /// Whether node n exists as a place to stand now.
    #[inline]
    pub fn exists(&self, n: u32) -> bool {
        if n < self.cells {
            self.flags[n as usize] & F_SOLID == 0
        } else {
            true
        }
    }
    /// Nodes of cell c: its ground floor (if any) and its extra floors.
    #[inline]
    pub fn floors(&self, c: u32) -> (bool, std::ops::Range<u32>) {
        let f = self.rec[c as usize].flags;
        let g = f & F_SOLID == 0;
        if f & F_EXTRA == 0 {
            return (g, 0..0);
        }
        let a = self.ext_start[c as usize];
        let b = self.ext_start[c as usize + 1];
        (g, (self.cells + a)..(self.cells + b))
    }
    pub fn specials_from(&self, n: u32) -> &[Special] {
        let c = self.cell_of(n);
        if self.flags[c as usize] & F_SPECIAL == 0 {
            return &[];
        }
        let lo = self.specials.partition_point(|s| s.from < n);
        let hi = self.specials.partition_point(|s| s.from <= n);
        &self.specials[lo..hi]
    }
    pub fn special_between(&self, a: u32, b: u32) -> Option<Special> {
        self.specials_from(a).iter().copied().find(|s| s.to == b)
    }
}

/// Builder: describes structures on a plain height field, then freezes them into a Map.
pub struct Builder {
    pub side: u32,
    pub ground_z: Vec<i8>,
    pub flags: Vec<u8>,
    pub ground_clear: Vec<u8>,
    /// Extra floors per cell before freezing.
    pub extra_list: Vec<Vec<Extra>>,
    /// Special edges given by (cell, kind of floor, cell, kind of floor, kind, levels).
    pub spec_list: Vec<(u32, Kind, u32, Kind, SpecialKind, i32)>,
    pub ladders: Vec<Ladder>,
    pub gates: Vec<Gate>,
    pub bases: Vec<(i32, i32)>,
    pub base_z: Vec<i8>,
}

impl Builder {
    pub fn flat(side: u32, z: i8) -> Builder {
        let cells = (side * side) as usize;
        Builder {
            side,
            ground_z: vec![z; cells],
            flags: vec![0; cells],
            ground_clear: vec![SKY; cells],
            extra_list: vec![Vec::new(); cells],
            spec_list: Vec::new(),
            ladders: Vec::new(),
            gates: Vec::new(),
            bases: Vec::new(),
            base_z: Vec::new(),
        }
    }
    pub fn c(&self, x: i32, y: i32) -> u32 {
        y as u32 * self.side + x as u32
    }
    /// A wall cell of height h (levels above the ground), owned by `owner`.
    pub fn wall(&mut self, x: i32, y: i32, h: i8, owner: u8) {
        let c = self.c(x, y) as usize;
        if self.flags[c] & (F_SOLID | F_GATE) != 0 {
            return;
        }
        self.flags[c] |= F_SOLID | F_PROTECTED;
        let z = self.ground_z[c] + h;
        self.extra_list[c].push(Extra { cell: c as u32, z, clear: SKY, kind: Kind::WallTop, owner });
    }
    /// A gate of opening height g in a wall of height h (§5.5). Units walk over it.
    pub fn gate(&mut self, x: i32, y: i32, g: u8, h: i8, owner: u8) {
        let c = self.c(x, y) as usize;
        self.flags[c] = (self.flags[c] & !F_SOLID) | F_GATE | F_PROTECTED;
        self.extra_list[c].retain(|e| e.kind != Kind::WallTop);
        self.ground_clear[c] = g;
        let top = self.ground_z[c] + h.max(g as i8);
        self.extra_list[c].push(Extra { cell: c as u32, z: top, clear: SKY, kind: Kind::GateTop, owner });
        self.gates.push(Gate { cell: c as u32, height: g, state: GateState::Open });
    }
    /// A tower on 2 x 2 cells with its lower corner at (x, y) (§5.1). Its interior
    /// node in each cell joins the adjacent ground and wall tops, for the owner only.
    pub fn tower(&mut self, x: i32, y: i32, owner: u8) {
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let c = self.c(x + dx, y + dy) as usize;
            self.flags[c] |= F_SOLID | F_PROTECTED;
            self.extra_list[c].retain(|e| e.kind != Kind::WallTop);
            let z = self.ground_z[c];
            self.extra_list[c].push(Extra { cell: c as u32, z, clear: SKY, kind: Kind::Tower, owner });
        }
    }
    /// One tunnel floor cell at floor level z with height h (§6.1).
    pub fn tunnel(&mut self, x: i32, y: i32, z: i8, h: u8) {
        let c = self.c(x, y) as usize;
        self.flags[c] |= F_PROTECTED;
        self.extra_list[c].push(Extra { cell: c as u32, z, clear: h, kind: Kind::Tunnel, owner: 255 });
    }
    /// A ladder across the wall cell (wx, wy) between the ground cells a and b (§5.6).
    pub fn ladder(&mut self, wx: i32, wy: i32, a: (i32, i32), b: (i32, i32), max_soldiers: u8) {
        let id = self.ladders.len() as u16;
        self.ladders.push(Ladder { max_soldiers });
        let w = self.c(wx, wy);
        for g in [a, b] {
            let gc = self.c(g.0, g.1);
            let wall_top = self.extra_list[w as usize].iter().find(|e| e.kind == Kind::WallTop).expect("wall").z;
            let lv = (wall_top - self.ground_z[gc as usize]) as i32;
            self.flags[gc as usize] |= F_PROTECTED;
            self.spec_list.push((gc, Kind::Ground, w, Kind::WallTop, SpecialKind::Ladder { id, up: true }, lv));
            self.spec_list.push((w, Kind::WallTop, gc, Kind::Ground, SpecialKind::Ladder { id, up: false }, lv));
        }
    }

    pub fn freeze(mut self) -> Map {
        let cells = self.side * self.side;
        // Tower edges: each tower node joins the ground and wall tops of the
        // 4 orthogonal neighbours, and the other cells of its tower.
        let mut tower_specs = Vec::new();
        for c in 0..cells {
            let (x, y) = ((c % self.side) as i32, (c / self.side) as i32);
            let Some(t) = self.extra_list[c as usize].iter().find(|e| e.kind == Kind::Tower).copied() else {
                continue;
            };
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx >= self.side as i32 || ny >= self.side as i32 {
                    continue;
                }
                let nc = self.c(nx, ny);
                let sk = SpecialKind::Tower { owner: t.owner };
                if self.flags[nc as usize] & F_SOLID == 0 {
                    let lv = (self.ground_z[nc as usize] - t.z) as i32;
                    tower_specs.push((c, Kind::Tower, nc, Kind::Ground, sk, lv));
                    tower_specs.push((nc, Kind::Ground, c, Kind::Tower, sk, lv));
                }
                for e in self.extra_list[nc as usize].clone() {
                    if e.kind == Kind::WallTop || e.kind == Kind::GateTop {
                        let lv = (e.z - t.z) as i32;
                        tower_specs.push((c, Kind::Tower, nc, e.kind, sk, lv));
                        tower_specs.push((nc, e.kind, c, Kind::Tower, sk, lv));
                    }
                }
            }
        }
        self.spec_list.extend(tower_specs);
        let mut ext_start = Vec::with_capacity(cells as usize + 1);
        let mut extras = Vec::new();
        for c in 0..cells as usize {
            ext_start.push(extras.len() as u32);
            extras.extend(self.extra_list[c].iter().copied());
        }
        ext_start.push(extras.len() as u32);
        for c in 0..cells as usize {
            if ext_start[c + 1] > ext_start[c] {
                self.flags[c] |= F_EXTRA;
            }
        }
        let rec = (0..cells as usize)
            .map(|c| CellRec { z: self.ground_z[c], clear: self.ground_clear[c], flags: self.flags[c] })
            .collect();
        let mut map = Map {
            side: self.side,
            shift: if self.side.is_power_of_two() { Some(self.side.trailing_zeros()) } else { None },
            cells,
            rec,
            ground_z: self.ground_z,
            ground_clear: self.ground_clear,
            flags: self.flags,
            ext_start,
            extras,
            specials: Vec::new(),
            ladder_planned: vec![0; self.ladders.len()],
            ladders: self.ladders,
            gates: self.gates,
            bases: self.bases,
            base_z: self.base_z,
        };
        let find = |m: &Map, c: u32, k: Kind| -> u32 {
            if k == Kind::Ground {
                return c;
            }
            let (_, r) = m.floors(c);
            r.into_iter().find(|&n| m.kind(n) == k).expect("floor of kind")
        };
        let mut specials: Vec<Special> = self
            .spec_list
            .iter()
            .map(|&(a, ka, b, kb, kind, levels)| Special { from: find(&map, a, ka), to: find(&map, b, kb), kind, levels })
            .collect();
        specials.sort_by_key(|s| (s.from, s.to));
        for s in &specials {
            let c = map.cell_of(s.from) as usize;
            map.flags[c] |= F_SPECIAL;
            map.rec[c].flags |= F_SPECIAL;
        }
        map.specials = specials;
        map
    }
}

/// Generates the measurement map: hills, cliffs, lakes, a river, mud, and one
/// walled base per player with towers, gates of heights 1 to 3, a ladder, a
/// soil ramp on both sides of one wall, and a tunnel under the wall (§5, §6, §7).
pub fn generate(side: u32, players: u32, seed: u64) -> Map {
    let mut rng = Rng::new(seed ^ 0x5eed_0f_3a9);
    let mut b = Builder::flat(side, 0);
    let s = side as i32;
    // Hills: bilinear interpolation of random levels 0..5 on a grid of 32 cells.
    let g = 32;
    let gn = s / g + 2;
    let pts: Vec<i32> = (0..gn * gn).map(|_| rng.below(6) as i32).collect();
    for y in 0..s {
        for x in 0..s {
            let (gx, gy) = (x / g, y / g);
            let (fx, fy) = (x % g, y % g);
            let p = |i: i32, j: i32| pts[(j * gn + i) as usize];
            let top = p(gx, gy) * (g - fx) + p(gx + 1, gy) * fx;
            let bot = p(gx, gy + 1) * (g - fx) + p(gx + 1, gy + 1) * fx;
            let v = top * (g - fy) + bot * fy; // scaled by g*g
            let z = (v + g * g / 2) / (g * g);
            let c = b.c(x, y) as usize;
            b.ground_z[c] = z as i8;
        }
    }
    // Plateaus with cliff edges: rectangles raised by 2 levels.
    for _ in 0..side / 16 {
        let (x0, y0) = (rng.below(side) as i32, rng.below(side) as i32);
        let (w, h) = (4 + rng.below(20) as i32, 4 + rng.below(20) as i32);
        for y in y0..(y0 + h).min(s) {
            for x in x0..(x0 + w).min(s) {
                let c = b.c(x, y) as usize;
                b.ground_z[c] = (b.ground_z[c] + 2).min(LEVEL_MAX);
            }
        }
    }
    // Lakes: every cell at level 0 holds water. A river crosses the map.
    for c in 0..(side * side) as usize {
        if b.ground_z[c] == 0 {
            b.flags[c] |= F_WATER;
        }
    }
    let mut ry = s / 3;
    for x in 0..s {
        ry = (ry + rng.below(3) as i32 - 1).clamp(2, s - 3);
        for dy in 0..3 {
            let c = b.c(x, ry + dy) as usize;
            b.flags[c] |= F_WATER;
        }
    }
    // Mud patches (drained channels, §7.5).
    for _ in 0..side / 8 {
        let (cx, cy) = (rng.below(side) as i32, rng.below(side) as i32);
        for y in (cy - 4).max(0)..(cy + 4).min(s) {
            for x in (cx - 4).max(0)..(cx + 4).min(s) {
                let c = b.c(x, y) as usize;
                if b.flags[c] & F_WATER == 0 {
                    b.flags[c] |= F_MUD;
                }
            }
        }
    }
    // Bases on a ring around the centre.
    let half = 20; // walls on the square from centre-half to centre+half
    // The flattened area reaches half + 20 cells from the base centre.
    let radius = s / 2 - (half + 20) - 2;
    for p in 0..players {
        // Integer directions: 8 points on a square ring scaled by radius.
        let dirs = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];
        let (dx, dy) = dirs[((p * 8 / players.max(1)) % 8) as usize];
        let r = if dx != 0 && dy != 0 { radius * 7 / 10 } else { radius };
        let (bx, by) = (s / 2 + dx * r, s / 2 + dy * r);
        build_base(&mut b, p as u8, bx, by, half, &mut rng);
    }
    // Keep terrain changes away from the edge of protected cells.
    let mut prot = b.flags.iter().map(|f| f & F_PROTECTED != 0).collect::<Vec<_>>();
    for _ in 0..2 {
        let old = prot.clone();
        for y in 0..s {
            for x in 0..s {
                if old[b.c(x, y) as usize] {
                    for (dx, dy) in NEIGH8 {
                        let (nx, ny) = (x + dx, y + dy);
                        if nx >= 0 && ny >= 0 && nx < s && ny < s {
                            prot[b.c(nx, ny) as usize] = true;
                        }
                    }
                }
            }
        }
    }
    for (c, p) in prot.iter().enumerate() {
        if *p {
            b.flags[c] |= F_PROTECTED;
        }
    }
    b.freeze()
}

pub const NEIGH8: [(i32, i32); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];

fn build_base(b: &mut Builder, p: u8, bx: i32, by: i32, half: i32, rng: &mut Rng) {
    let zb: i8 = 3;
    b.bases.push((bx, by));
    b.base_z.push(zb);
    // Flatten the base and a margin of 14 cells; slope back to the terrain over 6 cells.
    let outer = half + 14;
    for y in by - outer - 6..=by + outer + 6 {
        for x in bx - outer - 6..=bx + outer + 6 {
            let c = b.c(x, y) as usize;
            let d = (x - bx).abs().max((y - by).abs());
            if d <= outer {
                b.ground_z[c] = zb;
                b.flags[c] &= !(F_WATER | F_MUD);
            } else {
                let t = d - outer; // 1..6
                let cur = b.ground_z[c] as i32;
                let want = zb as i32 + ((cur - zb as i32) * t) / 6;
                b.ground_z[c] = want as i8;
                b.flags[c] &= !F_WATER;
            }
        }
    }
    let h: i8 = 4; // wall height
    let (x0, y0, x1, y1) = (bx - half, by - half, bx + half, by + half);
    for x in x0..=x1 {
        b.wall(x, y0, h, p);
        b.wall(x, y1, h, p);
    }
    for y in y0..=y1 {
        b.wall(x0, y, h, p);
        b.wall(x1, y, h, p);
    }
    // Towers at the 4 corners, standing on the corner and inward.
    b.tower(x0, y0, p);
    b.tower(x1 - 1, y0, p);
    b.tower(x0, y1 - 1, p);
    b.tower(x1 - 1, y1 - 1, p);
    // Gates: south side height 1..3 by player, north side height 3.
    b.gate(bx, y1, 1 + p % 3, h, p);
    b.gate(bx, y0, 3, h, p);
    // Ladder on the east wall, for units up to 3 or 6 soldiers.
    let ly = by - 8;
    b.ladder(x1, ly, (x1 - 1, ly), (x1 + 1, ly), if p % 2 == 0 { 3 } else { 6 });
    // Soil ramps against the west wall on both sides, 2 cells wide (§6.4).
    for ry in [by + 6, by + 7] {
        for d in 1..=h as i32 {
            let lvl = zb + h - (d as i8 - 1);
            for (x, inside) in [(x0 - d, false), (x0 + d, true)] {
                let c = b.c(x, ry) as usize;
                let _ = inside;
                b.ground_z[c] = lvl;
                b.flags[c] |= F_PROTECTED;
            }
        }
    }
    // Tunnel under the east wall: open cuts down 3 levels, then a tunnel of
    // height 1 or 2, width 1, under the wall (§6.1).
    let ty = by + 10;
    let th = 1 + (p / 2) % 2;
    let zt = zb - 3;
    let xs_out = x1 + 8;
    let xs_in = x1 - 8;
    for i in 0..3 {
        let c_out = b.c(xs_out + 1 + i, ty) as usize;
        let c_in = b.c(xs_in - 1 - i, ty) as usize;
        let lvl = zt + i as i8;
        b.ground_z[c_out] = lvl;
        b.ground_z[c_in] = lvl;
        b.flags[c_out] |= F_PROTECTED;
        b.flags[c_in] |= F_PROTECTED;
    }
    for x in xs_in..=xs_out {
        b.tunnel(x, ty, zt, th);
    }
    let _ = rng;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_map_has_every_structure() {
        let m = generate(512, 8, 1);
        assert_eq!(m.bases.len(), 8);
        assert_eq!(m.gates.len(), 16);
        assert_eq!(m.ladders.len(), 8);
        let kinds = |k: Kind| m.extras.iter().filter(|e| e.kind == k).count();
        assert_eq!(kinds(Kind::WallTop), 8 * 146); // 160 wall cells, 12 under towers, 2 gates
        assert_eq!(kinds(Kind::Tower), 8 * 16);
        assert!(kinds(Kind::Tunnel) >= 8 * 17);
        assert!(m.flags.iter().any(|f| f & F_WATER != 0));
        assert!(m.flags.iter().any(|f| f & F_MUD != 0));
        // specials sorted
        assert!(m.specials.windows(2).all(|w| w[0].from <= w[1].from));
    }

    #[test]
    fn generation_is_deterministic() {
        let a = generate(256, 4, 7);
        let b = generate(256, 4, 7);
        assert_eq!(a.ground_z, b.ground_z);
        assert_eq!(a.flags, b.flags);
    }
}
