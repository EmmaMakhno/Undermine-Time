//! The random generator of the match (F-TICK.024): one state value, `random.state`, from which
//! every rule draws (F-TICK.026), a draw below a whole number (F-TICK.025) and a draw of a
//! fraction (F-TICK.036).
//!
//! The generator is SplitMix64 with the numbers of `spec/params.toml`. Its arithmetic is exact
//! on numbers from 0 to M minus 1, where M is two to the power `sim.number.bit_count`; these
//! numbers are not whole numbers of F-FIX.001 and are never limited.

use crate::num::parameters::{FRACTION_BIT_COUNT, NUMBER_BIT_COUNT};
use crate::num::{Fixed, Whole};

use super::parameters::{MODULUS, RandomParameters};

// A draw of a fraction keeps the upper `sim.fixed.fraction_bit_count` bits of the drawn number,
// so a fixed-point number has fewer fraction bits than a drawn number has bits.
const _: () = assert!(
    FRACTION_BIT_COUNT < NUMBER_BIT_COUNT,
    "sim.fixed.fraction_bit_count must be below sim.number.bit_count for F-TICK.036"
);

/// The state value `random.state`: a number from 0 to M minus 1. It belongs to the reversible
/// state, so that a rewind restores it (`F1-numbers-time-jobs.md`, section 4).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RandomState {
    value: u64,
}

/// `z` divided by two to the power `shift`, rounded down. A shift is not below 0 (`Q-F1-006`);
/// a shift of 128 bits or more gives 0.
const fn shifted_down(z: u128, shift: Whole) -> u128 {
    let bits = shift.get();
    if bits >= u128::BITS as i64 {
        0
    } else if bits <= 0 {
        z
    } else {
        z >> bits
    }
}

impl RandomState {
    /// The state with the value `value`, if it is a number from 0 to M minus 1. Match setup sets
    /// the state to the seed of the match (F-SETUP.012), and a rewind restores a saved value.
    pub const fn of_value(value: u64) -> Option<RandomState> {
        if (value as u128) < MODULUS {
            Some(RandomState { value })
        } else {
            None
        }
    }

    /// The state that match setup sets from the seed of the match, a whole number that is not
    /// below 0 (F-SETUP.012); `None` for a seed below 0.
    /// Rule: F-SETUP.012
    pub const fn of_seed(seed: Whole) -> Option<RandomState> {
        if seed.get() < 0 {
            None
        } else {
            RandomState::of_value(seed.get() as u64)
        }
    }

    /// The value of the state.
    pub const fn value(self) -> u64 {
        self.value
    }

    /// One draw: changes the state and gives the drawn number, a number from 0 to M minus 1. No
    /// rule uses the drawn number directly: a rule draws through [`RandomState::draw_below`] or
    /// [`RandomState::draw_fraction`], and a rule of a tick receives only these two through its
    /// pass (`super::Pass`).
    /// Rule: F-TICK.024
    pub const fn draw(&mut self, parameters: &RandomParameters) -> u64 {
        // (a) The state becomes the remainder of (state plus offset) divided by M.
        let state = (self.value as u128 + parameters.state_offset() as u128) % MODULUS;
        self.value = state as u64;
        // (b) z starts as the new state.
        let mut z = state;
        // (c) and (d): each factor is below M, so the exact product fits 128 bits.
        z = ((z ^ shifted_down(z, parameters.first_shift()))
            * parameters.first_multiplier() as u128)
            % MODULUS;
        z = ((z ^ shifted_down(z, parameters.second_shift()))
            * parameters.second_multiplier() as u128)
            % MODULUS;
        // (e) Both operands of the exclusive or are below M, so the drawn number is too.
        (z ^ shifted_down(z, parameters.third_shift())) as u64
    }

    /// A draw below the whole number `n`: one draw, and the exact product of the drawn number
    /// and `n`, divided by M and rounded down. For `n` below 1 the draw is made and the result is
    /// 0.
    /// Rule: F-TICK.025
    pub const fn draw_below(&mut self, n: Whole, parameters: &RandomParameters) -> Whole {
        let drawn = self.draw(parameters);
        if n.get() < Whole::ONE.get() {
            return Whole::ZERO;
        }
        // The drawn number is below two to the power 64 and n below two to the power 63, so the
        // product fits 128 bits, and the quotient is below n.
        Whole::limited(((drawn as u128 * n.get() as u128) / MODULUS) as i128)
    }

    /// A draw of a fraction: one draw, and the fixed-point number whose raw value is the drawn
    /// number divided by two to the power (`sim.number.bit_count` minus
    /// `sim.fixed.fraction_bit_count`), rounded down. The result is not below 0 and is below 1.
    /// Rule: F-TICK.036
    pub const fn draw_fraction(&mut self, parameters: &RandomParameters) -> Fixed {
        let drawn = self.draw(parameters);
        Fixed::from_raw((drawn >> (NUMBER_BIT_COUNT - FRACTION_BIT_COUNT)) as i64)
    }
}
