//! The steps of a tick (F-TICK.009 to F-TICK.022), the rules that a tick evaluates, and their
//! order within a step (F-TICK.023) and for one command (F-TICK.010).

use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;

use super::command::StoredCommand;
use super::tick_loop::Pass;

/// The steps of a tick, in the order in which a tick evaluates them (F-TICK.009). A rule that is
/// evaluated in a tick names its step (F-TICK.022); no rule changes a state value outside a step,
/// except the receiving of a command between two ticks, match setup, the restoring of a snapshot
/// and the acts of the server that F-SETUP.045, F-SETUP.046, F-SETUP.047, F-SETUP.049 and
/// F-SETUP.051 state.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Step {
    /// The commands of the players are applied (F-TICK.010).
    Commands,
    /// Units, workers, spies and buildings choose a target, a path or a piece of work without a
    /// new command, and the under-attack state of each player is set; no position, hit points
    /// or stock of a resource changes (F-TICK.011).
    Behaviour,
    /// Positions change, and stopped movements stop (F-TICK.012).
    Movement,
    /// Work and its timers advance (F-TICK.013).
    Work,
    /// Hit points change by an action of a unit or a building (F-TICK.014).
    Combat,
    /// The terrain changes without the direct work of a worker (F-TICK.015).
    Terrain,
    /// Water changes (F-TICK.016).
    Water,
    /// Units and structures whose hit points are 0 leave the world (F-TICK.017).
    Removal,
    /// The standing of the players is counted (F-TICK.018).
    Control,
    /// What each player sees is brought up to date (F-TICK.019).
    Sight,
    /// `sim.tick` rises by 1; no other rule is evaluated (F-TICK.020).
    Count,
    /// The server saves a snapshot; no rule changes a value of the reversible state
    /// (F-TICK.021).
    Snapshot,
}

impl Step {
    /// All steps of a tick, in their order (F-TICK.009, F-TICK.022).
    pub const ALL: &'static [Step] = &[
        Step::Commands,
        Step::Behaviour,
        Step::Movement,
        Step::Work,
        Step::Combat,
        Step::Terrain,
        Step::Water,
        Step::Removal,
        Step::Control,
        Step::Sight,
        Step::Count,
        Step::Snapshot,
    ];

    /// The name of the step, as the rules write it.
    /// Rule: F-TICK.009, F-TICK.010, F-TICK.011, F-TICK.012, F-TICK.013, F-TICK.014, F-TICK.015, F-TICK.016, F-TICK.017, F-TICK.018, F-TICK.019, F-TICK.020, F-TICK.021, F-TICK.022
    pub const fn name(self) -> &'static str {
        match self {
            Step::Commands => "step_commands",
            Step::Behaviour => "step_behaviour",
            Step::Movement => "step_movement",
            Step::Work => "step_work",
            Step::Combat => "step_combat",
            Step::Terrain => "step_terrain",
            Step::Water => "step_water",
            Step::Removal => "step_removal",
            Step::Control => "step_control",
            Step::Sight => "step_sight",
            Step::Count => "step_count",
            Step::Snapshot => "step_snapshot",
        }
    }

    /// The place of the step in [`Step::ALL`], counted from 0.
    pub const fn index(self) -> usize {
        self as usize
    }
}

/// The identifier of a rule: its system identifier and its number, as `F-TICK.003`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RuleId {
    system: &'static str,
    number: u32,
}

const RULE_NUMBER_SEPARATOR: u8 = b'.';
const ZERO_DIGIT: u8 = b'0';
const NINE_DIGIT: u8 = b'9';
const DECIMAL_BASE: u32 = 10;

impl RuleId {
    /// The identifier of the text `text`, a system identifier, a dot and a number. A text in
    /// another form stops the build where a constant names it.
    pub const fn of_text(text: &'static str) -> RuleId {
        let bytes = text.as_bytes();
        let mut separator = 0;
        while separator < bytes.len() && bytes[separator] != RULE_NUMBER_SEPARATOR {
            separator += 1;
        }
        if separator == 0 || separator + 1 >= bytes.len() {
            panic!("a rule identifier is a system identifier, a dot and a number");
        }
        let mut number: u32 = 0;
        let mut index = separator + 1;
        while index < bytes.len() {
            let byte = bytes[index];
            if byte < ZERO_DIGIT || byte > NINE_DIGIT {
                panic!("the number of a rule identifier holds a character that is no digit");
            }
            number = number * DECIMAL_BASE + (byte - ZERO_DIGIT) as u32;
            index += 1;
        }
        let (system, _) = text.split_at(separator);
        RuleId { system, number }
    }

    /// The system identifier, as `F-TICK`.
    pub const fn system(self) -> &'static str {
        self.system
    }

    /// The number of the rule within its system.
    pub const fn number(self) -> u32 {
        self.number
    }

    /// The order of two identifiers: first by system identifier, compared character by
    /// character by character code, then by the number of the rule.
    /// Rule: F-TICK.023
    pub const fn compare(self, other: RuleId) -> Ordering {
        let first = self.system.as_bytes();
        let second = other.system.as_bytes();
        let mut index = 0;
        while index < first.len() && index < second.len() {
            if first[index] != second[index] {
                return if first[index] < second[index] {
                    Ordering::Less
                } else {
                    Ordering::Greater
                };
            }
            index += 1;
        }
        if first.len() != second.len() {
            return if first.len() < second.len() {
                Ordering::Less
            } else {
                Ordering::Greater
            };
        }
        if self.number < other.number {
            Ordering::Less
        } else if self.number > other.number {
            Ordering::Greater
        } else {
            Ordering::Equal
        }
    }

    /// True if the two identifiers are equal.
    const fn same(self, other: RuleId) -> bool {
        matches!(self.compare(other), Ordering::Equal)
    }
}

impl PartialOrd for RuleId {
    fn partial_cmp(&self, other: &RuleId) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for RuleId {
    /// Rule: F-TICK.023
    fn cmp(&self, other: &RuleId) -> Ordering {
        self.compare(*other)
    }
}

/// The ticks in which a rule is evaluated.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ticks {
    /// Every tick.
    Every,
    /// Update ticks only, as the rules of water flow and of terrain settling (F-TICK.027). In
    /// every other tick the rule is not evaluated and changes no state value; it keeps its place
    /// in the order of its step, so that its followers keep theirs (F-TICK.023).
    UpdateOnly,
}

/// What a rule does when it is evaluated.
pub enum Evaluation<W, C> {
    /// A rule of a step other than `step_commands`: it is evaluated once in its step.
    Step(fn(&mut Pass<'_, W, C>)),
    /// A rule of `step_commands`: it is evaluated once for each command of which it is a rule,
    /// that is each command whose content `of` accepts (F-TICK.010).
    Command {
        of: fn(&C) -> bool,
        apply: fn(&mut Pass<'_, W, C>, &StoredCommand<C>),
    },
}

impl<W, C> Clone for Evaluation<W, C> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<W, C> Copy for Evaluation<W, C> {}

/// A rule that a tick evaluates: its identifier, its step, the rule of the same step that it
/// follows, if any (F-TICK.023, F-TICK.010), the ticks in which it is evaluated, and what it
/// does. A probe is a rule that exists only in a test (`F1-numbers-time-jobs.md`, section 9).
pub struct Rule<W, C> {
    identifier: RuleId,
    step: Step,
    follows: Option<RuleId>,
    ticks: Ticks,
    probe: bool,
    evaluation: Evaluation<W, C>,
}

impl<W, C> Clone for Rule<W, C> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<W, C> Copy for Rule<W, C> {}

impl<W, C> Rule<W, C> {
    /// A rule of `step` other than `step_commands`, evaluated in every tick and following no
    /// rule.
    pub const fn in_step(
        identifier: RuleId,
        step: Step,
        evaluate: fn(&mut Pass<'_, W, C>),
    ) -> Rule<W, C> {
        Rule {
            identifier,
            step,
            follows: None,
            ticks: Ticks::Every,
            probe: false,
            evaluation: Evaluation::Step(evaluate),
        }
    }

    /// A rule of `step_commands`: a rule of each command whose content `of` accepts.
    pub const fn of_command(
        identifier: RuleId,
        of: fn(&C) -> bool,
        apply: fn(&mut Pass<'_, W, C>, &StoredCommand<C>),
    ) -> Rule<W, C> {
        Rule {
            identifier,
            step: Step::Commands,
            follows: None,
            ticks: Ticks::Every,
            probe: false,
            evaluation: Evaluation::Command { of, apply },
        }
    }

    /// The same rule, whose statement names `leader` as the rule that it follows.
    pub const fn following(self, leader: RuleId) -> Rule<W, C> {
        Rule {
            follows: Some(leader),
            ..self
        }
    }

    /// The same rule, evaluated in update ticks only (F-TICK.027).
    pub const fn in_update_ticks_only(self) -> Rule<W, C> {
        Rule {
            ticks: Ticks::UpdateOnly,
            ..self
        }
    }

    /// The same rule as a probe, which exists only in a test. A probe may stand in `step_count`,
    /// after F-TICK.001, and in `step_commands` as a rule of no command, before the commands.
    pub const fn as_probe(self) -> Rule<W, C> {
        Rule {
            probe: true,
            ..self
        }
    }

    pub const fn identifier(&self) -> RuleId {
        self.identifier
    }

    pub const fn step(&self) -> Step {
        self.step
    }

    pub const fn follows(&self) -> Option<RuleId> {
        self.follows
    }

    pub const fn ticks(&self) -> Ticks {
        self.ticks
    }

    pub const fn is_probe(&self) -> bool {
        self.probe
    }

    pub const fn evaluation(&self) -> Evaluation<W, C> {
        self.evaluation
    }
}

/// Why the build fails for the rules of a program.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ScheduleFailure {
    /// The rule is a follower of itself through one or more rules (F-TICK.023, F-TICK.010).
    FollowerOfItself(RuleId),
    /// Two rules have the same identifier, so that the order of F-TICK.023 cannot tell them
    /// apart.
    SameIdentifier(RuleId),
    /// A rule other than a probe stands in `step_count`, in which only F-TICK.001 is evaluated
    /// (F-TICK.020).
    RuleInStepCount(RuleId),
    /// A rule of `step_commands` is no rule of a command, or a rule of a command stands in
    /// another step (F-TICK.010).
    WrongEvaluation(RuleId),
}

impl ScheduleFailure {
    /// The statement of the failure, with the rule that states it, as the build reports it.
    pub const fn statement(self) -> &'static str {
        match self {
            ScheduleFailure::FollowerOfItself(_) => {
                "F-TICK.023: a rule is a follower of itself through one or more rules, so the \
                 build fails and produces no program"
            }
            ScheduleFailure::SameIdentifier(_) => {
                "F-TICK.023: two rules have the same identifier, so their order cannot be \
                 formed and the build produces no program"
            }
            ScheduleFailure::RuleInStepCount(_) => {
                "F-TICK.020: a rule other than F-TICK.001 stands in step_count, so the build \
                 produces no program"
            }
            ScheduleFailure::WrongEvaluation(_) => {
                "F-TICK.010: a rule of step_commands is no rule of a command, or a rule of a \
                 command stands in another step, so the build produces no program"
            }
        }
    }
}

/// Stops the build with the statement of the failure if `result` is a failure. The compiler
/// evaluates it for the constant item that [`rules_of_program!`](crate::rules_of_program)
/// declares, so that a program whose rules [`check_rules`] rejects fails its build and produces
/// no program.
/// Rule: F-TICK.010, F-TICK.020, F-TICK.023
pub const fn stop_build(result: Result<(), ScheduleFailure>) {
    if let Err(failure) = result {
        panic!("{}", failure.statement());
    }
}

/// Declares the rules of a program as a constant table, and a constant item that the compiler
/// evaluates while it builds the program: the item runs [`check_rules`] on the table, and a
/// failure stops the build, which then produces no program (F-TICK.023, F-TICK.010,
/// F-TICK.020). The program gives the table to [`Schedule::new`] with `NAME.to_vec()`.
///
/// ```ignore
/// sim::rules_of_program! {
///     pub const RULES: [Rule<World, Content>] = [
///         Rule::in_step(RuleId::of_text("W-WATER.014"), Step::Water, flow),
///     ];
/// }
/// ```
#[macro_export]
macro_rules! rules_of_program {
    (
        $(#[$attribute:meta])*
        $visibility:vis const $name:ident: [Rule<$world:ty, $content:ty>] = [
            $($rule:expr),* $(,)?
        ];
    ) => {
        $(#[$attribute])*
        $visibility const $name: &[$crate::tick::Rule<$world, $content>] = &[$($rule),*];
        const _: () = $crate::tick::stop_build($crate::tick::check_rules($name));
    };
}

/// The index of the rule of the same step as `rules[index]` whose identifier the rule names as
/// the rule that it follows; `None` if it follows no rule of its step.
/// Rule: F-TICK.010, F-TICK.023
const fn leader_of<W, C>(rules: &[Rule<W, C>], index: usize) -> Option<usize> {
    let rule = &rules[index];
    let leader = match rule.follows {
        Some(leader) => leader,
        None => return None,
    };
    let mut other = 0;
    while other < rules.len() {
        if other != index
            && rules[other].identifier.same(leader)
            && rules[other].step.index() == rule.step.index()
        {
            return Some(other);
        }
        other += 1;
    }
    None
}

/// Checks the rules of a program as the build does. The build fails and produces no program if
/// a rule is a follower of itself through one or more rules (F-TICK.023), if two rules have the
/// same identifier, if a rule other than a probe stands in `step_count` (F-TICK.020), if a rule
/// of `step_commands` other than a probe is no rule of a command (F-TICK.010), or if a rule of a
/// command stands in another step. The compiler evaluates it for the rules of a program that
/// [`rules_of_program!`](crate::rules_of_program) declares, and [`stop_build`] turns a failure
/// into a failure of the build.
/// Rule: F-TICK.010, F-TICK.020, F-TICK.023
pub const fn check_rules<W, C>(rules: &[Rule<W, C>]) -> Result<(), ScheduleFailure> {
    let mut index = 0;
    while index < rules.len() {
        let rule = &rules[index];
        let mut other = index + 1;
        while other < rules.len() {
            if rules[other].identifier.same(rule.identifier) {
                return Err(ScheduleFailure::SameIdentifier(rule.identifier));
            }
            other += 1;
        }
        if matches!(rule.step, Step::Count) && !rule.probe {
            return Err(ScheduleFailure::RuleInStepCount(rule.identifier));
        }
        // A probe of a test may stand in `step_commands` as a rule of no command; it is then
        // evaluated once in that step, before the commands.
        let of_command = matches!(rule.evaluation, Evaluation::Command { .. });
        let in_step_commands = matches!(rule.step, Step::Commands);
        if of_command != in_step_commands && !(rule.probe && in_step_commands) {
            return Err(ScheduleFailure::WrongEvaluation(rule.identifier));
        }
        // Following the leaders from the rule either ends at a rule that follows no rule of its
        // step, or comes back to the rule within as many steps as there are rules.
        let mut current = leader_of(rules, index);
        let mut walked = 0;
        while walked < rules.len() {
            match current {
                Some(leader) => {
                    if leader == index {
                        return Err(ScheduleFailure::FollowerOfItself(rule.identifier));
                    }
                    current = leader_of(rules, leader);
                }
                None => break,
            }
            walked += 1;
        }
        index += 1;
    }
    Ok(())
}

/// The rules of a program with their order: for each step the indexes of its rules in the order
/// of evaluation.
pub struct Schedule<W, C> {
    rules: Vec<Rule<W, C>>,
    orders: Vec<Vec<usize>>,
}

impl<W, C> Schedule<W, C> {
    /// The rules in the order of evaluation. Within one step, the rules that are followers of no
    /// rule come in ascending order of their identifiers, and directly after a rule come its
    /// followers in ascending order of their identifiers, each together with its own followers
    /// before the next (F-TICK.023). The rules of `step_commands` of every kind of command have
    /// this one order too (F-TICK.010). The order does not depend on the order in which the
    /// rules are given. A program gives the table that
    /// [`rules_of_program!`](crate::rules_of_program) declares, whose check has passed while the
    /// program was built; for rules that are formed while a test runs, the function returns the
    /// failure that [`check_rules`] finds.
    /// Rule: F-TICK.010, F-TICK.023
    pub fn new(rules: Vec<Rule<W, C>>) -> Result<Schedule<W, C>, ScheduleFailure> {
        check_rules(&rules)?;
        let leaders: Vec<Option<usize>> = (0..rules.len())
            .map(|index| leader_of(&rules, index))
            .collect();
        let by_identifier = |indexes: &mut Vec<usize>| {
            indexes.sort_by(|first, second| {
                rules[*first].identifier.compare(rules[*second].identifier)
            });
        };
        let mut orders = vec![Vec::new(); Step::ALL.len()];
        for step in Step::ALL {
            let mut roots: Vec<usize> = (0..rules.len())
                .filter(|index| rules[*index].step == *step && leaders[*index].is_none())
                .collect();
            by_identifier(&mut roots);
            // A depth-first walk: a rule, then each of its followers with its own followers.
            let mut pending: Vec<usize> = roots.into_iter().rev().collect();
            let order = &mut orders[step.index()];
            while let Some(index) = pending.pop() {
                order.push(index);
                let mut followers: Vec<usize> = (0..rules.len())
                    .filter(|other| leaders[*other] == Some(index))
                    .collect();
                by_identifier(&mut followers);
                pending.extend(followers.into_iter().rev());
            }
        }
        Ok(Schedule { rules, orders })
    }

    /// The rules of `step` in the order of evaluation.
    pub fn order(&self, step: Step) -> impl Iterator<Item = &Rule<W, C>> {
        self.orders[step.index()]
            .iter()
            .map(|index| &self.rules[*index])
    }
}
