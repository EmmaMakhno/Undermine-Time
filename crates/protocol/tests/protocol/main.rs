//! The tests of the protocol (`spec/N1-protocol-server-bridge.md`, system `N-PROTO`): the cases
//! 2 to 7 and the part of case 9 that the protocol states. Each test reads its expected numbers
//! from section 9 of the rule file at run time.

mod decoding;
mod messages;
mod support;
mod text;
mod values;
