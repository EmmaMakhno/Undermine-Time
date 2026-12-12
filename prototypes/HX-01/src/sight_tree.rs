//! Exact sight by a tree of lines, task HX-23 (`docs/measurements/hex-sight-exact.md`). The
//! result is the result of `sight::compute` (§10.6, question Q-GEN-074, option 2) in every cell;
//! the cost is one table lookup, one comparison and one store per node.
//!
//! The exact rule hides a target cell t at step n from the eye if a cell c at step i of the line
//! `Grid::line` between them has ground g with g n > eye (n - i) + tg i. Dividing by i n gives
//! (g - eye) / i > (tg - eye) / n: the cell hides the target if its slope from the eye, in levels
//! per step, is above the target's slope. So t is visible if its slope is not below the
//! **horizon** of its line: the largest slope of the cells of the line before t.
//!
//! The **line tree** of an observer holds the lines from the observer to every cell within the
//! largest radius. Lines whose first cells are the same share those cells, so the tree is a
//! trie of the cell sequences of `Grid::line`. A **node** is one cell at one place of a shared
//! sequence; its depth is the step of that cell on each line through it, and its horizon is the
//! larger of its parent's horizon and its own slope. Each line is followed cell by cell, so the
//! horizon of a node is the horizon of every line through it: the result is exact. A cell that
//! is the end of its own line has one **target node**, the node where that line ends.
//!
//! The lines depend only on the offset from the observer and on the parity of the observer's
//! row (offset coordinates, "odd-r"), so the tree is built once per parity.
//!
//! Slopes are fractions d / i with whole d and i. They are replaced by their **rank**: the
//! position of the fraction among all fractions that can occur, equal fractions sharing a rank.
//! Ranks compare as the fractions do, so the result stays exact.
//!
//! `compute` is the version measured against the thresholds. The earlier versions
//! (`compute_per_node`, `compute_cells`, `compute_cut`, `compute_layout`, `compute_with`) give
//! the same marks and are kept so that the report's times can be taken again.
use crate::grid::{Grid, Shape};
use crate::sight::Observer;
use crate::terrain::World;
use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;

/// Height differences d = ground - eye lie in -D..=D; ground and eye lie in 0..=16.
const D: i32 = 16;
/// Columns of the rank table: one per height difference.
const DW: usize = (2 * D + 1) as usize;
/// `need` of a node that is not the target node of a cell.
const NOT_TARGET: u8 = u8::MAX;
/// The horizon of the observer's cell: below every slope.
const LOWEST: u16 = 0;
/// The horizon after a cell outside the map: above every slope (the line leaves the map, and
/// `Grid::line` then reports the target as not visible).
const OUTSIDE: u16 = u16::MAX;

/// The tree of one row parity, nodes stored in arrays in processing order.
pub struct Tree {
    pub dcol: Vec<i8>,
    pub drow: Vec<i8>,
    /// Index of the parent node; `u32::MAX` for a node next to the observer.
    pub parent: Vec<u32>,
    /// Step of the node's cell on its lines (1 for a cell next to the observer).
    pub depth: Vec<u8>,
    /// For a target node: the smallest whole radius R (in cell widths) within which the cell's
    /// centre lies. `NOT_TARGET` for other nodes.
    pub need: Vec<u8>,
    /// For each reach R up to the largest: the count of leading nodes that hold every line to
    /// a cell within R. Nodes are ordered by the smallest `need` in their subtree, then by
    /// depth, so a parent always comes before its children.
    pub upto: Vec<u32>,
    /// Cell of each node, as an index into the cell arrays below.
    pub cid: Vec<u16>,
    /// The cells of the tree, ordered by the smallest `need` of any subtree that holds one of
    /// their nodes, then by depth. Offsets, depth (the same for every node of a cell: its hex
    /// distance from the observer) and need.
    pub cdcol: Vec<i8>,
    pub cdrow: Vec<i8>,
    pub cdepth: Vec<u8>,
    pub cneed: Vec<u8>,
    /// Parent of the cell's target node, shifted by 1 (0: the observer's cell). 0 for a cell
    /// without a target node, whose `cneed` is `NOT_TARGET`.
    pub ctpar1: Vec<u16>,
    /// For each reach R: the count of leading cells that hold every node of `upto[R]`.
    pub cupto: Vec<u32>,
    /// The same nodes in depth-first order (each node followed by its subtree, children by
    /// their smallest `need`), for `compute_cut`: cell, parent shifted by 1 (0: the observer's
    /// cell), index after the subtree, smallest `need` in the subtree, own `need`.
    pub fcid: Vec<u16>,
    pub fpar1: Vec<u16>,
    pub fend: Vec<u16>,
    pub fleast: Vec<u8>,
    pub fneed: Vec<u8>,
}

pub struct LineTrees {
    pub r_max: i32,
    pub trees: Vec<Tree>,
    /// Rank of the slope d / i at `rank[i * DW + (d + D)]`, for i from 1 to the largest depth.
    pub rank: Vec<u16>,
    /// Horizon of every node of the observer being computed.
    hor: Vec<u16>,
    /// Per tree: the node row offset `depth * DW` in the rank table.
    row: Vec<Vec<u16>>,
    /// Per tree: parent indices shifted by 1, with 0 for the observer's cell.
    par1: Vec<Vec<u16>>,
    /// Per tree: rank-table row `depth * DW` of each cell.
    crow: Vec<Vec<u16>>,
    /// Slope rank and ground of every cell of the observer being computed.
    slope: Vec<u16>,
    ground: Vec<u8>,
    /// The largest depth of any node.
    pub max_depth: usize,
    /// `cut[(m + D) * (max_depth + 1) + depth]`: the rank of the largest slope that a target
    /// below a node at `depth` can have if its ground lies at most m levels above the eye: m /
    /// (depth + 1) for m >= 0, m / max_depth for m < 0 (the slope nearest to 0 for any depth).
    cut: Vec<u16>,
    /// Per tree, for `compute`: cell and parent of each node in one word, `cid | par1 << 16`.
    node: Vec<Vec<u32>>,
    /// Per tree, for `compute`: the nodes after chains are joined (see `join_chains`), each as
    /// one word `par1 | c1 << 16 | c2 << 32 | c3 << 48` of its parent and up to three cells
    /// (`EMPTY` for an unused place); for each reach R the count of leading joined nodes; and
    /// for each cell the parent of its target node among the joined nodes, shifted by 1.
    pub joined: Vec<Vec<u64>>,
    pub jupto: Vec<Vec<u32>>,
    jtpar1: Vec<Vec<u16>>,
    /// Work arrays of `compute`, 65,536 entries each so that a 16-bit index needs no check:
    /// horizon of node k at k + 1 (0: the observer's cell), slope and ground of each cell.
    hor4: Box<[u16; 1 << 16]>,
    slope4: Box<[u16; 1 << 16]>,
    ground4: Box<[u8; 1 << 16]>,
    tslope4: Box<[u16; 1 << 16]>,
}

/// Options of `compute_with`. JOIN: the joined nodes of `join_chains`. PRELUDE: the ground
/// and block lows made row by row without a division per cell. REACH: the reach shrunk again
/// from the blocks within it until it stays. NO_BRANCH: the target test written to the marks
/// without a branch.
pub const JOIN: u32 = 1;
pub const PRELUDE: u32 = 2;
pub const REACH: u32 = 4;
pub const NO_BRANCH: u32 = 8;
/// EYE: the symmetric rule proposed by task HX-23: the sight line ends 1 level above the
/// target cell's ground (at the eye of a unit standing there) instead of on its ground.
pub const EYE: u32 = 16;

/// The cell place of a joined node that holds no cell: its slope stays `LOWEST`.
const EMPTY: u64 = 0xffff;

/// Joins chains of a tree in processing order (`Tree::parent`, `Tree::need`, `Tree::cid`). A
/// node P is removed and its cells are given to its only child X if P is not a target node, X
/// is not a target node, and X then holds at most 3 cells. X's horizon is then the largest of
/// its new parent's horizon and the slopes of its cells, which is the horizon X had before; P's
/// horizon was read only by X. The parent of a target node is never removed, because a removed
/// node's only child is not a target node. Returns the joined nodes, their `upto` and the new
/// parent of each cell's target node, shifted by 1.
fn join_chains(t: &Tree) -> (Vec<u64>, Vec<u32>, Vec<u16>) {
    let n = t.parent.len();
    let mut children = vec![0u32; n];
    for &p in &t.parent {
        if p != u32::MAX {
            children[p as usize] += 1;
        }
    }
    let mut cells: Vec<Vec<u64>> = vec![Vec::new(); n];
    let mut par: Vec<u32> = t.parent.clone();
    let mut removed = vec![false; n];
    for x in 0..n {
        cells[x].push(t.cid[x] as u64);
        let p = t.parent[x];
        if p == u32::MAX {
            continue;
        }
        let p = p as usize;
        if t.need[p] == NOT_TARGET && children[p] == 1 && t.need[x] == NOT_TARGET && cells[p].len() + 1 <= 3 {
            removed[p] = true;
            let mut c = cells[p].clone();
            c.push(t.cid[x] as u64);
            cells[x] = c;
            par[x] = par[p];
        }
    }
    let mut new_index = vec![u32::MAX; n];
    let mut m = 0u32;
    for k in 0..n {
        if !removed[k] {
            new_index[k] = m;
            m += 1;
        }
    }
    let mut out = Vec::new();
    for k in 0..n {
        if removed[k] {
            continue;
        }
        assert!(par[k] == u32::MAX || !removed[par[k] as usize], "a kept node's parent is kept");
        let p1 = if par[k] == u32::MAX { 0 } else { new_index[par[k] as usize] as u64 + 1 };
        let mut w = p1;
        for i in 0..3 {
            w |= cells[k].get(i).copied().unwrap_or(EMPTY) << (16 * (i + 1));
        }
        out.push(w);
    }
    let upto = t.upto.iter().map(|&u| (0..u as usize).filter(|&k| !removed[k]).count() as u32).collect();
    let mut tpar1 = vec![0u16; t.cdcol.len()];
    for k in 0..n {
        if t.need[k] != NOT_TARGET {
            let p = t.parent[k];
            assert!(p == u32::MAX || !removed[p as usize]);
            tpar1[t.cid[k] as usize] = if p == u32::MAX { 0 } else { new_index[p as usize] as u16 + 1 };
        }
    }
    (out, upto, tpar1)
}

/// A zeroed array of 65,536 entries on the heap.
fn big<T: Copy + Default>() -> Box<[T; 1 << 16]> {
    match vec![T::default(); 1 << 16].into_boxed_slice().try_into() {
        Ok(b) => b,
        Err(_) => unreachable!(),
    }
}

/// Smallest whole R with the centre of a cell at hex offset (dq, dr) within R cell widths:
/// (2 dq + dr)² + 3 dr² <= 4 R² (`Grid::within`).
fn need_of(dq: i32, dr: i32) -> u8 {
    let x = 2 * dq + dr;
    let d2 = x * x + 3 * dr * dr;
    let mut r = 0;
    while 4 * r * r < d2 {
        r += 1;
    }
    r as u8
}

impl LineTrees {
    /// Builds the trees of both row parities for radii up to `r_max` (hex grid only).
    pub fn new(r_max: i32) -> LineTrees {
        // A radius of R cell widths spans up to 1.155 R rows; 6/5 R + 3 on each side holds every
        // cell within R and every cell of the lines to them.
        let side = (2 * (r_max * 6 / 5 + 3) + 1) as usize;
        let g = Grid::new(Shape::Hex, side, side);
        let mut trees = Vec::new();
        let mut max_depth = 0usize;
        for par in 0..2usize {
            let orow = (side / 2) & !1 | par;
            let ocol = side / 2;
            let o = orow * side + ocol;
            let (oq, or_) = g.axial(o);
            // Children of each node, by the cell's offset; node 0 is the observer's cell.
            let mut child: BTreeMap<(u32, i32, i32), u32> = BTreeMap::new();
            let mut dcol = vec![0i8];
            let mut drow = vec![0i8];
            let mut parent = vec![u32::MAX];
            let mut depth = vec![0u8];
            let mut need = vec![NOT_TARGET];
            for t in 0..g.cells() {
                if t == o || !g.within(o, t, r_max) {
                    continue;
                }
                let mut cells = Vec::new();
                g.line(o, t, |c, _, _| {
                    cells.push(c);
                    true
                });
                cells.push(t);
                let mut node = 0u32;
                for (k, &c) in cells.iter().enumerate() {
                    let (cc, cr) = g.col_row(c);
                    let key = (node, cr - orow as i32, cc - ocol as i32);
                    node = match child.get(&key) {
                        Some(&n) => n,
                        None => {
                            let n = dcol.len() as u32;
                            dcol.push(key.2 as i8);
                            drow.push(key.1 as i8);
                            parent.push(key.0);
                            depth.push((k + 1) as u8);
                            need.push(NOT_TARGET);
                            child.insert(key, n);
                            n
                        }
                    };
                }
                let (q, r) = g.axial(t);
                need[node as usize] = need_of(q - oq, r - or_);
                max_depth = max_depth.max(cells.len());
            }
            // Smallest need in each subtree; children have larger indices than their parent.
            let n = dcol.len();
            let mut least = need.clone();
            for k in (1..n).rev() {
                let p = parent[k] as usize;
                if least[k] < least[p] {
                    least[p] = least[k];
                }
            }
            let mut order: Vec<usize> = (1..n).collect();
            order.sort_by_key(|&k| (least[k], depth[k], k));
            let mut new_index = vec![u32::MAX; n];
            for (i, &k) in order.iter().enumerate() {
                new_index[k] = i as u32;
            }
            let pick = |v: &Vec<i8>| order.iter().map(|&k| v[k]).collect::<Vec<i8>>();
            // Cells: one per offset; key of a cell = smallest `least` among its nodes.
            let mut cell_key: BTreeMap<(i8, i8), (u8, u8)> = BTreeMap::new();
            for k in 1..n {
                let e = cell_key.entry((drow[k], dcol[k])).or_insert((least[k], depth[k]));
                assert_eq!(e.1, depth[k], "every node of a cell has the cell's depth");
                if least[k] < e.0 {
                    e.0 = least[k];
                }
            }
            let mut corder: Vec<((u8, u8), (i8, i8))> = cell_key.iter().map(|(&o, &k)| (k, o)).collect();
            corder.sort();
            let mut cell_index: BTreeMap<(i8, i8), u16> = BTreeMap::new();
            for (j, e) in corder.iter().enumerate() {
                cell_index.insert(e.1, j as u16);
            }
            let nc = corder.len();
            let mut cneed = vec![NOT_TARGET; nc];
            let mut ctpar1 = vec![0u16; nc];
            for k in 1..n {
                if need[k] != NOT_TARGET {
                    let j = cell_index[&(drow[k], dcol[k])] as usize;
                    cneed[j] = need[k];
                    ctpar1[j] = if parent[k] == 0 { 0 } else { new_index[parent[k] as usize] as u16 + 1 };
                }
            }
            let tree = Tree {
                cid: order.iter().map(|&k| cell_index[&(drow[k], dcol[k])]).collect(),
                cdcol: corder.iter().map(|e| (e.1).1).collect(),
                cdrow: corder.iter().map(|e| (e.1).0).collect(),
                cdepth: corder.iter().map(|e| (e.0).1).collect(),
                cneed,
                ctpar1,
                cupto: (0..=r_max).map(|r| corder.iter().filter(|e| (e.0).0 as i32 <= r).count() as u32).collect(),
                dcol: pick(&dcol),
                drow: pick(&drow),
                parent: order
                    .iter()
                    .map(|&k| if parent[k] == 0 { u32::MAX } else { new_index[parent[k] as usize] })
                    .collect(),
                depth: order.iter().map(|&k| depth[k]).collect(),
                need: order.iter().map(|&k| need[k]).collect(),
                upto: (0..=r_max)
                    .map(|r| order.iter().filter(|&&k| least[k] as i32 <= r).count() as u32)
                    .collect(),
                fcid: Vec::new(),
                fpar1: Vec::new(),
                fend: Vec::new(),
                fleast: Vec::new(),
                fneed: Vec::new(),
            };
            for (i, &p) in tree.parent.iter().enumerate() {
                assert!(p == u32::MAX || (p as usize) < i, "parent comes first");
            }
            let mut tree = tree;
            // Depth-first order.
            let mut children: Vec<Vec<usize>> = vec![Vec::new(); n];
            for k in 1..n {
                children[parent[k] as usize].push(k);
            }
            for ch in children.iter_mut() {
                ch.sort_by_key(|&k| (least[k], k));
            }
            let mut pre: Vec<usize> = Vec::new();
            let mut stack: Vec<usize> = children[0].iter().rev().cloned().collect();
            while let Some(k) = stack.pop() {
                pre.push(k);
                for &c in children[k].iter().rev() {
                    stack.push(c);
                }
            }
            let mut fidx = vec![0usize; n];
            for (i, &k) in pre.iter().enumerate() {
                fidx[k] = i;
            }
            let mut size = vec![1usize; n];
            for k in (1..n).rev() {
                let p = parent[k] as usize;
                size[p] += size[k];
            }
            tree.fcid = pre.iter().map(|&k| cell_index[&(drow[k], dcol[k])]).collect();
            tree.fpar1 = pre.iter().map(|&k| if parent[k] == 0 { 0 } else { fidx[parent[k] as usize] as u16 + 1 }).collect();
            tree.fend = pre.iter().map(|&k| (fidx[k] + size[k]) as u16).collect();
            tree.fleast = pre.iter().map(|&k| least[k]).collect();
            tree.fneed = pre.iter().map(|&k| need[k]).collect();
            trees.push(tree);
        }
        // Ranks of all fractions d / i, by cross multiplication (i > 0).
        let mut fr: Vec<(i32, i32)> = Vec::new();
        for i in 1..=max_depth as i32 {
            for d in -D..=D {
                fr.push((d, i));
            }
        }
        fr.sort_by(|a, b| (a.0 as i64 * b.1 as i64).cmp(&(b.0 as i64 * a.1 as i64)));
        let mut rank = vec![0u16; (max_depth + 1) * DW];
        let mut r = 0u16;
        for k in 0..fr.len() {
            if k == 0 || fr[k].0 as i64 * fr[k - 1].1 as i64 != fr[k - 1].0 as i64 * fr[k].1 as i64 {
                r += 1;
            }
            rank[fr[k].1 as usize * DW + (fr[k].0 + D) as usize] = r;
        }
        assert!((r as u32) < OUTSIDE as u32);
        let n = trees.iter().map(|t| t.dcol.len()).max().unwrap();
        assert!(n < u16::MAX as usize, "parent indices fit 16 bits");
        let row = trees.iter().map(|t| t.depth.iter().map(|&d| d as u16 * DW as u16).collect()).collect();
        let par1 = trees
            .iter()
            .map(|t| t.parent.iter().map(|&p| if p == u32::MAX { 0 } else { p as u16 + 1 }).collect())
            .collect();
        let crow = trees.iter().map(|t| t.cdepth.iter().map(|&d| d as u16 * DW as u16).collect()).collect();
        let nc = trees.iter().map(|t| t.cdcol.len()).max().unwrap();
        let dep = max_depth + 1;
        let mut cut = vec![0u16; DW * dep];
        for m in -D..=D {
            for depth in 0..dep {
                let i = if m >= 0 { (depth + 1).min(max_depth) } else { max_depth };
                cut[(m + D) as usize * dep + depth] = rank[i * DW + (m + D) as usize];
            }
        }
        let node = trees.iter().map(|t| t.cid.iter().zip(t.parent.iter()).map(|(&c, &p)| c as u32 | (if p == u32::MAX { 0 } else { p + 1 }) << 16).collect()).collect();
        assert!(nc < (1 << 16) - 1 && n + 1 < (1 << 16));
        let mut joined = Vec::new();
        let mut jupto = Vec::new();
        let mut jtpar1 = Vec::new();
        for t in &trees {
            let (j, u, p) = join_chains(t);
            joined.push(j);
            jupto.push(u);
            jtpar1.push(p);
        }
        LineTrees {
            r_max,
            trees,
            rank,
            hor: vec![0; n + 1],
            row,
            par1,
            crow,
            slope: vec![0; nc],
            ground: vec![0; nc],
            max_depth,
            cut,
            node,
            joined,
            jupto,
            jtpar1,
            hor4: big(),
            slope4: big(),
            ground4: big(),
            tslope4: big(),
        }
    }

    /// Bytes of the stored trees, rank table and work arrays as `compute` uses them: per node a
    /// 4-byte word of cell and parent; per cell a 4-byte index offset (for one map width), a
    /// 2-byte rank-table row, a 1-byte need and a 2-byte parent of its target node; `upto`,
    /// `cupto` and the rank table once. The work arrays of `compute` are counted at their allocated size, 65,536 entries
    /// (5 bytes each), of which an observer uses as many as it has nodes or cells.
    pub fn bytes(&self) -> usize {
        let nodes: usize = self.trees.iter().map(|t| t.cid.len()).sum();
        let cells: usize = self.trees.iter().map(|t| t.cdcol.len()).sum();
        let upto: usize = self.trees.iter().map(|t| (t.upto.len() + t.cupto.len()) * 4).sum();
        nodes * (2 + 2) + cells * (4 + 2 + 1 + 2) + upto + self.rank.len() * 2 + (1 << 16) * 5
    }

    /// Bytes as `compute_per_node` uses them: per node a 4-byte index offset (for one map
    /// width), a 2-byte parent, a 2-byte rank-table row and a 1-byte need, plus a 2-byte
    /// horizon; `upto` and the rank table once.
    pub fn bytes_per_node(&self) -> usize {
        let nodes: usize = self.trees.iter().map(|t| t.dcol.len()).sum();
        let upto: usize = self.trees.iter().map(|t| t.upto.len() * 4).sum();
        nodes * (4 + 2 + 2 + 1) + upto + self.rank.len() * 2 + self.hor.len() * 2
    }

    /// First version, kept for the report: the same result as `compute`, with the ground, the
    /// slope and the target test taken once per node instead of once per cell.
    /// Returns the count of nodes processed.
    pub fn compute_per_node(&mut self, w: &World, observers: &[Observer], players: usize, seen: &mut Vec<u8>) -> u64 {
        let g = &w.grid;
        let cells = g.cells();
        if seen.len() != players * cells {
            *seen = vec![0; players * cells];
        } else {
            seen.iter_mut().for_each(|s| *s = 0);
        }
        let (wd, ht) = (g.width as i32, g.height as i32);
        // The lowest ground of each block of 16 x 16 cells bounds the radius (§10.6: h is never
        // larger than the eye minus the lowest ground), as in `sight2`.
        const B: i32 = 16;
        let (bw, bh) = ((wd + B - 1) / B, (ht + B - 1) / B);
        let mut low = vec![i32::MAX; (bw * bh) as usize];
        for c in 0..cells {
            let (col, row) = g.col_row(c);
            let k = ((row / B) * bw + col / B) as usize;
            let gr = w.ground(c);
            if gr < low[k] {
                low[k] = gr;
            }
        }
        let surface: Vec<u8> = (0..cells).map(|c| w.ground(c) as u8).collect();
        let deltas: Vec<Vec<i32>> = self
            .trees
            .iter()
            .map(|t| t.dcol.iter().zip(t.drow.iter()).map(|(&c, &r)| r as i32 * wd + c as i32).collect())
            .collect();
        let mut nodes = 0u64;
        for o in observers {
            let eye = w.ground(o.cell) + 1;
            let (oc, or) = g.col_row(o.cell);
            let wide = (o.r0 + eye).min(self.r_max) + 1;
            let mut lowest = i32::MAX;
            for by in ((or - wide).max(0) / B)..=((or + wide).min(ht - 1) / B) {
                for bx in ((oc - wide).max(0) / B)..=((oc + wide).min(wd - 1) / B) {
                    lowest = lowest.min(low[(by * bw + bx) as usize]);
                }
            }
            let reach = (o.r0 + (eye - lowest).max(0)).min(self.r_max);
            let ti = (or & 1) as usize;
            let tree = &self.trees[ti];
            let end = tree.upto[reach as usize] as usize;
            nodes += end as u64;
            let base = o.player as usize * cells;
            seen[base + o.cell] = 1;
            // rank[row + g + D - eye] is the rank of (g - eye) / depth.
            let shift = (D - eye) as usize;
            let rank = &self.rank[shift..];
            let hor = &mut self.hor;
            hor[0] = LOWEST;
            let row = &self.row[ti];
            let par1 = &self.par1[ti];
            let need = &tree.need;
            let r0 = o.r0;
            let margin = reach * 6 / 5 + 2;
            if oc >= margin && or >= margin && oc + margin < wd && or + margin < ht {
                let d = &deltas[ti];
                let oi = o.cell as i32;
                for k in 0..end {
                    let c = (oi + d[k]) as usize;
                    let gc = surface[c];
                    let s = rank[row[k] as usize + gc as usize];
                    let hp = hor[par1[k] as usize];
                    hor[k + 1] = if s > hp { s } else { hp };
                    let nd = need[k];
                    if nd != NOT_TARGET && s >= hp && nd as i32 <= r0 + (eye - gc as i32).max(0) {
                        seen[base + c] = 1;
                    }
                }
            } else {
                for k in 0..end {
                    let (cc, cr) = (oc + tree.dcol[k] as i32, or + tree.drow[k] as i32);
                    if cc < 0 || cr < 0 || cc >= wd || cr >= ht {
                        hor[k + 1] = OUTSIDE;
                        continue;
                    }
                    let c = (cr * wd + cc) as usize;
                    let gc = surface[c];
                    let s = rank[row[k] as usize + gc as usize];
                    let hp = hor[par1[k] as usize];
                    hor[k + 1] = if s > hp { s } else { hp };
                    let nd = need[k];
                    if nd != NOT_TARGET && hp != OUTSIDE && s >= hp && nd as i32 <= r0 + (eye - gc as i32).max(0) {
                        seen[base + c] = 1;
                    }
                }
            }
        }
        nodes
    }

    /// Second version, kept for the report: the passes of `compute` without its data layout and
    /// options.
    /// Every node of a cell has the same depth, so the slope of the cell's ground is taken once
    /// per cell. Three passes per observer: the slope of every cell, the horizon of every node
    /// (one lookup and one comparison), then the test of every cell against the horizon of its
    /// target node's parent and against its radius. Returns the count of nodes processed.
    pub fn compute_cells(&mut self, w: &World, observers: &[Observer], players: usize, seen: &mut Vec<u8>) -> u64 {
        let g = &w.grid;
        let cells = g.cells();
        if seen.len() != players * cells {
            *seen = vec![0; players * cells];
        } else {
            seen.iter_mut().for_each(|s| *s = 0);
        }
        let (wd, ht) = (g.width as i32, g.height as i32);
        const B: i32 = 16;
        let (bw, bh) = ((wd + B - 1) / B, (ht + B - 1) / B);
        let mut low = vec![i32::MAX; (bw * bh) as usize];
        for c in 0..cells {
            let (col, row) = g.col_row(c);
            let k = ((row / B) * bw + col / B) as usize;
            let gr = w.ground(c);
            if gr < low[k] {
                low[k] = gr;
            }
        }
        let surface: Vec<u8> = (0..cells).map(|c| w.ground(c) as u8).collect();
        let deltas: Vec<Vec<i32>> = self
            .trees
            .iter()
            .map(|t| t.cdcol.iter().zip(t.cdrow.iter()).map(|(&c, &r)| r as i32 * wd + c as i32).collect())
            .collect();
        let mut nodes = 0u64;
        for o in observers {
            let eye = w.ground(o.cell) + 1;
            let (oc, or) = g.col_row(o.cell);
            let wide = (o.r0 + eye).min(self.r_max) + 1;
            let mut lowest = i32::MAX;
            for by in ((or - wide).max(0) / B)..=((or + wide).min(ht - 1) / B) {
                for bx in ((oc - wide).max(0) / B)..=((oc + wide).min(wd - 1) / B) {
                    lowest = lowest.min(low[(by * bw + bx) as usize]);
                }
            }
            let reach = (o.r0 + (eye - lowest).max(0)).min(self.r_max);
            let ti = (or & 1) as usize;
            let tree = &self.trees[ti];
            let ne = tree.upto[reach as usize] as usize;
            let nc = tree.cupto[reach as usize] as usize;
            nodes += ne as u64;
            let base = o.player as usize * cells;
            seen[base + o.cell] = 1;
            let rank = &self.rank[(D - eye) as usize..];
            let crow = &self.crow[ti][..nc];
            let slope = &mut self.slope[..nc];
            let ground = &mut self.ground[..nc];
            let d = &deltas[ti][..nc];
            let oi = o.cell as i32;
            let margin = reach * 6 / 5 + 2;
            let inside = oc >= margin && or >= margin && oc + margin < wd && or + margin < ht;
            if inside {
                for j in 0..nc {
                    let gc = surface[(oi + d[j]) as usize];
                    ground[j] = gc;
                    slope[j] = rank[crow[j] as usize + gc as usize];
                }
            } else {
                for j in 0..nc {
                    let (cc, cr) = (oc + tree.cdcol[j] as i32, or + tree.cdrow[j] as i32);
                    if cc < 0 || cr < 0 || cc >= wd || cr >= ht {
                        ground[j] = 0;
                        slope[j] = OUTSIDE;
                    } else {
                        let gc = surface[(cr * wd + cc) as usize];
                        ground[j] = gc;
                        slope[j] = rank[crow[j] as usize + gc as usize];
                    }
                }
            }
            let hor = &mut self.hor[..ne + 1];
            hor[0] = LOWEST;
            let cid = &tree.cid[..ne];
            let par1 = &self.par1[ti][..ne];
            for k in 0..ne {
                let s = slope[cid[k] as usize];
                let hp = hor[par1[k] as usize];
                hor[k + 1] = if s > hp { s } else { hp };
            }
            let cneed = &tree.cneed[..nc];
            let ctpar1 = &tree.ctpar1[..nc];
            let r0 = o.r0;
            for j in 0..nc {
                let gc = ground[j] as i32;
                if cneed[j] as i32 <= r0 + (eye - gc).max(0) && slope[j] != OUTSIDE && slope[j] >= hor[ctpar1[j] as usize] {
                    seen[base + (oi + d[j]) as usize] = 1;
                }
            }
        }
        nodes
    }

    /// Third version, kept for the report: the cell pass of `compute_cells`, then the nodes in
    /// depth-first order with a cut-off. A target below a node is visible only if its slope is
    /// not below the node's horizon. Its ground lies at most m levels above the eye: m is (a)
    /// the highest ground of the blocks around the observer minus the eye, and if the smallest
    /// `need` in the subtree is above R0, the smaller of (a) and (b) R0 minus that need (a
    /// target beyond R0 is within its radius only if it lies that much below the eye, §10.6).
    /// If the horizon is above the slope bound of `cut`, no target of the subtree is visible
    /// and the subtree is skipped. Each target is tested at its target node. Returns the count
    /// of nodes processed.
    pub fn compute_cut(&mut self, w: &World, observers: &[Observer], players: usize, seen: &mut Vec<u8>) -> u64 {
        let g = &w.grid;
        let cells = g.cells();
        if seen.len() != players * cells {
            *seen = vec![0; players * cells];
        } else {
            seen.iter_mut().for_each(|s| *s = 0);
        }
        let (wd, ht) = (g.width as i32, g.height as i32);
        const B: i32 = 16;
        let (bw, bh) = ((wd + B - 1) / B, (ht + B - 1) / B);
        let mut low = vec![i32::MAX; (bw * bh) as usize];
        let mut high = vec![i32::MIN; (bw * bh) as usize];
        for c in 0..cells {
            let (col, row) = g.col_row(c);
            let k = ((row / B) * bw + col / B) as usize;
            let gr = w.ground(c);
            if gr < low[k] {
                low[k] = gr;
            }
            if gr > high[k] {
                high[k] = gr;
            }
        }
        let surface: Vec<u8> = (0..cells).map(|c| w.ground(c) as u8).collect();
        let deltas: Vec<Vec<i32>> = self
            .trees
            .iter()
            .map(|t| t.cdcol.iter().zip(t.cdrow.iter()).map(|(&c, &r)| r as i32 * wd + c as i32).collect())
            .collect();
        let dep = self.max_depth + 1;
        let mut nodes = 0u64;
        for o in observers {
            let eye = w.ground(o.cell) + 1;
            let (oc, or) = g.col_row(o.cell);
            let wide = (o.r0 + eye).min(self.r_max) + 1;
            let mut lowest = i32::MAX;
            let mut highest = i32::MIN;
            for by in ((or - wide).max(0) / B)..=((or + wide).min(ht - 1) / B) {
                for bx in ((oc - wide).max(0) / B)..=((oc + wide).min(wd - 1) / B) {
                    lowest = lowest.min(low[(by * bw + bx) as usize]);
                    highest = highest.max(high[(by * bw + bx) as usize]);
                }
            }
            let reach = (o.r0 + (eye - lowest).max(0)).min(self.r_max);
            let ti = (or & 1) as usize;
            let tree = &self.trees[ti];
            let nc = tree.cupto[reach as usize] as usize;
            let base = o.player as usize * cells;
            seen[base + o.cell] = 1;
            let rank = &self.rank[(D - eye) as usize..];
            let crow = &self.crow[ti][..nc];
            let slope = &mut self.slope[..nc];
            let ground = &mut self.ground[..nc];
            let d = &deltas[ti][..nc];
            let oi = o.cell as i32;
            let margin = reach * 6 / 5 + 2;
            let inside = oc >= margin && or >= margin && oc + margin < wd && or + margin < ht;
            if inside {
                for j in 0..nc {
                    let gc = surface[(oi + d[j]) as usize];
                    ground[j] = gc;
                    slope[j] = rank[crow[j] as usize + gc as usize];
                }
            } else {
                for j in 0..nc {
                    let (cc, cr) = (oc + tree.cdcol[j] as i32, or + tree.cdrow[j] as i32);
                    if cc < 0 || cr < 0 || cc >= wd || cr >= ht {
                        ground[j] = 0;
                        slope[j] = OUTSIDE;
                    } else {
                        let gc = surface[(cr * wd + cc) as usize];
                        ground[j] = gc;
                        slope[j] = rank[crow[j] as usize + gc as usize];
                    }
                }
            }
            // m from (a), then per node the smaller of it and (b).
            let ma = (highest - eye).min(D);
            let r0 = o.r0;
            let hor = &mut self.hor;
            hor[0] = LOWEST;
            let (fcid, fpar1, fend, fleast, fneed) = (&tree.fcid, &tree.fpar1, &tree.fend, &tree.fleast, &tree.fneed);
            let cdepth = &tree.cdepth;
            let cut = &self.cut;
            let total = fcid.len();
            let mut k = 0usize;
            while k < total {
                let lst = fleast[k] as i32;
                if lst > reach {
                    k = fend[k] as usize;
                    continue;
                }
                nodes += 1;
                let j = fcid[k] as usize;
                let s = slope[j];
                let hp = hor[fpar1[k] as usize];
                let h = if s > hp { s } else { hp };
                hor[k + 1] = h;
                let nd = fneed[k] as i32;
                if nd <= r0 + (eye - ground[j] as i32).max(0) && s >= hp && s != OUTSIDE {
                    seen[base + (oi + d[j]) as usize] = 1;
                }
                let m = if lst > r0 { ma.min(r0 - lst).max(-D) } else { ma };
                if h > cut[(m + D) as usize * dep + cdepth[j] as usize] {
                    k = fend[k] as usize;
                } else {
                    k += 1;
                }
            }
        }
        nodes
    }

    /// Fourth version, kept for the report: the passes of `compute_cells` with a data layout
    /// that needs fewer instructions: the cell and parent of a node in one word, work arrays
    /// indexed by 16-bit numbers without checks, and the radius test of a cell as a lookup by
    /// its ground in a table made once per observer. A cell outside the map gets the ground 16,
    /// whose table entry admits no cell. Returns the count of nodes processed.
    pub fn compute_layout(&mut self, w: &World, observers: &[Observer], players: usize, seen: &mut Vec<u8>) -> u64 {
        self.run(w, observers, players, seen, 0)
    }

    /// `compute_layout` with the options `opts` (bits `JOIN`, `PRELUDE`, `REACH`, `NO_BRANCH`,
    /// `EYE`), for the report. Every combination without `EYE` gives the marks of the exact
    /// rule; with `EYE` it gives the marks of the eye-to-eye line (`sight_line`, rule 1).
    pub fn compute_with(&mut self, w: &World, observers: &[Observer], players: usize, seen: &mut Vec<u8>, opts: u32) -> u64 {
        self.run(w, observers, players, seen, opts)
    }

    /// Marks what the observers see, as `sight::compute` does (§10.6, Q-GEN-074 option 2).
    /// The passes and layout of `compute_layout` with the options PRELUDE, REACH and
    /// NO_BRANCH, the fastest exact combination measured (`docs/measurements/hex-sight-exact.md`).
    /// Returns the count of nodes processed.
    pub fn compute(&mut self, w: &World, observers: &[Observer], players: usize, seen: &mut Vec<u8>) -> u64 {
        self.run(w, observers, players, seen, PRELUDE | REACH | NO_BRANCH)
    }

    fn run(&mut self, w: &World, observers: &[Observer], players: usize, seen: &mut Vec<u8>, opts: u32) -> u64 {
        let join = opts & JOIN != 0;
        let g = &w.grid;
        let cells = g.cells();
        if seen.len() != players * cells {
            *seen = vec![0; players * cells];
        } else {
            seen.iter_mut().for_each(|s| *s = 0);
        }
        let (wd, ht) = (g.width as i32, g.height as i32);
        const B: i32 = 16;
        let (bw, bh) = ((wd + B - 1) / B, (ht + B - 1) / B);
        let mut low = vec![i32::MAX; (bw * bh) as usize];
        let surface: Vec<u8> = if opts & PRELUDE != 0 {
            // Rows and columns counted directly, without a division per cell.
            let mut surface = vec![0u8; cells];
            for row in 0..ht {
                let lrow = &mut low[((row / B) * bw) as usize..((row / B + 1) * bw) as usize];
                let srow = &mut surface[(row * wd) as usize..((row + 1) * wd) as usize];
                let crow = &w.solid[(row * wd) as usize..((row + 1) * wd) as usize];
                for (col, (sv, &solid)) in srow.iter_mut().zip(crow.iter()).enumerate() {
                    let gr = 16 - solid.leading_zeros() as i32;
                    *sv = gr as u8;
                    let l = &mut lrow[col >> 4];
                    if gr < *l {
                        *l = gr;
                    }
                }
            }
            surface
        } else {
            for c in 0..cells {
                let (col, row) = g.col_row(c);
                let k = ((row / B) * bw + col / B) as usize;
                let gr = w.ground(c);
                if gr < low[k] {
                    low[k] = gr;
                }
            }
            (0..cells).map(|c| w.ground(c) as u8).collect()
        };
        let deltas: Vec<Vec<i32>> = self
            .trees
            .iter()
            .map(|t| t.cdcol.iter().zip(t.cdrow.iter()).map(|(&c, &r)| r as i32 * wd + c as i32).collect())
            .collect();
        let mut nodes = 0u64;
        for o in observers {
            let eye = w.ground(o.cell) + 1;
            let (oc, or) = g.col_row(o.cell);
            let reach = if opts & REACH != 0 {
                // A cell within r cell widths lies within 7 r / 6 + 1 rows and r + 1 columns
                // (rows lie 0.866 cell widths apart). If every cell of the blocks that cover
                // them has ground L or higher, no cell beyond R0 + eye - L is within its radius
                // (§10.6), so r shrinks to that; repeated until it stays.
                let mut r = (o.r0 + eye).min(self.r_max);
                loop {
                    let (hr, hc) = (r * 7 / 6 + 1, r + 1);
                    let mut lowest = i32::MAX;
                    for by in ((or - hr).max(0) / B)..=((or + hr).min(ht - 1) / B) {
                        for bx in ((oc - hc).max(0) / B)..=((oc + hc).min(wd - 1) / B) {
                            lowest = lowest.min(low[(by * bw + bx) as usize]);
                        }
                    }
                    let next = r.min(o.r0 + (eye - lowest).max(0));
                    if next == r {
                        break r;
                    }
                    r = next;
                }
            } else {
                let wide = (o.r0 + eye).min(self.r_max) + 1;
                let mut lowest = i32::MAX;
                for by in ((or - wide).max(0) / B)..=((or + wide).min(ht - 1) / B) {
                    for bx in ((oc - wide).max(0) / B)..=((oc + wide).min(wd - 1) / B) {
                        lowest = lowest.min(low[(by * bw + bx) as usize]);
                    }
                }
                (o.r0 + (eye - lowest).max(0)).min(self.r_max)
            };
            let ti = (or & 1) as usize;
            let tree = &self.trees[ti];
            let ne = if join { self.jupto[ti][reach as usize] } else { tree.upto[reach as usize] } as usize;
            let nc = tree.cupto[reach as usize] as usize;
            nodes += ne as u64;
            let base = o.player as usize * cells;
            seen[base + o.cell] = 1;
            // Rank of (g - eye) / depth at rank[row + g] for ground g of 0 to 15; the radius
            // limit of a cell with ground g at lim[g].
            let rank = &self.rank[(D - eye) as usize..];
            let mut lim = [-1i32; 32];
            for (gg, l) in lim.iter_mut().enumerate().take(16) {
                *l = o.r0 + (eye - gg as i32).max(0);
            }
            let crow = &self.crow[ti][..nc];
            let d = &deltas[ti][..nc];
            let slope = &mut self.slope4[..nc];
            let ground = &mut self.ground4[..nc];
            let oi = o.cell as i32;
            let margin = reach * 6 / 5 + 2;
            let inside = oc >= margin && or >= margin && oc + margin < wd && or + margin < ht;
            if inside {
                for (((sl, gr), &dj), &rw) in slope.iter_mut().zip(ground.iter_mut()).zip(d.iter()).zip(crow.iter()) {
                    let gc = surface[(oi + dj) as usize];
                    *gr = gc;
                    *sl = rank[rw as usize + gc as usize];
                }
            } else {
                for j in 0..nc {
                    let (cc, cr) = (oc + tree.cdcol[j] as i32, or + tree.cdrow[j] as i32);
                    if cc < 0 || cr < 0 || cc >= wd || cr >= ht {
                        ground[j] = 16;
                        slope[j] = OUTSIDE;
                    } else {
                        let gc = surface[(cr * wd + cc) as usize];
                        ground[j] = gc;
                        slope[j] = rank[crow[j] as usize + gc as usize];
                    }
                }
            }
            let slope: &[u16; 1 << 16] = &self.slope4;
            let hor: &mut [u16; 1 << 16] = &mut self.hor4;
            hor[0] = LOWEST;
            if join {
                for (k, &wd) in self.joined[ti][..ne].iter().enumerate() {
                    let s1 = slope[(wd >> 16 & 0xffff) as usize];
                    let s2 = slope[(wd >> 32 & 0xffff) as usize];
                    let s3 = slope[(wd >> 48) as usize];
                    let hp = hor[(wd & 0xffff) as usize];
                    let a = if s1 > s2 { s1 } else { s2 };
                    let b = if s3 > hp { s3 } else { hp };
                    hor[(k + 1) & 0xffff] = if a > b { a } else { b };
                }
            } else {
                for (k, &pc) in self.node[ti][..ne].iter().enumerate() {
                    let s = slope[(pc & 0xffff) as usize];
                    let hp = hor[(pc >> 16) as usize];
                    hor[(k + 1) & 0xffff] = if s > hp { s } else { hp };
                }
            }
            let ground = &self.ground4[..nc];
            let cneed = &tree.cneed[..nc];
            let ctpar1 = if join { &self.jtpar1[ti][..nc] } else { &tree.ctpar1[..nc] };
            // The slope of the target point: its ground, or with EYE 1 level above its ground.
            let tslope: &[u16; 1 << 16] = if opts & EYE != 0 {
                for j in 0..nc {
                    self.tslope4[j] = rank[crow[j] as usize + ground[j] as usize + 1];
                }
                &self.tslope4
            } else {
                slope
            };
            if opts & NO_BRANCH != 0 && inside {
                let seen_p = &mut seen[base..base + cells];
                for j in 0..nc {
                    let v = (cneed[j] as i32 <= lim[ground[j] as usize & 31]) & (tslope[j & 0xffff] >= hor[ctpar1[j] as usize]);
                    seen_p[(oi + d[j]) as usize] |= v as u8;
                }
            } else {
                for j in 0..nc {
                    if cneed[j] as i32 <= lim[ground[j] as usize & 31] && tslope[j & 0xffff] >= hor[ctpar1[j] as usize] {
                        seen[base + (oi + d[j]) as usize] = 1;
                    }
                }
            }
        }
        nodes
    }
}
