//! Copied without change from `prototypes/PP2-03/src/fixed.rs`.
//! Fixed-point arithmetic of file F1 (`spec/F1-numbers-time-jobs.md`).
//! A fixed-point number is an `i64` raw value that counts units of
//! 1 / 2^frac, where `frac` is param:sim.fixed.fraction_bit_count.
//! No floating-point type is used here (GDD §19.4, F-FIX.001).

/// F-FIX.004: default rounding of num/den, den > 0: nearest whole number,
/// a tie goes away from 0.
pub fn round_div(num: i128, den: i128) -> i128 {
    let q = num / den;
    let r = num % den;
    if 2 * r.abs() >= den {
        q + num.signum()
    } else {
        q
    }
}

/// F-FIX.018: limiting to the range of a whole number. The smallest whole
/// number is the negative of the largest (F-FIX.001).
pub fn limit(v: i128) -> i64 {
    let max = i64::MAX as i128;
    if v > max {
        i64::MAX
    } else if v < -max {
        -i64::MAX
    } else {
        v as i64
    }
}

/// F-FIX.020: whole number to fixed-point number.
pub fn from_int(n: i64, frac: u32) -> i64 {
    limit((n as i128) << frac)
}

/// F-FIX.005: product of two fixed-point numbers, rounded by F-FIX.019.
pub fn mul(a: i64, b: i64, frac: u32) -> i64 {
    limit(round_div(a as i128 * b as i128, 1i128 << frac))
}

/// F-FIX.014: square root. Raw value = largest whole number whose square is
/// not above raw(x) * 2^frac. 0 for x <= 0.
pub fn sqrt(x: i64, frac: u32) -> i64 {
    if x <= 0 {
        return 0;
    }
    let v: u128 = (x as u128) << frac;
    isqrt_u128(v) as i64
}

/// Largest whole number whose square is not above v.
pub fn isqrt_u128(v: u128) -> u128 {
    if v < 2 {
        return v;
    }
    // Start above the root: 2^(ceil(bits/2)).
    let bits = 128 - v.leading_zeros();
    let mut x: u128 = 1u128 << bits.div_ceil(2);
    loop {
        let y = (x + v / x) / 2;
        if y >= x {
            break;
        }
        x = y;
    }
    while x * x > v {
        x -= 1;
    }
    while (x + 1) * (x + 1) <= v {
        x += 1;
    }
    x
}

/// F-FIX.009: decimal text to fixed-point raw value. The exact value of the
/// text is divided by the smallest unit and rounded by F-FIX.004.
pub fn parse_decimal(text: &str, frac: u32) -> Result<i64, String> {
    let t = text.trim();
    let (neg, body) = match t.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, t),
    };
    let (ip, fp) = match body.split_once('.') {
        Some((a, b)) => (a, b),
        None => (body, ""),
    };
    if ip.is_empty() && fp.is_empty() {
        return Err(format!("not a number: {text}"));
    }
    let digits: String = format!("{ip}{fp}");
    if !digits.chars().all(|ch| ch.is_ascii_digit()) {
        return Err(format!("not a number: {text}"));
    }
    let num: i128 = digits.parse::<i128>().map_err(|e| e.to_string())?;
    let den: i128 = 10i128.pow(fp.len() as u32);
    let raw = round_div(num << frac, den);
    let raw = if neg { -raw } else { raw };
    if raw > i64::MAX as i128 || raw < -(i64::MAX as i128) {
        return Err(format!("out of range: {text}"));
    }
    Ok(raw as i64)
}

#[cfg(test)]
mod tests {
    use super::*;
    const F: u32 = 32;

    #[test]
    fn rounding_f_fix_004() {
        assert_eq!(round_div(5, 2), 3);
        assert_eq!(round_div(-5, 2), -3);
        assert_eq!(round_div(4, 3), 1);
        assert_eq!(round_div(-4, 3), -1);
    }

    #[test]
    fn sqrt_f_fix_014() {
        let four = from_int(4, F);
        assert_eq!(sqrt(four, F), from_int(2, F));
        let two = from_int(2, F);
        let r = sqrt(two, F) as i128;
        let v = (two as i128) << F;
        assert!(r * r <= v && (r + 1) * (r + 1) > v);
        assert_eq!(sqrt(0, F), 0);
        assert_eq!(sqrt(-5, F), 0);
    }

    #[test]
    fn decimal_f_fix_009() {
        assert_eq!(parse_decimal("7.0", F).unwrap(), from_int(7, F));
        assert_eq!(parse_decimal("0.5", F).unwrap(), 1i64 << 31);
        // 0.6 * 2^32 = 2576980377.6 -> 2576980378
        assert_eq!(parse_decimal("0.6", F).unwrap(), 2_576_980_378);
    }

    #[test]
    fn mul_f_fix_005() {
        assert_eq!(mul(from_int(3, F), from_int(4, F), F), from_int(12, F));
        assert_eq!(mul(1, 1i64 << 31, F), 1); // 0.5 smallest unit rounds away from 0
    }
}
