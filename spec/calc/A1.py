"""Expected numbers of the tests of A1-automated-build.md."""
import sys
import tomllib
from fractions import Fraction

with open(sys.argv[1], "rb") as file:
    PARAMS = tomllib.load(file)


def param(identifier):
    """The value of an entry of params.toml as an exact fraction."""
    entry = PARAMS
    for part in identifier.split("."):
        entry = entry[part]
    return Fraction(entry["value"])


def decimal_text(value):
    """Exact decimal text of a fraction. Fails if the fraction has none."""
    value = Fraction(value)
    digits = 0
    while (value * 10**digits).denominator != 1:
        digits += 1
        if digits > 40:
            raise ValueError(f"{value} has no exact decimal text; apply the rounding of the rule first")
    whole = str(abs(value * 10**digits).numerator).rjust(digits + 1, "0")
    text = whole if digits == 0 else whole[:-digits] + "." + whole[-digits:]
    return ("-" if value < 0 else "") + text


def show(case, name, value):
    print(f"case {case}: {name} = {decimal_text(value)}")


# ---------------------------------------------------------------------------
# Values of other rule files that the cases use
# ---------------------------------------------------------------------------

def ceiling(value):
    value = Fraction(value)
    return -((-value.numerator) // value.denominator)


def ticks_of_parameters(seconds):
    """F-TICK.003, part (a): a duration of parameters, rounded up to ticks."""
    return max(0, ceiling(Fraction(seconds) * param("sim.tick.rate")))


def snapshot_interval_ticks(interval_seconds):
    """F-SNAP.004"""
    return ticks_of_parameters(interval_seconds)


def window_limit_seconds():
    """F-TICK.030: the real time that one window is allowed to take."""
    return param("snapshot.save.interval") / param("sim.server.speed_factor")


# The test parameter file in which no entry is named (F1, section 9).
TEST_FILE_VALUES = {"sim.slow_update.interval": 4, "soil.slide.tick_count_max": 500}
# The small test parameter file of F2, section 9.
SMALL_FILE_SNAPSHOT_INTERVAL = Fraction("0.5")

# The parameters that the statements of rules of F1 cite, for the cases of A-CI.005.
CITED = {
    "F-FIX.001": ["sim.number.bit_count"],
    "F-TICK.001": [],
    "F-TICK.027": ["sim.slow_update.interval"],
    "F-TICK.029": ["soil.slide.tick_count_max"],
    "F-JOBS.001": ["sim.job.region_size"],
}


def has_value(identifier, without_value=()):
    """True if the entry of params.toml has a value. `without_value` names
    entries that the test repository of a case marks `value_missing`."""
    if identifier in without_value:
        return False
    entry = PARAMS
    for part in identifier.split("."):
        entry = entry[part]
    return "value" in entry or entry.get("formula_only", False)


# ---------------------------------------------------------------------------
# One function per rule
# ---------------------------------------------------------------------------

CHECKS = [
    "A-CI.004", "A-CI.009", "A-CI.010", "A-CI.011", "A-CI.012", "A-CI.013", "A-CI.014",
    "A-CI.015", "A-CI.016", "A-CI.018", "A-CI.020", "A-CI.021", "A-CI.022", "A-CI.023",
    "A-CI.024", "A-CI.025", "A-CI.026", "A-CI.027", "A-CI.028", "A-CI.029", "A-CI.030",
]

# What each check needs from a build or from another check.
NEEDS = {
    "A-CI.009": ["tests:sim", "tests:protocol", "tests:server", "tests:godot-bridge", "tests:sim-ffi"],
    "A-CI.018": ["records"],
    "A-CI.027": ["index"],
    "A-CI.028": ["lib:godot-bridge"],
    "A-CI.029": ["lib:godot-bridge"],
}

PARTS = ["sim", "protocol", "server", "godot-bridge", "sim-ffi"]


def runs(pushes):
    """A-CI.001: one run for the newest commit of each push."""
    return sum(1 for commits in pushes if commits > 0)


def run_result(own_failures=(), not_produced=()):
    """A-CI.002: the checks evaluated, the checks that failed, the run failure.
    `own_failures` names the checks that fail by their own statement,
    `not_produced` what the run did not produce."""
    failed = []
    for check in CHECKS:
        lacks = any(need in not_produced for need in NEEDS.get(check, []))
        if check in own_failures or lacks:
            failed.append(check)
    return len(CHECKS), len(failed), 1 if failed else 0


def machines_of_a_run():
    """A-CI.003: the machines, the machines of a check that names none, the
    machines that build the server for A-CI.016, the programs received."""
    machines = ["Windows", "macOS", "Linux"]
    of_unnamed_check = ["Linux"]
    return len(machines), len(of_unnamed_check), 1 if "Linux" in of_unnamed_check else 0, len(machines), 0


def build_check(parts_that_fail=(), rule_failures=()):
    """A-CI.004: the count of parts built, and the failure of the check."""
    if rule_failures:
        return 0, 1
    built = [part for part in PARTS if part not in parts_that_fail]
    return len(built), 0 if len(built) == len(PARTS) else 1


def parameter_file(implemented, without_value=()):
    """A-CI.005: the count of entries, whether the run uses params.toml, and
    whether F-FIX.022 fails the build with the chosen file."""
    cited = []
    for rule in implemented:
        for identifier in CITED[rule]:
            if identifier not in cited:
                cited.append(identifier)
    counted = [identifier for identifier in cited if not has_value(identifier, without_value)]
    uses_params_toml = 1 if not counted else 0
    still_missing = [identifier for identifier in counted if identifier not in TEST_FILE_VALUES]
    return len(counted), uses_params_toml, 1 if still_missing else 0


def test_build_probe_value(ticks, added_per_tick):
    """A-CI.006: a probe of the case is evaluated once in every tick."""
    return ticks * added_per_tick


def test_reports_failure(build_fails, expected_build_failures):
    """A-CI.007: the test compares the count with the expected number."""
    count = 1 if build_fails else 0
    return 1 if count != expected_build_failures else 0


def probe_source_text(checks_that_fail_for_each_probe):
    """A-CI.008: the programs built, and the failures of the three checks of
    the run, which read no source text of a probe."""
    built = sum(1 for fails in checks_that_fail_for_each_probe if not fails)
    return built, 0, 0, 0


def test_check(failing_tests=0, parts_without_test_build=0):
    """A-CI.009"""
    return 1 if failing_tests > 0 or parts_without_test_build > 0 else 0


ACTIVE_RULES = {"F-FIX.001", "F-FIX.002", "F-FIX.004", "F-TICK.003", "F-TICK.032"}


def rule_line_check(text_after_sign):
    """A-CI.010: `text_after_sign` is the comment line without its comment
    sign. A line that is no rule line is not read."""
    if not text_after_sign.startswith(" Rule:"):
        return 0
    rest = text_after_sign[len(" Rule:"):]
    if not rest.startswith(" "):
        return 1
    for identifier in rest[1:].split(", "):
        if identifier not in ACTIVE_RULES:
            return 1
    return 0


def test_line_check(has_line, empty_line_between):
    """A-CI.011"""
    return 0 if has_line and not empty_line_between else 1


def implemented(rule, lines_of_functions):
    """A-CI.012, first sentence."""
    return 1 if any(rule in line for line in lines_of_functions) else 0


def rule_test_check(lines_of_functions, lines_of_tests):
    """A-CI.012, second sentence."""
    for line in lines_of_functions:
        for rule in line:
            if not any(rule in test_line for test_line in lines_of_tests):
                return 1
    return 0


def case_test_check(has_gdd_number, rules_of_case, implemented_rules, cases_named, case):
    """A-CI.013"""
    needs_test = has_gdd_number and all(rule in implemented_rules for rule in rules_of_case)
    return 1 if needs_test and case not in cases_named else 0


def build_match_check(tick_count, interval_ticks, stamps=()):
    """A-CI.014: a stamp that is not above 0 is rejected by F-TICK.007,
    because every command is received before the first tick."""
    rejected = any(stamp <= 0 for stamp in stamps)
    return 1 if tick_count < interval_ticks or rejected else 0


def command_kind_check(kinds, kinds_in_match):
    """A-CI.015: `kinds` maps a kind to whether its rules are implemented."""
    need = [kind for kind, is_implemented in kinds.items() if is_implemented]
    uncovered = [kind for kind in need if kind not in kinds_in_match]
    return len(need), 1 if uncovered else 0


def tick_numbers_of_records(ticks, rewinds=()):
    """A-CI.016: the tick numbers of the records of one machine. A rewind is
    a triple: the tick after which it is carried out, the tick number of the
    restored snapshot, the tick to which it goes."""
    numbers = [0]
    for tick in range(1, ticks + 1):
        numbers.append(tick)
        for after, snapshot_tick, target in rewinds:
            if after == tick:
                numbers.extend(range(snapshot_tick + 1, target + 1))
    return numbers


def small_record(tick_number, probe_value=None, random_state=None):
    """A-CI.017: the state entries of the small record of section 9, as a
    list of (name, owner, value) in ascending order of the keys."""
    reversible = {
        ("probe.value", 0): 10 * tick_number if probe_value is None else probe_value,
        ("random.state", 0): 100 + tick_number if random_state is None else random_state,
        ("sim.tick", 0): tick_number,
        ("state.next_identifier", 0): 1,
    }
    ledger = {
        ("command.arrival_count", 0): 0,
        ("command.arrival_count", 1): 0,
        ("command.stored", 0): (),
        ("probe.ledger_value", 0): 0,
        ("snapshot.discarded_commands", 0): (),
        ("snapshot.replaying", 0): 0,
        ("snapshot.rewind_pending", 0): 0,
        ("snapshot.rewind_target", 0): 0,
        ("snapshot.rewinds", 0): (),
        ("snapshot.stored", 0): ("full snapshot of the tick 0",),
    }
    entries = dict(reversible)
    entries.update(ledger)
    return {"tick": tick_number, "entries": entries, "reversible": len(reversible), "ledger": len(ledger)}


def keys_in_order(record):
    return sorted(record["entries"])


def records_differ(first, second):
    """A-CI.018: the three cases in which two records differ."""
    if first["tick"] != second["tick"]:
        return True
    if set(first["entries"]) != set(second["entries"]):
        return True
    return any(first["entries"][key] != second["entries"][key] for key in first["entries"])


def differing_positions(lists):
    shortest = min(len(records) for records in lists)
    positions = []
    for index in range(shortest):
        at_position = [records[index] for records in lists]
        if any(records_differ(at_position[i], at_position[j]) for i in range(3) for j in range(i + 1, 3)):
            positions.append(index + 1)
    return positions


def comparison_check(lists):
    """A-CI.018"""
    same_count = len({len(records) for records in lists}) == 1
    return 1 if not same_count or differing_positions(lists) else 0


def first_difference(lists, names):
    """A-CI.019: the position, the tick numbers, the position of the name of
    the state entry among `names`, and its value on each machine (None for
    "absent"). Without a differing position: the three counts of records."""
    positions = differing_positions(lists)
    if not positions:
        return {"counts": [len(records) for records in lists]}
    position = positions[0]
    at_position = [records[position - 1] for records in lists]
    ticks = [record["tick"] for record in at_position]
    result = {"position": position, "ticks": ticks}
    if len(set(ticks)) != 1:
        return result
    all_keys = sorted(set().union(*[set(record["entries"]) for record in at_position]))
    for key in all_keys:
        values = [record["entries"].get(key) for record in at_position]
        present = [key in record["entries"] for record in at_position]
        if not all(present) or len(set(values)) != 1:
            result["name_position"] = names.index(key[0])
            result["values"] = values
            result["present"] = present
            return result
    return result


def first_list_difference(values):
    """A-CI.019: the lowest position of a list at which two machines differ
    or one has no entry, counted from 1, with the entry of each machine."""
    longest = max(len(value) for value in values)
    for index in range(longest):
        entries = [value[index] if index < len(value) else None for value in values]
        if len(set(entries)) != 1:
            return index + 1, entries
    return None


def first_map_difference(values):
    """A-CI.019: the lowest key of an ordered map at which two machines
    differ or which one lacks, with the entry of each machine."""
    for key in sorted(set().union(*[set(value) for value in values])):
        entries = [value.get(key) for value in values]
        if len(set(entries)) != 1:
            return key, entries
    return None


def determinism_case(lists, expected):
    """A-CI.020: the count of the case, and the failure of the check."""
    count = len(differing_positions(lists))
    if len({len(records) for records in lists}) != 1:
        count += 1
    return count, 1 if count != expected else 0


def no_std_check(sim_needs_std=False, protocol_needs_std=False):
    """A-CI.021: the count of builds for the target, and the failure."""
    return 2, 1 if sim_needs_std or protocol_needs_std else 0


FLOAT_NAMES = ("f16", "f32", "f64", "f128")


def float_check(tokens, in_simulation=True):
    """A-CI.022: `tokens` are the tokens of the line, as (kind, text); the
    text of a comment and of a string is no token."""
    if not in_simulation:
        return 0
    for kind, text in tokens:
        if kind == "identifier" and text in FLOAT_NAMES:
            return 1
        if kind == "number":
            ending = any(text.endswith(name) for name in FLOAT_NAMES)
            body = text.lower()
            if ending or "." in body or ("e" in body and not body.startswith("0x")):
                return 1
    return 0


REJECTED_COLLECTIONS = ("HashMap", "HashSet", "HashTable")


def collection_check(tokens, in_simulation=True):
    """A-CI.023"""
    if not in_simulation:
        return 0
    for kind, text in tokens:
        if kind == "identifier" and any(text.endswith(name) for name in REJECTED_COLLECTIONS):
            return 1
    return 0


CHANGEABLE_TYPES = ("Cell", "RefCell", "UnsafeCell", "OnceCell", "LazyCell", "Mutex", "RwLock", "OnceLock", "LazyLock")


def static_check(item):
    """A-CI.024: `item` is a dictionary with the kind of the item, whether it
    is declared with `mut`, the type names of its type, and the macro."""
    if item.get("macro") in ("thread_local", "lazy_static"):
        return 1
    if item.get("kind") != "static":
        return 0
    if item.get("mut"):
        return 1
    for name in item.get("type_names", ()):
        if name.startswith("Atomic") or name in CHANGEABLE_TYPES:
            return 1
    return 0


def tool_test_check(failing_tests):
    """A-CI.025"""
    return 1 if failing_tests > 0 else 0


def tool_check(exit_code):
    """A-CI.026"""
    return 1 if exit_code != 0 else 0


def index_check(written, committed):
    """A-CI.027"""
    return 1 if written != committed else 0


def godot_start_check(library_loaded, exit_code):
    """A-CI.028"""
    return 1 if not library_loaded or exit_code != 0 else 0


def view_check(views):
    """A-CI.029"""
    return 1 if views < 1 else 0


def speed_check(tick_times, gaps=None):
    """A-CI.030: `tick_times` holds the nanoseconds of each tick, `gaps` the
    nanoseconds between the end of a tick and the start of the next one.
    Returns the ticks of a window, the count of windows, the limit in
    nanoseconds, the slowest window and the failure."""
    gaps = gaps or {}
    window = snapshot_interval_ticks(param("snapshot.save.interval"))
    limit = window_limit_seconds() * 10**9
    before = []
    after = []
    clock = 0
    for index, time in enumerate(tick_times, start=1):
        before.append(clock)
        clock += time
        after.append(clock)
        clock += gaps.get(index, 0)
    times = [after[first + window - 1] - before[first] for first in range(len(tick_times) - window + 1)]
    slowest = max(times)
    return window, len(times), limit, slowest, 1 if slowest > limit else 0


def time_limit_seconds(minutes=None):
    """A-CI.031: the limit in seconds. `minutes` is the decimal text of the
    entry in the test repository of a case; without it, of params.toml."""
    minutes = param("build.run.time_max") if minutes is None else Fraction(minutes)
    return minutes * 60


def time_limit_check(end_second, limit=None):
    """A-CI.031: the failure, and the whole second at which the check fails:
    the first whole second that is above the limit."""
    limit = time_limit_seconds() if limit is None else limit
    if end_second > limit:
        first_second_above = limit.numerator // limit.denominator + 1
        return 1, first_second_above
    return 0, None


def run_with_time_limit(minutes, end_second):
    """A-CI.031: the checks evaluated and the run failure. `minutes` is None
    for an entry without a value."""
    if minutes is None or Fraction(minutes) <= 0:
        return 0, 1
    failure = time_limit_check(end_second, time_limit_seconds(minutes))[0]
    return len(CHECKS), failure


# ---------------------------------------------------------------------------
# The cases
# ---------------------------------------------------------------------------

# Case 1
show(1, "runs_for_three_changes", runs([1, 1, 1]))
show(1, "runs_for_two_commits_together", runs([2]))
show(1, "first_run_failures", run_result(own_failures=["A-CI.026"], not_produced=["index"])[2])
show(1, "second_run_failures", run_result()[2])

# Case 2
evaluated, failed, failure = run_result()
show(2, "checks_evaluated", evaluated)
show(2, "checks_failed", failed)
show(2, "run_failures", failure)

# Case 3
evaluated, failed, failure = run_result(own_failures=["A-CI.027"])
show(3, "checks_evaluated", evaluated)
show(3, "checks_failed", failed)
show(3, "rules_shown", failed)
show(3, "run_failures", failure)

# Case 4
parts_built, build_failure = build_check(parts_that_fail=["godot-bridge"])
evaluated, failed, failure = run_result(
    own_failures=["A-CI.004"] if build_failure else [],
    not_produced=["lib:godot-bridge", "tests:godot-bridge"],
)
show(4, "build_check_failures", build_failure)
show(4, "checks_evaluated", evaluated)
show(4, "checks_failed", failed)
show(4, "run_failures", failure)

# Cases 5 to 7
limit = time_limit_seconds()
show(5, "time_limit_seconds", limit)
show(5, "end_second", limit - 1)
show(5, "run_failures", time_limit_check(limit - 1)[0])
show(6, "end_second", limit)
show(6, "run_failures", time_limit_check(limit)[0])
late_failure, second_of_failure = time_limit_check(limit + 2)
show(7, "second_of_failure", second_of_failure)
evaluated, failed, failure = run_result(own_failures=["A-CI.030"] if late_failure else [])
show(7, "checks_failed", failed)
show(7, "run_failures", failure)

# Case 8
machines, machines_of_tests, tests_on_linux, server_builds, received = machines_of_a_run()
show(8, "machines", machines)
show(8, "machines_that_ran_the_tests", machines_of_tests)
show(8, "tests_on_linux", tests_on_linux)
show(8, "server_builds", server_builds)
show(8, "programs_received", received)

# Case 9
parts_built, build_failure = build_check()
show(9, "parts_built", parts_built)
show(9, "build_check_failures", build_failure)
show(9, "build_check_failures_with_error", build_check(parts_that_fail=["sim-ffi"])[1])

# Case 10: the region size 0 is below 1, so F-TICK.035 fails the build.
region_size = 0
build_failure = build_check(rule_failures=["F-TICK.035"] if region_size < 1 else [])[1]
show(10, "build_check_failures", build_failure)
show(10, "run_failures", run_result(own_failures=["A-CI.004"] if build_failure else [])[2])

# Case 11
counted, uses_params, fails = parameter_file(["F-FIX.001", "F-TICK.001"])
show(11, "entries_counted", counted)
show(11, "uses_params_toml", uses_params)
show(11, "build_check_failures", fails)

# Case 12: the two entries have no value in the test repository of the case,
# whatever params.toml holds when this script runs.
counted, uses_params, fails = parameter_file(
    ["F-FIX.001", "F-TICK.001", "F-TICK.027", "F-TICK.029"],
    without_value=["sim.slow_update.interval", "soil.slide.tick_count_max"],
)
show(12, "entries_counted", counted)
show(12, "uses_params_toml", uses_params)
show(12, "interval_in_program", TEST_FILE_VALUES["sim.slow_update.interval"])
show(12, "build_check_failures", fails)

# Case 13
counted, uses_params, fails = parameter_file(
    ["F-FIX.001", "F-TICK.001", "F-JOBS.001"], without_value=["sim.job.region_size"]
)
show(13, "entries_counted", counted)
show(13, "uses_params_toml", uses_params)
show(13, "build_check_failures", fails)

# Case 14
show(14, "interval_in_test_build", snapshot_interval_ticks(SMALL_FILE_SNAPSHOT_INTERVAL))
show(14, "interval_in_run", snapshot_interval_ticks(param("snapshot.save.interval")))
show(14, "probe.value", test_build_probe_value(5, 1))
show(14, "update_interval_in_second_test", TEST_FILE_VALUES["sim.slow_update.interval"])
show(14, "probes_in_run", 0)

# Case 15
reports = test_reports_failure(build_fails=True, expected_build_failures=1)
show(15, "tests_that_report_a_failure", reports)
show(15, "test_check_failures", test_check(failing_tests=reports))
show(15, "build_check_failures", build_check()[1])
show(15, "test_check_failures_with_other_expectation",
     test_check(failing_tests=test_reports_failure(build_fails=True, expected_build_failures=0)))

# Case 16
hash_map_probe = collection_check([("identifier", "HashMap")])
float_probe = float_check([("identifier", "f64")])
static_probe = static_check({"kind": "static", "mut": True, "type_names": ["i64"]})
built, float_failures, collection_failures, static_failures = probe_source_text(
    [hash_map_probe, float_probe, static_probe]
)
show(16, "programs_built", built)
show(16, "float_check_failures", float_failures)
show(16, "collection_check_failures", collection_failures)
show(16, "static_check_failures", static_failures)

# Case 17
show(17, "parts_tested", len(PARTS))
show(17, "test_check_failures", test_check())
show(17, "test_check_failures_with_failing_test", test_check(failing_tests=1))
show(17, "test_check_failures_without_build", test_check(parts_without_test_build=1))

# Case 18. "F-FIX.unknown" stands for an identifier that no rule has, and
# "F-FIX.withdrawn" for the identifier of the withdrawn rule.
show(18, "rule_line_failures_with_two_rules", rule_line_check(" Rule: F-FIX.001, F-FIX.002"))
show(18, "rule_line_failures_with_other_words", rule_line_check(" Rule: F-FIX.001 and F-FIX.002"))
show(18, "rule_line_failures_with_unknown_rule", rule_line_check(" Rule: F-FIX.unknown"))
show(18, "rule_line_failures_with_withdrawn_rule", rule_line_check(" Rule: F-FIX.withdrawn"))
show(18, "rule_line_failures_without_space", rule_line_check(" Rule: F-FIX.001,F-FIX.002"))
show(18, "rule_line_failures_with_citation", rule_line_check(" See the rule F-FIX.unknown"))
show(18, "rule_line_failures_in_script", rule_line_check(" Rule: F-FIX.unknown"))

# Case 19
show(19, "test_line_failures", test_line_check(True, False))
show(19, "test_line_failures_without_line", test_line_check(False, False))
show(19, "test_line_failures_with_empty_line", test_line_check(True, True))

# Case 20
show(20, "implemented", implemented("F-FIX.004", [["F-FIX.004"]]))
show(20, "rule_test_failures", rule_test_check([["F-FIX.004"]], [["F-FIX.004"]]))
show(20, "rule_test_failures_without_test",
     rule_test_check([["F-FIX.004"], ["F-FIX.001"]], [["F-FIX.001"], ["F-FIX.001"]]))
show(20, "implemented_without_line", implemented("F-FIX.004", [["F-FIX.001"]]))
show(20, "rule_test_failures_not_implemented", rule_test_check([["F-FIX.001"]], [["F-FIX.001"], ["F-FIX.001"]]))

# Case 21
rules_of_case_71 = ["F-TICK.003", "F-TICK.032"]
case_71 = ("F1-numbers-time-jobs.md", 71)
show(21, "case_test_failures", case_test_check(True, rules_of_case_71, rules_of_case_71, [case_71], case_71))
show(21, "case_test_failures_without_line", case_test_check(True, rules_of_case_71, rules_of_case_71, [], case_71))
show(21, "case_test_failures_not_implemented", case_test_check(True, rules_of_case_71, ["F-TICK.003"], [], case_71))
show(21, "case_test_failures_with_other_number",
     case_test_check(True, rules_of_case_71, rules_of_case_71, [("F1-numbers-time-jobs.md", 70)], case_71))

# Cases 22 to 25
interval = snapshot_interval_ticks(param("snapshot.save.interval"))
show(22, "interval_ticks", interval)
for case, tick_count in ((22, interval - 1), (23, interval), (24, interval + 1)):
    show(case, "tick_count", tick_count)
    failure = build_match_check(tick_count, interval)
    show(case, "build_match_failures", failure)
    if not failure:
        show(case, "ticks_computed", tick_numbers_of_records(tick_count)[-1])
show(25, "build_match_failures", build_match_check(interval, interval, stamps=[0]))
show(25, "build_match_failures_with_stamp_1", build_match_check(interval, interval, stamps=[1]))

# Case 26
kinds = {"test_order": True, "test_plan": False}
need, failure = command_kind_check(kinds, [])
show(26, "kinds_that_need_covering", need)
show(26, "command_kind_failures", failure)
show(26, "command_kind_failures_with_command", command_kind_check(kinds, ["test_order"])[1])

# Case 27
numbers = tick_numbers_of_records(interval)
for machine in ("windows", "macos", "linux"):
    show(27, f"records_on_{machine}", len(numbers))
show(27, "first_tick_number", numbers[0])
show(27, "last_tick_number", numbers[-1])
show(27, "determinism_run_failures", 0)

# Case 28: the program of the macOS machine ends after the tick 150.
full = [small_record(number) for number in tick_numbers_of_records(interval)]
short = [small_record(number) for number in tick_numbers_of_records(150)]
ended_early = 1 if len(short) < len(full) else 0
comparison = comparison_check([full, short, full])
show(28, "determinism_run_failures", ended_early)
show(28, "comparison_failures", comparison)
own = (["A-CI.016"] if ended_early else []) + (["A-CI.018"] if comparison else [])
show(28, "checks_failed", run_result(own_failures=own)[1])

# Case 29: the base match of F2. The rewind after the tick 27 restores the
# snapshot of the tick 10 and replays the ticks 11 to 17.
numbers = tick_numbers_of_records(27, rewinds=[(27, 10, 17)])
show(29, "records", len(numbers))
show(29, "tick_number_of_record_29", numbers[29 - 1])
lists = [[small_record(number) for number in numbers] for _ in range(3)]
show(29, "differing_positions", determinism_case(lists, 0)[0])

# Case 30
record = small_record(0)
order = keys_in_order(record)
show(30, "state_entries", len(order))
show(30, "reversible_entries", record["reversible"])
show(30, "ledger_entries", record["ledger"])
show(30, "position_of_sim_tick", order.index(("sim.tick", 0)) + 1)
show(30, "position_of_next_identifier", order.index(("state.next_identifier", 0)) + 1)
show(30, "first_owner_player", order[0][1])
show(30, "tick_number", record["tick"])


def lists_of_case_31():
    """Three lists (Windows, macOS, Linux) of 6 small records."""
    return [[small_record(number) for number in range(6)] for _ in range(3)]


WINDOWS, MACOS, LINUX = 0, 1, 2
NAMES = sorted({key[0] for key in small_record(0)["entries"]})

# Case 31
show(31, "comparison_failures", comparison_check(lists_of_case_31()))

# Case 32
lists = lists_of_case_31()
lists[LINUX][3]["entries"][("probe.value", 0)] = 31
show(32, "comparison_failures", comparison_check(lists))
show(32, "differing_positions", len(differing_positions(lists)))

# Case 33
lists = lists_of_case_31()
del lists[MACOS][2]["entries"][("probe.ledger_value", 0)]
show(33, "comparison_failures_with_absent_entry", comparison_check(lists))
lists = lists_of_case_31()
lists[WINDOWS][5 - 1]["tick"] = 3
show(33, "comparison_failures_with_other_tick_number", comparison_check(lists))

# Case 34
lists = lists_of_case_31()
lists[MACOS].pop()
show(34, "comparison_failures", comparison_check(lists))
counts = first_difference(lists, NAMES)["counts"]
show(34, "shown_records_on_windows", counts[WINDOWS])
show(34, "shown_records_on_macos", counts[MACOS])
show(34, "shown_records_on_linux", counts[LINUX])

# Case 35
lists = lists_of_case_31()
lists[MACOS][3]["entries"][("random.state", 0)] = 999
lists[MACOS][3]["entries"][("probe.value", 0)] = 31
lists[MACOS][4]["entries"][("probe.value", 0)] = 41
lists[LINUX][5]["entries"][("random.state", 0)] = 0
difference = first_difference(lists, NAMES)
show(35, "shown_position", difference["position"])
show(35, "shown_tick_number", difference["ticks"][LINUX])
show(35, "shown_name_position", difference["name_position"])
show(35, "shown_value_on_windows", difference["values"][WINDOWS])
show(35, "shown_value_on_macos", difference["values"][MACOS])
show(35, "shown_value_on_linux", difference["values"][LINUX])

# Case 36
position, entries = first_list_difference([(7, 8, 9, 4), (7, 8, 5), (7, 8, 9, 4)])
show(36, "shown_list_position", position)
show(36, "shown_list_entry_on_windows", entries[WINDOWS])
show(36, "shown_list_entry_on_macos", entries[MACOS])
key, entries = first_map_difference([{2: 20, 5: 50, 9: 90}, {2: 20, 5: 50, 9: 90}, {2: 20, 9: 91}])
show(36, "shown_map_key", key)
show(36, "shown_map_entry_on_windows", entries[WINDOWS])
show(36, "shown_map_entry_absent_on_linux", 1 if entries[LINUX] is None else 0)
lists = lists_of_case_31()
del lists[MACOS][2]["entries"][("probe.ledger_value", 0)]
difference = first_difference(lists, NAMES)
show(36, "absent_shown_for_macos", 0 if difference["present"][MACOS] else 1)

# Case 37: case 72 of F1 computes 100 ticks. In the second start a probe adds
# 1 on Windows and on macOS and 2 on Linux, from the tick 40 on.
ticks_of_case = 100
numbers = tick_numbers_of_records(ticks_of_case)
show(37, "machines_that_ran_the_test", machines_of_a_run()[0])
show(37, "records", len(numbers))
lists = [[small_record(number) for number in numbers] for _ in range(3)]
show(37, "determinism_case_failures", determinism_case(lists, 0)[1])


def probe_sum(number, added):
    return 10 * number + added * max(0, number - 40 + 1)


lists = [
    [small_record(number, probe_value=probe_sum(number, added)) for number in numbers]
    for added in (1, 1, 2)
]
count, failure = determinism_case(lists, 0)
show(37, "differing_positions", count)
show(37, "determinism_case_failures_with_probe", failure)

# Case 38
builds, failure = no_std_check()
show(38, "target_builds", builds)
show(38, "no_std_failures", failure)
show(38, "no_std_failures_with_clock", no_std_check(sim_needs_std=True)[1])
show(38, "no_std_failures_with_dependency", no_std_check(protocol_needs_std=True)[1])
show(38, "no_std_failures_in_server", no_std_check()[1])

# Case 39: the tokens of each line, as the Rust compiler divides it.
show(39, "float_check_failures_with_type", float_check([("identifier", "a"), ("identifier", "f32"), ("identifier", "x")]))
show(39, "float_check_failures_with_decimal_point", float_check([("identifier", "a"), ("number", "1.5")]))
show(39, "float_check_failures_with_exponent", float_check([("identifier", "a"), ("number", "2e3")]))
show(39, "float_check_failures_with_ending", float_check([("identifier", "a"), ("number", "1f64")]))
show(39, "float_check_failures_in_comment", float_check([]))
show(39, "float_check_failures_in_string", float_check([("identifier", "a"), ("string", "1.5")]))
show(39, "float_check_failures_with_longer_name", float_check([("identifier", "f32_bits"), ("number", "15")]))
show(39, "float_check_failures_with_range", float_check([("identifier", "i"), ("number", "1"), ("number", "5")]))
show(39, "float_check_failures_in_test_of_library", float_check([("identifier", "a"), ("identifier", "f64")]))
show(39, "float_check_failures_in_server", float_check([("identifier", "a"), ("identifier", "f64")], in_simulation=False))

# Case 40
show(40, "collection_check_failures_with_hash_map", collection_check([("identifier", "m"), ("identifier", "HashMap")]))
show(40, "collection_check_failures_with_longer_name", collection_check([("identifier", "m"), ("identifier", "FxHashMap")]))
show(40, "collection_check_failures_with_hash_set", collection_check([("identifier", "s"), ("identifier", "HashSet")]))
show(40, "collection_check_failures_with_hash_table", collection_check([("identifier", "t"), ("identifier", "HashTable")]))
show(40, "collection_check_failures_with_ordered_map", collection_check([("identifier", "m"), ("identifier", "BTreeMap")]))
show(40, "collection_check_failures_in_comment", collection_check([]))
show(40, "collection_check_failures_with_other_name", collection_check([("identifier", "hash_map_count"), ("number", "0")]))
show(40, "collection_check_failures_in_server",
     collection_check([("identifier", "m"), ("identifier", "HashMap")], in_simulation=False))

# Case 41
show(41, "static_check_failures_with_mut", static_check({"kind": "static", "mut": True, "type_names": ["i64"]}))
show(41, "static_check_failures_inside_function",
     static_check({"kind": "static", "mut": True, "type_names": ["i64"], "inside_function": True}))
show(41, "static_check_failures_with_atomic", static_check({"kind": "static", "type_names": ["AtomicI64"]}))
show(41, "static_check_failures_with_mutex", static_check({"kind": "static", "type_names": ["Mutex", "i64"]}))
show(41, "static_check_failures_with_thread_local", static_check({"macro": "thread_local"}))
show(41, "static_check_failures_with_table", static_check({"kind": "static", "type_names": ["i64"]}))
show(41, "static_check_failures_with_constant", static_check({"kind": "const", "type_names": ["i64"]}))

# Case 42
show(42, "tool_test_failures", tool_test_check(0))
show(42, "tool_test_failures_with_changed_value", tool_test_check(1))

# Case 43
show(43, "tool_failures", tool_check(0))
show(43, "tool_failures_with_duplicate", tool_check(1))
show(43, "tool_failures_with_script", tool_check(1))

# Case 44
index = ["line 1", "line 2", "line 3"]
show(44, "index_failures", index_check(index, index))
show(44, "index_failures_with_old_index", index_check(index, index[:-1]))
failed_checks = run_result(own_failures=["A-CI.026"], not_produced=["index"])[1]
show(44, "index_failures_without_tool_output", failed_checks - tool_check(1))

# Case 45
show(45, "ticks_of_scripted_match", 20)
show(45, "godot_start_failures", godot_start_check(True, 0))
show(45, "godot_start_failures_without_library", godot_start_check(False, 0))
show(45, "godot_start_failures_with_exit_code", godot_start_check(True, 3))

# Cases 46 to 48
for case, views in ((46, 0), (47, 1), (48, 2)):
    show(case, "views_counted", views)
    show(case, "view_failures", view_check(views))

# Cases 49 to 51: 400 ticks of 1000000 nanoseconds; the tick 250 is slower.
TICK = 1000000


def times_with_slow_tick(ticks, slow_tick, slow_time):
    return [slow_time if tick == slow_tick else TICK for tick in range(1, ticks + 1)]


window, windows, limit, _, _ = speed_check(times_with_slow_tick(400, 250, TICK))
at_limit = limit - (window - 1) * TICK
show(49, "window_ticks", window)
show(49, "windows", windows)
show(49, "limit_nanoseconds", limit)
for case, slow_time in ((49, at_limit - 1), (50, at_limit), (51, at_limit + 1)):
    _, _, _, slowest, failure = speed_check(times_with_slow_tick(400, 250, slow_time))
    show(case, "slowest_window_nanoseconds", slowest)
    show(case, "speed_failures", failure)

# Case 52
_, _, _, slowest, failure = speed_check([TICK] * 400, gaps={250: 400000000})
show(52, "slowest_window_nanoseconds_with_gap", slowest)
show(52, "speed_failures_with_gap", failure)
show(52, "speed_failures_with_slow_last_tick", speed_check(times_with_slow_tick(400, 400, at_limit + 1))[4])
_, windows, _, _, failure = speed_check([TICK] * window)
show(52, "windows_of_short_match", windows)
show(52, "speed_failures_of_short_match", failure)

# Case 53
evaluated, failure = run_with_time_limit("0", 0)
show(53, "checks_evaluated_with_zero", evaluated)
show(53, "run_failures_with_zero", failure)
evaluated, failure = run_with_time_limit(None, 0)
show(53, "checks_evaluated_without_value", evaluated)
show(53, "run_failures_without_value", failure)
half_minute = time_limit_seconds("0.5")
show(53, "half_minute_limit_seconds", half_minute)
evaluated, failure = run_with_time_limit("0.5", half_minute)
show(53, "checks_evaluated_with_half_minute", evaluated)
show(53, "run_failures_with_half_minute", failure)
