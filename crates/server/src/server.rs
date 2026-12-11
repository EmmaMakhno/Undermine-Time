//! The server: connections, the setup of a match, the receiving of commands, the computing of the
//! ticks with the acts between two ticks, the views and the removal of a match
//! (`N1-protocol-server-bridge.md`, system `N-SERVER`).

use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Mutex};

use protocol::{
    Event, Kind, Message, NamedValue, REFUSED_MATCH_EXISTS, REFUSED_VERSION, Sender, Value, View,
    WHOLE_BYTE_COUNT, decode,
};
use sim::num::Whole;
use sim::num::parameters::NUMBER_BIT_COUNT;
use sim::snapshot::{RecordedRewinds, RewindReading, Snapshots};
use sim::state::{Owner, World};
use sim::tick::{Arrival, TickLoop};

use crate::program::{CommandContent, Program, take_reported};
use crate::system::{Clock, RandomSource, nanoseconds_per_second};

/// The identity of a connection on its transport: the transport names each connection by such a
/// number from the moment it opens. It is not the connection number of N-SERVER.003, which the
/// server gives a connection when it welcomes it.
pub type ConnectionId = usize;

/// What a transport or the program that holds the server hands the server.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Incoming {
    /// A byte sequence of a connection (N-SERVER.002).
    Bytes(ConnectionId, Vec<u8>),
    /// The report that a connection has ended (N-SERVER.021).
    Ended(ConnectionId),
    /// The order of the program that holds the server to remove the match (N-SERVER.017).
    RemovalOrder,
}

/// The place where things reach the server, in the order in which they reach it. A transport and
/// the program that holds the server each keep a copy; the server takes what waits there at the
/// moments of N-SERVER.012. What waits there is no state value (N-SERVER.022).
#[derive(Clone, Default)]
pub struct Inbox(Arc<Mutex<VecDeque<Incoming>>>);

impl Inbox {
    /// An empty inbox.
    pub fn new() -> Inbox {
        Inbox::default()
    }

    /// `incoming` reaches the server.
    pub fn push(&self, incoming: Incoming) {
        if let Ok(mut queue) = self.0.lock() {
            queue.push_back(incoming);
        }
    }

    /// The byte sequence `bytes` of the connection `connection` reaches the server.
    pub fn bytes(&self, connection: ConnectionId, bytes: Vec<u8>) {
        self.push(Incoming::Bytes(connection, bytes));
    }

    /// The first thing that waits, if any.
    fn pop(&self) -> Option<Incoming> {
        self.0.lock().ok().and_then(|mut queue| queue.pop_front())
    }
}

/// What the server waits for when [`Server::run`] returns.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Waits {
    /// No match exists, and nothing waits in the inbox.
    NoMatch,
    /// A match exists, and the server waits until the reading of the clock is not below the due
    /// time (act (g) of N-SERVER.012, or before the first tick).
    DueTime(i128),
}

/// One act of the server that a test can follow (section 9, case 21).
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Act {
    /// The server sent a protocol message of the kind to the connection.
    Sent(ConnectionId, Kind),
    /// A rewind that was carried out has ended.
    RewindEnded,
    /// The server took a waiting command in act (f); `true` if it was stored.
    CommandTaken(bool),
}

/// One seat: the connection number of a connection and the human player to whom it is tied
/// (N-SERVER.006, N-SERVER.008).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Seat {
    connection_number: Whole,
    player: Whole,
}

/// A match that exists (F-SETUP.039), with what the server program keeps for it outside the
/// library `crates/sim` (N-SERVER.022).
struct Game {
    world: World,
    tick_loop: TickLoop<CommandContent>,
    snapshots: Snapshots<CommandContent>,
    /// The setup that the server handed to match setup.
    setup: Vec<NamedValue>,
    /// The seat table, in the order of the seats of the `setup` (N-SERVER.008).
    seats: Vec<Seat>,
    /// The view event list of each player that has a seat (N-SERVER.016).
    view_events: BTreeMap<i64, Vec<Event>>,
    /// The tick duration of the match in nanoseconds (N-SERVER.013).
    tick_duration: i128,
    /// The due time in nanoseconds (N-SERVER.013).
    due: i128,
}

/// The moment at which the server handles what it takes from the inbox (N-SERVER.012).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Moment {
    /// At the moment at which it reaches the server: no tick is computed.
    AtOnce,
    /// In the acts after a tick: a `command` of a welcomed connection waits for act (f), and an
    /// order of the removal waits for the end of act (f).
    AfterTick,
}

/// The match server, started with clients (N-SERVER.002). `P` is what the embedding program gives
/// it (see [`Program`]).
pub struct Server<P: Program> {
    program: P,
    clock: Box<dyn Clock>,
    random: Box<dyn RandomSource>,
    inbox: Inbox,
    /// The byte sequences that the server has sent and that the transport has not taken.
    sent: Vec<(ConnectionId, Vec<u8>)>,
    /// The welcomed connections with their connection numbers (N-SERVER.003).
    welcomed: BTreeMap<ConnectionId, Whole>,
    /// The count of connections welcomed before (N-SERVER.003).
    welcomed_before: Whole,
    game: Option<Game>,
    /// The `command` protocol messages that wait for act (f) (N-SERVER.012).
    waiting_commands: VecDeque<(ConnectionId, Message)>,
    /// An order of the removal of the match that waits (N-SERVER.017).
    removal_ordered: bool,
    /// The thread count (N-SERVER.018).
    threads: usize,
    /// The acts that a test follows, if it asked for them.
    trace: Option<Vec<Act>>,
}

impl<P: Program> Server<P> {
    /// A server started with clients, with no welcomed connection and no match. `threads` is the
    /// thread count of N-SERVER.018.
    pub fn new(
        program: P,
        clock: Box<dyn Clock>,
        random: Box<dyn RandomSource>,
        threads: usize,
    ) -> Server<P> {
        Server {
            program,
            clock,
            random,
            inbox: Inbox::new(),
            sent: Vec::new(),
            welcomed: BTreeMap::new(),
            welcomed_before: Whole::ZERO,
            game: None,
            waiting_commands: VecDeque::new(),
            removal_ordered: false,
            threads,
            trace: None,
        }
    }

    /// A copy of the inbox of the server, for a transport and for the program that holds it.
    pub fn inbox(&self) -> Inbox {
        self.inbox.clone()
    }

    /// The program that the server holds.
    pub fn program(&mut self) -> &mut P {
        &mut self.program
    }

    /// Takes the byte sequences that the server has sent, each with its connection, in the order
    /// of the sending.
    pub fn take_sent(&mut self) -> Vec<(ConnectionId, Vec<u8>)> {
        std::mem::take(&mut self.sent)
    }

    /// Starts the record of the acts that a test follows.
    pub fn follow_acts(&mut self) {
        self.trace = Some(Vec::new());
    }

    /// Takes the recorded acts.
    pub fn take_acts(&mut self) -> Vec<Act> {
        self.trace.as_mut().map(std::mem::take).unwrap_or_default()
    }

    /// The thread count (N-SERVER.018).
    pub fn threads(&self) -> usize {
        self.threads
    }

    /// True if a match exists (F-SETUP.039).
    pub fn match_exists(&self) -> bool {
        self.game.is_some()
    }

    /// The connection number of `connection`, if it is welcomed.
    pub fn connection_number(&self, connection: ConnectionId) -> Option<Whole> {
        self.welcomed.get(&connection).copied()
    }

    /// The count of welcomed connections.
    pub fn welcomed_count(&self) -> usize {
        self.welcomed.len()
    }

    /// The world state, the tick loop and the snapshots of the match, if one exists.
    pub fn world(
        &self,
    ) -> Option<(
        &World,
        &TickLoop<CommandContent>,
        &Snapshots<CommandContent>,
    )> {
        self.game
            .as_ref()
            .map(|game| (&game.world, &game.tick_loop, &game.snapshots))
    }

    /// The setup that the server handed to match setup for the match that exists.
    pub fn setup(&self) -> Option<&[NamedValue]> {
        self.game.as_ref().map(|game| game.setup.as_slice())
    }

    /// The due time, if a match exists.
    pub fn due_time(&self) -> Option<i128> {
        self.game.as_ref().map(|game| game.due)
    }

    /// The count of events in the view event list of the player `player` (N-SERVER.016), if a
    /// match exists and the player has a seat.
    pub fn held_events(&self, player: Whole) -> Option<usize> {
        let game = self.game.as_ref()?;
        game.view_events.get(&player.get()).map(Vec::len)
    }

    /// The tick duration of the match, if one exists.
    pub fn tick_duration(&self) -> Option<i128> {
        self.game.as_ref().map(|game| game.tick_duration)
    }

    /// Goes on until the server waits: handles what reaches it at once, and computes every tick
    /// whose due time the clock has reached, each with the acts after it (N-SERVER.012,
    /// N-SERVER.013).
    /// Rule: N-SERVER.012, N-SERVER.013
    pub fn run(&mut self) -> Waits {
        loop {
            self.handle_inbox(Moment::AtOnce);
            let Some(game) = &self.game else {
                return Waits::NoMatch;
            };
            if self.clock.now() < game.due {
                return Waits::DueTime(game.due);
            }
            self.tick();
        }
    }

    /// Takes what waits in the inbox, one after another in the order in which it reached the
    /// server, until nothing waits, and handles each at the moment `moment`.
    fn handle_inbox(&mut self, moment: Moment) {
        while let Some(incoming) = self.inbox.pop() {
            self.handle(incoming, moment);
        }
    }

    /// Records an act that a test follows.
    fn act(&mut self, act: Act) {
        if let Some(trace) = &mut self.trace {
            trace.push(act);
        }
    }

    /// Sends the protocol message `message` to the connection `connection`.
    fn send(&mut self, connection: ConnectionId, message: &Message) {
        self.act(Act::Sent(connection, message.kind()));
        self.sent.push((connection, message.encode()));
    }

    /// The connection whose connection number is `number`, if it is welcomed.
    fn connection_of(&self, number: Whole) -> Option<ConnectionId> {
        self.welcomed
            .iter()
            .find(|(_, welcomed)| **welcomed == number)
            .map(|(connection, _)| *connection)
    }

    /// Handles one thing that reached the server. A byte sequence is rejected in the cases of
    /// N-SERVER.004, checked at this moment: for it the server sends nothing, stores nothing and
    /// changes no state value.
    /// Rule: N-SERVER.004, N-SERVER.012
    fn handle(&mut self, incoming: Incoming, moment: Moment) {
        let (connection, bytes) = match incoming {
            Incoming::Bytes(connection, bytes) => (connection, bytes),
            Incoming::Ended(connection) => return self.end_connection(connection),
            Incoming::RemovalOrder => {
                return match moment {
                    Moment::AtOnce => self.remove_match(),
                    Moment::AfterTick => self.removal_ordered = true,
                };
            }
        };
        // (a) Decoding fails.
        let Ok(message) = decode(&bytes, Sender::Client) else {
            return;
        };
        let kind = message.kind();
        let welcomed = self.welcomed.contains_key(&connection);
        // (b) A kind that a server sends; (c) not welcomed and no `hello`; (d) welcomed and a
        // `hello`.
        if !kind.sent_by_client() || (!welcomed && kind != Kind::Hello) {
            return;
        }
        if welcomed && kind == Kind::Hello {
            return;
        }
        match message {
            Message::Hello { version } => self.hello(connection, version),
            Message::Setup { values, seats } => self.setup_of(connection, values, seats),
            Message::Command { .. } => match moment {
                Moment::AfterTick => self.waiting_commands.push_back((connection, message)),
                Moment::AtOnce => {
                    self.receive_command(connection, &message);
                }
            },
            Message::Request { name, arguments } => self.request(connection, &name, &arguments),
            _ => {}
        }
    }

    /// The answer to a `hello` of a connection that is not welcomed: `refused` with the reason
    /// `version` if the protocol version differs; otherwise `refused` with the reason
    /// `match_exists` if a match exists; otherwise `welcome` with the connection number, which is
    /// the count of connections welcomed before. A refused connection stays open and is not
    /// welcomed.
    /// Rule: N-SERVER.003
    fn hello(&mut self, connection: ConnectionId, version: Whole) {
        let answer = if version != protocol::PROTOCOL_VERSION {
            Message::Refused {
                reason: REFUSED_VERSION.to_owned(),
            }
        } else if self.game.is_some() {
            Message::Refused {
                reason: REFUSED_MATCH_EXISTS.to_owned(),
            }
        } else {
            let number = self.welcomed_before;
            self.welcomed.insert(connection, number);
            self.welcomed_before = number + Whole::ONE;
            Message::Welcome { connection: number }
        };
        self.send(connection, &answer);
    }

    /// Rejects a setup with the effects of F-SETUP.003: no match starts from it, and the
    /// connection that sent it receives the event `setup_rejected` once.
    /// Rule: N-SERVER.005, N-SERVER.006, N-SERVER.007, N-SERVER.016
    fn reject_setup(&mut self, connection: ConnectionId) {
        let event = Message::Event(Event::new("setup_rejected", Vec::new()));
        self.send(connection, &event);
    }

    /// The handling of a `setup`: the setup connection (N-SERVER.005), the seats (N-SERVER.006),
    /// the seed (N-SERVER.007), match setup, and the seat table with the first views
    /// (N-SERVER.008). A setup that reaches the server while a match exists is rejected
    /// (F-SETUP.039).
    /// Rule: N-SERVER.005, N-SERVER.006, N-SERVER.007, N-SERVER.008, N-PROTO.010, F-SETUP.039
    fn setup_of(
        &mut self,
        connection: ConnectionId,
        mut values: Vec<NamedValue>,
        seats: Vec<Whole>,
    ) {
        if self.game.is_some() {
            return self.reject_setup(connection);
        }
        // N-SERVER.005: the setup connection has the smallest connection number among the
        // welcomed connections.
        let smallest = self.welcomed.values().min().copied();
        if self.welcomed.get(&connection).copied() != smallest {
            return self.reject_setup(connection);
        }
        // N-SERVER.006: the seats, before the seed is formed.
        if !self.seats_agree(&values, &seats) {
            return self.reject_setup(connection);
        }
        // N-SERVER.007 (a): a setup of a client names no seed.
        if values.iter().any(|named| named.name == "seed") {
            return self.reject_setup(connection);
        }
        // N-SERVER.007 (b): the seed from the random source of the operating system.
        let Some(seed) = self.seed() else {
            return self.reject_setup(connection);
        };
        values.push(NamedValue::new("seed", Value::Whole(seed)));
        // N-PROTO.010: match setup rejects a setup value of another value type in act (a) of
        // F-SETUP.002; the check runs here, before the match setup of the program.
        if !protocol::setup_value_types_agree(&values) {
            return self.reject_setup(connection);
        }
        let Some(start) = self.program.match_setup(&values) else {
            return self.reject_setup(connection);
        };
        self.start_match(start, values, &seats);
    }

    /// The check of the seats: the count of seats equals the count of human entries, every seat
    /// is the connection number of a welcomed connection, and no two seats are equal. The count of
    /// human entries is the count of entries of `player_kinds` that are the text `human`, and 0 if
    /// the row holds no value of that name, several, or one that is no list.
    /// Rule: N-SERVER.006
    fn seats_agree(&self, values: &[NamedValue], seats: &[Whole]) -> bool {
        let humans = match protocol::single(values, "player_kinds") {
            Some(Value::List(kinds)) => kinds
                .iter()
                .filter(|kind| **kind == Value::text("human"))
                .count(),
            _ => 0,
        };
        let welcomed = |seat: &Whole| self.welcomed.values().any(|number| number == seat);
        let distinct = seats
            .iter()
            .enumerate()
            .all(|(index, seat)| !seats[..index].contains(seat));
        seats.len() == humans && seats.iter().all(welcomed) && distinct
    }

    /// The seed: the server asks the random source once for as many bytes as the bytes of one
    /// whole number, reads them as a number without sign with the first byte as the lowest bits,
    /// and forms the remainder of that number divided by two to the power
    /// (`sim.number.bit_count` minus 1). `None` if the random source reports a failure.
    /// Rule: N-SERVER.007
    fn seed(&mut self) -> Option<Whole> {
        let mut bytes = vec![0; WHOLE_BYTE_COUNT];
        if !self.random.fill(&mut bytes) {
            return None;
        }
        let mut number: u128 = 0;
        for byte in bytes.iter().rev() {
            number = (number << u8::BITS) | u128::from(*byte);
        }
        let modulus_bits = NUMBER_BIT_COUNT.saturating_sub(1).min(u128::BITS - 1);
        let seed = number % (1u128 << modulus_bits);
        i128::try_from(seed).ok().map(Whole::limited)
    }

    /// The start of the match: the seat table ties the seat at the position k to the human player
    /// at the position k in ascending order of player numbers (N-SERVER.008); the tick duration
    /// and the due time (N-SERVER.013); the empty view event lists (N-SERVER.016); and the first
    /// views (N-SERVER.014).
    /// Rule: N-SERVER.008, N-SERVER.013, N-SERVER.014, N-SERVER.016
    fn start_match(
        &mut self,
        start: crate::program::MatchStart,
        setup: Vec<NamedValue>,
        seats: &[Whole],
    ) {
        let seats: Vec<Seat> = seats
            .iter()
            .zip(&start.human_players)
            .map(|(number, player)| Seat {
                connection_number: *number,
                player: *player,
            })
            .collect();
        let view_events = seats
            .iter()
            .map(|seat| (seat.player.get(), Vec::new()))
            .collect();
        let tick_duration = tick_duration(start.tick_loop.parameters().tick_rate());
        let snapshots =
            Snapshots::at_match_setup(start.snapshot_parameters, &start.world, &start.tick_loop);
        self.game = Some(Game {
            world: start.world,
            tick_loop: start.tick_loop,
            snapshots,
            setup,
            seats,
            view_events,
            tick_duration,
            due: self.clock.now().saturating_add(tick_duration),
        });
        self.send_views();
    }

    /// The player that the seat table names for `connection`.
    fn player_of(&self, connection: ConnectionId) -> Option<Whole> {
        let number = self.welcomed.get(&connection)?;
        let game = self.game.as_ref()?;
        game.seats
            .iter()
            .find(|seat| seat.connection_number == *number)
            .map(|seat| seat.player)
    }

    /// The count of pairs that `snapshot.rewinds` holds.
    fn rewind_count(game: &Game) -> Whole {
        let count = game
            .world
            .get::<RecordedRewinds>(Owner::Match)
            .map(|rewinds| rewinds.len())
            .unwrap_or(0);
        Whole::limited(i128::try_from(count).unwrap_or(i128::MAX))
    }

    /// Receives a `command` protocol message of `connection`. It is rejected if the seat table
    /// names no player for the connection, if the command registry holds no entry of its name, if
    /// its arguments differ from those of the entry (N-SERVER.009), or if its rewind count differs
    /// from the count of pairs of `snapshot.rewinds` (N-SERVER.010); a rejected command changes no
    /// state value. Otherwise the tick loop receives it as a command of the client of the player
    /// (F-TICK.033, F-TICK.006, F-TICK.005). Returns true if it was stored.
    /// Rule: N-SERVER.009, N-SERVER.010
    fn receive_command(&mut self, connection: ConnectionId, message: &Message) -> bool {
        let Message::Command {
            rewind_count,
            name,
            arguments,
        } = message
        else {
            return false;
        };
        let Some(player) = self.player_of(connection) else {
            return false;
        };
        let Some(entry) = self
            .program
            .commands()
            .iter()
            .find(|entry| entry.name == *name)
        else {
            return false;
        };
        if !entry.agrees(arguments) {
            return false;
        }
        let Some(game) = &mut self.game else {
            return false;
        };
        if *rewind_count != Self::rewind_count(game) {
            return false;
        }
        let content = CommandContent {
            name: name.clone(),
            arguments: arguments.clone(),
        };
        game.tick_loop
            .receive(Arrival::FromClient { player, content })
            .is_ok()
    }

    /// A `request` of a connection for which the seat table names a player is a direct request of
    /// that player; the program handles it, and the events that it reports outside a step are
    /// sent at once (part (b) of N-SERVER.016). A `request` of a connection for which the seat
    /// table names no player is rejected.
    /// Rule: N-SERVER.011, N-SERVER.016
    fn request(&mut self, connection: ConnectionId, name: &str, arguments: &[NamedValue]) {
        let Some(player) = self.player_of(connection) else {
            return;
        };
        let events = self.program.direct_request(player, name, arguments);
        for (player, event) in events {
            self.send_event_outside_step(player, event);
        }
    }

    /// Sends an event that the server reports outside a step to the connection of the seat of the
    /// player `player`, if the player has a seat and its connection has not ended.
    /// Rule: N-SERVER.016, N-SERVER.021
    fn send_event_outside_step(&mut self, player: Whole, event: Event) {
        let Some(game) = &self.game else {
            return;
        };
        let Some(seat) = game.seats.iter().find(|seat| seat.player == player) else {
            return;
        };
        if let Some(connection) = self.connection_of(seat.connection_number) {
            self.send(connection, &Message::Event(event));
        }
    }

    /// Adds the events that rules reported to the view since the last call to the view event lists
    /// of their players: an event with a player named to the list of that player, an event with no
    /// player named to the list of every player of the match in ascending order. An event for a
    /// player without a seat is not added.
    /// Rule: N-SERVER.016
    fn take_events(&mut self) {
        let reported = take_reported();
        let Some(game) = &mut self.game else {
            return;
        };
        for (player, event) in reported {
            match player {
                Some(player) => {
                    if let Some(list) = game.view_events.get_mut(&player.get()) {
                        list.push(event);
                    }
                }
                None => {
                    for list in game.view_events.values_mut() {
                        list.push(event.clone());
                    }
                }
            }
        }
    }

    /// Sends one `view` to the connection of each seat, in ascending order of the player numbers
    /// of the seats, with the tick number `sim.tick`, the count of pairs of `snapshot.rewinds`,
    /// the player number, the events of the view event list of the player, which the sending
    /// empties, and no view entry. For a seat whose connection has ended it sends none and empties
    /// the list.
    /// Rule: N-SERVER.014, N-SERVER.015, N-SERVER.016, N-SERVER.019, N-SERVER.021
    fn send_views(&mut self) {
        let Some(game) = &mut self.game else {
            return;
        };
        let tick = game.tick_loop.tick();
        let rewind_count = Self::rewind_count(game);
        let mut seats = game.seats.clone();
        seats.sort_by_key(|seat| seat.player);
        let mut views = Vec::new();
        for seat in seats {
            let events = game
                .view_events
                .get_mut(&seat.player.get())
                .map(std::mem::take)
                .unwrap_or_default();
            views.push((
                seat.connection_number,
                View {
                    tick,
                    rewind_count,
                    player: seat.player,
                    events,
                },
            ));
        }
        for (number, view) in views {
            if let Some(connection) = self.connection_of(number) {
                self.send(connection, &Message::View(view));
            }
        }
    }

    /// Changes the due time directly before `step_commands` of a tick: if the reading of the clock
    /// minus the due time is above the tick duration, the due time becomes the reading plus the
    /// tick duration; otherwise it rises by the tick duration.
    /// Rule: N-SERVER.013
    fn advance_due(&mut self) {
        let now = self.clock.now();
        if let Some(game) = &mut self.game {
            game.due = if now.saturating_sub(game.due) > game.tick_duration {
                now.saturating_add(game.tick_duration)
            } else {
                game.due.saturating_add(game.tick_duration)
            };
        }
    }

    /// Computes the next tick that is not a replayed tick, and makes the acts after it in their
    /// order (N-SERVER.012): (a) the views; (c) the waiting byte sequences that are no `command`;
    /// (e) the reading of F-SNAP.009 with the rewind and its shown replay; (f) the waiting
    /// commands, then the waiting byte sequences of the kinds of act (c), then an ordered removal.
    /// The acts (b) and (d), the reading of the pause and the wait for its end, and the act of
    /// F-SETUP.045 after act (e) belong to the rules of the pauses and of a surrender, which are
    /// not built: this server never finds a match paused.
    /// Rule: N-SERVER.012, N-SERVER.013, N-SERVER.014
    fn tick(&mut self) {
        self.advance_due();
        if let Some(game) = &mut self.game {
            game.snapshots.compute_tick(
                &mut game.world,
                &mut game.tick_loop,
                self.program.schedule(),
            );
        }
        self.take_events();
        // (a)
        self.send_views();
        // (c)
        self.handle_inbox(Moment::AfterTick);
        // (e)
        let reading = self.rewind();
        // (f)
        self.take_waiting_commands(reading);
    }

    /// Act (e): the reading of F-SNAP.009. If it carries out a rewind, the server computes the
    /// replayed ticks; after each it sends the views, handles the waiting byte sequences of the
    /// kinds of act (c), and, if a further replayed tick follows, waits for the due time, which
    /// changes directly before that further replayed tick as before every other tick. A rewind
    /// without a replayed tick sends the views once when it has ended.
    /// Rule: N-SERVER.012, N-SERVER.013, N-SERVER.014, F-SNAP.009, F-SNAP.014
    fn rewind(&mut self) -> RewindReading {
        let Some(game) = &mut self.game else {
            return RewindReading::NotPending;
        };
        let reading = game
            .snapshots
            .read_rewind(&mut game.world, &mut game.tick_loop);
        let RewindReading::CarriedOut { target, .. } = reading else {
            return reading;
        };
        let mut replayed = 0usize;
        loop {
            let Some(game) = &self.game else {
                return reading;
            };
            if game.tick_loop.tick() >= target {
                break;
            }
            if replayed > 0 {
                let due = game.due;
                self.clock.wait_until(due);
                self.handle_inbox(Moment::AfterTick);
                self.advance_due();
            }
            let Some(game) = &mut self.game else {
                return reading;
            };
            if !game.snapshots.replay_tick(
                &mut game.world,
                &mut game.tick_loop,
                self.program.schedule(),
            ) {
                break;
            }
            replayed += 1;
            self.take_events();
            self.send_views();
            self.handle_inbox(Moment::AfterTick);
        }
        if let Some(game) = &mut self.game {
            game.snapshots.end_rewind(&mut game.world, &game.tick_loop);
        }
        self.act(Act::RewindEnded);
        if replayed == 0 {
            self.send_views();
        }
        reading
    }

    /// Act (f): the server takes the waiting `command` protocol messages one after another, in the
    /// order in which they reached it; a `command` of a welcomed connection that reaches the
    /// server during this act is taken after the last waiting one. After a rewind that was carried
    /// out each is rejected (part (a) of F-SNAP.021); otherwise it is received with the checks of
    /// N-SERVER.009 and N-SERVER.010. The server then handles the byte sequences of the kinds of
    /// act (c) that wait, and then carries out a removal of the match that was ordered.
    /// Rule: N-SERVER.012, N-SERVER.017, F-SNAP.021
    fn take_waiting_commands(&mut self, reading: RewindReading) {
        let mut others = Vec::new();
        loop {
            if let Some((connection, message)) = self.waiting_commands.pop_front() {
                let stored = !reading.carried_out() && self.receive_command(connection, &message);
                self.act(Act::CommandTaken(stored));
                continue;
            }
            match self.inbox.pop() {
                Some(Incoming::Bytes(connection, bytes)) => {
                    let command = self.welcomed.contains_key(&connection)
                        && matches!(decode(&bytes, Sender::Client), Ok(Message::Command { .. }));
                    if command {
                        self.handle(Incoming::Bytes(connection, bytes), Moment::AfterTick);
                    } else {
                        others.push(Incoming::Bytes(connection, bytes));
                    }
                }
                Some(other) => others.push(other),
                None => break,
            }
        }
        for incoming in others {
            self.handle(incoming, Moment::AfterTick);
        }
        if std::mem::take(&mut self.removal_ordered) {
            self.remove_match();
        }
    }

    /// The end of a connection: it is no longer welcomed, and every waiting byte sequence of it
    /// that the server has not handled is dropped. A seat of it stays in the seat table, and the
    /// player stays a player of the match; from now on the server sends nothing to it.
    /// Rule: N-SERVER.021
    fn end_connection(&mut self, connection: ConnectionId) {
        self.welcomed.remove(&connection);
        self.waiting_commands
            .retain(|(waiting, _)| *waiting != connection);
    }

    /// The removal of a match: the match no longer exists; the server drops its world state, its
    /// parameter set, the seat table, the view event lists and the due time; it sends one
    /// `match_removed` to every welcomed connection in ascending order of the connection numbers.
    /// The welcomed connections stay welcomed. Without a match the order changes nothing.
    /// Rule: N-SERVER.017
    fn remove_match(&mut self) {
        if self.game.take().is_none() {
            return;
        }
        let mut connections: Vec<(Whole, ConnectionId)> = self
            .welcomed
            .iter()
            .map(|(connection, number)| (*number, *connection))
            .collect();
        connections.sort();
        for (_, connection) in connections {
            self.send(connection, &Message::MatchRemoved);
        }
    }
}

/// The tick duration: the whole quotient of the count of nanoseconds of one second and
/// `sim.tick.rate` of the parameter set of the match; 0 for a tick rate above that count.
/// Rule: N-SERVER.013
pub fn tick_duration(tick_rate: Whole) -> i128 {
    let rate = i128::from(tick_rate.get());
    if rate < 1 {
        return 0;
    }
    nanoseconds_per_second() / rate
}
