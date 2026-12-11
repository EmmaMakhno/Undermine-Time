//! The view of one player (GDD §10.6, §19.6; N-PROTO.008, N-SERVER.014,
//! N-SERVER.015) and its encodings.
//!
//! A view holds only what the player sees: its own things, the other
//! players' things that stand in a visible cube, and the cubes of the map
//! state of §10.6 (visible cubes as they are, fogged cubes as last seen,
//! black cubes not at all). The server keeps for each player a copy of what
//! that player's client holds, and a view carries only the changes against
//! that copy ("changes only", system `N-VIEW` of `PLAN.md` Part 5).
//!
//! The form of a view entry belongs to the file `N2-player-views.md`, which
//! does not exist yet (N-PROTO.008). The prototype takes this form: a view
//! entry is one tagged value of the value type `list` whose entries are tagged
//! values; the first is the kind of the entry (the table `KINDS`). Positions
//! and their changes are `fixed` values (their raw value, N-PROTO.003 (b));
//! every other value is a `whole` value.
//! Masks of the 15 levels of a column take 16 bits each, and four of them
//! are packed into one whole number. Every value is encoded as N-PROTO.003
//! states, the whole view as N-PROTO.004 and N-PROTO.008 state.

use crate::state::{State, Thing, F_LAST_CRYSTAL, F_LAST_ORE, F_LAST_SOIL, F_LAST_SOLID, F_LAST_STRUCTURE, F_LAST_WATER, F_VISIBLE};
use crate::world::ActiveSet;

/// Kind number of `view`: its position in the list of N-PROTO.002.
pub const KIND_VIEW: u8 = 6;
/// Type numbers of N-PROTO.003 (f).
pub const TYPE_WHOLE: u8 = 0;
pub const TYPE_FIXED: u8 = 1;
pub const TYPE_LIST: u8 = 4;

/// Kinds of view entry of the prototype and their whole numbers after the kind.
pub const KINDS: [(&str, &str); 8] = [
    ("thing_new", "identifier, owner + 256 * kind + 65536 * soldiers, x, y, hit points"),
    ("thing_move", "identifier, x, y"),
    ("thing_hp", "identifier, hit points"),
    ("thing_gone", "identifier"),
    ("terrain", "column, solid + 2^16 * soil + 2^32 * ore + 2^48 * crystal, structure"),
    ("water", "column, water"),
    ("visible", "column, visible"),
    ("thing_motion", "identifier, x, y, target x, target y"),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    ThingNew { id: u32, info: i64, x: i64, y: i64, hp: i64 },
    /// `px`, `py`: the position the client held before; used only by the
    /// encoding with differences.
    ThingMove { id: u32, x: i64, y: i64, px: i64, py: i64 },
    ThingHp { id: u32, hp: i64 },
    ThingGone { id: u32 },
    Terrain { col: u32, a: i64, b: i64 },
    Water { col: u32, water: i64 },
    Visible { col: u32, visible: i64 },
    ThingMotion { id: u32, x: i64, y: i64, tx: i64, ty: i64 },
}

impl Entry {
    pub fn kind(&self) -> usize {
        match self {
            Entry::ThingNew { .. } => 0,
            Entry::ThingMove { .. } => 1,
            Entry::ThingHp { .. } => 2,
            Entry::ThingGone { .. } => 3,
            Entry::Terrain { .. } => 4,
            Entry::Water { .. } => 5,
            Entry::Visible { .. } => 6,
            Entry::ThingMotion { .. } => 7,
        }
    }

    /// The whole numbers of the entry, the kind first. With `delta`, a
    /// `thing_move` carries the change of x and y instead of x and y.
    pub fn values(&self, delta: bool) -> ([i64; 6], usize) {
        let k = self.kind() as i64;
        match *self {
            Entry::ThingNew { id, info, x, y, hp } => ([k, id as i64, info, x, y, hp], 6),
            Entry::ThingMove { id, x, y, px, py } => {
                if delta {
                    ([k, id as i64, x - px, y - py, 0, 0], 4)
                } else {
                    ([k, id as i64, x, y, 0, 0], 4)
                }
            }
            Entry::ThingHp { id, hp } => ([k, id as i64, hp, 0, 0, 0], 3),
            Entry::ThingGone { id } => ([k, id as i64, 0, 0, 0, 0], 2),
            Entry::Terrain { col, a, b } => ([k, col as i64, a, b, 0, 0], 4),
            Entry::Water { col, water } => ([k, col as i64, water, 0, 0, 0], 3),
            Entry::Visible { col, visible } => ([k, col as i64, visible, 0, 0, 0], 3),
            Entry::ThingMotion { id, x, y, tx, ty } => ([k, id as i64, x, y, tx, ty], 6),
        }
    }

    /// Type number (N-PROTO.003 (f)) of value i of `values`: `fixed` for a
    /// position or the change of a position, `whole` otherwise.
    pub fn type_of(&self, i: usize) -> u8 {
        type_of_kind(self.kind() as i64, i)
    }
}

/// Type number of value i of an entry of kind k (see `Entry::type_of`).
pub fn type_of_kind(k: i64, i: usize) -> u8 {
    let fixed = match k {
        0 => i == 3 || i == 4,
        1 => i == 2 || i == 3,
        7 => (2..=5).contains(&i),
        _ => false,
    };
    if fixed {
        TYPE_FIXED
    } else {
        TYPE_WHOLE
    }
}

/// The whole-number fields of a view before its entries (N-PROTO.008):
/// tick number, rewind count, player number; the count of events follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    pub tick: i64,
    pub rewinds: i64,
    pub player: i64,
}

/// N-PROTO.003 (a): a whole number as param:sim.number.bit_count bits, two's
/// complement, the lowest byte first. `bytes` is that count divided by 8.
#[inline]
pub fn put_whole(out: &mut Vec<u8>, v: i64, bytes: usize) {
    let b = v.to_le_bytes();
    out.extend_from_slice(&b[..bytes]);
}

/// Bytes of a whole number for param:sim.number.bit_count; the build of the
/// prototype handles counts of 8 to 64 bits.
pub fn whole_bytes(number_bits: u32) -> usize {
    assert!(number_bits % 8 == 0 && (8..=64).contains(&number_bits), "N-PROTO.003: bit count");
    (number_bits / 8) as usize
}

/// N-PROTO.004 and N-PROTO.008: one `view` protocol message with no event.
/// Each view entry is a tagged `list` (N-PROTO.003 (e), (f)) of tagged
/// `whole` and `fixed` values.
pub fn encode_n1(h: &Header, entries: &[Entry], nb: usize, out: &mut Vec<u8>) {
    out.push(KIND_VIEW);
    put_whole(out, h.tick, nb);
    put_whole(out, h.rewinds, nb);
    put_whole(out, h.player, nb);
    put_whole(out, 0, nb); // count of events
    put_whole(out, entries.len() as i64, nb);
    for e in entries {
        out.push(TYPE_LIST);
        let (v, n) = e.values(false);
        put_whole(out, n as i64, nb);
        for (i, &x) in v[..n].iter().enumerate() {
            out.push(e.type_of(i));
            put_whole(out, x, nb);
        }
    }
}

/// Run-length encoding of zero bytes (the "compressed stream" of the
/// fallback of `RT-06`, in its simplest form): a run of 1 to 255 zero bytes
/// becomes the byte 0 followed by the length of the run; every other byte is
/// copied.
pub fn zrle(inp: &[u8], out: &mut Vec<u8>) {
    let mut i = 0;
    while i < inp.len() {
        if inp[i] == 0 {
            let mut r = 0usize;
            while i < inp.len() && inp[i] == 0 && r < 255 {
                r += 1;
                i += 1;
            }
            out.push(0);
            out.push(r as u8);
        } else {
            out.push(inp[i]);
            i += 1;
        }
    }
}

pub fn unzrle(inp: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < inp.len() {
        if inp[i] == 0 {
            out.extend(std::iter::repeat(0u8).take(inp[i + 1] as usize));
            i += 2;
        } else {
            out.push(inp[i]);
            i += 1;
        }
    }
    out
}

/// A whole number in a variable count of bytes: zigzag form (0, -1, 1, -2,
/// ... become 0, 1, 2, 3, ...), then 7 bits per byte, the lowest first, the
/// top bit of a byte set if another byte follows. Not N-PROTO.003: a
/// possible change of its part (a), measured for the question of the report.
#[inline]
pub fn put_var(out: &mut Vec<u8>, v: i64) {
    let mut z = ((v << 1) ^ (v >> 63)) as u64;
    loop {
        let b = (z & 0x7f) as u8;
        z >>= 7;
        if z == 0 {
            out.push(b);
            return;
        }
        out.push(b | 0x80);
    }
}

/// The view with whole numbers of variable length (`put_var`) and with the
/// position of a `thing_move` as the change since the last view (difference
/// encoding). Same structure and tags as `encode_n1`.
pub fn encode_var(h: &Header, entries: &[Entry], out: &mut Vec<u8>) {
    out.push(KIND_VIEW);
    put_var(out, h.tick);
    put_var(out, h.rewinds);
    put_var(out, h.player);
    put_var(out, 0);
    put_var(out, entries.len() as i64);
    for e in entries {
        out.push(TYPE_LIST);
        let (v, n) = e.values(true);
        put_var(out, n as i64);
        for (i, &x) in v[..n].iter().enumerate() {
            out.push(e.type_of(i));
            put_var(out, x);
        }
    }
}

/// Reads a view of `encode_n1` (N-PROTO.005 for the parts that this form
/// uses). Returns the header and the whole numbers of each entry.
pub fn decode_n1(b: &[u8], nb: usize) -> Result<(Header, Vec<Vec<i64>>), String> {
    let mut i = 0usize;
    let whole = |i: &mut usize| -> Result<i64, String> {
        if *i + nb > b.len() {
            return Err("ends inside a whole number".into());
        }
        let mut buf = [0u8; 8];
        buf[..nb].copy_from_slice(&b[*i..*i + nb]);
        if b[*i + nb - 1] & 0x80 != 0 {
            for x in buf.iter_mut().skip(nb) {
                *x = 0xff;
            }
        }
        *i += nb;
        Ok(i64::from_le_bytes(buf))
    };
    if b.first() != Some(&KIND_VIEW) {
        return Err("not a view".into());
    }
    i += 1;
    let h = Header { tick: whole(&mut i)?, rewinds: whole(&mut i)?, player: whole(&mut i)? };
    if whole(&mut i)? != 0 {
        return Err("events are not part of the prototype".into());
    }
    let count = whole(&mut i)?;
    let mut entries = Vec::new();
    for _ in 0..count {
        if b.get(i) != Some(&TYPE_LIST) {
            return Err("entry is no list".into());
        }
        i += 1;
        let n = whole(&mut i)?;
        let mut v: Vec<i64> = Vec::new();
        for j in 0..n as usize {
            let want = if j == 0 { TYPE_WHOLE } else { type_of_kind(v[0], j) };
            if b.get(i) != Some(&want) {
                return Err("value has the wrong type number".into());
            }
            i += 1;
            v.push(whole(&mut i)?);
        }
        entries.push(v);
    }
    if i != b.len() {
        return Err("bytes follow the last field".into());
    }
    Ok((h, entries))
}

/// Reads a view of `encode_var`; a `thing_move` keeps its differences.
pub fn decode_var(b: &[u8]) -> Result<(Header, Vec<Vec<i64>>), String> {
    let mut i = 1usize;
    let var = |i: &mut usize| -> Result<i64, String> {
        let mut z = 0u64;
        let mut s = 0;
        loop {
            let byte = *b.get(*i).ok_or("ends inside a number")?;
            *i += 1;
            z |= ((byte & 0x7f) as u64) << s;
            if byte & 0x80 == 0 {
                break;
            }
            s += 7;
        }
        Ok(((z >> 1) as i64) ^ -((z & 1) as i64))
    };
    if b.first() != Some(&KIND_VIEW) {
        return Err("not a view".into());
    }
    let h = Header { tick: var(&mut i)?, rewinds: var(&mut i)?, player: var(&mut i)? };
    var(&mut i)?;
    let count = var(&mut i)?;
    let mut entries = Vec::new();
    for _ in 0..count {
        i += 1;
        let n = var(&mut i)?;
        let mut v: Vec<i64> = Vec::new();
        for j in 0..n as usize {
            let want = if j == 0 { TYPE_WHOLE } else { type_of_kind(v[0], j) };
            if b.get(i) != Some(&want) {
                return Err("value has the wrong type number".into());
            }
            i += 1;
            v.push(var(&mut i)?);
        }
        entries.push(v);
    }
    if i != b.len() {
        return Err("bytes follow the last field".into());
    }
    Ok((h, entries))
}

/// What the server knows that one client holds of one thing.
#[derive(Clone, Copy, Default)]
struct Sent {
    present: bool,
    x: i64,
    y: i64,
    hp: i64,
    /// Target that the client holds (motion entries).
    tx: i64,
    ty: i64,
    /// The server's target of the thing when the client's target was sent.
    rtx: i64,
    rty: i64,
}

/// What the server knows that one client holds.
pub struct ClientCopy {
    vis: Vec<u16>,
    terr_a: Vec<i64>,
    terr_b: Vec<u16>,
    water: Vec<u16>,
    /// Columns in which the client holds a visible cube.
    vis_list: Vec<u32>,
    things: Vec<Sent>,
    /// Identifiers of the things the client holds, ascending.
    present: Vec<u32>,
    /// Columns visible in any tick since the last sending of columns
    /// (only with a batch interval above 1).
    window: ActiveSet,
}

/// Packs the four material masks of a column into one whole number.
#[inline]
pub fn pack_terrain(solid: u16, soil: u16, ore: u16, crystal: u16) -> i64 {
    (solid as u64 | (soil as u64) << 16 | (ore as u64) << 32 | (crystal as u64) << 48) as i64
}

/// Builds the views of all players and counts their bytes.
pub struct Builder {
    pub clients: Vec<ClientCopy>,
    /// Columns are sent every `batch` ticks; things every tick.
    pub batch: u64,
    /// Things carry their movement target (`thing_motion`); the client moves
    /// them by the movement rule between views (question PP2-05-Q2).
    pub motion: bool,
    pub move_per_tick: i64,
    pub nb: usize,
    mark: Vec<u32>,
    epoch: u32,
    pub entries: Vec<Entry>,
    pub bytes: Vec<u8>,
    /// Counts of `thing_motion` entries since the last reset: all, those
    /// whose target was shortened to the sight of the player, and those that
    /// hold the thing at its position (`seen_target`).
    pub motion_count: [u64; 3],
}

impl Builder {
    pub fn new(st: &State, batch: u64, motion: bool) -> Builder {
        let cells = st.w.n * st.w.n;
        let clients = (0..st.fog.len())
            .map(|_| ClientCopy {
                vis: vec![0; cells],
                terr_a: vec![0; cells],
                terr_b: vec![0; cells],
                water: vec![0; cells],
                vis_list: Vec::new(),
                things: Vec::new(),
                present: Vec::new(),
                window: ActiveSet::new(cells),
            })
            .collect();
        Builder {
            clients,
            batch: batch.max(1),
            motion,
            move_per_tick: st.p.move_per_tick,
            nb: whole_bytes(st.p.number_bits),
            mark: vec![0; cells],
            epoch: 0,
            entries: Vec::new(),
            bytes: Vec::new(),
            motion_count: [0; 3],
        }
    }

    /// Builds the view of player p after the tick that `st` has just
    /// computed and encodes it as N1 states into `self.bytes`. `first` marks
    /// the view sent directly after the seat table is set (N-SERVER.014):
    /// it sends the columns whatever the batch interval.
    pub fn build(&mut self, st: &State, p: usize, first: bool) {
        self.entries.clear();
        self.things(st, p);
        let send_columns = first || st.tick % self.batch == 0;
        if self.batch > 1 {
            let cl = &mut self.clients[p];
            for &c in &st.vis_list[p] {
                cl.window.add(c as usize);
            }
        }
        if send_columns {
            self.columns(st, p);
        }
        self.bytes.clear();
        let h = Header { tick: st.tick as i64, rewinds: 0, player: p as i64 };
        encode_n1(&h, &self.entries, self.nb, &mut self.bytes);
    }

    fn things(&mut self, st: &State, p: usize) {
        let cl = &mut self.clients[p];
        let mut present = Vec::with_capacity(cl.present.len() + 16);
        let mut k = 0usize;
        let v = self.move_per_tick;
        for t in st.things.iter() {
            // Things the client holds that no longer exist.
            while k < cl.present.len() && cl.present[k] < t.id {
                let id = cl.present[k];
                self.entries.push(Entry::ThingGone { id });
                cl.things[id as usize].present = false;
                k += 1;
            }
            if k < cl.present.len() && cl.present[k] == t.id {
                k += 1;
            }
            let id = t.id as usize;
            if cl.things.len() <= id {
                cl.things.resize(id + 1, Sent::default());
            }
            let s = &mut cl.things[id];
            if !st.sees(p, t) {
                if s.present {
                    s.present = false;
                    self.entries.push(Entry::ThingGone { id: t.id });
                }
                continue;
            }
            present.push(t.id);
            if !s.present {
                let info = t.owner as i64 + 256 * t.kind as i64 + 65536 * t.soldiers as i64;
                self.entries.push(Entry::ThingNew { id: t.id, info, x: t.x, y: t.y, hp: t.hp });
                *s = Sent { present: true, x: t.x, y: t.y, hp: t.hp, tx: t.x, ty: t.y, rtx: t.tx, rty: t.ty };
                if self.motion && (t.tx, t.ty) != (t.x, t.y) {
                    let (gx, gy) = seen_target(st, p, t);
                    if (gx, gy) != (t.x, t.y) {
                        count_motion(&mut self.motion_count, t, gx, gy);
                        self.entries.push(Entry::ThingMotion { id: t.id, x: t.x, y: t.y, tx: gx, ty: gy });
                        s.tx = gx;
                        s.ty = gy;
                    }
                }
                continue;
            }
            if self.motion {
                // The client moves the thing by the movement rule toward the
                // target it holds; the server sends the motion again where
                // the client's position differs from the server's, or where
                // the server's target has changed since the last sending.
                let mut c = Thing { x: s.x, y: s.y, tx: s.tx, ty: s.ty, ..t.clone() };
                State::move_toward(&mut c, v);
                s.x = c.x;
                s.y = c.y;
                if (s.x, s.y, s.rtx, s.rty) != (t.x, t.y, t.tx, t.ty) {
                    let (gx, gy) = seen_target(st, p, t);
                    count_motion(&mut self.motion_count, t, gx, gy);
                    self.entries.push(Entry::ThingMotion { id: t.id, x: t.x, y: t.y, tx: gx, ty: gy });
                    *s = Sent { present: true, x: t.x, y: t.y, hp: s.hp, tx: gx, ty: gy, rtx: t.tx, rty: t.ty };
                }
            } else if (s.x, s.y) != (t.x, t.y) {
                self.entries.push(Entry::ThingMove { id: t.id, x: t.x, y: t.y, px: s.x, py: s.y });
                s.x = t.x;
                s.y = t.y;
            }
            if s.hp != t.hp {
                self.entries.push(Entry::ThingHp { id: t.id, hp: t.hp });
                s.hp = t.hp;
            }
        }
        while k < cl.present.len() {
            let id = cl.present[k];
            self.entries.push(Entry::ThingGone { id });
            cl.things[id as usize].present = false;
            k += 1;
        }
        cl.present = present;
    }

    fn columns(&mut self, st: &State, p: usize) {
        self.epoch = self.epoch.wrapping_add(1);
        if self.epoch == 0 {
            self.mark.iter_mut().for_each(|m| *m = 0);
            self.epoch = 1;
        }
        let ep = self.epoch;
        let f = &st.fog[p].t;
        let cl = &mut self.clients[p];
        let window;
        let cand: &[u32] = if self.batch > 1 {
            window = cl.window.take();
            &window
        } else {
            &st.vis_list[p]
        };
        let mut new_list = Vec::with_capacity(cand.len());
        let mark = &mut self.mark;
        let entries = &mut self.entries;
        let compare = |c: usize, cl: &mut ClientCopy, entries: &mut Vec<Entry>| {
            let col = c as u32;
            let a = pack_terrain(f[F_LAST_SOLID][c], f[F_LAST_SOIL][c], f[F_LAST_ORE][c], f[F_LAST_CRYSTAL][c]);
            let b = f[F_LAST_STRUCTURE][c];
            if a != cl.terr_a[c] || b != cl.terr_b[c] {
                entries.push(Entry::Terrain { col, a, b: b as i64 });
                cl.terr_a[c] = a;
                cl.terr_b[c] = b;
            }
            let w = f[F_LAST_WATER][c];
            if w != cl.water[c] {
                entries.push(Entry::Water { col, water: w as i64 });
                cl.water[c] = w;
            }
            let v = f[F_VISIBLE][c];
            if v != cl.vis[c] {
                entries.push(Entry::Visible { col, visible: v as i64 });
                cl.vis[c] = v;
            }
        };
        for &c in cand {
            let c = c as usize;
            mark[c] = ep;
            compare(c, cl, entries);
            if cl.vis[c] != 0 {
                new_list.push(c as u32);
            }
        }
        // Columns the client holds as visible that are not visible now.
        let old = std::mem::take(&mut cl.vis_list);
        for &c in &old {
            let c = c as usize;
            if mark[c] == ep {
                continue;
            }
            mark[c] = ep;
            compare(c, cl, entries);
            if cl.vis[c] != 0 {
                new_list.push(c as u32);
            }
        }
        cl.vis_list = new_list;
    }
}

fn count_motion(c: &mut [u64; 3], t: &Thing, gx: i64, gy: i64) {
    c[0] += 1;
    if (gx, gy) != (t.tx, t.ty) {
        if (gx, gy) == (t.x, t.y) {
            c[2] += 1;
        } else {
            c[1] += 1;
        }
    }
}

/// The target of thing t that a motion entry to player p carries (§10.6,
/// §19.6, N-SERVER.015: a view carries no position that p does not see).
/// The server's target if its cube is visible to p. Otherwise the farthest
/// point on the straight line from the thing toward that target, sampled
/// once per cell along the longer axis, up to which every sample lies in a
/// cube visible to p: the client learns only the direction of the walk
/// inside its sight. If the first sample is not visible, the thing's own
/// position: the client holds the thing still and the server corrects its
/// position in the next view.
pub fn seen_target(st: &State, p: usize, t: &Thing) -> (i64, i64) {
    if st.sees_pos(p, t.tx, t.ty) {
        return (t.tx, t.ty);
    }
    let dx = (t.tx - t.x) as i128;
    let dy = (t.ty - t.y) as i128;
    let m = dx.abs().max(dy.abs());
    let one = st.one as i128;
    let mut best = (t.x, t.y);
    let mut d = one;
    while d < m {
        let x = t.x + (dx * d / m) as i64;
        let y = t.y + (dy * d / m) as i64;
        if !st.sees_pos(p, x, y) {
            break;
        }
        best = (x, y);
        d += one;
    }
    best
}

/// A client: applies the entries of views and holds what its player sees.
/// Used by the tests to check that the views are complete and hold nothing
/// more (§19.6).
#[derive(Default, Clone)]
pub struct Client {
    pub vis: std::collections::BTreeMap<u32, i64>,
    pub terr: std::collections::BTreeMap<u32, (i64, i64)>,
    pub water: std::collections::BTreeMap<u32, i64>,
    /// identifier -> (info, x, y, hit points, target x, target y)
    pub things: std::collections::BTreeMap<u32, (i64, i64, i64, i64, i64, i64)>,
}

impl Client {
    /// Applies the entries of one view. `delta`: positions of `thing_move`
    /// are differences. `motion`: the client moves things by the movement
    /// rule before it applies the view.
    pub fn apply(&mut self, entries: &[Vec<i64>], delta: bool, motion: Option<i64>) {
        if let Some(v) = motion {
            for t in self.things.values_mut() {
                let mut th = Thing {
                    id: 0, owner: 0, kind: 0, soldiers: 0, phase: 0, carry: 0, left: 0, depth: 0, hp: 0,
                    x: t.1, y: t.2, tx: t.4, ty: t.5, rx: 0, ry: 0, rw: 0, rh: 0, rcur: 0, timer: 0, dump: 0, target: 0,
                };
                State::move_toward(&mut th, v);
                t.1 = th.x;
                t.2 = th.y;
            }
        }
        for e in entries {
            let id = e[1] as u32;
            match e[0] {
                0 => {
                    self.things.insert(id, (e[2], e[3], e[4], e[5], e[3], e[4]));
                }
                1 => {
                    let t = self.things.get_mut(&id).expect("move of a thing the client does not hold");
                    if delta {
                        t.1 += e[2];
                        t.2 += e[3];
                    } else {
                        t.1 = e[2];
                        t.2 = e[3];
                    }
                    t.4 = t.1;
                    t.5 = t.2;
                }
                2 => self.things.get_mut(&id).expect("hp of a thing the client does not hold").3 = e[2],
                3 => {
                    self.things.remove(&id).expect("gone of a thing the client does not hold");
                }
                4 => {
                    self.terr.insert(id, (e[2], e[3]));
                }
                5 => {
                    self.water.insert(id, e[2]);
                }
                6 => {
                    self.vis.insert(id, e[2]);
                }
                7 => {
                    let t = self.things.get_mut(&id).expect("motion of a thing the client does not hold");
                    t.1 = e[2];
                    t.2 = e[3];
                    t.4 = e[4];
                    t.5 = e[5];
                }
                k => panic!("unknown entry kind {k}"),
            }
        }
    }
}
