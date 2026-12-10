//! Fixed-point numbers by `spec/F1-numbers-time-jobs.md`.
//!
//! A whole number is an `i64` (param `sim.number.bit_count` = 64). A fixed-point
//! number is an `i64` raw value that counts units of 1/2^32
//! (param `sim.fixed.fraction_bit_count` = 32), F-FIX.002. Products and
//! quotients are formed exactly in `i128` and rounded by the default rounding
//! (F-FIX.004: nearest, ties away from 0) and then limited (F-FIX.018).

pub const FRAC_BITS: u32 = 32;
pub const ONE: i64 = 1 << FRAC_BITS;

/// A fixed-point number. Comparison is comparison of raw values (F-FIX.002).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Fx(pub i64);

fn limit(v: i128) -> i64 {
    if v > i64::MAX as i128 {
        i64::MAX
    } else if v < i64::MIN as i128 {
        i64::MIN
    } else {
        v as i64
    }
}

/// Exact quotient n/d rounded to the nearest whole number, ties away from 0 (F-FIX.004).
pub fn div_round(n: i128, d: i128) -> i128 {
    assert!(d != 0);
    let (n, d) = if d < 0 { (-n, -d) } else { (n, d) };
    let q = n / d;
    let r = n % d;
    // |r| * 2 >= d means the distance to the next whole number is not larger.
    if 2 * r.abs() >= d {
        if n >= 0 {
            q + 1
        } else {
            q - 1
        }
    } else {
        q
    }
}

impl Fx {
    pub const ZERO: Fx = Fx(0);
    pub const ONE: Fx = Fx(ONE);
    pub const MAX: Fx = Fx(i64::MAX);

    /// F-FIX.020: a whole number converted to a fixed-point number.
    pub fn from_int(i: i64) -> Fx {
        Fx(limit((i as i128) << FRAC_BITS))
    }

    /// The exact ratio num/den rounded to a fixed-point number (F-FIX.019).
    pub fn ratio(num: i64, den: i64) -> Fx {
        Fx(limit(div_round((num as i128) << FRAC_BITS, den as i128)))
    }

    /// F-FIX.010: a `_percent` parameter is its decimal text divided by 100.
    /// The text is given as tenths of a percent to stay in whole numbers:
    /// 61.8 % is `percent_tenths(618)`.
    pub fn percent_tenths(t: i64) -> Fx {
        Fx::ratio(t, 1000)
    }

    pub fn add(self, o: Fx) -> Fx {
        Fx(limit(self.0 as i128 + o.0 as i128))
    }

    pub fn sub(self, o: Fx) -> Fx {
        Fx(limit(self.0 as i128 - o.0 as i128))
    }

    /// F-FIX.005: exact product, rounded by F-FIX.019.
    pub fn mul(self, o: Fx) -> Fx {
        Fx(limit(div_round(self.0 as i128 * o.0 as i128, ONE as i128)))
    }

    pub fn mul_int(self, i: i64) -> Fx {
        Fx(limit(self.0 as i128 * i as i128))
    }

    /// F-FIX.006: exact quotient, rounded by F-FIX.019; divisor 0 gives the limit.
    pub fn div(self, o: Fx) -> Fx {
        if o.0 == 0 {
            return if self.0 > 0 {
                Fx::MAX
            } else if self.0 < 0 {
                Fx(i64::MIN)
            } else {
                Fx::ZERO
            };
        }
        Fx(limit(div_round((self.0 as i128) << FRAC_BITS, o.0 as i128)))
    }

    /// F-FIX.014: the largest raw value whose square is not above raw * 2^32.
    pub fn sqrt(self) -> Fx {
        if self.0 <= 0 {
            return Fx::ZERO;
        }
        let t: u128 = (self.0 as u128) << FRAC_BITS;
        // Integer square root by Newton's method on u128.
        let mut x: u128 = 1u128 << ((128 - t.leading_zeros()).div_ceil(2));
        loop {
            let y = (x + t / x) / 2;
            if y >= x {
                break;
            }
            x = y;
        }
        while x * x > t {
            x -= 1;
        }
        while (x + 1) * (x + 1) <= t {
            x += 1;
        }
        Fx(x as i64)
    }

    /// Value as f64, for reports only. Never used by a rule.
    pub fn to_f64(self) -> f64 {
        self.0 as f64 / ONE as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_rounding_ties_away_from_zero() {
        assert_eq!(div_round(5, 2), 3);
        assert_eq!(div_round(-5, 2), -3);
        assert_eq!(div_round(4, 3), 1);
        assert_eq!(div_round(-4, 3), -1);
    }

    #[test]
    fn speed_per_tick_is_one_tenth() {
        // §19.4: a unit at 2 cells/s moves 0.1 cell per tick (F-TICK.004).
        let v = Fx::ratio(2, 20);
        assert_eq!(v.0, 429_496_730); // 0.1 * 2^32 = 429496729.6
    }

    #[test]
    fn sqrt_two() {
        let r = Fx::from_int(2).sqrt();
        // floor(sqrt(2) * 2^32) = 6074000999
        assert_eq!(r.0, 6_074_000_999);
    }

    #[test]
    fn mul_div_round_trip() {
        let a = Fx::percent_tenths(618);
        let b = Fx::percent_tenths(1618);
        let p = a.mul(b);
        assert!((p.to_f64() - 0.999924).abs() < 1e-6);
        assert_eq!(Fx::ONE.div(Fx::ZERO), Fx::MAX);
    }
}
