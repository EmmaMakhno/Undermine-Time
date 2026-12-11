//! What the tests of the server share: the expected numbers, which the tests read from
//! `spec/N1-protocol-server-bridge.md`; the test clock, the test random source and the test
//! transport of section 9; the protocol build with its probe commands, probe events and probes;
//! and a stand-in for match setup (F-SETUP.002), which `crates/sim` does not hold yet.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use protocol::{Event, Message, NamedValue, PROTOCOL_VERSION, Sender, Value, View, decode};
use server::{
    Clock, CommandContent, CommandEntry, ConnectionId, Form, Inbox, Incoming, MatchStart, Program,
    RandomSource, Server, report_to_view,
};
use sim::num::Whole;
use sim::snapshot::{
    RecordedRewinds, RewindPending, RewindTarget, SnapshotParameterTexts, SnapshotParameters,
};
use sim::state::values::{CommandStored, NextIdentifier, RandomStateValue, SimTick};
use sim::state::{
    Access, CommandRule, Owner, OwnerKind, Part, RegistryEntry, StateValue, StepRule, ThingKind,
    World, WorldInTick, command_rule, registry_with, step_rule,
};
use sim::tick::{RandomState, Rule, Schedule, Step, StoredCommand, TickLoop, TickParameters};

/// The file whose cases the tests prove.
const RULE_FILE: &str = "spec/N1-protocol-server-bridge.md";

/// The text of the expected number `name` of case `case`, without its source.
pub fn expected_text(case: u32, name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(RULE_FILE);
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {RULE_FILE}: {error}"));
    let heading = format!("### Case {case}:");
    let mut inside = false;
    for line in text.lines() {
        if line.starts_with('#') {
            inside = line.starts_with(&heading);
            continue;
        }
        if !inside {
            continue;
        }
        let Some(rest) = line.strip_prefix("- Expected: ") else {
            continue;
        };
        let Some((found, value)) = rest.split_once(" = ") else {
            continue;
        };
        if found == name {
            let value = value.split(';').next().unwrap_or_default().trim();
            return value.split(' ').next().unwrap_or_default().to_owned();
        }
    }
    panic!("case {case} of {RULE_FILE} has no expected number {name}");
}

/// The expected number `name` of case `case`, a whole number.
pub fn expected(case: u32, name: &str) -> i128 {
    let value = expected_text(case, name);
    value
        .parse()
        .unwrap_or_else(|_| panic!("the expected number {name} of case {case} is {value}"))
}

/// A count as the tests compare it with an expected number.
pub fn count(value: usize) -> i128 {
    i128::try_from(value).unwrap()
}

/// The whole number `value`.
pub fn whole(value: i64) -> Whole {
    Whole::new(value)
}

/// A `whole` value.
pub fn w(value: i64) -> Value {
    Value::Whole(whole(value))
}

/// A `text` value.
pub fn t(text: &str) -> Value {
    Value::text(text)
}

/// A named value.
pub fn named(name: &str, value: Value) -> NamedValue {
    NamedValue::new(name, value)
}

// ---------------------------------------------------------------------------------------------
// The test clock and the test random source.

/// The test clock: the test sets it to a reading in whole nanoseconds, never below the reading
/// before. When the server waits for a due time during the shown replay of a rewind, the test sets
/// it to the due time, as the cases 21 and 24 state, and counts the wait.
#[derive(Clone, Default)]
pub struct TestClock(Arc<Mutex<(i128, usize)>>);

impl TestClock {
    /// Sets the reading.
    pub fn set(&self, reading: i128) {
        let mut state = self.0.lock().unwrap();
        assert!(reading >= state.0, "the test clock never goes backwards");
        state.0 = reading;
    }

    /// The count of the moments at which the server waited for a due time during a replay.
    pub fn waits(&self) -> usize {
        self.0.lock().unwrap().1
    }
}

impl Clock for TestClock {
    fn now(&self) -> i128 {
        self.0.lock().unwrap().0
    }

    fn wait_until(&mut self, due: i128) {
        let mut state = self.0.lock().unwrap();
        if state.0 < due {
            state.0 = due;
            state.1 += 1;
        }
    }
}

/// The test random source: it gives the bytes that the case states, in their order, and 0 where
/// the case states none; or it reports a failure and gives no byte.
#[derive(Clone, Default)]
pub struct TestRandom(Arc<Mutex<(VecDeque<u8>, bool, usize)>>);

impl TestRandom {
    /// The next bytes that the source gives.
    pub fn give(&self, bytes: &[u8]) {
        self.0.lock().unwrap().0.extend(bytes);
    }

    /// The source reports a failure from now on.
    pub fn fail(&self) {
        self.0.lock().unwrap().1 = true;
    }

    /// The count of bytes that the server took.
    pub fn taken(&self) -> usize {
        self.0.lock().unwrap().2
    }
}

impl RandomSource for TestRandom {
    fn fill(&mut self, bytes: &mut [u8]) -> bool {
        let mut state = self.0.lock().unwrap();
        if state.1 {
            return false;
        }
        for byte in bytes.iter_mut() {
            *byte = state.0.pop_front().unwrap_or(0);
        }
        state.2 += bytes.len();
        true
    }
}

// ---------------------------------------------------------------------------------------------
// The probe values, the probe commands and the probes of a protocol build.

/// `probe.value`: a whole number of the reversible state of the match, 0 at the start.
pub struct ProbeValue;

impl StateValue for ProbeValue {
    const NAME: &'static str = "probe.value";
    const PART: Part = Part::Reversible;
    const OWNER: OwnerKind = OwnerKind::Match;
    type Data = Whole;

    fn start() -> Option<Whole> {
        Some(Whole::ZERO)
    }
}

/// `probe.thing_value`: the one state value of a probe thing.
pub struct ProbeThingValue;

impl StateValue for ProbeThingValue {
    const NAME: &'static str = "probe.thing_value";
    const PART: Part = Part::Reversible;
    const OWNER: OwnerKind = OwnerKind::Thing;
    type Data = Whole;
}

/// The kind of a probe thing: its one state value is `probe.thing_value` (F-STATE.011).
pub struct ProbeThing;

impl ThingKind for ProbeThing {
    type Values = (ProbeThingValue,);
}

/// A probe event that a case plans: tick number, step, player (or none named), amount.
type PlannedReport = (i64, Step, Option<i64>, i64);

thread_local! {
    /// The probe events that the case plans: tick number, step, player (or none named), amount.
    static REPORTS: RefCell<Vec<PlannedReport>> = const { RefCell::new(Vec::new()) };
    /// The player to whose view a probe reports one probe event in every tick (case 26).
    static EVERY_TICK: Cell<Option<i64>> = const { Cell::new(None) };
    /// What reaches the server while a tick is computed: tick number and the thing.
    static ARRIVALS: RefCell<Vec<(i64, Incoming)>> = const { RefCell::new(Vec::new()) };
    /// What reaches the server while it handles a direct request (case 21).
    static DURING_REQUEST: RefCell<Vec<Incoming>> = const { RefCell::new(Vec::new()) };
    /// The inbox of the server of the test.
    static INBOX: RefCell<Option<Inbox>> = const { RefCell::new(None) };
    /// True if a probe makes one draw below 1000 in every tick (case 27).
    static DRAW: Cell<bool> = const { Cell::new(false) };
}

/// A probe reports a probe event with the `amount` `amount` in the step `step` of the tick `tick`
/// to the view of the player `player`, or to the view with no player named.
pub fn plan_report(tick: i64, step: Step, player: Option<i64>, amount: i64) {
    REPORTS.with(|reports| reports.borrow_mut().push((tick, step, player, amount)));
}

/// A probe reports one probe event to the view of the player `player` in `step_work` of every
/// tick.
pub fn report_every_tick(player: i64) {
    EVERY_TICK.with(|every| every.set(Some(player)));
}

/// `incoming` reaches the server in `step_work` of the tick `tick`.
pub fn plan_arrival(tick: i64, incoming: Incoming) {
    ARRIVALS.with(|arrivals| arrivals.borrow_mut().push((tick, incoming)));
}

/// `incoming` reaches the server while it handles the next direct request.
pub fn plan_during_request(incoming: Incoming) {
    DURING_REQUEST.with(|during| during.borrow_mut().push(incoming));
}

/// A probe makes one draw below 1000 in every tick and writes the number into no state value.
pub fn draw_every_tick() {
    DRAW.with(|draw| draw.set(true));
}

/// A probe event with the `amount` `amount`.
pub fn probe_event(amount: i64) -> Event {
    Event::new("probe_event", vec![named("amount", w(amount))])
}

sim::declaration! {
    struct AddDeclaration {
        reads: [CommandStored, ProbeValue],
        changes: [ProbeValue],
    }
}

/// The probe commands `add` and `pair`: `add` adds its `content` to `probe.value`, and `pair`
/// adds its `first`.
struct AddRule;

impl CommandRule<CommandContent> for AddRule {
    const IDENTIFIER: &'static str = "PROBE-ADD.001";
    type Declaration = AddDeclaration;

    fn of(content: &CommandContent) -> bool {
        content.name == "add" || content.name == "pair"
    }

    fn apply(
        access: &mut Access<'_, '_, AddDeclaration, CommandContent>,
        command: &StoredCommand<CommandContent>,
    ) {
        let argument = if command.content.name == "pair" {
            "first"
        } else {
            "content"
        };
        if let (Some(amount), Some(mut value)) = (
            command.content.whole(argument),
            access.change::<ProbeValue>(Owner::Match),
        ) {
            *value = *value + amount;
        }
    }
}

sim::declaration! {
    struct CreateDeclaration {
        reads: [CommandStored, NextIdentifier],
        changes: [ProbeThingValue, NextIdentifier],
    }
}

/// The probe command `create`: creates one probe thing whose value is the `content`.
struct CreateRule;

impl CommandRule<CommandContent> for CreateRule {
    const IDENTIFIER: &'static str = "PROBE-CREATE.001";
    type Declaration = CreateDeclaration;

    fn of(content: &CommandContent) -> bool {
        content.name == "create"
    }

    fn apply(
        access: &mut Access<'_, '_, CreateDeclaration, CommandContent>,
        command: &StoredCommand<CommandContent>,
    ) {
        if let Some(value) = command.content.whole("content") {
            access.create::<ProbeThing>((value,));
        }
    }
}

sim::declaration! {
    struct OrderDeclaration {
        reads: [CommandStored],
        changes: [RewindPending, RewindTarget],
    }
}

/// The probe command `order`: sets `snapshot.rewind_pending` to true and `snapshot.rewind_target`
/// to its `content`.
struct OrderRule;

impl CommandRule<CommandContent> for OrderRule {
    const IDENTIFIER: &'static str = "PROBE-ORDER.001";
    type Declaration = OrderDeclaration;

    fn of(content: &CommandContent) -> bool {
        content.name == "order"
    }

    fn apply(
        access: &mut Access<'_, '_, OrderDeclaration, CommandContent>,
        command: &StoredCommand<CommandContent>,
    ) {
        if let Some(target) = command.content.whole("content") {
            access.set::<RewindPending>(Owner::Match, true);
            access.set::<RewindTarget>(Owner::Match, target);
        }
    }
}

sim::declaration! {
    struct QuietDeclaration {
        reads: [ProbeValue, SimTick],
        changes: [],
    }
}

/// The probe in `step_work`: it reports the planned probe events of this step and the probe event
/// of every tick, and lets the planned things reach the server. It changes no state value.
struct WorkProbe;

impl StepRule<CommandContent> for WorkProbe {
    const IDENTIFIER: &'static str = "PROBE-WORK.001";
    const STEP: Step = Step::Work;
    type Declaration = QuietDeclaration;

    fn evaluate(access: &mut Access<'_, '_, QuietDeclaration, CommandContent>) {
        let tick = access.tick_number().get();
        report_planned(tick, Step::Work);
        if let Some(player) = EVERY_TICK.with(Cell::get) {
            report_to_view(Some(whole(player)), probe_event(tick));
        }
        let arrived: Vec<Incoming> = ARRIVALS.with(|arrivals| {
            let mut arrivals = arrivals.borrow_mut();
            let (now, later): (Vec<_>, Vec<_>) =
                arrivals.drain(..).partition(|(at, _)| *at == tick);
            *arrivals = later;
            now.into_iter().map(|(_, incoming)| incoming).collect()
        });
        push_all(arrived);
    }
}

/// The probe in `step_combat`: it reports the planned probe events of this step.
struct CombatProbe;

impl StepRule<CommandContent> for CombatProbe {
    const IDENTIFIER: &'static str = "PROBE-COMBAT.001";
    const STEP: Step = Step::Combat;
    type Declaration = QuietDeclaration;

    fn evaluate(access: &mut Access<'_, '_, QuietDeclaration, CommandContent>) {
        report_planned(access.tick_number().get(), Step::Combat);
    }
}

sim::declaration! {
    struct DrawDeclaration {
        reads: [RandomStateValue],
        changes: [RandomStateValue],
    }
}

/// The probe of case 27: one draw below 1000 in every tick, written into no state value.
struct DrawProbe;

impl StepRule<CommandContent> for DrawProbe {
    const IDENTIFIER: &'static str = "PROBE-DRAW.001";
    const STEP: Step = Step::Work;
    type Declaration = DrawDeclaration;

    fn evaluate(access: &mut Access<'_, '_, DrawDeclaration, CommandContent>) {
        if DRAW.with(Cell::get) {
            let _ = access.draw_below(whole(1000));
        }
    }
}

/// Reports the probe events planned for the tick `tick` and the step `step`.
fn report_planned(tick: i64, step: Step) {
    let planned: Vec<(Option<i64>, i64)> = REPORTS.with(|reports| {
        reports
            .borrow()
            .iter()
            .filter(|(at, in_step, _, _)| *at == tick && *in_step == step)
            .map(|(_, _, player, amount)| (*player, *amount))
            .collect()
    });
    for (player, amount) in planned {
        report_to_view(player.map(whole), probe_event(amount));
    }
}

/// Lets `incoming` reach the server of the test.
fn push_all(incoming: Vec<Incoming>) {
    INBOX.with(|inbox| {
        if let Some(inbox) = &*inbox.borrow() {
            for thing in incoming {
                inbox.push(thing);
            }
        }
    });
}

/// The rules of a protocol build.
const RULES: [Rule<WorldInTick, CommandContent>; 6] = [
    command_rule::<AddRule, CommandContent>(),
    command_rule::<CreateRule, CommandContent>(),
    command_rule::<OrderRule, CommandContent>(),
    step_rule::<WorkProbe, CommandContent>(),
    step_rule::<CombatProbe, CommandContent>(),
    step_rule::<DrawProbe, CommandContent>(),
];

/// The texts of the small test parameter file of section 9 of `F2-state-snapshots.md`, which the
/// setup test parameter file holds: `snapshot.save.interval` 0.5 s, `snapshot.keep.window_time`
/// 0.05 minutes and `rewind.player.allowance_time` 0.05 minutes.
const SMALL: SnapshotParameterTexts<'static> = SnapshotParameterTexts {
    interval: b"0.5",
    window: b"0.05",
    allowance: b"0.05",
};

/// The program of a protocol build: the command registry with the probe commands `add`,
/// `create`, `order` and `pair`, the rules, a stand-in for match setup, and a stand-in for the
/// direct request `message` (F-SETUP.034) that cases 21 and 26 use.
pub struct TestProgram {
    commands: Vec<CommandEntry>,
    schedule: Schedule<WorldInTick, CommandContent>,
    players: Cell<i64>,
}

impl TestProgram {
    pub fn new() -> TestProgram {
        let content = || ("content", Form::Whole);
        TestProgram {
            commands: vec![
                CommandEntry::new("add", &[content()]),
                CommandEntry::new("create", &[content()]),
                CommandEntry::new("order", &[content()]),
                CommandEntry::new(
                    "pair",
                    &[
                        ("first", Form::Whole),
                        ("second", Form::Whole),
                        ("items", Form::List(Box::new(Form::Whole))),
                    ],
                ),
            ],
            schedule: Schedule::new(RULES.to_vec()).unwrap(),
            players: Cell::new(0),
        }
    }
}

impl Program for TestProgram {
    fn commands(&self) -> &[CommandEntry] {
        &self.commands
    }

    fn schedule(&self) -> &Schedule<WorldInTick, CommandContent> {
        &self.schedule
    }

    /// A stand-in for match setup (F-SETUP.002): it reads `player_count`, `player_kinds` and
    /// `seed`, rejects a setup in which one of them is missing or of another form, and makes the
    /// world state with the probe values, the tick loop with `random.state` set to the seed
    /// (F-SETUP.012) and the parameters of the small test parameter file. The player number of a
    /// player is its position in `player_kinds` (F-SETUP.007).
    fn match_setup(&self, setup: &[NamedValue]) -> Option<MatchStart> {
        let players = match protocol::single(setup, "player_count")? {
            Value::Whole(players) => *players,
            _ => return None,
        };
        let Value::List(kinds) = protocol::single(setup, "player_kinds")? else {
            return None;
        };
        let Value::Whole(seed) = protocol::single(setup, "seed")? else {
            return None;
        };
        if count(kinds.len()) != i128::from(players.get()) {
            return None;
        }
        let human_players = kinds
            .iter()
            .enumerate()
            .filter(|(_, kind)| **kind == t("human"))
            .map(|(position, _)| whole(i64::try_from(position).unwrap()))
            .collect();
        let registry = registry_with(&[
            RegistryEntry::of::<ProbeValue>(),
            RegistryEntry::of::<ProbeThingValue>(),
        ]);
        let world = World::for_match(&registry, players);
        let random = RandomState::of_seed(*seed)?;
        let tick_loop = TickLoop::new(TickParameters::BASE, players, random);
        let snapshot_parameters = SnapshotParameters::read(&SMALL, &TickParameters::BASE).ok()?;
        self.players.set(players.get());
        Some(MatchStart {
            world,
            tick_loop,
            snapshot_parameters,
            human_players,
        })
    }

    /// A stand-in for the direct request `message` (F-SETUP.034): with the `recipients` all, as
    /// a `text` value, and a `text` of the form of N-PROTO.007, every player of the match receives
    /// the event `message_received`. It also lets the things that a case plans reach the server.
    fn direct_request(
        &mut self,
        player: Whole,
        name: &str,
        arguments: &[NamedValue],
    ) -> Vec<(Whole, Event)> {
        let during = DURING_REQUEST.with(|during| std::mem::take(&mut *during.borrow_mut()));
        push_all(during);
        if name != "message" {
            return Vec::new();
        }
        let recipients = protocol::single(arguments, "recipients");
        let text = protocol::single(arguments, "text");
        let (Some(Value::Text(all)), Some(text)) = (recipients, text) else {
            return Vec::new();
        };
        if all != "all" || !protocol::has_message_text_form(text) {
            return Vec::new();
        }
        let event = Event::new(
            "message_received",
            vec![
                named("sender", Value::Whole(player)),
                named("recipients", t("all")),
                named("text", text.clone()),
            ],
        );
        (0..self.players.get())
            .map(|player| (whole(player), event.clone()))
            .collect()
    }
}

// ---------------------------------------------------------------------------------------------
// The test transport.

/// A server of a protocol build on the test transport, with what each client received.
pub struct Harness {
    pub server: Server<TestProgram>,
    pub clock: TestClock,
    pub inbox: Inbox,
    /// Every byte sequence that the server sent, with its connection, in the order of the sending.
    pub log: Vec<(ConnectionId, Vec<u8>)>,
}

impl Harness {
    /// A server with no connection and no match; the test clock stands at 0.
    pub fn new() -> Harness {
        Harness::with_random(TestRandom::default())
    }

    /// A server whose test random source is `random`.
    pub fn with_random(random: TestRandom) -> Harness {
        let clock = TestClock::default();
        let server = Server::new(
            TestProgram::new(),
            Box::new(clock.clone()),
            Box::new(random.clone()),
            1,
        );
        let inbox = server.inbox();
        INBOX.with(|slot| *slot.borrow_mut() = Some(inbox.clone()));
        Harness {
            server,
            clock,
            inbox,
            log: Vec::new(),
        }
    }

    /// The server goes on until it waits; the test records what it sent.
    pub fn run(&mut self) {
        self.server.run();
        let sent = self.server.take_sent();
        self.log.extend(sent);
    }

    /// The count of byte sequences sent so far.
    pub fn sent_count(&self) -> usize {
        self.log.len()
    }

    /// Client `client` sends the byte sequence `bytes`, and the server goes on until it waits.
    pub fn send_bytes(&mut self, client: ConnectionId, bytes: Vec<u8>) {
        self.inbox.bytes(client, bytes);
        self.run();
    }

    /// Client `client` sends `message`.
    pub fn send(&mut self, client: ConnectionId, message: &Message) {
        self.send_bytes(client, message.encode());
    }

    /// Clients `clients` send a `hello` with the protocol version of the build.
    pub fn welcome(&mut self, clients: &[ConnectionId]) {
        for client in clients {
            self.send(
                *client,
                &Message::Hello {
                    version: PROTOCOL_VERSION,
                },
            );
        }
    }

    /// The two-client match: clients 0 and 1 are welcomed and client 0 sends the client setup with
    /// the seats 0, 1 while the test clock stands at its reading.
    pub fn two_client_match() -> Harness {
        let mut harness = Harness::new();
        harness.welcome(&[0, 1]);
        harness.send(0, &client_setup(&[0, 1]));
        assert!(harness.server.match_exists());
        harness
    }

    /// Sets the test clock to the due time, so that the server computes one tick.
    pub fn tick(&mut self) {
        let due = self.server.due_time().expect("a match exists");
        self.clock.set(due);
        self.run();
    }

    /// Computes ticks until `sim.tick` is `tick`.
    pub fn ticks_until(&mut self, tick: i64) {
        while self.sim_tick() < tick {
            self.tick();
        }
    }

    /// `sim.tick`.
    pub fn sim_tick(&self) -> i64 {
        self.server.world().expect("a match exists").1.tick().get()
    }

    /// `probe.value`.
    pub fn probe_value(&self) -> i64 {
        let (world, _, _) = self.server.world().expect("a match exists");
        world.get::<ProbeValue>(Owner::Match).unwrap().get()
    }

    /// `command.stored`.
    pub fn stored(&self) -> Vec<StoredCommand<CommandContent>> {
        self.server
            .world()
            .expect("a match exists")
            .1
            .stored()
            .to_vec()
    }

    /// `command.arrival_count` of `player`.
    pub fn arrival_count(&self, player: i64) -> i128 {
        let (_, tick_loop, _) = self.server.world().expect("a match exists");
        i128::from(tick_loop.arrival_count(whole(player)).unwrap().get())
    }

    /// The count of pairs of `snapshot.rewinds`.
    pub fn rewinds(&self) -> usize {
        let (world, _, _) = self.server.world().expect("a match exists");
        world.get::<RecordedRewinds>(Owner::Match).unwrap().len()
    }

    /// The decoded protocol messages that client `client` received, in their order.
    pub fn received(&self, client: ConnectionId) -> Vec<Message> {
        self.log
            .iter()
            .filter(|(connection, _)| *connection == client)
            .map(|(_, bytes)| decode(bytes, Sender::Server).unwrap())
            .collect()
    }

    /// The views that client `client` received.
    pub fn views(&self, client: ConnectionId) -> Vec<View> {
        self.received(client)
            .into_iter()
            .filter_map(|message| match message {
                Message::View(view) => Some(view),
                _ => None,
            })
            .collect()
    }

    /// The `event` protocol messages with the name `name` that client `client` received.
    pub fn events(&self, client: ConnectionId, name: &str) -> usize {
        self.received(client)
            .into_iter()
            .filter(|message| matches!(message, Message::Event(event) if event.name == name))
            .count()
    }
}

/// The client setup with the seats `seats` (section 9): the base setup of section 9 of
/// `F3-parameters-match-setup.md` without `seed`, in the order of F-SETUP.001.
pub fn client_setup(seats: &[i64]) -> Message {
    client_setup_with(seats, |_| {})
}

/// The client setup with the seats `seats`, whose values `change` changes.
pub fn client_setup_with(seats: &[i64], change: impl FnOnce(&mut Vec<NamedValue>)) -> Message {
    let mut values = vec![
        named("player_count", w(2)),
        named("player_kinds", Value::List(vec![t("human"), t("human")])),
        named("teams", Value::List(vec![w(0), w(1)])),
        named("map_kind", t("symmetric")),
        named("map_width", w(128)),
        named("map_height", w(128)),
        named("map_number", w(7)),
        named("match_speed", t("first")),
        named("pause_orders", t("refused")),
        named("recorded_messages", t("none")),
        named("surrendered_player", t("neutral")),
        named("parameter_changes", Value::List(Vec::new())),
    ];
    change(&mut values);
    Message::Setup {
        values,
        seats: seats.iter().map(|seat| whole(*seat)).collect(),
    }
}

/// Sets the value `name` of a setup.
pub fn set(values: &mut [NamedValue], name: &str, value: Value) {
    let named = values
        .iter_mut()
        .find(|named| named.name == name)
        .expect("the setup holds the value");
    named.value = value;
}

/// A `command` with the rewind count `rewind_count`, the name `name` and the arguments
/// `arguments`.
pub fn command(rewind_count: i64, name: &str, arguments: Vec<NamedValue>) -> Message {
    Message::Command {
        rewind_count: whole(rewind_count),
        name: name.to_owned(),
        arguments,
    }
}

/// The command `name` with the one argument `content`, the whole number `content`, and the rewind
/// count 0.
pub fn probe_command(name: &str, content: i64) -> Message {
    command(0, name, vec![named("content", w(content))])
}

/// A `request` `message` with the `recipients` `recipients` and the `text` `text`.
pub fn message_request(recipients: Value, text: &str) -> Message {
    Message::Request {
        name: "message".to_owned(),
        arguments: vec![named("recipients", recipients), named("text", t(text))],
    }
}
