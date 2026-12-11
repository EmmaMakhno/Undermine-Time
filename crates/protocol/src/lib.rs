//! The protocol messages that pass between server and client, and their encoding (GDD §19.3,
//! `N1-protocol-server-bridge.md`, system `N-PROTO`).
//!
//! A value is one of the five value types of N-PROTO.003 ([`Value`], [`ValueType`]); a row of
//! named values ([`Row`]) carries a setup, the arguments of a command or of a direct request and
//! the content of an event. A protocol message ([`Message`]) is one byte sequence of one of the
//! nine kinds of N-PROTO.002 ([`Kind`]): [`Message::encode`] gives its bytes (N-PROTO.004,
//! N-PROTO.008), and [`decode`] gives the protocol message of a byte sequence or the reason why
//! it is none (N-PROTO.005). [`has_message_text_form`] is the form of the text of a direct request
//! `message` (N-PROTO.007), and [`setup_value_types_agree`] the check of the value types of a
//! setup (N-PROTO.010).
//!
//! The library is written without the standard library of Rust and depends on `crates/sim` alone
//! (A-CI.021, A-CI.032, N-PROTO.001). It reads its parameters from the base values of the
//! parameter file of the build (F-PARAM.004); no number is typed into the source text.
//!
//! Task PP1-13.

#![no_std]

extern crate alloc;

mod decode;
mod message;
mod parameters;
mod setup;
mod text;
mod value;

pub use decode::{DecodeFailure, Sender, decode, decode_row};
pub use message::{Event, Kind, Message, REFUSED_MATCH_EXISTS, REFUSED_VERSION, View, single};
pub use parameters::{
    CLIENT_BYTE_COUNT_MAX, LIST_DEPTH_MAX, PROTOCOL_VERSION, TEXT_CHARACTER_COUNT_MAX,
    WHOLE_BYTE_COUNT,
};
pub use setup::setup_value_types_agree;
pub use text::{character_count, has_message_text_form};
pub use value::{
    NamedValue, Row, Value, ValueType, encode_row, encode_tagged, encode_text, encode_whole,
};
