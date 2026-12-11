//! The state registry (F-STATE.002): one entry for each value that the simulation keeps from one
//! tick to the next, with its name, its part and the kind of its owner; and the checks with which
//! the build compares it with the rows of the sections "State" of the rule files (F-STATE.002,
//! F-STATE.004, F-STATE.005, F-STATE.017).
//!
//! The build script reads the table of the section "State" of every rule file in the directory
//! `spec` and writes the name and the mark of each row into the constant [`ROWS`]; a test build
//! reads the rows that its case states in place of the rows of the same name (A-CI.006, part
//! (c)). The registry of the program is [`PROGRAM`]; in a test build, a probe file that declares
//! a constant `REGISTRY` adds its entries, and an entry of a probe replaces the entry of the
//! program of the same name, so that a case can state another registry (section 9 of
//! `F2-state-snapshots.md`). A constant of this module evaluates the checks, so that a failed
//! check stops the build and produces no program.

use alloc::boxed::Box;
use alloc::vec::Vec;

use crate::num::Whole;

use super::store::{Column, new_column};
use super::value::{Holder, OwnerKind, Part, StateValue, same_name};
use super::values;

/// One entry of the state registry.
#[derive(Clone, Copy)]
pub struct RegistryEntry {
    name: &'static str,
    part: Part,
    owner: OwnerKind,
    holder: Option<Holder>,
    column: Option<fn(Whole) -> Box<dyn Column>>,
}

impl RegistryEntry {
    /// The entry of the state value `V`: its name, its part and the kind of its owner.
    pub const fn of<V: StateValue>() -> RegistryEntry {
        RegistryEntry {
            name: V::NAME,
            part: V::PART,
            owner: V::OWNER,
            holder: Some(V::HOLDER),
            column: match V::HOLDER {
                Holder::World => Some(new_column::<V> as fn(Whole) -> Box<dyn Column>),
                Holder::TickLoop | Holder::Snapshots => None,
            },
        }
    }

    /// An entry that only states a name, a part and the kind of an owner, for which the program
    /// keeps no value. A probe file of a test build uses it to state another registry (section 9
    /// of `F2-state-snapshots.md`).
    pub const fn named(name: &'static str, part: Part, owner: OwnerKind) -> RegistryEntry {
        RegistryEntry {
            name,
            part,
            owner,
            holder: None,
            column: None,
        }
    }

    pub const fn name(&self) -> &'static str {
        self.name
    }

    pub const fn part(&self) -> Part {
        self.part
    }

    pub const fn owner(&self) -> OwnerKind {
        self.owner
    }

    /// Where the program holds the value; `None` for an entry made by [`RegistryEntry::named`].
    pub const fn holder(&self) -> Option<Holder> {
        self.holder
    }

    /// The empty values of the entry for a match of `players` players, if the world state holds
    /// them.
    pub(super) fn new_column(&self, players: Whole) -> Option<Box<dyn Column>> {
        self.column.map(|make| make(players))
    }
}

impl core::fmt::Debug for RegistryEntry {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_struct("RegistryEntry")
            .field("name", &self.name)
            .field("part", &self.part)
            .field("owner", &self.owner)
            .field("holder", &self.holder)
            .finish()
    }
}

/// The name and the mark of one row of a table "State" of a rule file (F-STATE.002).
#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub name: &'static str,
    pub part: Part,
}

impl Row {
    pub const fn new(name: &'static str, part: Part) -> Row {
        Row { name, part }
    }
}

// The rows that the build reads: `pub const ROWS: &[Row]`. The build script writes the file.
include!(concat!(env!("OUT_DIR"), "/rows.rs"));

/// The registry of the program: the entries of every module that keeps state values, among them
/// the six values of the snapshots (`crate::snapshot::ENTRIES`, task PP1-10).
pub const PROGRAM: &[&[RegistryEntry]] = &[values::ENTRIES, crate::snapshot::ENTRIES];

/// The names that F-STATE.004 places in the reversible state.
pub const REVERSIBLE_BY_NAME: &[&str] = &[
    values::SimTick::NAME,
    values::RandomStateValue::NAME,
    values::NextIdentifier::NAME,
];

/// The names that F-STATE.005 places in the ledger: `command.stored`, `command.arrival_count`,
/// and the values of the kind (g), which the module of the snapshots of task PP1-10 holds.
pub const LEDGER_BY_NAME: &[&str] = &[
    values::CommandStored::NAME,
    values::ArrivalCount::NAME,
    "snapshot.stored",
    "snapshot.rewind_pending",
    "snapshot.rewind_target",
    "snapshot.replaying",
];

/// Why the build fails for the state registry.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RegistryFailure {
    /// An entry has a name that no row holds (F-STATE.002).
    NameWithoutRow,
    /// An entry has a part that differs from the mark of the row of its name (F-STATE.002).
    PartDiffersFromRow,
    /// Two entries have the same name; the registry holds one entry for each value
    /// (F-STATE.002).
    TwoEntriesOfOneName,
    /// `sim.tick`, `random.state` or `state.next_identifier` is placed in the ledger
    /// (F-STATE.004).
    ReversibleValueInLedger,
    /// `command.stored`, `command.arrival_count` or a value of the kind (g) is placed in the
    /// reversible state (F-STATE.005).
    LedgerValueInReversibleState,
    /// An entry of the ledger has a thing as its owner (F-STATE.017).
    LedgerValueOfThing,
}

impl RegistryFailure {
    /// The message with which the build stops.
    pub const fn message(self) -> &'static str {
        match self {
            RegistryFailure::NameWithoutRow => {
                "F-STATE.002: the state registry holds an entry whose name no row of a section \
                 State of a rule file holds"
            }
            RegistryFailure::PartDiffersFromRow => {
                "F-STATE.002: the state registry places a value in a part that differs from the \
                 mark of the row of its name"
            }
            RegistryFailure::TwoEntriesOfOneName => {
                "F-STATE.002: the state registry holds two entries with the same name"
            }
            RegistryFailure::ReversibleValueInLedger => {
                "F-STATE.004: the state registry places sim.tick, random.state or \
                 state.next_identifier in the ledger"
            }
            RegistryFailure::LedgerValueInReversibleState => {
                "F-STATE.005: the state registry places command.stored, command.arrival_count or \
                 a value of the snapshots in the reversible state"
            }
            RegistryFailure::LedgerValueOfThing => {
                "F-STATE.017: the state registry holds an entry of the ledger whose owner is a \
                 thing"
            }
        }
    }
}

/// True if a list of names holds `name`.
const fn names_hold(names: &[&str], name: &str) -> bool {
    let mut index = 0;
    while index < names.len() {
        if same_name(names[index], name) {
            return true;
        }
        index += 1;
    }
    false
}

/// True if an entry of the groups `groups` has the name `name`.
const fn groups_hold(groups: &[&[RegistryEntry]], name: &str) -> bool {
    let mut group = 0;
    while group < groups.len() {
        let mut index = 0;
        while index < groups[group].len() {
            if same_name(groups[group][index].name, name) {
                return true;
            }
            index += 1;
        }
        group += 1;
    }
    false
}

/// The count of entries of the groups `groups` with the name `name`.
const fn count_in_groups(groups: &[&[RegistryEntry]], name: &str) -> usize {
    let mut count = 0;
    let mut group = 0;
    while group < groups.len() {
        let mut index = 0;
        while index < groups[group].len() {
            if same_name(groups[group][index].name, name) {
                count += 1;
            }
            index += 1;
        }
        group += 1;
    }
    count
}

/// The part that the row of the name `name` states, if a row holds the name. A row that a test
/// build states stands in `rows` in place of the row of the rule file (A-CI.006, part (c)).
const fn row_part(rows: &[Row], name: &str) -> Option<Part> {
    let mut index = 0;
    while index < rows.len() {
        if same_name(rows[index].name, name) {
            return Some(rows[index].part);
        }
        index += 1;
    }
    None
}

/// The checks of one entry that stands in the registry of the program.
/// Rule: F-STATE.002, F-STATE.004, F-STATE.005, F-STATE.017
const fn check_entry(
    entry: &RegistryEntry,
    program: &[&[RegistryEntry]],
    probes: &[&[RegistryEntry]],
    rows: &[Row],
) -> Result<(), RegistryFailure> {
    // F-STATE.002: one entry for each value; an entry of a probe replaces the entry of the program
    // of the same name, so the name counts once in each of the two groups.
    let in_program = count_in_groups(program, entry.name);
    let in_probes = count_in_groups(probes, entry.name);
    if in_program > 1 || in_probes > 1 {
        return Err(RegistryFailure::TwoEntriesOfOneName);
    }
    match row_part(rows, entry.name) {
        None => return Err(RegistryFailure::NameWithoutRow),
        Some(part) => {
            if !part.same(entry.part) {
                return Err(RegistryFailure::PartDiffersFromRow);
            }
        }
    }
    Ok(())
}

/// The checks that read the registry and no row (F-STATE.004, F-STATE.005), and the owner of a
/// value of the ledger (F-STATE.017).
/// Rule: F-STATE.004, F-STATE.005, F-STATE.017
const fn check_entry_alone(entry: &RegistryEntry) -> Result<(), RegistryFailure> {
    let in_ledger = entry.part.same(Part::Ledger);
    if in_ledger && names_hold(REVERSIBLE_BY_NAME, entry.name) {
        return Err(RegistryFailure::ReversibleValueInLedger);
    }
    if !in_ledger && names_hold(LEDGER_BY_NAME, entry.name) {
        return Err(RegistryFailure::LedgerValueInReversibleState);
    }
    if in_ledger && entry.owner.same(OwnerKind::Thing) {
        return Err(RegistryFailure::LedgerValueOfThing);
    }
    Ok(())
}

/// The checks of the build for the registry that the program holds: the entries of `program`
/// whose names no entry of `probes` holds, and the entries of `probes`. The comparison with the
/// rows of the rule files (F-STATE.002) is made for every entry first; then the checks that read
/// the registry and no row (F-STATE.004, F-STATE.005) and the owners of the ledger
/// (F-STATE.017). A row whose name has no entry does not stop the build. The function can be
/// evaluated by the compiler.
/// Rule: F-STATE.001, F-STATE.002, F-STATE.004, F-STATE.005, F-STATE.017
pub const fn check(
    program: &[&[RegistryEntry]],
    probes: &[&[RegistryEntry]],
    rows: &[Row],
) -> Result<(), RegistryFailure> {
    // Each pass first goes through the entries of the program that stay, then through the
    // entries of the probes.
    let mut pass = 0;
    while pass < 2 {
        let mut from_probes = 0;
        while from_probes < 2 {
            let groups = if from_probes == 0 { program } else { probes };
            let mut group = 0;
            while group < groups.len() {
                let mut index = 0;
                while index < groups[group].len() {
                    let entry = &groups[group][index];
                    let replaced = from_probes == 0 && groups_hold(probes, entry.name);
                    if !replaced {
                        let result = if pass == 0 {
                            check_entry(entry, program, probes, rows)
                        } else {
                            check_entry_alone(entry)
                        };
                        if let Err(failure) = result {
                            return Err(failure);
                        }
                    }
                    index += 1;
                }
                group += 1;
            }
            from_probes += 1;
        }
        pass += 1;
    }
    Ok(())
}

// The build evaluates the checks of the registry of the program and fails and produces no
// program if one fails (F-STATE.002, F-STATE.004, F-STATE.005, F-STATE.017).
const _: () = match check(PROGRAM, crate::PROBE_REGISTRIES, ROWS) {
    Ok(()) => (),
    Err(failure) => panic!("{}", failure.message()),
};

/// The registry that the program holds: the entries of the program whose names no entry of a
/// probe holds, then the entries of the probes of a test build.
/// Rule: F-STATE.002
pub fn registry() -> Vec<RegistryEntry> {
    registry_with(&[])
}

/// The registry of the program with the entries `probe_entries` added, each of which replaces
/// the entry of the program of the same name. A test whose probes stand in the test itself and
/// not in a probe file gives the entries of its probe values here (section 9 of
/// `F2-state-snapshots.md`); the build does not compare them with rows.
/// Rule: F-STATE.002
pub fn registry_with(probe_entries: &[RegistryEntry]) -> Vec<RegistryEntry> {
    let mut probes: Vec<RegistryEntry> = crate::PROBE_REGISTRIES
        .iter()
        .flat_map(|group| group.iter().copied())
        .filter(|entry| !probe_entries.iter().any(|other| other.name == entry.name))
        .collect();
    probes.extend(probe_entries.iter().copied());
    let mut entries: Vec<RegistryEntry> = PROGRAM
        .iter()
        .flat_map(|group| group.iter().copied())
        .filter(|entry| !probes.iter().any(|probe| probe.name == entry.name))
        .collect();
    entries.extend(probes);
    entries
}
