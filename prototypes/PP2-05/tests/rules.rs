//! Tests of the prototype PP2-05 on a small fight. Each test cites the rule
//! that it checks.

use pp2_05_view_size::params::Params;
use pp2_05_view_size::state::{State, F_LAST_CRYSTAL, F_LAST_ORE, F_LAST_SOIL, F_LAST_SOLID, F_LAST_STRUCTURE, F_LAST_WATER, F_SEEN, F_VISIBLE};
use pp2_05_view_size::view::{decode_n1, decode_var, encode_n1, encode_var, pack_terrain, put_whole, unzrle, whole_bytes, zrle, Builder, Client, Entry, Header};

/// A small fight: 128 cells, 2 players, the rule values of spec/params.toml;
/// only sizes and times of the script are smaller.
fn small() -> Params {
    let mut p = Params::load();
    p.side = 128;
    p.players = 2;
    p.workers = 10;
    p.population = 40;
    p.reservoir_side = 16;
    p.army_radius = 20;
    p.search_radius = 24;
    p.reservoir_break_tick = 40;
    p.dig_ticks = 10;
    p
}

/// Runs `ticks` ticks; after each, builds every player's view, decodes it as
/// a client would, and calls `check` with the state and the clients.
fn run_clients(p: &Params, batch: u64, motion: bool, var: bool, ticks: u64, mut check: impl FnMut(&State, &[Client], bool)) {
    let mut st = State::new(p);
    let mut b = Builder::new(&st, batch, motion);
    let nb = whole_bytes(p.number_bits);
    let mut clients = vec![Client::default(); p.players];
    let apply = |b: &Builder, st: &State, pl: usize, c: &mut Client, first: bool| {
        let h = Header { tick: st.tick as i64, rewinds: 0, player: pl as i64 };
        let mv = if motion && !first { Some(p.move_per_tick) } else { None };
        if var {
            let mut out = Vec::new();
            encode_var(&h, &b.entries, &mut out);
            let (h2, e) = decode_var(&out).unwrap();
            assert_eq!(h2, h);
            c.apply(&e, true, mv);
        } else {
            let (h2, e) = decode_n1(&b.bytes, nb).unwrap();
            assert_eq!(h2, h);
            c.apply(&e, false, mv);
        }
    };
    for pl in 0..p.players {
        b.build(&st, pl, true);
        apply(&b, &st, pl, &mut clients[pl], true);
    }
    check(&st, &clients, true);
    for _ in 0..ticks {
        st.step();
        for pl in 0..p.players {
            b.build(&st, pl, false);
            apply(&b, &st, pl, &mut clients[pl], false);
        }
        check(&st, &clients, st.tick % batch == 0);
    }
}

/// The client's things are exactly the things its player sees, with their
/// positions and hit points (§10.6, §19.6, N-SERVER.015).
fn check_things(st: &State, clients: &[Client]) {
    for (pl, c) in clients.iter().enumerate() {
        let seen: Vec<_> = st.things.iter().filter(|t| st.sees(pl, t)).collect();
        assert_eq!(c.things.len(), seen.len(), "player {pl} tick {}", st.tick);
        for t in seen {
            let ct = c.things.get(&t.id).expect("a seen thing is held");
            assert_eq!((ct.1, ct.2, ct.3), (t.x, t.y, t.hp), "thing {} of player {pl}", t.id);
        }
    }
}

/// The client's columns equal the player's map state of §10.6: visible
/// cubes, and the last-seen copy of every seen cube; no column that is black
/// for the player reaches the client (§19.6, N-SERVER.015).
fn check_columns(st: &State, clients: &[Client]) {
    for (pl, c) in clients.iter().enumerate() {
        let f = &st.fog[pl].t;
        for &col in c.terr.keys().chain(c.water.keys()).chain(c.vis.keys()) {
            assert_ne!(f[F_SEEN][col as usize], 0, "column {col} is black for player {pl} but was sent");
        }
        for col in 0..st.w.n * st.w.n {
            let a = pack_terrain(f[F_LAST_SOLID][col], f[F_LAST_SOIL][col], f[F_LAST_ORE][col], f[F_LAST_CRYSTAL][col]);
            let k = col as u32;
            assert_eq!(c.terr.get(&k).copied().unwrap_or((0, 0)), (a, f[F_LAST_STRUCTURE][col] as i64), "terrain {col} player {pl}");
            assert_eq!(c.water.get(&k).copied().unwrap_or(0), f[F_LAST_WATER][col] as i64, "water {col} player {pl}");
            assert_eq!(c.vis.get(&k).copied().unwrap_or(0), f[F_VISIBLE][col] as i64, "visible {col} player {pl}");
        }
    }
}

#[test]
fn empty_view_has_41_bytes_n_proto_008() {
    // N-PROTO.004, N-PROTO.008: kind byte, tick, rewind count, player, count
    // of events, count of view entries; N1 Case 23 expects 41 bytes.
    let p = Params::load();
    let nb = whole_bytes(p.number_bits);
    let mut out = Vec::new();
    encode_n1(&Header { tick: 5, rewinds: 0, player: 1 }, &[], nb, &mut out);
    assert_eq!(out.len(), 41);
    assert_eq!(out[0], 6, "kind number of view (N-PROTO.002)");
}

#[test]
fn whole_number_and_list_bytes_n_proto_003() {
    let p = Params::load();
    let nb = whole_bytes(p.number_bits);
    let mut out = Vec::new();
    put_whole(&mut out, -2, nb);
    assert_eq!(out[0], 0xfe);
    assert!(out[1..].iter().all(|&b| b == 0xff), "two's complement, lowest byte first");
    // One entry: tag of the list, count, then each value with its tag.
    let mut v = Vec::new();
    encode_n1(&Header { tick: 0, rewinds: 0, player: 0 }, &[Entry::ThingHp { id: 3, hp: 90 }], nb, &mut v);
    assert_eq!(v.len(), 41 + 1 + nb + 3 * (1 + nb));
    let (_, e) = decode_n1(&v, nb).unwrap();
    assert_eq!(e, vec![vec![2, 3, 90]]);
}

#[test]
fn client_holds_exactly_what_its_player_sees_s10_6_s19_6() {
    let p = small();
    run_clients(&p, 1, false, false, 300, |st, cl, _| {
        check_things(st, cl);
        check_columns(st, cl);
    });
}

#[test]
fn encoding_with_differences_gives_the_same_client_n_proto_003() {
    let p = small();
    run_clients(&p, 1, false, true, 200, |st, cl, _| {
        check_things(st, cl);
        check_columns(st, cl);
    });
}

#[test]
fn columns_every_5_ticks_complete_at_each_sending_s19_6() {
    let p = small();
    run_clients(&p, 5, false, false, 200, |st, cl, flush| {
        check_things(st, cl);
        if flush {
            check_columns(st, cl);
        }
    });
}

#[test]
fn motion_entries_give_the_same_positions_s19_6() {
    let p = small();
    run_clients(&p, 1, true, false, 300, |st, cl, _| {
        check_things(st, cl);
        check_columns(st, cl);
    });
}

#[test]
fn run_length_encoding_returns_the_bytes() {
    let p = small();
    let mut st = State::new(&p);
    let mut b = Builder::new(&st, 1, false);
    for _ in 0..30 {
        st.step();
        for pl in 0..p.players {
            b.build(&st, pl, false);
            let mut z = Vec::new();
            zrle(&b.bytes, &mut z);
            assert_eq!(unzrle(&z), b.bytes);
            assert!(z.len() < b.bytes.len());
        }
    }
}

/// §10.6, §19.6, N-SERVER.015: every position that a view carries lies in a
/// cube that the receiving player sees: the position of a `thing_new` or a
/// `thing_motion` entry, and the target of a `thing_motion` entry. The fight
/// must hold targets outside the player's sight, so that the test checks the
/// shortened and the held targets as well.
#[test]
fn motion_targets_lie_in_sight_s10_6_s19_6() {
    let p = small();
    for batch in [1u64, 5] {
        let mut st = State::new(&p);
        let mut b = Builder::new(&st, batch, true);
        let mut hidden = 0u64;
        let mut checked = 0u64;
        let mut check = |st: &State, b: &Builder, pl: usize| {
            for e in &b.entries {
                let (x, y, tx, ty) = match *e {
                    Entry::ThingMotion { x, y, tx, ty, .. } => (x, y, tx, ty),
                    Entry::ThingNew { x, y, .. } => (x, y, x, y),
                    _ => continue,
                };
                let t = st.things.iter().find(|t| t.id == match *e {
                    Entry::ThingMotion { id, .. } | Entry::ThingNew { id, .. } => id,
                    _ => unreachable!(),
                });
                let t = t.expect("an entry of an existing thing");
                assert!(st.sees(pl, t), "tick {} player {pl}: thing {} not seen", st.tick, t.id);
                assert_eq!((x, y), (t.x, t.y));
                if (tx, ty) != (x, y) {
                    assert!(st.sees_pos(pl, tx, ty), "tick {} player {pl}: target of thing {} not in sight", st.tick, t.id);
                }
                if !st.sees_pos(pl, t.tx, t.ty) {
                    hidden += 1;
                }
                checked += 1;
            }
            // The encodings carry the same targets.
            let h = Header { tick: st.tick as i64, rewinds: 0, player: pl as i64 };
            let mut out = Vec::new();
            encode_var(&h, &b.entries, &mut out);
            let ev = decode_var(&out).unwrap().1;
            let en = decode_n1(&b.bytes, whole_bytes(p.number_bits)).unwrap().1;
            for (a, (v, n)) in b.entries.iter().zip(ev.iter().zip(en.iter())) {
                if let Entry::ThingMotion { tx, ty, .. } = *a {
                    assert_eq!((v[4], v[5]), (tx, ty));
                    assert_eq!((n[4], n[5]), (tx, ty));
                }
            }
        };
        for pl in 0..p.players {
            b.build(&st, pl, true);
            check(&st, &b, pl);
        }
        for _ in 0..300 {
            st.step();
            for pl in 0..p.players {
                b.build(&st, pl, false);
                check(&st, &b, pl);
            }
        }
        assert!(checked > 0 && hidden > 0, "batch {batch}: {checked} entries, {hidden} with a target out of sight");
        assert!(b.motion_count[1] + b.motion_count[2] > 0);
    }
}

/// N-PROTO.003 (b), (f): positions are tagged `fixed` (type number 1), the
/// other values `whole` (type number 0).
#[test]
fn positions_are_tagged_fixed_n_proto_003() {
    let nb = whole_bytes(64);
    let h = Header { tick: 1, rewinds: 0, player: 0 };
    let e = [Entry::ThingMotion { id: 3, x: 10, y: 11, tx: 12, ty: 13 }, Entry::ThingHp { id: 3, hp: 5 }];
    let mut out = Vec::new();
    encode_n1(&h, &e, nb, &mut out);
    // Header 41 bytes; then the list tag and count (9 bytes); the values
    // follow at steps of 9 bytes, each starting with its type number.
    let tags: Vec<u8> = (0..6).map(|i| out[41 + 9 + 9 * i]).collect();
    assert_eq!(tags, vec![0, 0, 1, 1, 1, 1]);
    let second = 41 + 9 + 9 * 6;
    assert_eq!(out[second], 4);
    assert_eq!(out[second + 9], 0);
    assert_eq!(out[second + 18], 0);
    assert_eq!(out[second + 27], 0);
    assert_eq!(decode_n1(&out, nb).unwrap().1, vec![vec![7, 3, 10, 11, 12, 13], vec![2, 3, 5]]);
    // A position tagged `whole` is refused.
    let mut bad = out.clone();
    bad[41 + 9 + 9 * 2] = 0;
    assert!(decode_n1(&bad, nb).is_err());
}

#[test]
fn same_fight_gives_same_views_s19_4() {
    let p = small();
    let all = || {
        let mut st = State::new(&p);
        let mut b = Builder::new(&st, 1, false);
        let mut v = Vec::new();
        for _ in 0..120 {
            st.step();
            for pl in 0..p.players {
                b.build(&st, pl, false);
                v.extend_from_slice(&b.bytes);
            }
        }
        v
    };
    assert_eq!(all(), all());
}

#[test]
fn water_volume_is_finite_s7_1() {
    // §7.1: water has finite volume; only the spring adds and the drain of
    // the prototype removes cubes. Soil never covers water in this script
    // except by a slide, which moves the water cube up (PP2-01 question 2).
    let p = small();
    let mut st = State::new(&p);
    let start = st.w.water_total();
    for _ in 0..200 {
        st.step();
    }
    let added: u64 = st.springs.iter().map(|s| s.emitted).sum();
    let removed: u64 = st.drains.iter().map(|d| d.removed).sum();
    assert_eq!(st.w.water_total(), start + added - removed);
    assert!(st.water_moved > 0, "the water flows");
}

#[test]
fn population_of_each_player_s9_2() {
    // §9.2: every soldier and worker counts one; the army takes the rest of
    // param:population.player.target, units of at most param:unit.size.soldiers_max.
    let p = Params::load();
    let army = p.army();
    assert_eq!(army.iter().sum::<usize>() + p.workers, p.population);
    assert!(army.iter().all(|&s| s >= 1 && s <= p.soldiers_max));
    let p = small();
    let mut st = State::new(&p);
    for _ in 0..400 {
        st.step();
        for pl in 0..p.players {
            let pop: usize = st.things.iter().filter(|t| t.owner as usize == pl).map(|t| (t.soldiers as usize).max(1)).sum();
            assert_eq!(pop, p.population);
        }
    }
}
