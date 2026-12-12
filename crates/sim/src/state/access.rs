//! What a rule receives when it is evaluated (F-STATE.003, F-STATE.015): an [`Access`] that gives
//! it the state values that its declaration names, the tick, the parameters and the random
//! generator, the events of the tick, and the walks of things, players and cells in their fixed
//! orders (F-STATE.009, F-STATE.011, F-STATE.014, F-STATE.016).
//!
//! A rule of the program is a type that implements [`StepRule`] or [`CommandRule`]; the functions
//! [`step_rule`] and [`command_rule`] make the [`Rule`] of the tick loop from it and check its
//! declaration (F-STATE.006, F-TICK.021). The compiler evaluates the check for every use of these
//! functions, in a constant or in a function, so that a failed check stops the build. The tick
//! loop gives a rule the world state as a [`WorldInTick`], through which only an [`Access`]
//! reaches a state value: a function that a program gives the tick loop without these two
//! functions reaches no value of the world state (F-STATE.015).

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::marker::PhantomData;
use core::ops::{Deref, DerefMut};

use crate::jobs::MapShape;
use crate::num::{Fixed, Whole};
use crate::tick::{Pass, Rule, RuleId, Step, StoredCommand, TickParameters};

use super::declaration::{Changes, Declaration, Reads, require_declaration};
use super::store::{Column, Event, World, WorldInTick};
use super::thing::{ChangesAll, ThingKind, ThingValues};
use super::value::{Cell, Owner, StateData, StateValue};
use super::values::{
    MapHeight, MapWidth, NextIdentifier, PlayerCount, RandomStateValue, ShortOddRows, SimTick,
};

/// What a rule receives when it is evaluated: the state values that its declaration `D` names,
/// and nothing else that outlives its evaluation (F-STATE.003, F-STATE.015). `C` is the content of
/// a command.
pub struct Access<'p, 'w, D: Declaration, C> {
    pass: &'p mut Pass<'w, WorldInTick, C>,
    rule: RuleId,
    declaration: PhantomData<D>,
}

impl<'p, 'w, D: Declaration, C> Access<'p, 'w, D, C> {
    fn new(pass: &'p mut Pass<'w, WorldInTick, C>, rule: RuleId) -> Access<'p, 'w, D, C> {
        Access {
            pass,
            rule,
            declaration: PhantomData,
        }
    }

    fn world(&self) -> &World {
        self.pass.world.world()
    }

    fn world_mut(&mut self) -> &mut World {
        self.pass.world.world_mut()
    }

    /// The identifier of the rule that is evaluated.
    pub fn rule(&self) -> RuleId {
        self.rule
    }

    /// The tick number of the tick that is computed: `sim.tick` plus 1 before `step_count`, and
    /// `sim.tick` in and after it (F-TICK.001). It is read from `sim.tick`, which the declaration
    /// names for reading.
    /// Rule: F-STATE.015, F-TICK.001
    pub fn tick_number(&self) -> Whole
    where
        D: Reads<SimTick>,
    {
        self.pass.tick_number()
    }

    /// The step in which the rule is evaluated.
    pub fn step(&self) -> Step {
        self.pass.step()
    }

    /// The parameters of the tick loop, which are no state values.
    pub fn parameters(&self) -> &TickParameters {
        self.pass.parameters()
    }

    /// `sim.tick`, which the declaration names for reading.
    /// Rule: F-STATE.015
    pub fn sim_tick(&self) -> Whole
    where
        D: Reads<SimTick>,
    {
        self.pass.sim_tick()
    }

    /// A draw below `n` (F-TICK.025); it reads and changes `random.state`, which the declaration
    /// names for both.
    /// Rule: F-STATE.015
    pub fn draw_below(&mut self, n: Whole) -> Whole
    where
        D: Reads<RandomStateValue> + Changes<RandomStateValue>,
    {
        self.pass.draw_below(n)
    }

    /// A draw of a fraction (F-TICK.036); it reads and changes `random.state`.
    /// Rule: F-STATE.015
    pub fn draw_fraction(&mut self) -> Fixed
    where
        D: Reads<RandomStateValue> + Changes<RandomStateValue>,
    {
        self.pass.draw_fraction()
    }

    /// The value of the state entry of `V` whose owner is `owner`, which the declaration names
    /// for reading; `None` if the world state holds no such entry.
    /// Rule: F-STATE.015
    pub fn get<V: StateValue>(&self, owner: Owner) -> Option<&V::Data>
    where
        D: Reads<V>,
    {
        self.world().get::<V>(owner)
    }

    /// Sets the state entry of `V` whose owner is `owner`, which the declaration names for
    /// changing. An entry of the match, of a player or of a cell is added if the world state
    /// lacks it; an entry of a thing is set only if the thing exists and holds an entry of `V`
    /// (F-STATE.010, F-STATE.013). A collection that replaces the earlier value is a new value
    /// for every walk of the earlier value (F-STATE.016). Returns true if the entry was set.
    /// Rule: F-STATE.015
    pub fn set<V: StateValue>(&mut self, owner: Owner, data: V::Data) -> bool
    where
        D: Changes<V>,
    {
        self.world_mut().set::<V>(owner, data)
    }

    /// The value of the state entry of `V` whose owner is `owner`, to read and change it; the
    /// declaration names `V` for reading and for changing. A collection that the rule puts in
    /// place of the value through it is a new value for every walk of the earlier value
    /// (F-STATE.016).
    /// Rule: F-STATE.015, F-STATE.016
    pub fn change<V: StateValue>(&mut self, owner: Owner) -> Option<Changing<'_, V::Data>>
    where
        D: Reads<V> + Changes<V>,
    {
        let data = self.world_mut().get_mut::<V>(owner)?;
        let count = data.hold();
        Some(Changing { data, count })
    }

    /// Creates a thing of the kind `K` whose state entries hold the values `data`, one for each
    /// state value of `K`, and returns its identifier: the value of `state.next_identifier`, which
    /// then rises by 1. If `state.next_identifier` equals the largest whole number, no thing is
    /// created, no state value changes, and the rest of the rule is evaluated (F-STATE.010). The
    /// declaration names every state value of `K` for changing.
    /// Rule: F-STATE.010, F-STATE.015
    pub fn create<K: ThingKind>(&mut self, data: <K::Values as ThingValues>::Data) -> Option<Whole>
    where
        D: ChangesAll<K::Values> + Reads<NextIdentifier> + Changes<NextIdentifier>,
    {
        self.world_mut().create::<K>(data)
    }

    /// Removes the thing of the kind `K` with the identifier `identifier`: every state entry whose
    /// owner is the thing leaves the reversible state (F-STATE.012). The entries of a thing of
    /// the kind `K` are entries of the state values of `K`, and the declaration names every one
    /// of them for changing (F-STATE.015). Returns true if the thing existed and was removed.
    /// Rule: F-STATE.012, F-STATE.015
    pub fn remove<K: ThingKind>(&mut self, identifier: Whole) -> bool
    where
        D: ChangesAll<K::Values>,
    {
        self.world_mut().remove_thing::<K>(identifier)
    }

    /// Finds the thing of the kind of `V` that has the identifier `identifier` at this moment:
    /// true if the reversible state holds a state entry whose owner is that thing (F-STATE.013).
    /// Rule: F-STATE.013, F-STATE.015
    pub fn find<V: StateValue>(&self, identifier: Whole) -> bool
    where
        D: Reads<V>,
    {
        self.world().holds_thing::<V>(identifier)
    }

    /// A walk through the things of the kind of `V`, in ascending order of their identifiers
    /// (F-STATE.011, F-STATE.016).
    /// Rule: F-STATE.011, F-STATE.016
    pub fn walk_things<V: StateValue>(&self) -> ThingWalk<V>
    where
        D: Reads<V>,
    {
        ThingWalk::of(self.world().things::<V>())
    }

    /// A walk through the things of the kind of `V` whose identifiers `named` holds, such as a
    /// list or another collection that names them. The walk goes through them in ascending order
    /// of their identifiers and not in the order of the collection, each once (F-STATE.011). It
    /// goes through the named things that exist when it starts: an identifier of no such thing is
    /// left out, also if a thing with that identifier is created during the walk (F-STATE.016).
    /// Rule: F-STATE.011, F-STATE.016
    pub fn walk_named_things<V: StateValue>(
        &self,
        named: impl IntoIterator<Item = Whole>,
    ) -> ThingWalk<V>
    where
        D: Reads<V>,
    {
        let world = self.world();
        ThingWalk::of(
            named
                .into_iter()
                .filter(|identifier| world.holds_thing::<V>(*identifier))
                .collect(),
        )
    }

    /// The player numbers of the match, from 0 to `setup.player_count` minus 1, in ascending
    /// order (F-STATE.014).
    /// Rule: F-STATE.014
    pub fn players(&self) -> Vec<Whole>
    where
        D: Reads<PlayerCount>,
    {
        let count = self.player_count();
        (0..count.get().max(0)).map(Whole::new).collect()
    }

    /// The players whose player numbers `named` holds, such as a list or another collection that
    /// names them, in ascending order of the player numbers and not in the order of the
    /// collection, each once; a number that is no player number of the match is left out
    /// (F-STATE.014).
    /// Rule: F-STATE.014
    pub fn named_players(&self, named: impl IntoIterator<Item = Whole>) -> Vec<Whole>
    where
        D: Reads<PlayerCount>,
    {
        let count = self.player_count();
        let mut players: Vec<Whole> = named
            .into_iter()
            .filter(|player| *player >= Whole::ZERO && *player < count)
            .collect();
        players.sort();
        players.dedup();
        players
    }

    fn player_count(&self) -> Whole {
        self.world()
            .get::<PlayerCount>(Owner::Match)
            .copied()
            .unwrap_or(Whole::ZERO)
    }

    /// The cells of the map, in ascending row number and, within one row, in ascending column
    /// number (F-STATE.009): the cells that W-TERRAIN.005 creates from `terrain.map_width`,
    /// `terrain.map_height` and `terrain.short_odd_rows`. While `terrain.short_odd_rows` is true,
    /// a row with an odd row number holds no cell with the column number `terrain.map_width`
    /// minus 1, and the walk leaves out that pair, a cell outside the map (W-TERRAIN.019). A
    /// world without one of the three values has a width or a height of 0, or full rows.
    /// Rule: F-STATE.009, W-TERRAIN.005, W-TERRAIN.019
    pub fn cells(&self) -> CellWalk
    where
        D: Reads<MapWidth> + Reads<MapHeight> + Reads<ShortOddRows>,
    {
        let world = self.world();
        let size = |value: Option<&Whole>| value.copied().unwrap_or(Whole::ZERO).max(Whole::ZERO);
        CellWalk {
            map: MapShape::new(
                size(world.get::<MapWidth>(Owner::Match)),
                size(world.get::<MapHeight>(Owner::Match)),
                world
                    .get::<ShortOddRows>(Owner::Match)
                    .copied()
                    .unwrap_or(false),
            ),
            next: Cell {
                column: Whole::ZERO,
                row: Whole::ZERO,
            },
        }
    }

    /// Reports the event `E` with the content `content` to the system `system`: the event is added
    /// to the end of the event list of the tick (F-STATE.018).
    /// Rule: F-STATE.018
    pub fn report<E: Event>(&mut self, system: &'static str, content: E::Content) {
        self.world_mut().report::<E>(system, content);
    }

    /// Every event of the name of `E` that the event list of the tick holds and that was reported
    /// to the system of this rule, in the order of the list; the receiving removes no event
    /// (F-STATE.018).
    /// Rule: F-STATE.018
    pub fn received<E: Event>(&self) -> Vec<E::Content> {
        self.world().received::<E>(self.rule.system())
    }
}

/// The value of a state entry while a rule changes it, as [`Access::change`] hands it out: it
/// reads and changes as the value itself. When the rule has ended the change, a collection that
/// the rule has put in place of the value gives its entries marks that follow the marks of the
/// value that it replaced (F-STATE.016, [`StateData`]).
pub struct Changing<'a, T: StateData> {
    data: &'a mut T,
    count: u64,
}

impl<T: StateData> Deref for Changing<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        self.data
    }
}

impl<T: StateData> DerefMut for Changing<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        self.data
    }
}

impl<T: StateData> Drop for Changing<'_, T> {
    /// Rule: F-STATE.016
    fn drop(&mut self) {
        self.data.follow(self.count, true);
    }
}

/// A walk through things, in ascending order of their identifiers. It goes through the things
/// that existed when the walk started; a thing that is removed before the walk reaches it is left
/// out, and a thing that is created during the walk is not reached (F-STATE.016).
pub struct ThingWalk<V: StateValue> {
    identifiers: Vec<Whole>,
    next: usize,
    kind: PhantomData<V>,
}

impl<V: StateValue> ThingWalk<V> {
    /// Rule: F-STATE.011
    fn of(mut identifiers: Vec<Whole>) -> ThingWalk<V> {
        identifiers.sort();
        identifiers.dedup();
        ThingWalk {
            identifiers,
            next: 0,
            kind: PhantomData,
        }
    }

    /// The identifier of the next thing of the walk that exists at this moment; `None` when the
    /// walk has ended.
    /// Rule: F-STATE.011, F-STATE.013, F-STATE.016
    pub fn next<D: Reads<V>, C>(&mut self, access: &Access<'_, '_, D, C>) -> Option<Whole> {
        while self.next < self.identifiers.len() {
            let identifier = self.identifiers[self.next];
            self.next += 1;
            if access.find::<V>(identifier) {
                return Some(identifier);
            }
        }
        None
    }
}

/// The cells of a map, row by row: ascending row number and, within one row, ascending column
/// number (F-STATE.009). A row ends where the map ends ([`MapShape::row_end`]), one cell earlier
/// in a row with an odd row number while `terrain.short_odd_rows` is true (W-TERRAIN.005). The
/// cells of a map are neither created nor removed during a walk.
pub struct CellWalk {
    map: MapShape,
    next: Cell,
}

impl Iterator for CellWalk {
    type Item = Cell;

    /// Rule: F-STATE.009, W-TERRAIN.005, W-TERRAIN.019
    fn next(&mut self) -> Option<Cell> {
        while self.next.row < self.map.height() {
            if self.next.column < self.map.row_end(self.next.row) {
                let cell = self.next;
                self.next.column = self.next.column + Whole::ONE;
                return Some(cell);
            }
            // The row has ended: the walk goes on with the first cell of the next row.
            self.next.column = Whole::ZERO;
            self.next.row = self.next.row + Whole::ONE;
        }
        None
    }
}

/// A rule of a step other than `step_commands` (F-TICK.022): its identifier, its step, its
/// declaration (F-STATE.015), and what it does when it is evaluated.
pub trait StepRule<C: 'static>: 'static {
    /// The rule identifier, as `F-STATE.010`.
    const IDENTIFIER: &'static str;
    const STEP: Step;
    type Declaration: Declaration;

    fn evaluate(access: &mut Access<'_, '_, Self::Declaration, C>);
}

/// A rule of `step_commands`: a rule of each command whose content `of` accepts (F-TICK.010).
pub trait CommandRule<C: 'static>: 'static {
    /// The rule identifier.
    const IDENTIFIER: &'static str;
    type Declaration: Declaration;

    /// True if the rule is a rule of a command with this content.
    fn of(content: &C) -> bool;

    fn apply(access: &mut Access<'_, '_, Self::Declaration, C>, command: &StoredCommand<C>);
}

/// In a replayed tick (`F2-state-snapshots.md`, F-SNAP.014), copies of the columns of the ledger
/// that the declaration `D` names for changing; none in every other tick. The rule does not read
/// `snapshot.replaying`: the program reads it before the rule is evaluated.
/// Rule: F-SNAP.015
fn ledger_kept_in_replayed_tick<D: Declaration>(world: &World) -> Vec<Box<dyn Column>> {
    if crate::snapshot::replaying(world) {
        world.copy_ledger_columns(D::CHANGES)
    } else {
        Vec::new()
    }
}

/// Evaluates the rule `R` with the access that its declaration gives. In a replayed tick the
/// program leaves out every change that the rule makes to a value of the ledger when it accepts
/// the changes of the rule, and every other part of the rule is evaluated (F-SNAP.015).
/// Rule: F-STATE.015, F-SNAP.015
fn evaluate_step_rule<R: StepRule<C>, C: 'static>(pass: &mut Pass<'_, WorldInTick, C>) {
    let kept = ledger_kept_in_replayed_tick::<R::Declaration>(pass.world.world());
    let mut access = Access::<R::Declaration, C>::new(pass, RuleId::of_text(R::IDENTIFIER));
    R::evaluate(&mut access);
    pass.world.world_mut().put_back_ledger_columns(kept);
}

/// Applies a command with the rule `R` and the access that its declaration gives. In a replayed
/// tick every change that the rule makes to a value of the ledger is left out (F-SNAP.015).
/// Rule: F-STATE.015, F-SNAP.015
fn apply_command_rule<R: CommandRule<C>, C: 'static>(
    pass: &mut Pass<'_, WorldInTick, C>,
    command: &StoredCommand<C>,
) {
    let kept = ledger_kept_in_replayed_tick::<R::Declaration>(pass.world.world());
    let mut access = Access::<R::Declaration, C>::new(pass, RuleId::of_text(R::IDENTIFIER));
    R::apply(&mut access, command);
    pass.world.world_mut().put_back_ledger_columns(kept);
}

/// The rule of the tick loop for the step rule `R`. The build fails and produces no program if
/// the declaration of `R` fails a check of [`super::check_declaration`]: the check stands in an
/// inline constant, which the compiler evaluates for every use of this function with `R`, in a
/// constant or in a function.
/// Rule: F-STATE.006, F-STATE.015, F-TICK.021
pub const fn step_rule<R: StepRule<C>, C: 'static>() -> Rule<WorldInTick, C> {
    const { require_declaration::<R::Declaration>(R::STEP, false) };
    Rule::in_step(
        RuleId::of_text(R::IDENTIFIER),
        R::STEP,
        evaluate_step_rule::<R, C>,
    )
}

/// The rule of the tick loop for the rule of a command `R`, with the checks of [`step_rule`].
/// Rule: F-STATE.006, F-STATE.015
pub const fn command_rule<R: CommandRule<C>, C: 'static>() -> Rule<WorldInTick, C> {
    const { require_declaration::<R::Declaration>(Step::Commands, true) };
    Rule::of_command(
        RuleId::of_text(R::IDENTIFIER),
        R::of,
        apply_command_rule::<R, C>,
    )
}
