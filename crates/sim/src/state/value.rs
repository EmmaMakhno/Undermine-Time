//! State values: their names, the part of the world state that holds them, and their owners
//! (F-STATE.001, F-SNAP.001).

use core::fmt::Debug;

use crate::num::Whole;

/// The part of the world state that holds a state value. The mark of the row of the value in the
/// section "State" of its rule file decides the part (F-STATE.001).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    /// The reversible state: a rewind restores it.
    Reversible,
    /// The ledger: a rewind does not set it back.
    Ledger,
}

impl Part {
    /// True if the two parts are the same; the compiler can evaluate it.
    pub const fn same(self, other: Part) -> bool {
        matches!(
            (self, other),
            (Part::Reversible, Part::Reversible) | (Part::Ledger, Part::Ledger)
        )
    }

    /// The mark of a row of a section "State" that names this part.
    pub const fn mark(self) -> &'static str {
        match self {
            Part::Reversible => "reversible",
            Part::Ledger => "ledger",
        }
    }
}

/// What a state value exists once for: the match, one player, one cell or one thing
/// (F-SNAP.001).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OwnerKind {
    Match,
    Player,
    Cell,
    Thing,
}

impl OwnerKind {
    /// True if the two kinds are the same; the compiler can evaluate it.
    pub const fn same(self, other: OwnerKind) -> bool {
        matches!(
            (self, other),
            (OwnerKind::Match, OwnerKind::Match)
                | (OwnerKind::Player, OwnerKind::Player)
                | (OwnerKind::Cell, OwnerKind::Cell)
                | (OwnerKind::Thing, OwnerKind::Thing)
        )
    }
}

/// A cell of the map, identified by its column number and its row number, the whole numbers that
/// F-JOBS.002 states.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Cell {
    pub column: Whole,
    pub row: Whole,
}

/// The owner of one state entry: the match, the player with a player number, a cell, or the thing
/// with an identifier (F-SNAP.001, F-STATE.010).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Owner {
    Match,
    Player(Whole),
    Cell(Cell),
    Thing(Whole),
}

impl Owner {
    /// The kind of the owner.
    pub const fn kind(self) -> OwnerKind {
        match self {
            Owner::Match => OwnerKind::Match,
            Owner::Player(_) => OwnerKind::Player,
            Owner::Cell(_) => OwnerKind::Cell,
            Owner::Thing(_) => OwnerKind::Thing,
        }
    }

    /// The two numbers of the owner in the key of a state entry: for the match 0 and 0; for a
    /// player the player number and 0; for a cell the row number and the column number; for a
    /// thing the identifier and 0. Within one state value, the entries stand in ascending order
    /// of these two numbers, which is row by row for cells (F-STATE.009) and in ascending order of
    /// the identifiers for things (F-STATE.011); F-SNAP.023 names them as part of the key.
    /// Rule: F-STATE.009, F-STATE.011
    pub const fn numbers(self) -> (Whole, Whole) {
        match self {
            Owner::Match => (Whole::ZERO, Whole::ZERO),
            Owner::Player(player) => (player, Whole::ZERO),
            Owner::Cell(cell) => (cell.row, cell.column),
            Owner::Thing(identifier) => (identifier, Whole::ZERO),
        }
    }

    /// The owner of the kind `kind` whose two numbers are `numbers`.
    pub const fn of_numbers(kind: OwnerKind, numbers: (Whole, Whole)) -> Owner {
        match kind {
            OwnerKind::Match => Owner::Match,
            OwnerKind::Player => Owner::Player(numbers.0),
            OwnerKind::Cell => Owner::Cell(Cell {
                column: numbers.1,
                row: numbers.0,
            }),
            OwnerKind::Thing => Owner::Thing(numbers.0),
        }
    }
}

/// Where the program holds the values of a state value. The world state of the match
/// ([`super::World`]) holds most of them; the tick loop of `F1-numbers-time-jobs.md` holds
/// `sim.tick`, `random.state`, `command.stored` and `command.arrival_count` (task PP1-08), and a
/// rule reaches these through the functions of [`super::Access`] that name them. The snapshots of
/// `F2-state-snapshots.md` ([`crate::snapshot::Snapshots`], task PP1-10) hold `snapshot.stored`
/// and `snapshot.discarded_commands`, which no rule of a step reads or changes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Holder {
    World,
    TickLoop,
    Snapshots,
}

/// A state value: a value that the simulation keeps from one tick to the next. Its name and its
/// part are those of its row in the section "State" of its rule file; the build compares them
/// (F-STATE.002). `Data` is the value of one state entry: a whole number, a fixed-point number, a
/// list or an ordered map ([`super::List`], [`super::OrderedMap`]), or a value of several parts.
pub trait StateValue: 'static {
    /// The name of the state value, as its row writes it.
    const NAME: &'static str;
    /// The part of the world state that holds it.
    const PART: Part;
    /// The kind of its owner.
    const OWNER: OwnerKind;
    /// Where the program holds it.
    const HOLDER: Holder = Holder::World;
    /// The value of one state entry.
    type Data: Clone + PartialEq + Debug + 'static;

    /// The starting value that match setup gives the state value once for the match or once for
    /// each player, if its row states one and names no rule that sets it (F-SETUP.035, act (f)).
    /// `None` for a value that a rule sets, and for a value whose owner is a cell or a thing.
    fn start() -> Option<Self::Data> {
        None
    }
}

/// The name and the part of a state value that a declaration names (F-STATE.015).
#[derive(Clone, Copy, Debug)]
pub struct Declared {
    pub name: &'static str,
    pub part: Part,
}

impl Declared {
    /// The name and the part of the state value `V`.
    pub const fn of<V: StateValue>() -> Declared {
        Declared {
            name: V::NAME,
            part: V::PART,
        }
    }
}

/// True if the two names are the same character by character; the compiler can evaluate it.
pub const fn same_name(first: &str, second: &str) -> bool {
    let first = first.as_bytes();
    let second = second.as_bytes();
    if first.len() != second.len() {
        return false;
    }
    let mut index = 0;
    while index < first.len() {
        if first[index] != second[index] {
            return false;
        }
        index += 1;
    }
    true
}
