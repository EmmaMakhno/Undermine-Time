//! Reference values of the exponential and the natural logarithm, computed outside the
//! simulation with whole numbers that count two to the power -256, by the series of the
//! functions `reference_ln2`, `exact_exp` and `exact_ln` of `spec/calc/F1.py` (cases 22 and 27
//! of `F1-numbers-time-jobs.md`). The whole numbers have any count of bits ([`Big`]).

use std::cmp::Ordering;

/// The bits after the point of the reference values.
pub const REFERENCE_BITS: u64 = 256;

const LIMB_BITS: u64 = u64::BITS as u64;

/// A whole number that is not below 0, of any count of bits: limbs of 64 bits, the lowest
/// first, without a highest limb of 0.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Big {
    limbs: Vec<u64>,
}

impl Big {
    pub fn zero() -> Big {
        Big { limbs: Vec::new() }
    }

    pub fn from_u128(value: u128) -> Big {
        Big {
            limbs: vec![value as u64, (value >> LIMB_BITS) as u64],
        }
        .normalized()
    }

    /// Two to the power `exponent`.
    pub fn power_of_two(exponent: u64) -> Big {
        Big::from_u128(1).shl(exponent)
    }

    fn normalized(mut self) -> Big {
        while self.limbs.last() == Some(&0) {
            self.limbs.pop();
        }
        self
    }

    pub fn is_zero(&self) -> bool {
        self.limbs.is_empty()
    }

    pub fn shl(&self, shift: u64) -> Big {
        if self.is_zero() {
            return Big::zero();
        }
        let whole_limbs = (shift / LIMB_BITS) as usize;
        let bits = shift % LIMB_BITS;
        let mut limbs = vec![0u64; whole_limbs];
        let mut carry = 0u64;
        for &limb in &self.limbs {
            if bits == 0 {
                limbs.push(limb);
            } else {
                limbs.push((limb << bits) | carry);
                carry = limb >> (LIMB_BITS - bits);
            }
        }
        limbs.push(carry);
        Big { limbs }.normalized()
    }

    /// The quotient by two to the power `shift`, rounded down.
    pub fn shr(&self, shift: u64) -> Big {
        let whole_limbs = (shift / LIMB_BITS) as usize;
        if whole_limbs >= self.limbs.len() {
            return Big::zero();
        }
        let bits = shift % LIMB_BITS;
        let rest = &self.limbs[whole_limbs..];
        let mut limbs = Vec::with_capacity(rest.len());
        for index in 0..rest.len() {
            let low = rest[index] >> bits;
            let high = if bits == 0 || index + 1 == rest.len() {
                0
            } else {
                rest[index + 1] << (LIMB_BITS - bits)
            };
            limbs.push(low | high);
        }
        Big { limbs }.normalized()
    }

    pub fn add(&self, other: &Big) -> Big {
        let length = self.limbs.len().max(other.limbs.len());
        let mut limbs = Vec::with_capacity(length + 1);
        let mut carry = 0u128;
        for index in 0..length {
            let sum = *self.limbs.get(index).unwrap_or(&0) as u128
                + *other.limbs.get(index).unwrap_or(&0) as u128
                + carry;
            limbs.push(sum as u64);
            carry = sum >> LIMB_BITS;
        }
        limbs.push(carry as u64);
        Big { limbs }.normalized()
    }

    /// The difference; `other` is not above `self`.
    pub fn sub(&self, other: &Big) -> Big {
        assert!(*self >= *other, "a difference below 0");
        let mut limbs = Vec::with_capacity(self.limbs.len());
        let mut borrow = 0i128;
        for index in 0..self.limbs.len() {
            let mut difference =
                self.limbs[index] as i128 - *other.limbs.get(index).unwrap_or(&0) as i128 - borrow;
            if difference < 0 {
                difference += 1i128 << LIMB_BITS;
                borrow = 1;
            } else {
                borrow = 0;
            }
            limbs.push(difference as u64);
        }
        Big { limbs }.normalized()
    }

    pub fn mul(&self, other: &Big) -> Big {
        if self.is_zero() || other.is_zero() {
            return Big::zero();
        }
        let mut limbs = vec![0u64; self.limbs.len() + other.limbs.len()];
        for (i, &a) in self.limbs.iter().enumerate() {
            let mut carry = 0u128;
            for (j, &b) in other.limbs.iter().enumerate() {
                let sum = limbs[i + j] as u128 + a as u128 * b as u128 + carry;
                limbs[i + j] = sum as u64;
                carry = sum >> LIMB_BITS;
            }
            limbs[i + other.limbs.len()] = carry as u64;
        }
        Big { limbs }.normalized()
    }

    /// The quotient by a divisor of at most 64 bits, rounded down, and the remainder.
    pub fn div_rem_small(&self, divisor: u64) -> (Big, u64) {
        assert!(divisor != 0);
        let mut limbs = vec![0u64; self.limbs.len()];
        let mut remainder = 0u128;
        for index in (0..self.limbs.len()).rev() {
            let current = (remainder << LIMB_BITS) | self.limbs[index] as u128;
            limbs[index] = (current / divisor as u128) as u64;
            remainder = current % divisor as u128;
        }
        (Big { limbs }.normalized(), remainder as u64)
    }

    pub fn div_small(&self, divisor: u64) -> Big {
        self.div_rem_small(divisor).0
    }

    fn bit_count(&self) -> u64 {
        match self.limbs.last() {
            None => 0,
            Some(&high) => {
                (self.limbs.len() as u64 - 1) * LIMB_BITS
                    + (LIMB_BITS - high.leading_zeros() as u64)
            }
        }
    }

    fn bit(&self, index: u64) -> bool {
        let limb = (index / LIMB_BITS) as usize;
        limb < self.limbs.len() && (self.limbs[limb] >> (index % LIMB_BITS)) & 1 == 1
    }

    /// The quotient rounded down and the remainder, by long division one bit at a time.
    pub fn div_rem(&self, divisor: &Big) -> (Big, Big) {
        assert!(!divisor.is_zero());
        let mut quotient = Big::zero();
        let mut remainder = Big::zero();
        let one = Big::from_u128(1);
        for index in (0..self.bit_count()).rev() {
            remainder = remainder.shl(1);
            if self.bit(index) {
                remainder = remainder.add(&one);
            }
            if remainder >= *divisor {
                remainder = remainder.sub(divisor);
                quotient = quotient.add(&Big::power_of_two(index));
            }
        }
        (quotient, remainder)
    }

    /// The value, which has at most 128 bits.
    pub fn to_u128(&self) -> u128 {
        assert!(self.limbs.len() <= 2, "a number above 128 bits");
        self.limbs
            .iter()
            .rev()
            .fold(0u128, |value, &limb| (value << LIMB_BITS) | limb as u128)
    }
}

impl Ord for Big {
    fn cmp(&self, other: &Big) -> Ordering {
        self.limbs
            .len()
            .cmp(&other.limbs.len())
            .then_with(|| self.limbs.iter().rev().cmp(other.limbs.iter().rev()))
    }
}

impl PartialOrd for Big {
    fn partial_cmp(&self, other: &Big) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// A whole number with a sign.
#[derive(Clone, Debug)]
pub struct Signed {
    pub negative: bool,
    pub magnitude: Big,
}

impl Signed {
    pub fn of_big(negative: bool, magnitude: Big) -> Signed {
        Signed {
            negative,
            magnitude,
        }
    }

    pub fn add(&self, other: &Signed) -> Signed {
        if self.negative == other.negative {
            return Signed::of_big(self.negative, self.magnitude.add(&other.magnitude));
        }
        if self.magnitude >= other.magnitude {
            Signed::of_big(self.negative, self.magnitude.sub(&other.magnitude))
        } else {
            Signed::of_big(other.negative, other.magnitude.sub(&self.magnitude))
        }
    }

    pub fn sub(&self, other: &Signed) -> Signed {
        self.add(&Signed::of_big(!other.negative, other.magnitude.clone()))
    }
}

/// ln 2 in counts of two to the power -256: two times the area hyperbolic tangent of 1/3
/// (`reference_ln2` of `spec/calc/F1.py`). The error is below two to the power -240.
pub fn reference_ln2() -> Big {
    let mut total = Big::zero();
    let mut power = Big::power_of_two(REFERENCE_BITS).div_small(3);
    let mut j = 0u64;
    while !power.is_zero() {
        total = total.add(&power.div_small(2 * j + 1));
        power = power.div_small(9);
        j += 1;
    }
    total.add(&total)
}

/// The exponential of the fixed-point number with the raw value `raw` and `fraction_bits`
/// fraction bits, as (sum, k): the value is the sum times two to the power (k minus 256). None if
/// the value is below two to the power (-4 times `number_bits` + 1), which `exact_exp` of
/// `spec/calc/F1.py` takes as 0. The relative error is below two to the power -200.
pub fn exact_exp(raw: i64, fraction_bits: u64, number_bits: i64, ln2: &Big) -> Option<(Big, i64)> {
    let scaled = Big::from_u128(raw.unsigned_abs() as u128).shl(REFERENCE_BITS - fraction_bits);
    let (quotient, remainder) = scaled.div_rem(ln2);
    let quotient = quotient.to_u128() as i64;
    let (k, r) = if raw >= 0 {
        (quotient, remainder)
    } else if remainder.is_zero() {
        (-quotient, remainder)
    } else {
        (-quotient - 1, ln2.sub(&remainder))
    };
    if k <= -4 * number_bits {
        return None;
    }
    let one = Big::power_of_two(REFERENCE_BITS);
    let mut total = one.clone();
    let mut term = one;
    let mut i = 0u64;
    while !term.is_zero() {
        i += 1;
        term = term.mul(&r).shr(REFERENCE_BITS).div_small(i);
        total = total.add(&term);
    }
    Some((total, k))
}

/// The natural logarithm of the fixed-point number with the raw value `raw`, which is above 0,
/// in counts of two to the power -256 (`exact_ln` of `spec/calc/F1.py`). The error is below two
/// to the power -200.
pub fn exact_ln(raw: i64, fraction_bits: u64, ln2: &Big) -> Signed {
    assert!(raw > 0);
    let raw = raw as u64;
    // value = raw / 2^fraction_bits = 2^n times v, with v from 1 to below 2.
    let top = (u64::BITS - 1 - raw.leading_zeros()) as u64;
    let n = top as i64 - fraction_bits as i64;
    let power = 1u64 << top;
    // s = (v - 1) / (v + 1) in counts, rounded down; raw + 2^top is below 2^64.
    let s = Big::from_u128((raw - power) as u128)
        .shl(REFERENCE_BITS)
        .div_small(raw + power);
    let square = s.mul(&s).shr(REFERENCE_BITS);
    let mut total = Big::zero();
    let mut current = s;
    let mut j = 0u64;
    while !current.is_zero() {
        total = total.add(&current.div_small(2 * j + 1));
        current = current.mul(&square).shr(REFERENCE_BITS);
        j += 1;
    }
    let logarithms_of_two =
        Signed::of_big(n < 0, ln2.mul(&Big::from_u128(n.unsigned_abs() as u128)));
    logarithms_of_two.add(&Signed::of_big(false, total.add(&total)))
}
