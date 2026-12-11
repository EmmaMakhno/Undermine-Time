//! The five entries of the parameter file that the protocol reads (`N1-protocol-server-bridge.md`,
//! section 6). Each constant reads the base value of its entry (F-PARAM.001, F-PARAM.004), so a
//! test parameter file (A-CI.006, part (a)) reaches these constants too. A rule of this file needs
//! each of them as a whole number (F-FIX.021): a base value with a decimal point stops the build.
//!
//! The entries are cited with `param!` without the form `whole`, because `VALUE_CHECKS` of
//! `crates/sim/src/params/checks.rs` holds no check `WholeNumber` for the four entries of the
//! protocol, and this task does not write `crates/sim` (see the line `PP1-13` of the defects table
//! of `STATUS.md`). The conversion below makes the same check of F-FIX.021 for the base value.

use sim::num::Whole;
use sim::num::parameters::NUMBER_BIT_COUNT;
use sim::params::Parameter;

/// The whole number of the base value of `parameter`. The build stops if the base value is not a
/// whole number.
/// Rule: F-FIX.021
const fn whole_of(parameter: Parameter) -> Whole {
    match parameter.base_number().whole() {
        Some(whole) => whole,
        None => panic!(
            "F-FIX.021: a parameter of the protocol is needed as a whole number and holds a \
             decimal point"
        ),
    }
}

/// The count of bytes of an encoded whole number: `sim.number.bit_count` bits in bytes of eight
/// bits each. The build fails and produces no program if `sim.number.bit_count` is not a whole
/// multiple of eight.
/// Rule: N-PROTO.003
const fn whole_byte_count(bit_count: u32) -> usize {
    if !bit_count.is_multiple_of(u8::BITS) {
        panic!("N-PROTO.003: sim.number.bit_count is not a whole multiple of eight");
    }
    (bit_count / u8::BITS) as usize
}

/// The count of bytes of an encoded whole number (N-PROTO.003, part (a)).
/// Rule: N-PROTO.003
pub const WHOLE_BYTE_COUNT: usize = whole_byte_count(NUMBER_BIT_COUNT);

/// `protocol.version.number`: the protocol version that a client and a server compare
/// (N-SERVER.003, N-FFI.002).
/// Rule: N-SERVER.003
pub const PROTOCOL_VERSION: Whole = whole_of(sim::param!("protocol.version.number"));

/// `protocol.message.client_byte_count_max`: the largest count of bytes of a byte sequence of a
/// client that decoding reads (part (h) of N-PROTO.005).
/// Rule: N-PROTO.005
pub const CLIENT_BYTE_COUNT_MAX: Whole =
    whole_of(sim::param!("protocol.message.client_byte_count_max"));

/// `protocol.list.depth_max`: the largest depth of a list that decoding accepts (part (i) of
/// N-PROTO.005).
/// Rule: N-PROTO.005, N-PROTO.011
pub const LIST_DEPTH_MAX: Whole = whole_of(sim::param!("protocol.list.depth_max"));

/// `message.text.character_count_max`: the largest count of characters of the text of a direct
/// request `message` (N-PROTO.007).
/// Rule: N-PROTO.007
pub const TEXT_CHARACTER_COUNT_MAX: Whole =
    whole_of(sim::param!("message.text.character_count_max"));
