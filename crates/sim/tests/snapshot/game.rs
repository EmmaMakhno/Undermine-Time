//! The match of a case of the snapshots: the probe commands and the probes of the base match of
//! section 9 of `F2-state-snapshots.md`, the server program that computes the ticks, carries out
//! the rewinds and takes the commands that waited (N-SERVER.012), and the saved copies and counts
//! that the cases read.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

use sim::num::Whole;
use sim::snapshot::{
    DiscardedCommand, RecordedRewind, RecordedRewinds, Replaying, RewindPending, RewindReading,
    RewindTarget, SnapshotParameterTexts, SnapshotParameters, Snapshots, State, WaitingRejection,
};
use sim::state::values::{CommandStored, NextIdentifier};
use sim::state::{Access, CommandRule, Owner, RegistryEntry, StepRule, World, command_rule, step_rule};
use sim::tick::{
    Arrival, RandomState, Rejection, Rule, Schedule, Step, StoredCommand, TickLoop, TickParameters,
};

use crate::state_probes::{
    ProbeLedgerValue, ProbeThingValue, ProbeValue, RANDOM_STATE, case_registry, whole,
};

/// The texts of the small test parameter file (section 9): `snapshot.save.interval` 0.5 s,
/// `snapshot.keep.window_time` 0.05 minutes and `rewind.player.allowance_time` 0.05 minutes.
pub const SMALL: SnapshotParameterTexts<'static> = SnapshotParameterTexts {
    interval: b"0.5",
    window: b"0.05",
    allowance: b"0.05",
};

/// The parameters of the snapshots that the build reads from the texts `texts`, with the entries
/// of the tick loop as `params.toml` holds them.
/// Rule: F-SNAP.004, F-SNAP.008
pub fn parameters_of(texts: SnapshotParameterTexts<'_>) -> SnapshotParameters {
    SnapshotParameters::read(&texts, &TickParameters::BASE)
        .unwrap_or_else(|failure| panic!("{}", failure.message()))
}

/// The parameters of the small test parameter file.
pub fn small() -> SnapshotParameters {
    parameters_of(SMALL)
}

/// A probe command: its kind and its content, one whole number.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProbeCommand {
    /// Adds its content to `probe.value`.
    Add(Whole),
    /// Creates one probe thing whose `probe.thing_value` is the content.
    Create(Whole),
    /// Sets `snapshot.rewind_pending` to true and `snapshot.rewind_target` to its content; it
    /// stands in the place of the rule of `T1-crystals-rewind.md` that orders a rewind.
    Order(Whole),
}

/// A command that reaches the server at a moment that the case states: while the tick with the
/// tick number `tick` is computed, in `step_work`, as a replayed tick or as a tick that is not
/// replayed.
struct Planned {
    tick: Whole,
    replayed: bool,
    arrival: Arrival<ProbeCommand>,
}

thread_local! {
    /// The commands that reach the server while a tick is computed, before their moment.
    static PLANNED: RefCell<Vec<Planned>> = const { RefCell::new(Vec::new()) };
    /// The commands that wait in the server program, in the order in which they reached it
    /// (F-TICK.034, F-SNAP.020).
    static WAITING: RefCell<Vec<Arrival<ProbeCommand>>> = const { RefCell::new(Vec::new()) };
    /// The count of commands applied, counted by the rules of the probe commands.
    static APPLIED: Cell<usize> = const { Cell::new(0) };
}

/// Counts one applied command.
fn count_applied() {
    APPLIED.with(|applied| applied.set(applied.get() + 1));
}

sim::declaration! {
    struct AddDeclaration {
        reads: [CommandStored, ProbeValue],
        changes: [ProbeValue],
    }
}

/// The rule of a probe command of the kind `add`.
struct AddRule;

impl CommandRule<ProbeCommand> for AddRule {
    const IDENTIFIER: &'static str = "PROBE-ADD.001";
    type Declaration = AddDeclaration;

    fn of(content: &ProbeCommand) -> bool {
        matches!(content, ProbeCommand::Add(_))
    }

    fn apply(
        access: &mut Access<'_, '_, AddDeclaration, ProbeCommand>,
        command: &StoredCommand<ProbeCommand>,
    ) {
        count_applied();
        if let (ProbeCommand::Add(amount), Some(value)) =
            (command.content, access.change::<ProbeValue>(Owner::Match))
        {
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

/// The rule of a probe command of the kind `create`.
struct CreateRule;

impl CommandRule<ProbeCommand> for CreateRule {
    const IDENTIFIER: &'static str = "PROBE-CREATE.001";
    type Declaration = CreateDeclaration;

    fn of(content: &ProbeCommand) -> bool {
        matches!(content, ProbeCommand::Create(_))
    }

    fn apply(
        access: &mut Access<'_, '_, CreateDeclaration, ProbeCommand>,
        command: &StoredCommand<ProbeCommand>,
    ) {
        count_applied();
        if let ProbeCommand::Create(value) = command.content {
            access.create::<ProbeThingValue>(value);
        }
    }
}

sim::declaration! {
    struct OrderDeclaration {
        reads: [CommandStored],
        changes: [RewindPending, RewindTarget],
    }
}

/// The rule of a probe command of the kind `order`.
struct OrderRule;

impl CommandRule<ProbeCommand> for OrderRule {
    const IDENTIFIER: &'static str = "PROBE-ORDER.001";
    type Declaration = OrderDeclaration;

    fn of(content: &ProbeCommand) -> bool {
        matches!(content, ProbeCommand::Order(_))
    }

    fn apply(
        access: &mut Access<'_, '_, OrderDeclaration, ProbeCommand>,
        command: &StoredCommand<ProbeCommand>,
    ) {
        count_applied();
        if let ProbeCommand::Order(target) = command.content {
            access.set::<RewindPending>(Owner::Match, true);
            access.set::<RewindTarget>(Owner::Match, target);
        }
    }
}

sim::declaration! {
    struct ArrivalDeclaration {
        reads: [Replaying],
        changes: [],
    }
}

/// Stands in the place of the network: in `step_work` of the tick and in the kind of tick that a
/// case states, the commands of that moment reach the server, which keeps them waiting. It
/// changes no state value.
struct ArrivalProbe;

impl StepRule<ProbeCommand> for ArrivalProbe {
    const IDENTIFIER: &'static str = "PROBE-ARRIVAL.001";
    const STEP: Step = Step::Work;
    type Declaration = ArrivalDeclaration;

    fn evaluate(access: &mut Access<'_, '_, ArrivalDeclaration, ProbeCommand>) {
        let tick = access.tick_number();
        let replayed = access
            .get::<Replaying>(Owner::Match)
            .copied()
            .unwrap_or(false);
        let arrived: Vec<Arrival<ProbeCommand>> = PLANNED.with(|planned| {
            let mut planned = planned.borrow_mut();
            let (now, later): (Vec<Planned>, Vec<Planned>) = planned
                .drain(..)
                .partition(|plan| plan.tick == tick && plan.replayed == replayed);
            *planned = later;
            now.into_iter().map(|plan| plan.arrival).collect()
        });
        WAITING.with(|waiting| waiting.borrow_mut().extend(arrived));
    }
}

sim::declaration! {
    pub struct DrawDeclaration {
        reads: [ProbeValue],
        changes: [ProbeValue],
    }
}

/// The first probe of the base match, in `step_work`: in every tick it makes one draw below 1000
/// (F-TICK.025) and adds the number to `probe.value`.
pub struct DrawProbe;

impl StepRule<ProbeCommand> for DrawProbe {
    const IDENTIFIER: &'static str = "PROBE-DRAW.001";
    const STEP: Step = Step::Work;
    type Declaration = DrawDeclaration;

    fn evaluate(access: &mut Access<'_, '_, DrawDeclaration, ProbeCommand>) {
        let number = access.draw_below(whole(1000));
        if let Some(value) = access.change::<ProbeValue>(Owner::Match) {
            *value = *value + number;
        }
    }
}

sim::declaration! {
    pub struct ThingsDeclaration {
        reads: [NextIdentifier],
        changes: [ProbeThingValue, NextIdentifier],
    }
}

/// The second probe of the base match, in `step_work`: it creates a probe thing with the
/// `probe.thing_value` 30 in the tick 3 and one with 140 in the tick 14, removes the thing with the
/// identifier 1 in the tick 18, and creates a probe thing with 220 in the tick 22.
pub struct ThingsProbe;

impl StepRule<ProbeCommand> for ThingsProbe {
    const IDENTIFIER: &'static str = "PROBE-THINGS.001";
    const STEP: Step = Step::Work;
    type Declaration = ThingsDeclaration;

    fn evaluate(access: &mut Access<'_, '_, ThingsDeclaration, ProbeCommand>) {
        match access.tick_number().get() {
            3 => {
                access.create::<ProbeThingValue>(whole(30));
            }
            14 => {
                access.create::<ProbeThingValue>(whole(140));
            }
            18 => {
                access.remove::<ProbeThingValue>(whole(1));
            }
            22 => {
                access.create::<ProbeThingValue>(whole(220));
            }
            _ => {}
        }
    }
}

sim::declaration! {
    pub struct LedgerDeclaration {
        reads: [ProbeLedgerValue],
        changes: [ProbeLedgerValue],
    }
}

/// The third probe of the base match, in `step_control`: it raises `probe.ledger_value` by 1 in
/// every tick.
pub struct LedgerProbe;

impl StepRule<ProbeCommand> for LedgerProbe {
    const IDENTIFIER: &'static str = "PROBE-LEDGER.001";
    const STEP: Step = Step::Control;
    type Declaration = LedgerDeclaration;

    fn evaluate(access: &mut Access<'_, '_, LedgerDeclaration, ProbeCommand>) {
        if let Some(value) = access.change::<ProbeLedgerValue>(Owner::Match) {
            *value = *value + Whole::ONE;
        }
    }
}

pub const DRAW_PROBE: Rule<World, ProbeCommand> = step_rule::<DrawProbe, ProbeCommand>();
pub const THINGS_PROBE: Rule<World, ProbeCommand> = step_rule::<ThingsProbe, ProbeCommand>();
pub const LEDGER_PROBE: Rule<World, ProbeCommand> = step_rule::<LedgerProbe, ProbeCommand>();

/// The rules that every match of a case holds: the rules of the three kinds of probe commands and
/// the probe that stands in the place of the network.
const COMMON_RULES: [Rule<World, ProbeCommand>; 4] = [
    command_rule::<AddRule, ProbeCommand>(),
    command_rule::<CreateRule, ProbeCommand>(),
    command_rule::<OrderRule, ProbeCommand>(),
    step_rule::<ArrivalProbe, ProbeCommand>(),
];

/// The start of a case.
pub struct Start {
    /// The count of players.
    pub players: i64,
    /// The parameters of the snapshots.
    pub parameters: SnapshotParameters,
    /// The registry entries of the probe collections that the case names.
    pub more: Vec<RegistryEntry>,
    /// The probes of the case.
    pub rules: Vec<Rule<World, ProbeCommand>>,
    /// The value of `sim.tick` at the end of match setup.
    pub sim_tick: i64,
}

impl Start {
    /// The start of a case that states no other value (section 9, "The start of a case"): 2
    /// players, the small test parameter file, no probe.
    pub fn small() -> Start {
        Start {
            players: crate::state_probes::PLAYERS,
            parameters: small(),
            more: Vec::new(),
            rules: Vec::new(),
            sim_tick: 0,
        }
    }

    /// The same start with the probes `rules`.
    pub fn with_rules(mut self, rules: &[Rule<World, ProbeCommand>]) -> Start {
        self.rules.extend_from_slice(rules);
        self
    }

    /// Match setup: the world state and the tick loop of the case, and, as its last act, the full
    /// snapshot of F-SNAP.005 and the saved copy of the tick 0.
    pub fn game(self) -> Game {
        PLANNED.with(|planned| planned.borrow_mut().clear());
        WAITING.with(|waiting| waiting.borrow_mut().clear());
        APPLIED.with(|applied| applied.set(0));
        let players = Whole::new(self.players);
        let mut more = self.more;
        more.extend_from_slice(sim::snapshot::ENTRIES);
        let world = World::for_match(&case_registry(&more), players);
        let random = RandomState::of_value(RANDOM_STATE).unwrap();
        let mut tick_loop = TickLoop::new(TickParameters::BASE, players, random);
        let mut values = tick_loop.reversible();
        values.tick = Whole::new(self.sim_tick);
        tick_loop.restore(values);
        let mut rules = self.rules;
        rules.extend_from_slice(&COMMON_RULES);
        let schedule = Schedule::new(rules).unwrap();
        let snapshots = Snapshots::at_match_setup(self.parameters, &world, &tick_loop);
        let mut copies = BTreeMap::new();
        copies.insert(0, State::of_match(&world, &tick_loop));
        Game {
            world,
            tick_loop,
            schedule,
            snapshots,
            copies,
            replayed_ticks: 0,
            rejected: 0,
            before_replay: Vec::new(),
            results: Vec::new(),
            reading: RewindReading::NotPending,
        }
    }
}

/// The base match of section 9 with the command of the kind `order` of the tick 27 whose content
/// is `order`, or without that command.
pub fn base_match(order: Option<i64>) -> Game {
    let mut game = Start::small()
        .with_rules(&[DRAW_PROBE, THINGS_PROBE, LEDGER_PROBE])
        .game();
    game.recording(25, 0, 1, ProbeCommand::Add(whole(1000)));
    game.recording(12, 1, 0, ProbeCommand::Add(whole(5)));
    if let Some(target) = order {
        game.recording(27, 1, 1, ProbeCommand::Order(whole(target)));
    }
    game.recording(17, 0, 0, ProbeCommand::Add(whole(100)));
    game
}

/// A match of a case: the world state, the tick loop, the snapshots, and what the server program
/// and the test keep beside them.
pub struct Game {
    pub world: World,
    pub tick_loop: TickLoop<ProbeCommand>,
    pub schedule: Schedule<World, ProbeCommand>,
    pub snapshots: Snapshots<ProbeCommand>,
    /// The saved copies, by tick number.
    copies: BTreeMap<i64, State>,
    /// replayed_ticks of section 9.
    pub replayed_ticks: i128,
    /// commands_rejected of section 9: the commands of clients rejected by part (a) of
    /// F-SNAP.021.
    pub rejected: i128,
    /// The commands that reach the server after F-SNAP.019 and before the first replayed tick.
    pub before_replay: Vec<Arrival<ProbeCommand>>,
    /// The results of the commands that waited, taken after the last tick.
    pub results: Vec<Result<(), WaitingRejection>>,
    /// What the reading of F-SNAP.009 found after the last tick.
    pub reading: RewindReading,
}

impl Game {
    /// A command reaches the server while `sim.tick` has the tick number `tick` is computed, in
    /// `step_work` of a replayed tick if `replayed` is true and of a tick that is not replayed
    /// otherwise.
    pub fn plan(&mut self, tick: i64, replayed: bool, arrival: Arrival<ProbeCommand>) {
        PLANNED.with(|planned| {
            planned.borrow_mut().push(Planned {
                tick: whole(tick),
                replayed,
                arrival,
            })
        });
    }

    /// The server receives `arrival` between two ticks (F-TICK.034).
    pub fn receive(&mut self, arrival: Arrival<ProbeCommand>) -> Result<(), Rejection> {
        self.tick_loop.receive(arrival)
    }

    /// The server receives a probe command of a match recording; the test asserts that it is
    /// stored.
    pub fn recording(&mut self, stamp: i64, player: i64, arrival: i64, content: ProbeCommand) {
        let command = StoredCommand {
            stamp: whole(stamp),
            player: whole(player),
            arrival: whole(arrival),
            content,
        };
        assert_eq!(self.receive(Arrival::FromRecording(command)), Ok(()));
    }

    /// The server receives a probe command from the client of `player`.
    pub fn client(&mut self, player: i64, content: ProbeCommand) {
        let arrival = Arrival::FromClient {
            player: whole(player),
            content,
        };
        assert_eq!(self.receive(arrival), Ok(()));
    }

    /// Computes the next tick, which is not a replayed tick, with `step_snapshot`, and makes the
    /// saved copy of that tick. Returns true if a snapshot was saved in it.
    pub fn compute(&mut self) -> bool {
        let saved = self
            .snapshots
            .compute_tick(&mut self.world, &mut self.tick_loop, &self.schedule);
        self.copies.insert(
            self.tick_loop.tick().get(),
            State::of_match(&self.world, &self.tick_loop),
        );
        saved
    }

    /// The acts of the server after a tick that is not a replayed tick (N-SERVER.012, parts (e)
    /// and (f)): the reading of F-SNAP.009 and the rewind with its replayed ticks, and then the
    /// commands that waited (F-SNAP.021).
    /// Rule: F-SNAP.009, F-SNAP.014, F-SNAP.020, F-SNAP.021
    pub fn after_tick(&mut self) {
        let reading = self
            .snapshots
            .read_rewind(&mut self.world, &mut self.tick_loop);
        if reading.carried_out() {
            let arrived = std::mem::take(&mut self.before_replay);
            WAITING.with(|waiting| waiting.borrow_mut().extend(arrived));
        }
        while self
            .snapshots
            .replay_tick(&mut self.world, &mut self.tick_loop, &self.schedule)
        {
            self.replayed_ticks += 1;
        }
        assert!(self.snapshots.end_rewind(&mut self.world, &self.tick_loop));
        let waiting = WAITING.with(|waiting| std::mem::take(&mut *waiting.borrow_mut()));
        self.results = reading.receive_waiting(&mut self.tick_loop, waiting);
        self.rejected += crate::support::count(
            self.results
                .iter()
                .filter(|result| **result == Err(WaitingRejection::RewindCarriedOut))
                .count(),
        );
        self.reading = reading;
    }

    /// Computes one tick and the acts of the server after it. Returns true if a snapshot was saved
    /// in the tick.
    pub fn tick(&mut self) -> bool {
        let saved = self.compute();
        self.after_tick();
        saved
    }

    /// Computes `count` ticks, each with the acts of the server after it.
    pub fn run(&mut self, count: usize) {
        for _ in 0..count {
            self.tick();
        }
    }

    /// Computes ticks until `sim.tick` equals `tick`.
    pub fn run_to(&mut self, tick: i64) {
        while self.tick_loop.tick().get() < tick {
            self.tick();
        }
    }

    /// The count of commands applied since the start.
    pub fn applied(&self) -> usize {
        APPLIED.with(Cell::get)
    }

    /// `sim.tick`.
    pub fn sim_tick(&self) -> i128 {
        i128::from(self.tick_loop.tick().get())
    }

    /// The whole number of the state value `V` of the match.
    fn whole_of<V: sim::state::StateValue<Data = Whole>>(&self) -> i128 {
        i128::from(
            self.world
                .get::<V>(Owner::Match)
                .expect("the state entry exists")
                .get(),
        )
    }

    /// `probe.value`.
    pub fn probe_value(&self) -> i128 {
        self.whole_of::<ProbeValue>()
    }

    /// `probe.ledger_value`.
    pub fn ledger_value(&self) -> i128 {
        self.whole_of::<ProbeLedgerValue>()
    }

    /// `state.next_identifier`.
    pub fn next_identifier(&self) -> i128 {
        self.whole_of::<NextIdentifier>()
    }

    /// `snapshot.rewind_target`.
    pub fn rewind_target(&self) -> i128 {
        self.whole_of::<RewindTarget>()
    }

    /// `snapshot.rewind_pending`, as 1 or 0.
    pub fn rewind_pending(&self) -> i128 {
        i128::from(*self.world.get::<RewindPending>(Owner::Match).unwrap())
    }

    /// `snapshot.replaying`, as 1 or 0.
    pub fn replaying(&self) -> i128 {
        i128::from(*self.world.get::<Replaying>(Owner::Match).unwrap())
    }

    /// `snapshot.rewinds`.
    pub fn rewinds(&self) -> Vec<RecordedRewind> {
        self.world
            .get::<RecordedRewinds>(Owner::Match)
            .unwrap()
            .iter()
            .copied()
            .collect()
    }

    /// rewinds_carried_out of section 9: the count of pairs of `snapshot.rewinds`.
    pub fn rewinds_carried_out(&self) -> i128 {
        crate::support::count(self.rewinds().len())
    }

    /// The identifiers of the probe things that exist, in ascending order.
    pub fn things(&self) -> Vec<Whole> {
        self.world.things::<ProbeThingValue>()
    }

    /// The `probe.thing_value` of the thing with the identifier `identifier`.
    pub fn thing_value(&self, identifier: Whole) -> i128 {
        i128::from(
            self.world
                .get::<ProbeThingValue>(Owner::Thing(identifier))
                .expect("the thing exists")
                .get(),
        )
    }

    /// The identifier of the probe thing whose `probe.thing_value` is `value`.
    pub fn thing_with_value(&self, value: i64) -> i128 {
        let found: Vec<Whole> = self
            .things()
            .into_iter()
            .filter(|identifier| self.thing_value(*identifier) == i128::from(value))
            .collect();
        assert_eq!(found.len(), 1, "things with the value {value}: {found:?}");
        i128::from(found[0].get())
    }

    /// 1 if a thing with the identifier `identifier` exists, 0 if not.
    pub fn exists(&self, identifier: i64) -> i128 {
        i128::from(self.world.exists(whole(identifier)))
    }

    /// `command.stored`.
    pub fn stored(&self) -> &[StoredCommand<ProbeCommand>] {
        self.tick_loop.stored()
    }

    /// `snapshot.discarded_commands`.
    pub fn discarded(&self) -> &[DiscardedCommand<ProbeCommand>] {
        self.snapshots.discarded()
    }

    /// `command.arrival_count` of `player`.
    pub fn arrival_count(&self, player: i64) -> i128 {
        i128::from(self.tick_loop.arrival_count(whole(player)).unwrap().get())
    }

    /// The tick numbers of the snapshots of `snapshot.stored`, in their order.
    pub fn snapshot_ticks(&self) -> Vec<i128> {
        self.snapshots
            .stored()
            .iter()
            .map(|snapshot| i128::from(snapshot.tick().get()))
            .collect()
    }

    /// The tick number of the oldest snapshot.
    pub fn oldest_snapshot(&self) -> i128 {
        self.snapshot_ticks()[0]
    }

    /// The tick number of the last snapshot.
    pub fn last_snapshot(&self) -> i128 {
        *self.snapshot_ticks().last().unwrap()
    }

    /// The position in `snapshot.stored` of the snapshot with the tick number `tick`.
    pub fn snapshot_index(&self, tick: i64) -> usize {
        self.snapshots
            .stored()
            .iter()
            .position(|snapshot| snapshot.tick() == whole(tick))
            .unwrap_or_else(|| panic!("no snapshot of the tick {tick}"))
    }

    /// The reversible state at this moment.
    pub fn state(&self) -> State {
        State::of_match(&self.world, &self.tick_loop)
    }

    /// The saved copy of the tick `tick`.
    pub fn copy(&self, tick: i64) -> &State {
        self.copies
            .get(&tick)
            .unwrap_or_else(|| panic!("no saved copy of the tick {tick}"))
    }

    /// reversible_state_differences of section 9: the count of state entries that the saved copy
    /// of the tick `tick` or the reversible state holds and that the other lacks or holds with
    /// another value (F-SNAP.024).
    pub fn differences_to_copy(&self, tick: i64) -> i128 {
        crate::support::count(self.copy(tick).differences(&self.state()))
    }
}
