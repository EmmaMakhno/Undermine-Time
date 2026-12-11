//! What the embedding program gives the server beside the library `crates/sim`, until
//! `crates/sim` holds it: the command registry (N-PROTO.006), the rules, match setup (F-SETUP.002)
//! and the handling of a direct request (F-SETUP.032); and the event function through which a
//! rule reports an event to the view (part (a) of N-SERVER.016).

use std::cell::RefCell;

use protocol::{Event, NamedValue, Value, ValueType};
use sim::num::Whole;
use sim::snapshot::SnapshotParameters;
use sim::state::{World, WorldInTick};
use sim::tick::{Schedule, TickLoop};

/// The content of a command that the server stores: the name and the values of the arguments
/// (N-SERVER.009). It is the content of the commands of the tick loop of the server.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CommandContent {
    pub name: String,
    pub arguments: Vec<NamedValue>,
}

impl CommandContent {
    /// The value of the argument `name`, if exactly one argument has that name.
    pub fn argument(&self, name: &str) -> Option<&Value> {
        protocol::single(&self.arguments, name)
    }

    /// The whole number of the argument `name`, if it is a `whole` value.
    pub fn whole(&self, name: &str) -> Option<Whole> {
        match self.argument(name) {
            Some(Value::Whole(whole)) => Some(*whole),
            _ => None,
        }
    }
}

/// The value type of an argument of a command; for a `list` argument also the value type of its
/// entries (N-PROTO.006, N-PROTO.011).
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Form {
    Whole,
    Fixed,
    Truth,
    Text,
    /// A list whose entries all have the form that it holds.
    List(Box<Form>),
}

impl Form {
    /// True if `value` has this form: the same value type, and for a list every entry of the
    /// form of the entries.
    /// Rule: N-SERVER.009
    pub fn holds(&self, value: &Value) -> bool {
        match (self, value) {
            (Form::List(entries), Value::List(values)) => {
                values.iter().all(|value| entries.holds(value))
            }
            (Form::List(_), _) => false,
            (form, value) => form.value_type() == value.value_type(),
        }
    }

    /// The value type of the form.
    pub fn value_type(&self) -> ValueType {
        match self {
            Form::Whole => ValueType::Whole,
            Form::Fixed => ValueType::Fixed,
            Form::Truth => ValueType::Truth,
            Form::Text => ValueType::Text,
            Form::List(_) => ValueType::List,
        }
    }
}

/// One entry of the command registry: the name of a command and its arguments in their order,
/// each with its name and its form (N-PROTO.006).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CommandEntry {
    pub name: String,
    pub arguments: Vec<(String, Form)>,
}

impl CommandEntry {
    /// The entry `name` with the arguments `arguments`.
    pub fn new(name: &str, arguments: &[(&str, Form)]) -> CommandEntry {
        CommandEntry {
            name: name.to_owned(),
            arguments: arguments
                .iter()
                .map(|(name, form)| ((*name).to_owned(), form.clone()))
                .collect(),
        }
    }

    /// True if `arguments` agree with the arguments of the entry: in their count, in the name of
    /// the argument at each position and in the value type at each position, which for a `list`
    /// argument includes the value type of every entry of the list (part (c) of N-SERVER.009).
    /// Rule: N-SERVER.009
    pub fn agrees(&self, arguments: &[NamedValue]) -> bool {
        self.arguments.len() == arguments.len()
            && self
                .arguments
                .iter()
                .zip(arguments)
                .all(|((name, form), named)| *name == named.name && form.holds(&named.value))
    }
}

/// The start of a match that match setup has made (F-SETUP.002): the world state, the tick loop,
/// the parameters of the snapshots, and the player numbers of the human players in ascending order
/// (F-SETUP.007).
pub struct MatchStart {
    pub world: World,
    pub tick_loop: TickLoop<CommandContent>,
    pub snapshot_parameters: SnapshotParameters,
    pub human_players: Vec<Whole>,
}

/// What the embedding program gives the server. `crates/sim` holds no command registry and no
/// match setup yet; until it does, the embedding program supplies both (see the result section of
/// `docs/tasks/PP1-13.md`).
pub trait Program {
    /// The command registry (N-PROTO.006).
    fn commands(&self) -> &[CommandEntry];

    /// The rules that a tick evaluates.
    fn schedule(&self) -> &Schedule<WorldInTick, CommandContent>;

    /// Match setup (F-SETUP.002) for the setup `setup`: the start of the match, or `None` if
    /// match setup rejects the setup (F-SETUP.003).
    fn match_setup(&self, setup: &[NamedValue]) -> Option<MatchStart>;

    /// Handles the direct request `name` of the player `player` (F-SETUP.032) and returns the
    /// events that it reports outside a step, each with the player to whose view it is reported
    /// (part (b) of N-SERVER.016). The direct requests of F-SETUP.033, F-SETUP.034 and F-SETUP.048
    /// are not built; a program that holds none handles nothing.
    fn direct_request(
        &mut self,
        _player: Whole,
        _name: &str,
        _arguments: &[NamedValue],
    ) -> Vec<(Whole, Event)> {
        Vec::new()
    }
}

thread_local! {
    /// The events that rules have reported to the view since the server last took them, each with
    /// the player that the report names, or `None` for an event reported with no player named.
    static REPORTED: RefCell<Vec<(Option<Whole>, Event)>> = const { RefCell::new(Vec::new()) };
}

/// The event function of the server (part (a) of N-SERVER.016): a rule of the embedding program
/// reports the event `event` to the view of the player `player`, or, with `None`, to the view with
/// no player named. The server takes the reported events after each tick and each replayed tick,
/// in the order of the reports. The rules run on the thread of the server, so the reports of one
/// server are kept apart from those of another.
/// Rule: N-SERVER.016
pub fn report_to_view(player: Option<Whole>, event: Event) {
    REPORTED.with(|reported| reported.borrow_mut().push((player, event)));
}

/// Takes the events reported to the view since the last call, in the order of the reports.
pub(crate) fn take_reported() -> Vec<(Option<Whole>, Event)> {
    REPORTED.with(|reported| std::mem::take(&mut *reported.borrow_mut()))
}
