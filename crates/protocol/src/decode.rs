//! Decoding a byte sequence into a protocol message (N-PROTO.005).

use alloc::string::String;
use alloc::vec::Vec;

use sim::num::{Fixed, Whole};

use crate::message::{Event, Kind, Message, View};
use crate::parameters::{CLIENT_BYTE_COUNT_MAX, LIST_DEPTH_MAX, WHOLE_BYTE_COUNT};
use crate::value::{NamedValue, Row, Value, ValueType};

/// Who sent a byte sequence. Part (h) of N-PROTO.005 holds only for a byte sequence of a client.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sender {
    Client,
    Server,
}

/// Why decoding a byte sequence fails: one variant for each part of N-PROTO.005, and one for a
/// view that holds a view entry, whose form no rule states yet (`Q-N1-005`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DecodeFailure {
    /// (a) The byte sequence is empty, or its first byte holds no kind number.
    NoKind,
    /// (b) The byte sequence ends before the last field of the kind ends, or bytes follow it.
    Length,
    /// (c) The bits of a whole number are those of the number 1 below the smallest whole number.
    BelowSmallestWhole,
    /// (d) A count is below 0 or above the count of bytes that follow it.
    Count,
    /// (e) The byte of a value that is true or false holds a number above 1.
    Truth,
    /// (f) The bytes of a text are not in the Unicode transformation format with units of eight
    /// bits.
    Text,
    /// (g) The first byte of a tagged value holds no type number.
    NoValueType,
    /// (h) A client sent more than `protocol.message.client_byte_count_max` bytes.
    TooLong,
    /// (i) A list has a depth above `protocol.list.depth_max`.
    Depth,
    /// A view holds a count of view entries other than 0: no rule of `N2-player-views.md`
    /// exists, so a view entry has no form that decoding could read (`Q-N1-005`).
    ViewEntry,
}

/// The reader of one byte sequence: the bytes and the position of the next byte.
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    /// The count of bytes that follow the position.
    fn remaining(&self) -> usize {
        self.bytes.len().saturating_sub(self.at)
    }

    /// The next `count` bytes; part (b) if the byte sequence ends before them.
    /// Rule: N-PROTO.005
    fn take(&mut self, count: usize) -> Result<&'a [u8], DecodeFailure> {
        if count > self.remaining() {
            return Err(DecodeFailure::Length);
        }
        let taken = &self.bytes[self.at..self.at + count];
        self.at += count;
        Ok(taken)
    }

    /// The next byte.
    fn byte(&mut self) -> Result<u8, DecodeFailure> {
        Ok(self.take(1)?[0])
    }

    /// A whole number: `sim.number.bit_count` bits in two's complement, the lowest bits first.
    /// Part (c): the bits of the number 1 below the smallest whole number are no whole number.
    /// Rule: N-PROTO.003, N-PROTO.005
    fn whole(&mut self) -> Result<Whole, DecodeFailure> {
        let bytes = self.take(WHOLE_BYTE_COUNT)?;
        let negative = bytes.last().is_some_and(|last| last.leading_zeros() == 0);
        let mut value: i128 = if negative { -1 } else { 0 };
        for byte in bytes.iter().rev() {
            value = (value << u8::BITS) | i128::from(*byte);
        }
        if value < i128::from(Whole::SMALLEST.get()) {
            return Err(DecodeFailure::BelowSmallestWhole);
        }
        Ok(Whole::limited(value))
    }

    /// A count: a whole number that is not below 0 and not above the count of bytes that follow
    /// it (part (d)).
    /// Rule: N-PROTO.005
    fn count(&mut self) -> Result<usize, DecodeFailure> {
        let count = self.whole()?.get();
        let count = usize::try_from(count).map_err(|_| DecodeFailure::Count)?;
        if count > self.remaining() {
            return Err(DecodeFailure::Count);
        }
        Ok(count)
    }

    /// A text: the count of its bytes followed by its bytes, which are in the Unicode
    /// transformation format with units of eight bits (part (f)). The decoder of the core
    /// language rejects bytes that write a code point with more bytes than needed, the halves of
    /// a pair of units of sixteen bits, and numbers above the largest code point.
    /// Rule: N-PROTO.003, N-PROTO.005
    fn text(&mut self) -> Result<String, DecodeFailure> {
        let count = self.count()?;
        let bytes = self.take(count)?;
        core::str::from_utf8(bytes)
            .map(String::from)
            .map_err(|_| DecodeFailure::Text)
    }

    /// A value that is true or false: one byte that holds 1 or 0 (part (e)).
    /// Rule: N-PROTO.003, N-PROTO.005
    fn truth(&mut self) -> Result<bool, DecodeFailure> {
        let byte = self.byte()?;
        if byte == u8::from(true) {
            Ok(true)
        } else if byte == u8::from(false) {
            Ok(false)
        } else {
            Err(DecodeFailure::Truth)
        }
    }

    /// A tagged value. A list among its values has the depth `depth` (part (e) of N-PROTO.003);
    /// part (i) fails a list whose depth is above `protocol.list.depth_max`.
    /// Rule: N-PROTO.003, N-PROTO.005
    fn tagged(&mut self, depth: i128) -> Result<Value, DecodeFailure> {
        let value_type = ValueType::of_number(self.byte()?).ok_or(DecodeFailure::NoValueType)?;
        Ok(match value_type {
            ValueType::Whole => Value::Whole(self.whole()?),
            ValueType::Fixed => Value::Fixed(Fixed::from_raw(self.whole()?.get())),
            ValueType::Truth => Value::Truth(self.truth()?),
            ValueType::Text => Value::Text(self.text()?),
            ValueType::List => {
                if depth > i128::from(LIST_DEPTH_MAX.get()) {
                    return Err(DecodeFailure::Depth);
                }
                let count = self.count()?;
                let mut entries = Vec::new();
                for _ in 0..count {
                    entries.push(self.tagged(depth + 1)?);
                }
                Value::List(entries)
            }
        })
    }

    /// A row of named values: the count, followed by the named values, each a name and a tagged
    /// value. A list of a named value is no entry of a list and has the depth 1.
    /// Rule: N-PROTO.003, N-PROTO.005
    fn row(&mut self) -> Result<Row, DecodeFailure> {
        let count = self.count()?;
        let mut row = Vec::new();
        for _ in 0..count {
            let name = self.text()?;
            let value = self.tagged(1)?;
            row.push(NamedValue { name, value });
        }
        Ok(row)
    }

    /// An event: its name, followed by its content.
    /// Rule: N-PROTO.008
    fn event(&mut self) -> Result<Event, DecodeFailure> {
        let name = self.text()?;
        let content = self.row()?;
        Ok(Event { name, content })
    }

    /// The fields of a view. A count of view entries other than 0 fails (`Q-N1-005`).
    /// Rule: N-PROTO.008
    fn view(&mut self) -> Result<View, DecodeFailure> {
        let tick = self.whole()?;
        let rewind_count = self.whole()?;
        let player = self.whole()?;
        let count = self.count()?;
        let mut events = Vec::new();
        for _ in 0..count {
            events.push(self.event()?);
        }
        if self.count()? != 0 {
            return Err(DecodeFailure::ViewEntry);
        }
        Ok(View {
            tick,
            rewind_count,
            player,
            events,
        })
    }

    /// The fields of the kind `kind`.
    /// Rule: N-PROTO.004, N-PROTO.008
    fn fields(&mut self, kind: Kind) -> Result<Message, DecodeFailure> {
        Ok(match kind {
            Kind::Hello => Message::Hello {
                version: self.whole()?,
            },
            Kind::Setup => {
                let values = self.row()?;
                let count = self.count()?;
                let mut seats = Vec::new();
                for _ in 0..count {
                    seats.push(self.whole()?);
                }
                Message::Setup { values, seats }
            }
            Kind::Command => Message::Command {
                rewind_count: self.whole()?,
                name: self.text()?,
                arguments: self.row()?,
            },
            Kind::Request => Message::Request {
                name: self.text()?,
                arguments: self.row()?,
            },
            Kind::Welcome => Message::Welcome {
                connection: self.whole()?,
            },
            Kind::Refused => Message::Refused {
                reason: self.text()?,
            },
            Kind::View => Message::View(self.view()?),
            Kind::Event => Message::Event(self.event()?),
            Kind::MatchRemoved => Message::MatchRemoved,
        })
    }

    /// Part (b): no byte follows the last field.
    /// Rule: N-PROTO.005
    fn end(&self) -> Result<(), DecodeFailure> {
        if self.remaining() == 0 {
            Ok(())
        } else {
            Err(DecodeFailure::Length)
        }
    }
}

/// Part (h): a byte sequence of a client with more than `protocol.message.client_byte_count_max`
/// bytes is not read further. With a value below 1, every byte sequence of a client fails.
/// Rule: N-PROTO.005
fn too_long(bytes: &[u8], sender: Sender) -> bool {
    let count = i128::try_from(bytes.len()).unwrap_or(i128::MAX);
    sender == Sender::Client
        && (count > i128::from(CLIENT_BYTE_COUNT_MAX.get()) || CLIENT_BYTE_COUNT_MAX < Whole::ONE)
}

/// Decodes the byte sequence `bytes`, which `sender` sent: the protocol message, or the part of
/// N-PROTO.005 by which decoding fails. Decoding the bytes that encoding gave returns that
/// protocol message, unless part (h) or part (i) holds for them.
/// Rule: N-PROTO.005
pub fn decode(bytes: &[u8], sender: Sender) -> Result<Message, DecodeFailure> {
    if too_long(bytes, sender) {
        return Err(DecodeFailure::TooLong);
    }
    let mut reader = Reader { bytes, at: 0 };
    let first = reader.byte().map_err(|_| DecodeFailure::NoKind)?;
    let kind = Kind::of_number(first).ok_or(DecodeFailure::NoKind)?;
    let message = reader.fields(kind)?;
    reader.end()?;
    Ok(message)
}

/// Decodes the byte sequence `bytes` as one row of named values with no byte after it, with the
/// failures of the parts (b) to (i) of N-PROTO.005: the form of a setup of a match file
/// (A-CI.041) and of the byte sequence of `ut_match_create` (N-FFI.004).
/// Rule: N-PROTO.005
pub fn decode_row(bytes: &[u8], sender: Sender) -> Result<Row, DecodeFailure> {
    if too_long(bytes, sender) {
        return Err(DecodeFailure::TooLong);
    }
    let mut reader = Reader { bytes, at: 0 };
    let row = reader.row()?;
    reader.end()?;
    Ok(row)
}
