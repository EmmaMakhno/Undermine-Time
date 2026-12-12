//! Task HX-24: each method of group 1 of `docs/measurements/hex-targets.md` gives, in every
//! tick of the measured scenario, the same target for every unit as the direct method of the
//! rule (GDD §10.2; tie rule of `spec/README.md`, condition 5), and method KA the same as
//! method K (point 1 of the thresholds). The scenario is the one of the timing binary
//! `src/bin/targets2.rs`: 512 x 512 hex cells, hills seed 7, population seed 21, 200 ticks.
use hx_01_hex_vs_square::grid::{Grid, Shape};
use hx_01_hex_vs_square::targets::{self, Blocks, NONE};
use hx_01_hex_vs_square::targets2::{self as t2, in_range, Blocks8, Reach8, StepSets, B8};
use hx_01_hex_vs_square::targets_keep;
use hx_01_hex_vs_square::terrain;
use hx_01_hex_vs_square::units::{Population, Unit};

const SIDE: usize = 512;
const TICKS: u32 = 200;
/// The level count of the measured map: terrain.level.max - terrain.level.min + 1 of
/// `spec/params.toml`.
fn levels() -> usize {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../spec/params.toml")).unwrap();
    let get = |id: &str| -> i64 {
        let at = text.find(&format!("[{}]", id)).unwrap();
        let rest = &text[at..];
        let v = rest.find("value = \"").unwrap() + 9;
        let end = rest[v..].find('"').unwrap();
        rest[v..v + end].parse().unwrap()
    };
    (get("terrain.level.max") - get("terrain.level.min") + 1) as usize
}

/// Targets of all units by k threads, each searching one range of identifiers with `f`.
fn parallel<F>(n: usize, k: usize, f: F) -> Vec<u32>
where
    F: Fn(usize, usize, &mut [u32]) + Sync,
{
    let mut out = vec![NONE; n];
    let len = n.div_ceil(k);
    std::thread::scope(|s| {
        for (c, chunk) in out.chunks_mut(len).enumerate() {
            let f = &f;
            s.spawn(move || f(c * len, c * len + chunk.len(), chunk));
        }
    });
    out
}

#[test]
fn group_one_methods_equal_the_rule_in_every_tick() {
    let g = Grid::new(Shape::Hex, SIDE, SIDE);
    let w = terrain::hills(g, levels(), 7);
    let mut pop = Population::new(&w, 21);
    let (wd, ht) = (SIDE as i32, SIDE as i32);
    let mut b16 = Blocks::new(g.width, g.height, &pop.units);
    let mut b8 = Blocks8::new(g.width, g.height, &pop.units);
    let mut reach = Reach8::new(g.width, g.height, &pop.units);
    let mut s16 = StepSets::new(g.width, g.height, targets::B);
    let mut s8 = StepSets::new(g.width, g.height, B8);
    let (mut r, mut a, mut ab, mut k, mut ka) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut moved = Vec::new();
    let mut stepped = vec![false; pop.units.len()];
    let (mut found, mut k_found, mut k_differs) = (0u64, 0u64, 0u64);
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for tick in 0..TICKS {
        pop.walk(&w, tick, &mut moved);
        let units: &[Unit] = &pop.units;
        stepped.iter_mut().for_each(|s| *s = false);
        for &(i, old) in &moved {
            b16.update(i, &units[i as usize]);
            b8.update(i, old, &units[i as usize]);
            reach.update(i, old, &units[i as usize], g.width);
            stepped[i as usize] = true;
        }
        s16.record(units, &moved, g.width);
        s8.record(units, &moved, g.width);
        let first = tick == 0;

        targets::direct(units, &mut r);
        for &x in &r {
            hx_01_hex_vs_square::rng::fnv(&mut hash, &x.to_le_bytes());
        }
        found += r.iter().filter(|&&x| x != NONE).count() as u64;

        let mut b16_out = vec![NONE; units.len()];
        t2::search16_range(units, &b16, wd, ht, 0, units.len(), &mut b16_out);
        assert_eq!(b16_out, r, "B16, tick {}", tick);

        t2::changed16(units, &b16, &s16, &stepped, first, wd, ht, &mut a);
        assert_eq!(a, r, "A, tick {}", tick);

        let b_out: Vec<u32> = (0..units.len()).map(|i| b8.search(units, i, wd, ht)).collect();
        assert_eq!(b_out, r, "B, tick {}", tick);

        t2::changed8(units, &b8, &s8, &stepped, first, wd, ht, &mut ab);
        assert_eq!(ab, r, "AB, tick {}", tick);

        let c_out: Vec<u32> = (0..units.len()).map(|i| reach.search(units, i)).collect();
        assert_eq!(c_out, r, "C, tick {}", tick);

        for threads in [2, 4] {
            let d16 = parallel(units.len(), threads, |lo, hi, o| t2::search16_range(units, &b16, wd, ht, lo, hi, o));
            assert_eq!(d16, r, "D-B16 on {} threads, tick {}", threads, tick);
            let d8 = parallel(units.len(), threads, |lo, hi, o| t2::search8_range(units, &b8, wd, ht, lo, hi, o));
            assert_eq!(d8, r, "D-B on {} threads, tick {}", threads, tick);
        }

        targets_keep::keep(units, &b8, first, wd, ht, &mut k);
        targets_keep::keep_changed(units, &b8, &s8, &stepped, first, wd, ht, &mut ka);
        assert_eq!(ka, k, "KA against K, tick {}", tick);
        // Under K every target is an enemy within range, and a unit without a target has none
        // within range, as under the rule.
        for (i, &t) in k.iter().enumerate() {
            if t == NONE {
                assert_eq!(r[i], NONE, "K has no target where the rule has one, tick {}", tick);
            } else {
                assert!(in_range(&units[i], &units[t as usize]), "K target out of range, tick {}", tick);
                k_found += 1;
                if t != r[i] {
                    k_differs += 1;
                }
            }
        }
    }
    assert!(found > 0, "some units have targets");
    assert_eq!(k_found, found, "K and the rule give a target in the same unit-ticks");
    assert!(k_differs > 0, "keeping the target changes some targets in this scenario");
    // The rule's hash of task HX-19 (`docs/measurements/hex-speed-gaps.md`, scenario 1).
    assert_eq!(format!("{:016x}", hash), "374cb498941a6e92");
}

/// The wording of the task names only an enemy that entered or left a block. Searching again
/// only then misses an enemy that stepped within a block toward or away from the unit; this
/// test shows that such a variant of method A gives other targets than the rule in this
/// scenario, so that a step within a block must count as well.
#[test]
fn entries_and_exits_alone_give_other_targets() {
    let g = Grid::new(Shape::Hex, SIDE, SIDE);
    let w = terrain::hills(g, levels(), 7);
    let mut pop = Population::new(&w, 21);
    let (wd, ht) = (SIDE as i32, SIDE as i32);
    let mut b16 = Blocks::new(g.width, g.height, &pop.units);
    let mut s16 = StepSets::new(g.width, g.height, targets::B);
    let (mut r, mut a) = (Vec::new(), Vec::new());
    let mut moved = Vec::new();
    let mut stepped = vec![false; pop.units.len()];
    let mut differing_ticks = 0;
    for tick in 0..TICKS {
        pop.walk(&w, tick, &mut moved);
        let units: &[Unit] = &pop.units;
        stepped.iter_mut().for_each(|s| *s = false);
        let crossing: Vec<(u32, u32)> = moved
            .iter()
            .copied()
            .filter(|&(i, old)| {
                let u = &units[i as usize];
                let (oc, or) = ((old as usize % g.width) as i32, (old as usize / g.width) as i32);
                (oc / targets::B, or / targets::B) != (u.col as i32 / targets::B, u.row as i32 / targets::B)
            })
            .collect();
        for &(i, _) in &moved {
            b16.update(i, &units[i as usize]);
            stepped[i as usize] = true;
        }
        s16.record(units, &crossing, g.width);
        t2::changed16(units, &b16, &s16, &stepped, tick == 0, wd, ht, &mut a);
        targets::direct(units, &mut r);
        if a != r {
            differing_ticks += 1;
        }
    }
    assert!(differing_ticks > 0);
}
