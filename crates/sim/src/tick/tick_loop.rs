//! The tick loop: the state values of `F1-numbers-time-jobs.md`, section 4, the computing of one
//! tick, and the receiving of commands between two ticks.

use alloc::vec::Vec;
use core::marker::PhantomData;

use crate::num::{Fixed, Whole};

use super::command::{Arrival, CommandLedger, Rejection, StoredCommand};
use super::exact::Exact;
use super::parameters::TickParameters;
use super::random::RandomState;
use super::rule::{Evaluation, Schedule, Step, Ticks};
use super::time::is_update_tick;

/// The values of the tick loop that belong to the reversible state: `sim.tick` and
/// `random.state`. A snapshot holds them, and a rewind restores them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TickValues {
    pub tick: Whole,
    pub random: RandomState,
}

/// What a rule receives when it is evaluated: the world, the tick, and the random generator.
/// Through a pass a rule draws only by F-TICK.025 and F-TICK.036 (F-TICK.026). A pass gives no
/// access to the commands: no rule creates a command, and a command reaches the tick loop only
/// through [`TickLoop::receive`] between two ticks (F-TICK.034). `C` is the content of the
/// commands of the tick loop, the same type that a rule of a command receives.
pub struct Pass<'a, W, C> {
    /// The world state of the program that embeds the tick loop.
    pub world: &'a mut W,
    tick_number: Whole,
    sim_tick: Whole,
    step: Step,
    random: &'a mut RandomState,
    parameters: &'a TickParameters,
    content: PhantomData<fn() -> C>,
}

impl<W, C> Pass<'_, W, C> {
    /// The tick number of the tick that is computed.
    pub fn tick_number(&self) -> Whole {
        self.tick_number
    }

    /// The value of `sim.tick` when the rule is evaluated: the tick number minus 1 before
    /// `step_count`, the tick number in and after it (F-TICK.001).
    pub fn sim_tick(&self) -> Whole {
        self.sim_tick
    }

    /// The step in which the rule is evaluated.
    pub fn step(&self) -> Step {
        self.step
    }

    /// The parameters of the tick loop.
    pub fn parameters(&self) -> &TickParameters {
        self.parameters
    }

    /// A draw below the whole number `n` from the one `random.state`, at the moment at which the
    /// rule is evaluated.
    /// Rule: F-TICK.025, F-TICK.026
    pub fn draw_below(&mut self, n: Whole) -> Whole {
        self.random.draw_below(n, self.parameters.random())
    }

    /// A draw of a fraction from the one `random.state`, at the moment at which the rule is
    /// evaluated.
    /// Rule: F-TICK.026, F-TICK.036
    pub fn draw_fraction(&mut self) -> Fixed {
        self.random.draw_fraction(self.parameters.random())
    }
}

/// The tick loop of one match: the parameters, the count of players, the state values `sim.tick`
/// and `random.state` of the reversible state, and the state values `command.arrival_count` and
/// `command.stored` of the ledger. `C` is the content of a command. The world state, which the
/// rules change, is given to [`TickLoop::compute_tick`]. The commands that reach the server while
/// a tick is computed wait in the server program, outside this library: they are no state value
/// (N-SERVER.012).
pub struct TickLoop<C> {
    parameters: TickParameters,
    tick: Whole,
    random: RandomState,
    commands: CommandLedger<C>,
}

impl<C> TickLoop<C> {
    /// The tick loop after match setup: `sim.tick` 0, no stored command, the arrival count of
    /// each player 0 (F-SETUP.035), and `random.state` set to the seed (F-SETUP.012). The players
    /// are the player numbers from 0 to `player_count` minus 1.
    /// Rule: F-SETUP.035, F-SETUP.012
    pub fn new(parameters: TickParameters, player_count: Whole, seed: RandomState) -> TickLoop<C> {
        TickLoop {
            parameters,
            tick: Whole::ZERO,
            random: seed,
            commands: CommandLedger::new(player_count),
        }
    }

    /// The parameters of the tick loop.
    pub fn parameters(&self) -> &TickParameters {
        &self.parameters
    }

    /// The count of players of the match.
    pub fn player_count(&self) -> Whole {
        self.commands.player_count()
    }

    /// `sim.tick`, the count of ticks that the simulation has computed.
    /// Rule: F-TICK.001
    pub fn tick(&self) -> Whole {
        self.tick
    }

    /// The game time in seconds: `sim.tick` divided exactly by `sim.tick.rate`. No rule reads a
    /// clock.
    /// Rule: F-TICK.002
    pub fn game_time(&self) -> Exact {
        // The tick rate is at least 1 (F-TICK.035), and both parts fit 64 bits.
        Exact::of_whole(self.tick)
            .divided_by(Exact::of_whole(self.parameters.tick_rate()))
            .unwrap_or(Exact::ZERO)
    }

    /// `random.state`.
    pub fn random_state(&self) -> RandomState {
        self.random
    }

    /// The values of the reversible state that the tick loop holds.
    pub fn reversible(&self) -> TickValues {
        TickValues {
            tick: self.tick,
            random: self.random,
        }
    }

    /// Sets `sim.tick` and `random.state`, as the restoring of a snapshot does (F-SNAP.011:
    /// `sim.tick` then equals the tick number of that snapshot), and changes no value of the
    /// ledger. It is one of the four exceptions of F-TICK.022, the changes outside a step.
    /// Rule: F-TICK.022, F-SNAP.011
    pub fn restore(&mut self, values: TickValues) {
        self.tick = values.tick;
        self.random = values.random;
    }

    /// `command.arrival_count` of `player`; `None` for a number that is no player number of the
    /// match.
    pub fn arrival_count(&self, player: Whole) -> Option<Whole> {
        self.commands.arrival_count(player)
    }

    /// `command.stored`, in the order in which the server stored the commands.
    pub fn stored(&self) -> &[StoredCommand<C>] {
        self.commands.stored()
    }

    /// Removes from `command.stored` every command whose stamp is above `tick`, as a rewind to the
    /// tick number `tick` does (`F2-state-snapshots.md`), and returns the removed commands in the
    /// order that they had in `command.stored`. `command.arrival_count` does not change. Like the
    /// restoring of a snapshot, it is a change outside a step (F-TICK.022).
    /// Rule: F-SNAP.013
    pub fn remove_commands_after(&mut self, tick: Whole) -> Vec<StoredCommand<C>> {
        self.commands.remove_after(tick)
    }

    /// Receives a command between two ticks: a command of a client is stamped with `sim.tick`
    /// plus 1 and receives its arrival number (F-TICK.033, F-TICK.006); a command of a match
    /// recording keeps its numbers and is rejected if its stamp is not above `sim.tick` or its
    /// player number is no player number of the match (F-TICK.007). This is the only way in
    /// which a command reaches the tick loop, and it needs the tick loop, which
    /// [`TickLoop::compute_tick`] holds while a tick is computed: so the server receives a
    /// command only between two ticks. The server program holds a command that reaches it while
    /// a tick is computed, and receives the waiting commands with this function after
    /// `step_snapshot` of that tick has ended, in the order in which they reached it (F-TICK.034,
    /// act (f) of N-SERVER.012).
    /// Rule: F-TICK.005, F-TICK.006, F-TICK.007, F-TICK.033, F-TICK.034
    pub fn receive(&mut self, arrival: Arrival<C>) -> Result<(), Rejection> {
        match arrival {
            Arrival::FromClient { player, content } => self
                .commands
                .receive_from_client(self.tick, player, content),
            Arrival::FromRecording(command) => {
                self.commands.receive_from_recording(self.tick, command)
            }
        }
    }

    /// Computes one tick, the tick whose tick number is `sim.tick` plus 1: the steps of F-TICK.009
    /// one after another, each completely before the next, with the rules of `schedule` in the
    /// order of F-TICK.023; in `step_commands` the commands of `command.stored` whose stamp is
    /// the tick number, in the order of F-TICK.008, each with its rules in the order of
    /// F-TICK.010; in `step_count` the rise of `sim.tick` (F-TICK.001, F-TICK.020). A rule that
    /// is evaluated in update ticks only is left out in every other tick (F-TICK.027). The tick
    /// reads nothing but the state, the commands, the parameters and the world it is given: no
    /// clock, no file and no random source of the operating system (F-TICK.031).
    /// Rule: F-TICK.001, F-TICK.008, F-TICK.009, F-TICK.010, F-TICK.020, F-TICK.021, F-TICK.022, F-TICK.027, F-TICK.031
    pub fn compute_tick<W>(&mut self, schedule: &Schedule<W, C>, world: &mut W) {
        let tick_number = self.tick + Whole::ONE;
        let update = is_update_tick(tick_number, &self.parameters);
        for step in Step::ALL {
            let step = *step;
            match step {
                Step::Commands => {
                    // A probe of a test that is a rule of no command (`Rule::as_probe`).
                    self.evaluate_step(schedule, world, step, tick_number, update);
                    self.apply_commands(schedule, world, tick_number, update);
                }
                Step::Count => {
                    // F-TICK.001 is the one rule of this step; the probes of a test follow it.
                    self.tick = self.tick + Whole::ONE;
                    self.evaluate_step(schedule, world, step, tick_number, update);
                }
                _ => self.evaluate_step(schedule, world, step, tick_number, update),
            }
        }
    }

    /// Evaluates the rules of `step`, other than `step_commands`, in their order.
    /// Rule: F-TICK.023, F-TICK.027
    fn evaluate_step<W>(
        &mut self,
        schedule: &Schedule<W, C>,
        world: &mut W,
        step: Step,
        tick_number: Whole,
        update: bool,
    ) {
        for rule in schedule.order(step) {
            if matches!(rule.ticks(), Ticks::UpdateOnly) && !update {
                continue;
            }
            if let Evaluation::Step(evaluate) = rule.evaluation() {
                let mut pass = Pass {
                    world: &mut *world,
                    tick_number,
                    sim_tick: self.tick,
                    step,
                    random: &mut self.random,
                    parameters: &self.parameters,
                    content: PhantomData,
                };
                evaluate(&mut pass);
            }
        }
    }

    /// Applies the commands of the tick one after another, each completely before the next, in
    /// the order of F-TICK.008. For each command the rules of `step_commands` are evaluated in
    /// their one order, and a rule that is not a rule of the command is left out; a follower of
    /// such a rule keeps its place.
    /// Rule: F-TICK.008, F-TICK.010
    fn apply_commands<W>(
        &mut self,
        schedule: &Schedule<W, C>,
        world: &mut W,
        tick_number: Whole,
        update: bool,
    ) {
        let order = self.commands.order_of_tick(tick_number);
        let stored = self.commands.stored();
        for index in order {
            let command = &stored[index];
            for rule in schedule.order(Step::Commands) {
                if matches!(rule.ticks(), Ticks::UpdateOnly) && !update {
                    continue;
                }
                if let Evaluation::Command { of, apply } = rule.evaluation()
                    && of(&command.content)
                {
                    let mut pass = Pass {
                        world: &mut *world,
                        tick_number,
                        sim_tick: self.tick,
                        step: Step::Commands,
                        random: &mut self.random,
                        parameters: &self.parameters,
                        content: PhantomData,
                    };
                    apply(&mut pass, command);
                }
            }
        }
    }
}
