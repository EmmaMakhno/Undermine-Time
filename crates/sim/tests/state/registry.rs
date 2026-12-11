//! The state registry, the rows that the build reads, the two parts of the world state and the
//! checks of declarations (F-STATE.001, F-STATE.002, F-STATE.004, F-STATE.005, F-STATE.006,
//! F-STATE.015, F-STATE.017, F-TICK.021), and the part of case 3 of `F2-state-snapshots.md` that
//! reads the registry of the program.

use sim::num::Whole;
use sim::state::values::{ArrivalCount, CommandStored, NextIdentifier, RandomStateValue, SimTick};
use sim::state::{
    DeclarationFailure, Declared, Owner, OwnerKind, PROGRAM, Part, ROWS, RegistryEntry,
    RegistryFailure, Row, StateValue, World, check, check_declaration, registry,
};
use sim::tick::Step;

use crate::probes::{ProbeLedgerValue, ProbeThingValue, ProbeValue, case_registry, whole};
use crate::rows;
use crate::support::{count, expected, repository_directory};

// Rule: F-STATE.002
#[test]
fn the_build_reads_the_rows_of_every_rule_file() {
    // The rows that the library holds are the rows that the tables "State" of the rule files
    // hold, read again by the test with the reading of the build script.
    let read = rows::rows(&repository_directory().join("spec"), &[]).unwrap();
    let held: Vec<(String, String)> = ROWS
        .iter()
        .map(|row| {
            let mark = match row.part {
                Part::Reversible => "reversible",
                Part::Ledger => "ledger",
            };
            (row.name.to_string(), mark.to_string())
        })
        .collect();
    let read: Vec<(String, String)> = read.into_iter().map(|row| (row.name, row.mark)).collect();
    assert_eq!(held, read);
    // Every value that the program holds has a row (F-STATE.002), and the comparison passes.
    for entry in registry() {
        assert!(
            ROWS.iter().any(|row| row.name == entry.name()),
            "{} has no row",
            entry.name()
        );
    }
    assert_eq!(check(PROGRAM, &[], ROWS), Ok(()));
}

// Rule: F-STATE.002
#[test]
fn a_row_of_a_rule_file_has_one_of_two_marks() {
    let table = "## 4. State\n\n| Name | Type | Unit | Range | Start | Kind |\n|---|---|---|---|---|---|\n\
                 | `probe.value` | whole number | none | any | 0 | reversible |\n\
                 | `probe.ledger_value` | whole number | none | any | 0 | ledger |\n\n## 5. Rules\n\n\
                 | Name | Kind |\n|---|---|\n| `outside` | other |\n";
    let read = rows::rows_of_text(table).unwrap();
    assert_eq!(
        read,
        vec![
            rows::StateRow {
                name: "probe.value".to_string(),
                mark: "reversible".to_string(),
            },
            rows::StateRow {
                name: "probe.ledger_value".to_string(),
                mark: "ledger".to_string(),
            },
        ]
    );
    // A row of a test build stands in place of the row of the same name.
    let test_rows = rows::rows_of_variable("probe.value=ledger, probe.other=reversible").unwrap();
    assert_eq!(test_rows.len(), 2);
    assert!(rows::rows_of_variable("probe.value").is_err());
}

const VALUE_ROWS: &[Row] = &[
    Row::new(ProbeValue::NAME, Part::Reversible),
    Row::new(ProbeLedgerValue::NAME, Part::Ledger),
    Row::new(ProbeThingValue::NAME, Part::Reversible),
];

// Rule: F-STATE.001, F-STATE.002
// Case 1 of F2-state-snapshots.md.
#[test]
fn the_registry_agrees_with_the_rows() {
    let both = [
        RegistryEntry::of::<ProbeValue>(),
        RegistryEntry::of::<ProbeLedgerValue>(),
    ];
    assert_eq!(check(&[&both], &[], VALUE_ROWS), Ok(()));
    let unlisted = [
        RegistryEntry::of::<ProbeValue>(),
        RegistryEntry::named("probe.other_value", Part::Reversible, OwnerKind::Match),
    ];
    assert_eq!(
        check(&[&unlisted], &[], VALUE_ROWS),
        Err(RegistryFailure::NameWithoutRow)
    );
    let other_part = [
        RegistryEntry::named(ProbeValue::NAME, Part::Ledger, OwnerKind::Match),
        RegistryEntry::of::<ProbeLedgerValue>(),
    ];
    assert_eq!(
        check(&[&other_part], &[], VALUE_ROWS),
        Err(RegistryFailure::PartDiffersFromRow)
    );
    let without_ledger_value = [RegistryEntry::of::<ProbeValue>()];
    assert_eq!(check(&[&without_ledger_value], &[], VALUE_ROWS), Ok(()));
    // The registry holds one entry for each value.
    let twice = [
        RegistryEntry::of::<ProbeValue>(),
        RegistryEntry::of::<ProbeValue>(),
    ];
    assert_eq!(
        check(&[&twice], &[], VALUE_ROWS),
        Err(RegistryFailure::TwoEntriesOfOneName)
    );
    // An entry of a probe replaces the entry of the program of the same name.
    assert_eq!(
        check(&[&both], &[&other_part], VALUE_ROWS),
        Err(RegistryFailure::PartDiffersFromRow)
    );
}

// Rule: F-STATE.001, F-SETUP.035
#[test]
fn the_world_state_holds_the_two_parts_apart() {
    let world = World::for_match(&case_registry(&[]), whole(2));
    let reversible: Vec<&str> = world.reversible().map(|column| column.name()).collect();
    let ledger: Vec<&str> = world.ledger().map(|column| column.name()).collect();
    assert!(reversible.contains(&ProbeValue::NAME));
    assert!(reversible.contains(&NextIdentifier::NAME));
    assert!(reversible.contains(&ProbeThingValue::NAME));
    assert!(!reversible.contains(&ProbeLedgerValue::NAME));
    assert!(ledger.contains(&ProbeLedgerValue::NAME));
    assert!(!ledger.contains(&ProbeValue::NAME));
    // Every value of the world is in exactly one part, the part of its entry.
    for entry in world.registry() {
        let in_reversible = reversible.contains(&entry.name());
        let in_ledger = ledger.contains(&entry.name());
        assert!(!(in_reversible && in_ledger), "{}", entry.name());
        if in_reversible {
            assert_eq!(entry.part(), Part::Reversible, "{}", entry.name());
        }
        if in_ledger {
            assert_eq!(entry.part(), Part::Ledger, "{}", entry.name());
        }
    }
    // The starting values: `probe.value` and `probe.ledger_value` are 0, and
    // `state.next_identifier` is 1.
    assert_eq!(world.get::<ProbeValue>(Owner::Match), Some(&Whole::ZERO));
    assert_eq!(
        world.get::<ProbeLedgerValue>(Owner::Match),
        Some(&Whole::ZERO)
    );
    assert_eq!(world.get::<NextIdentifier>(Owner::Match), Some(&Whole::ONE));
}

// Rule: F-STATE.004, F-STATE.001
// Case 3 of F2-state-snapshots.md.
#[test]
fn the_values_of_the_reversible_state_by_name_are_in_the_reversible_state() {
    let program = registry();
    let named_values_in_reversible_state =
        [SimTick::NAME, RandomStateValue::NAME, NextIdentifier::NAME]
            .iter()
            .filter(|name| {
                program
                    .iter()
                    .any(|entry| entry.name() == **name && entry.part() == Part::Reversible)
            })
            .count();
    assert_eq!(
        count(named_values_in_reversible_state),
        expected(3, "named_values_in_reversible_state")
    );

    // Each of the three placed in the ledger, with a row that agrees, fails the check.
    for name in [SimTick::NAME, RandomStateValue::NAME, NextIdentifier::NAME] {
        let rows: Vec<Row> = ROWS
            .iter()
            .map(|row| {
                if row.name == name {
                    Row::new(row.name, Part::Ledger)
                } else {
                    *row
                }
            })
            .collect();
        let entry = [RegistryEntry::named(name, Part::Ledger, OwnerKind::Match)];
        assert_eq!(
            check(PROGRAM, &[&entry], &rows),
            Err(RegistryFailure::ReversibleValueInLedger),
            "{name}"
        );
    }
}

// Rule: F-STATE.005, F-STATE.001
// Case 4 of F2-state-snapshots.md.
#[test]
fn the_values_of_the_ledger_by_name_are_in_the_ledger() {
    // The values of the kinds (f) and (g) that the program holds today are in the ledger; the
    // values of the snapshots are added by task PP1-10.
    let program = registry();
    for name in [CommandStored::NAME, ArrivalCount::NAME] {
        let entry = program
            .iter()
            .find(|entry| entry.name() == name)
            .unwrap_or_else(|| panic!("the registry holds no {name}"));
        assert_eq!(entry.part(), Part::Ledger, "{name}");
    }

    // Each of the six placed in the reversible state, with a row that agrees, fails the check.
    for (name, owner) in [
        (CommandStored::NAME, OwnerKind::Match),
        (ArrivalCount::NAME, OwnerKind::Player),
        ("snapshot.stored", OwnerKind::Match),
        ("snapshot.rewind_pending", OwnerKind::Match),
        ("snapshot.rewind_target", OwnerKind::Match),
        ("snapshot.replaying", OwnerKind::Match),
    ] {
        let mut rows: Vec<Row> = ROWS
            .iter()
            .filter(|row| row.name != name)
            .copied()
            .collect();
        rows.push(Row::new(name, Part::Reversible));
        let entry = [RegistryEntry::named(name, Part::Reversible, owner)];
        assert_eq!(
            check(PROGRAM, &[&entry], &rows),
            Err(RegistryFailure::LedgerValueInReversibleState),
            "{name}"
        );
    }
}

// Rule: F-STATE.017, F-STATE.013
// Case 48 of F2-state-snapshots.md.
#[test]
fn no_value_of_the_ledger_has_a_thing_as_its_owner() {
    let things = [
        RegistryEntry::of::<ProbeValue>(),
        RegistryEntry::of::<ProbeThingValue>(),
        RegistryEntry::of::<ProbeLedgerValue>(),
    ];
    assert_eq!(check(&[&things], &[], VALUE_ROWS), Ok(()));
    let rows = [Row::new("probe.thing_ledger_value", Part::Ledger)];
    let ledger_of_thing = [RegistryEntry::named(
        "probe.thing_ledger_value",
        Part::Ledger,
        OwnerKind::Thing,
    )];
    assert_eq!(
        check(&[&ledger_of_thing], &[], &rows),
        Err(RegistryFailure::LedgerValueOfThing)
    );
}

// Rule: F-STATE.006, F-STATE.015, F-TICK.021
// Case 5 of F2-state-snapshots.md.
#[test]
fn the_declaration_of_a_rule_of_a_step_is_checked() {
    let value = Declared::of::<ProbeValue>();
    let ledger_value = Declared::of::<ProbeLedgerValue>();
    let commands = Declared::of::<CommandStored>();

    // The three probes of case 5.
    assert_eq!(
        check_declaration(Step::Work, false, &[ledger_value], &[value]),
        Err(DeclarationFailure::ChangesReversibleAndReadsLedger)
    );
    assert_eq!(
        check_declaration(Step::Work, false, &[value, ledger_value], &[ledger_value]),
        Ok(())
    );
    assert_eq!(
        check_declaration(Step::Work, false, &[value], &[value, ledger_value]),
        Ok(())
    );

    // A rule of step_snapshot changes no value of the reversible state (F-TICK.021).
    assert_eq!(
        check_declaration(Step::Snapshot, false, &[value], &[value]),
        Err(DeclarationFailure::ChangesReversibleInStepSnapshot)
    );
    assert_eq!(
        check_declaration(Step::Snapshot, false, &[value], &[ledger_value]),
        Ok(())
    );

    // A rule of a command reads `command.stored`, the one value of the ledger that a rule that
    // changes the reversible state may read.
    assert_eq!(
        check_declaration(Step::Commands, true, &[commands], &[value]),
        Ok(())
    );
    assert_eq!(
        check_declaration(Step::Commands, true, &[], &[value]),
        Err(DeclarationFailure::CommandRuleWithoutCommands)
    );
    assert_eq!(
        check_declaration(Step::Commands, true, &[commands, ledger_value], &[value]),
        Err(DeclarationFailure::ChangesReversibleAndReadsLedger)
    );
}
