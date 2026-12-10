//! Movement rules of §5.5, §5.6, §7.3, §7.5 and §10.5 in fixed-point numbers.

use crate::fixed::Fx;

/// Ticks per second, param `sim.tick.rate` (§19.4).
pub const TICK_RATE: i64 = 20;
/// Flat speed in cells per second, param `unit.move.speed` (§10.5).
pub const SPEED_CELLS_PER_S: i64 = 2;
/// Largest step between neighbouring cells that a unit walks, param `unit.move.step_levels_max`.
pub const STEP_LEVELS_MAX: i32 = 1;

/// §5.5: height of a unit of n soldiers, S(n) = 1 + floor(n/3).
pub fn unit_height(n: u8) -> u8 {
    1 + n / 3
}

/// §5.5: a size of 1 or a multiple of 3 is a full size.
pub fn is_full_size(n: u8) -> bool {
    n == 1 || n.is_multiple_of(3)
}

/// §5.5: n_G, the largest unit that passes an opening of height G at normal speed.
pub fn n_normal(g: u8) -> u8 {
    if g <= 1 {
        1
    } else {
        3 * (g - 1)
    }
}

/// Result of the passing rule of §5.5 for an opening of height G.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pass {
    Blocked,
    Normal,
    /// The unit ducks; k soldiers above n_G, speed v0 * e^-k.
    Duck(u8),
}

/// §5.5 passing rule; also for tunnels (§6.1) with tunnel height in place of G.
/// An opening height of 255 stands for open sky.
pub fn passing(n: u8, g: u8) -> Pass {
    if g == 255 {
        return Pass::Normal;
    }
    let s = unit_height(n);
    if g < s {
        Pass::Blocked
    } else if g > s || is_full_size(n) {
        Pass::Normal
    } else {
        let k = n - n_normal(g);
        if k >= 3 {
            Pass::Blocked
        } else {
            Pass::Duck(k)
        }
    }
}

/// e^-k as fixed-point raw values for k = 0, 1, 2, read from a table as §19.4 allows.
/// The raw values are round(e^-k * 2^32); the test `ducking_table_matches_exp`
/// checks them against an integer series.
pub const EXP_NEG: [Fx; 3] = [Fx(1 << 32), Fx(1_580_030_169), Fx(581_260_615)];

/// Surface condition of the cell a step enters (§3.2, §7.3, §7.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Land = 0,
    Mud = 1,
    Water = 2,
}

/// Speed factors (fixed-point). Percent parameters by F-FIX.010.
pub struct Factors {
    pub uphill: Fx,
    pub downhill: Fx,
    pub water: Fx,
    pub mud: Fx,
    pub ladder_up: Fx,
    pub ladder_down: Fx,
}

pub fn factors() -> Factors {
    Factors {
        uphill: Fx::percent_tenths(618),     // unit.move.uphill_percent = 61.8
        downhill: Fx::percent_tenths(1618),  // unit.move.downhill_percent = 161.8
        water: Fx::from_int(2),              // unit.move.water_factor = 2
        mud: Fx::ratio(5, 10),               // unit.move.mud_factor = 0.5
        ladder_up: Fx::percent_tenths(900),  // ladder.climb.up_percent = 90
        ladder_down: Fx::percent_tenths(1100), // ladder.climb.down_percent = 110
    }
}

/// Flat speed per tick (F-TICK.004): 2 / 20 = 0.1 cell per tick.
pub fn base_speed() -> Fx {
    Fx::ratio(SPEED_CELLS_PER_S, TICK_RATE)
}

/// Length of an orthogonal step and of a diagonal step in cells.
pub fn step_len(diag: bool) -> Fx {
    if diag {
        Fx::from_int(2).sqrt()
    } else {
        Fx::ONE
    }
}

/// Table of step times in ticks (fixed-point), indexed by
/// [diag][surface][dz + 1][duck k]. A step time is its length divided by its speed.
pub struct CostTable {
    t: [[[[Fx; 3]; 3]; 3]; 2],
    /// Time per orthogonal and per diagonal cell that the A* heuristic counts.
    /// `new()` uses flat land speed; `admissible()` uses the highest speed (water, 2),
    /// which never overestimates.
    pub min_per_cell: Fx,
    pub min_per_diag: Fx,
    pub f: Factors,
    pub base: Fx,
}

impl CostTable {
    pub fn new() -> CostTable {
        let f = factors();
        let base = base_speed();
        let mut t = [[[[Fx::ZERO; 3]; 3]; 3]; 2];
        for (d, td) in t.iter_mut().enumerate() {
            let len = step_len(d == 1);
            for (s, ts) in td.iter_mut().enumerate() {
                for (z, tz) in ts.iter_mut().enumerate() {
                    for (k, tk) in tz.iter_mut().enumerate() {
                        let slope = match z {
                            0 => f.downhill,
                            1 => Fx::ONE,
                            _ => f.uphill,
                        };
                        // Water: units float at twice land speed on any water cell (§7.3);
                        // the slope factor does not apply in water.
                        let surf = match s {
                            0 => slope,
                            1 => f.mud.mul(slope),
                            _ => f.water,
                        };
                        let v = base.mul(surf).mul(EXP_NEG[k]);
                        *tk = len.div(v);
                    }
                }
            }
        }
        let vmax = base;
        CostTable {
            t,
            min_per_cell: Fx::ONE.div(vmax),
            min_per_diag: step_len(true).div(vmax),
            f,
            base,
        }
    }

    /// The table with a heuristic that never overestimates (speed factor 2).
    pub fn admissible() -> CostTable {
        let mut c = CostTable::new();
        let vmax = c.base.mul(c.f.water);
        c.min_per_cell = Fx::ONE.div(vmax);
        c.min_per_diag = step_len(true).div(vmax);
        c
    }

    /// Scales the heuristic by w/100 (weighted A*: w > 100 expands fewer nodes).
    /// The bound "at most w/100 times as long as the fastest route" holds only for an
    /// estimate that never overestimates. The scaled estimate here is the flat-speed
    /// estimate, which overestimates on water (§7.3: water doubles the speed), so the
    /// bound does not hold: `pp2-02-path quality` measures the real ratios.
    pub fn weighted(mut self, w: i64) -> CostTable {
        self.min_per_cell = self.min_per_cell.mul(Fx::ratio(w, 100));
        self.min_per_diag = self.min_per_diag.mul(Fx::ratio(w, 100));
        self
    }

    #[inline]
    pub fn step(&self, diag: bool, surf: Surface, dz: i32, duck: u8) -> Fx {
        self.t[diag as usize][surf as usize][(dz + 1) as usize][duck as usize]
    }

    /// Ladder time: `levels` levels climbed at 90% (up) or 110% (down) of flat
    /// speed, one level counted as one cell (§5.6).
    pub fn ladder(&self, levels: i32, up: bool) -> Fx {
        let fct = if up { self.f.ladder_up } else { self.f.ladder_down };
        Fx::from_int(levels as i64).div(self.base.mul(fct))
    }

    /// Time to go through a tower between its door and a wall top: |dz| levels
    /// and one cell, at flat speed (prototype assumption, see the task file).
    pub fn tower(&self, levels: i32) -> Fx {
        Fx::from_int(levels.abs() as i64 + 1).div(self.base)
    }
}

impl Default for CostTable {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_height_and_full_size() {
        let h: Vec<u8> = (1..=6).map(unit_height).collect();
        assert_eq!(h, vec![1, 1, 2, 2, 2, 3]);
        let full: Vec<bool> = (1..=6).map(is_full_size).collect();
        assert_eq!(full, vec![true, false, true, false, false, true]);
    }

    #[test]
    fn passing_table_of_5_5() {
        use Pass::*;
        // Rows: soldiers 1..6; columns: gate 1, 2, 3 (table of §5.5).
        let want = [
            [Normal, Normal, Normal],
            [Duck(1), Normal, Normal],
            [Blocked, Normal, Normal],
            [Blocked, Duck(1), Normal],
            [Blocked, Duck(2), Normal],
            [Blocked, Blocked, Normal],
        ];
        for n in 1..=6u8 {
            for g in 1..=3u8 {
                assert_eq!(passing(n, g), want[(n - 1) as usize][(g - 1) as usize], "n={n} g={g}");
            }
        }
    }

    #[test]
    fn ducking_table_matches_exp() {
        // Integer Taylor series of e^-k with 96 fraction bits, rounded to 32 bits.
        for k in 0..3i128 {
            let w: i128 = 1 << 96;
            let mut term = w;
            let mut sum = w;
            for i in 1..60i128 {
                term = term * (-k) / i;
                sum += term;
            }
            let raw = crate::fixed::div_round(sum, 1 << 64);
            assert_eq!(EXP_NEG[k as usize].0 as i128, raw, "k={k}");
        }
        // 36.79% and 13.53% (§5.5).
        assert_eq!((EXP_NEG[1].to_f64() * 10000.0).round() as i64, 3679);
        assert_eq!((EXP_NEG[2].to_f64() * 10000.0).round() as i64, 1353);
    }

    #[test]
    fn flat_step_is_ten_ticks() {
        let c = CostTable::new();
        let t = c.step(false, Surface::Land, 0, 0);
        assert!((t.to_f64() - 10.0).abs() < 1e-6);
        assert!((c.step(false, Surface::Water, 0, 0).to_f64() - 5.0).abs() < 1e-6);
        assert!((c.step(false, Surface::Mud, 0, 0).to_f64() - 20.0).abs() < 1e-6);
    }

    #[test]
    fn hill_speed_test_of_19_7() {
        // 10 cells uphill and 10 back down take the time of 22.36 flat cells.
        let c = CostTable::new();
        let up = c.step(false, Surface::Land, 1, 0).mul_int(10);
        let down = c.step(false, Surface::Land, -1, 0).mul_int(10);
        let flat_cells = up.add(down).div(c.step(false, Surface::Land, 0, 0));
        assert!((flat_cells.to_f64() - 22.36).abs() < 0.005, "{}", flat_cells.to_f64());
    }

    #[test]
    fn ladder_times_of_5_6() {
        // 4-level wall: 4/1.8 s up + 4/2.2 s down = 4.0 s; 7 levels: 7.1 s.
        let c = CostTable::new();
        let t4 = c.ladder(4, true).add(c.ladder(4, false)).to_f64() / TICK_RATE as f64;
        let t7 = c.ladder(7, true).add(c.ladder(7, false)).to_f64() / TICK_RATE as f64;
        assert_eq!((t4 * 10.0).round() as i64, 40);
        assert_eq!((t7 * 10.0).round() as i64, 71);
    }
}
