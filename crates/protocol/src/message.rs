//! The kinds of protocol message and their fields (N-PROTO.002, N-PROTO.004, N-PROTO.008).

use alloc::string::String;
use alloc::vec::Vec;

use sim::num::Whole;

use crate::value::{NamedValue, Row, encode_row, encode_text, encode_whole};

/// The kinds of protocol message. The kind number of a kind is its position in this list,
/// counted from 0, which is the discriminant of the variant.
/// Rule: N-PROTO.002
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Hello,
    Setup,
    Command,
    Request,
    Welcome,
    Refused,
    View,
    Event,
    MatchRemoved,
}

impl Kind {
    /// The kinds in the order of their kind numbers.
    pub const ALL: [Kind; 9] = [
        Kind::Hello,
        Kind::Setup,
        Kind::Command,
        Kind::Request,
        Kind::Welcome,
        Kind::Refused,
        Kind::View,
        Kind::Event,
        Kind::MatchRemoved,
    ];

    /// The kind number: the position in the list of kinds, counted from 0.
    /// Rule: N-PROTO.002
    pub const fn number(self) -> u8 {
        self as u8
    }

    /// The kind whose kind number is `number`, or `None` if no kind has it (part (a) of
    /// N-PROTO.005).
    /// Rule: N-PROTO.002, N-PROTO.005
    pub fn of_number(number: u8) -> Option<Kind> {
        Kind::ALL.get(usize::from(number)).copied()
    }

    /// True for the kinds that a client sends: `hello`, `setup`, `command` and `request`. A
    /// server sends the other kinds.
    /// Rule: N-PROTO.002
    pub const fn sent_by_client(self) -> bool {
        matches!(
            self,
            Kind::Hello | Kind::Setup | Kind::Command | Kind::Request
        )
    }
}

/// The reason `version` of a `refused` (N-PROTO.008, N-SERVER.003).
pub const REFUSED_VERSION: &str = "version";

/// The reason `match_exists` of a `refused` (N-PROTO.008, N-SERVER.003).
pub const REFUSED_MATCH_EXISTS: &str = "match_exists";

/// An event: its name, followed by its content, a row of named values (N-PROTO.008).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Event {
    pub name: String,
    pub content: Row,
}

impl Event {
    /// The event `name` with the content `content`.
    pub fn new(name: &str, content: Row) -> Event {
        Event {
            name: String::from(name),
            content,
        }
    }
}

/// The fields of a view (N-PROTO.008): the tick number, the rewind count, the player number, the
/// events in their order, and the view entries. The form of a view entry is stated by
/// `N2-player-views.md`; no rule of that file exists, so a view holds no view entry and its count
/// of view entries is 0 (`Q-N1-005`).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct View {
    pub tick: Whole,
    pub rewind_count: Whole,
    pub player: Whole,
    pub events: Vec<Event>,
}

/// A protocol message: one byte sequence that a client and a server exchange (N-PROTO.002), with
/// the fields of its kind (N-PROTO.004, N-PROTO.008).
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Message {
    /// The protocol version of the client.
    Hello { version: Whole },
    /// The setup values, a row of named values (N-PROTO.010), and the seats, each a whole number
    /// (N-SERVER.006).
    Setup { values: Row, seats: Vec<Whole> },
    /// The rewind count that the client holds (N-BRIDGE.004), the name of the command and its
    /// arguments.
    Command {
        rewind_count: Whole,
        name: String,
        arguments: Row,
    },
    /// The name of a direct request (F-SETUP.032) and its arguments.
    Request { name: String, arguments: Row },
    /// The connection number.
    Welcome { connection: Whole },
    /// The reason, a text that is `version` or `match_exists`.
    Refused { reason: String },
    /// The fields of a view.
    View(View),
    /// One event.
    Event(Event),
    /// No field.
    MatchRemoved,
}

impl Message {
    /// The kind of the protocol message.
    pub fn kind(&self) -> Kind {
        match self {
            Message::Hello { .. } => Kind::Hello,
            Message::Setup { .. } => Kind::Setup,
            Message::Command { .. } => Kind::Command,
            Message::Request { .. } => Kind::Request,
            Message::Welcome { .. } => Kind::Welcome,
            Message::Refused { .. } => Kind::Refused,
            Message::View(_) => Kind::View,
            Message::Event(_) => Kind::Event,
            Message::MatchRemoved => Kind::MatchRemoved,
        }
    }

    /// The bytes of the protocol message: one byte that holds its kind number, followed by the
    /// fields of its kind in their order, each encoded as N-PROTO.003 states. A protocol message
    /// has the same bytes on every transport.
    /// Rule: N-PROTO.004, N-PROTO.008
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.push(self.kind().number());
        match self {
            Message::Hello { version } => encode_whole(&mut out, *version),
            Message::Setup { values, seats } => {
                encode_row(&mut out, values);
                encode_count(&mut out, seats.len());
                for seat in seats {
                    encode_whole(&mut out, *seat);
                }
            }
            Message::Command {
                rewind_count,
                name,
                arguments,
            } => {
                encode_whole(&mut out, *rewind_count);
                encode_text(&mut out, name);
                encode_row(&mut out, arguments);
            }
            Message::Request { name, arguments } => {
                encode_text(&mut out, name);
                encode_row(&mut out, arguments);
            }
            Message::Welcome { connection } => encode_whole(&mut out, *connection),
            Message::Refused { reason } => encode_text(&mut out, reason),
            Message::View(view) => encode_view(&mut out, view),
            Message::Event(event) => encode_event(&mut out, event),
            Message::MatchRemoved => {}
        }
        out
    }
}

/// Appends a count as a whole number.
fn encode_count(out: &mut Vec<u8>, count: usize) {
    let count = i128::try_from(count).unwrap_or(i128::MAX);
    encode_whole(out, Whole::limited(count));
}

/// Appends the fields of a view: the tick number, the rewind count and the player number; the
/// count of events followed by the events; the count of view entries, 0, and no view entry
/// (`Q-N1-005`).
/// Rule: N-PROTO.008
fn encode_view(out: &mut Vec<u8>, view: &View) {
    encode_whole(out, view.tick);
    encode_whole(out, view.rewind_count);
    encode_whole(out, view.player);
    encode_count(out, view.events.len());
    for event in &view.events {
        encode_event(out, event);
    }
    // A program that holds no rule of `N2-player-views.md` sends the count 0 and no view entry.
    encode_whole(out, Whole::ZERO);
}

/// Appends an event: its name, a text, followed by its content, a row of named values.
/// Rule: N-PROTO.008
fn encode_event(out: &mut Vec<u8>, event: &Event) {
    encode_text(out, &event.name);
    encode_row(out, &event.content);
}

/// The value of the named value `name` of `row`, if exactly one named value has that name.
pub fn single<'a>(row: &'a [NamedValue], name: &str) -> Option<&'a crate::value::Value> {
    let mut found = row.iter().filter(|named| named.name == name);
    let first = found.next()?;
    match found.next() {
        Some(_) => None,
        None => Some(&first.value),
    }
}
