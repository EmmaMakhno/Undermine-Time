//! Tests of the prototype PP2-03 on a small match. Each test cites the rule
//! that it checks.

use pp2_03_rewind::params::Params;
use pp2_03_rewind::server::Server;
use pp2_03_rewind::state::{table_count, table_name, F_LAST_SOLID, F_LAST_WATER, F_SEEN, F_VISIBLE};
use std::collections::BTreeMap;

/// A small match: 64 cells, 2 players, a snapshot every 20 ticks, a window
/// of 200 ticks. The rule values come from spec/params.toml; only sizes and
/// times are made smaller so that the tests run fast.
fn small() -> Params {
    let mut p = Params::load();
    p.side = 64;
    p.players = 2;
    p.workers = 20;
    p.diggers = 10;
    p.population = 20 + 2 * p.soldiers_max;
    p.snap_ticks = 20;
    p.window_ticks = 200;
    p.allowance_ticks = 200;
    p.dig_ticks = 10;
    p.dig_order_ticks = 5;
    p.move_order_ticks = 7;
    p
}

fn run(s: &mut Server, ticks: u64, hashes: &mut BTreeMap<u64, u64>) {
    for _ in 0..ticks {
        s.tick();
        hashes.insert(s.st.sc.tick, s.st.hash());
    }
}

#[test]
fn table_names_ascend_f_snap_023() {
    let n = table_count(8);
    let names: Vec<String> = (0..n).map(|i| table_name(8, i)).collect();
    let mut sorted = names.clone();
    sorted.sort();
    assert_eq!(names, sorted);
}

/// F-TICK.031 (§19.4): two runs with the same start and the same commands
/// have the same state after every tick.
#[test]
fn same_commands_same_state_f_tick_031() {
    let mut a = Server::new(small(), true);
    let mut b = Server::new(small(), true);
    for _ in 0..600 {
        a.tick();
        b.tick();
    }
    assert_eq!(a.st.hash(), b.st.hash());
    assert_eq!(a.log, b.log);
}

#[test]
fn rewind_restores_the_state_of_its_tick_f_snap_016() {
    for keep_old in [true, false] {
        let mut s = Server::new(small(), keep_old);
        let mut h = BTreeMap::new();
        h.insert(0, s.st.hash());
        run(&mut s, 700, &mut h);
        // A rewind of 137 ticks: the target lies between two snapshots.
        let r = s.rewind(0, 137).expect("carried out");
        assert_eq!(r.to, 700 - 137);
        assert_eq!(s.st.sc.tick, 563);
        assert_eq!(r.snapshot, 560);
        assert_eq!(r.replayed, 3);
        assert_eq!(s.st.hash(), h[&563], "keep_old={keep_old}");
        // F-SNAP.013, F-SNAP.019: no stored command lies after the target.
        assert!(s.log.iter().all(|c| c.stamp <= 563));
        assert!(!s.discarded.is_empty());
        assert!(s.discarded.iter().all(|(c, k)| c.stamp > 563 && *k == 1));
        // F-SNAP.012: no snapshot after the target.
        assert!(s.store.diffs.iter().all(|d| d.tick <= 563));
        // A second player rewinds further, from the restored world: the
        // state is that of tick 563 - 190 of the first timeline.
        let r2 = s.rewind(1, 190).expect("carried out");
        assert_eq!(r2.to, 373);
        assert_eq!(s.st.hash(), h[&373], "keep_old={keep_old}");
        assert_eq!(s.rewinds, vec![(700, 563), (563, 373)]);
        // The match goes on after the rewinds, and new snapshots are saved.
        let mut h2 = BTreeMap::new();
        run(&mut s, 300, &mut h2);
        assert_eq!(s.st.sc.tick, 673);
    }
}

#[test]
fn rewind_limits_f_snap_010_and_allowance() {
    let mut s = Server::new(small(), true);
    let mut h = BTreeMap::new();
    run(&mut s, 500, &mut h);
    let p = s.p.clone();
    // Longer than the window of one player: not carried out (F-SNAP.010 c).
    assert!(s.rewind(0, p.window_ticks + 1).is_none());
    // Longer than the allowance left (§15.4): not carried out.
    assert!(s.rewind(0, 150).is_some());
    assert!(s.rewind(0, 60).is_none());
    assert!(s.rewind(0, 50).is_some());
    assert_eq!(s.used[0], 200);
}

#[test]
fn snapshots_of_the_kept_ticks_f_snap_007() {
    let mut s = Server::new(small(), true);
    let mut h = BTreeMap::new();
    run(&mut s, 1000, &mut h);
    let p = &s.p;
    let kept = p.kept_ticks();
    assert_eq!(kept, 400);
    assert_eq!(s.store.base.tick, 1000 - kept);
    assert_eq!(s.store.len() as u64, kept / p.snap_ticks + 1);
    // The full snapshot holds the state of its tick.
    let mut t = Server::new(small(), true);
    let mut h2 = BTreeMap::new();
    run(&mut t, 1000, &mut h2);
    t.store.base.install(&mut t.st);
    assert_eq!(t.st.hash(), h[&(1000 - kept)]);
}

#[test]
fn forward_and_backward_restore_agree_f_snap_003() {
    let mut s = Server::new(small(), true);
    let mut h = BTreeMap::new();
    run(&mut s, 900, &mut h);
    let now = s.st.sc.tick;
    let before = s.st.hash();
    for j in 0..s.store.len() {
        s.store.restore_forward(j, &mut s.st);
        let f = s.st.hash();
        let tick = s.st.sc.tick;
        s.store.restore_backward(j, &mut s.st);
        let b = s.st.hash();
        assert_eq!(f, b, "snapshot {j}");
        assert_eq!(f, h[&tick], "snapshot {j} at tick {tick}");
    }
    s.store.shadow.install(&mut s.st);
    assert_eq!(s.st.sc.tick, now);
    assert_eq!(s.st.hash(), before);
}

/// Checks the measurement only, no rule of the game: a probe of the
/// prototype restores a snapshot (F-SNAP.003), replays and puts the state
/// back, and leaves the match as it was.
#[test]
fn probe_leaves_the_match_unchanged_measurement_only() {
    let mut s = Server::new(small(), true);
    let mut h = BTreeMap::new();
    run(&mut s, 400, &mut h);
    let before = s.st.hash();
    for backward in [false, true] {
        let (_, _, snap, n) = s.probe(300, backward, 19);
        assert_eq!(snap, 100);
        assert_eq!(n, 19);
    }
    assert_eq!(s.st.hash(), before);
    // The match continues as it would have without the probe.
    let mut t = Server::new(small(), true);
    let mut h2 = BTreeMap::new();
    run(&mut t, 400, &mut h2);
    run(&mut s, 100, &mut h);
    run(&mut t, 100, &mut h2);
    assert_eq!(s.st.hash(), t.st.hash());
}

/// §7.1 and §6.3, with F-SNAP.016: the volumes of soil and water stay exact
/// across ticks and rewinds. spec/ has no rule file for water and soil
/// volumes yet (spec/index.md lists no rule that cites §7.1), so the test
/// cites the GDD section and the rewind rule F-SNAP.016.
#[test]
fn volumes_are_kept_across_rewinds_section_7_1_f_snap_016() {
    let mut s = Server::new(small(), true);
    let soil0 = s.st.soil_now();
    let water0 = s.st.w.water_total();
    let mut h = BTreeMap::new();
    for round in 0..3 {
        run(&mut s, 400, &mut h);
        assert_eq!(s.st.soil_now(), soil0, "round {round}");
        assert_eq!(s.st.w.water_total(), water0 + s.st.water_emitted(), "round {round}");
        s.rewind(round % 2, 90);
        assert_eq!(s.st.soil_now(), soil0);
        assert_eq!(s.st.w.water_total(), water0 + s.st.water_emitted());
    }
    assert!(s.st.sc.soil_dug > 0, "the workers dig");
    assert!(s.st.water_emitted() > 0, "the springs add water");
}

/// §10.6, with F-STATE.004 (x): the map state of each player (seen,
/// visible, last-seen copy). spec/ has no rule file for sight yet
/// (spec/index.md lists no rule that cites §10.6), so the test cites the
/// GDD section and F-STATE.004 (x), which makes the map state reversible.
#[test]
fn map_state_section_10_6_f_state_004() {
    let mut s = Server::new(small(), true);
    let mut h = BTreeMap::new();
    run(&mut s, 300, &mut h);
    for f in &s.st.fog {
        let mut visible = 0;
        for c in 0..s.st.w.n * s.st.w.n {
            let v = f.t[F_VISIBLE][c];
            // Every visible cube is seen.
            assert_eq!(v & !f.t[F_SEEN][c], 0);
            // The last-seen copy of a visible cube is the cube.
            assert_eq!(f.t[F_LAST_SOLID][c] & v, s.st.w.solid[c] & v);
            assert_eq!(f.t[F_LAST_WATER][c] & v, s.st.w.water[c] & v);
            visible += (v != 0) as usize;
        }
        assert!(visible > 0);
        // Black cubes exist: the player has not seen the whole map.
        assert!(f.t[F_SEEN].iter().any(|&m| m == 0));
    }
}
