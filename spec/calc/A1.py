"""Expected numbers of the tests of A1-automated-build.md."""
import re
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
# The values of a test repository in which "the two entries have a value".
REPOSITORY_VALUES = {"sim.slow_update.interval": 8, "soil.slide.tick_count_max": 300}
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
    "A-CI.032", "A-CI.033", "A-CI.039",
]

# A-CI.035: what each check needs from outside its own statement. The entry
# of A-CI.009 is the second half of its own statement: a part that could not
# be built for its tests.
NEEDS = {
    "A-CI.009": ["tests:sim", "tests:protocol", "tests:server", "tests:godot-bridge", "tests:sim-ffi"],
    "A-CI.014": ["server:linux"],
    "A-CI.015": ["build-match", "applied-kinds"],
    "A-CI.016": ["build-match", "machine-file:windows", "machine-file:macos"],
    "A-CI.018": ["records", "machine-file:windows", "machine-file:macos"],
    "A-CI.020": ["machine-file:windows", "machine-file:macos"],
    "A-CI.027": ["index"],
    "A-CI.028": ["lib:godot-bridge"],
    "A-CI.029": ["count-file"],
}

PARTS = ["sim", "protocol", "server", "godot-bridge", "sim-ffi"]

# A-CI.032: the parts that a part is allowed to name (GDD §19.3, "Depends on").
ALLOWED_PARTS = {
    "sim": [],
    "protocol": ["sim"],
    "server": ["sim", "protocol"],
    "godot-bridge": ["protocol", "server"],
    "sim-ffi": ["sim"],
}


def rule_number(check):
    return int(check.split(".")[1])


def parts_not_built(parts_that_fail):
    """A-CI.004: a part is not built if its own build fails or if a part that
    it depends on, directly or through another part, is not built."""
    not_built = list(parts_that_fail)
    changed = True
    while changed:
        changed = False
        for part in PARTS:
            if part not in not_built and any(other in not_built for other in ALLOWED_PARTS[part]):
                not_built.append(part)
                changed = True
    return not_built


def failed_checks(own_failures=(), not_produced=(), not_ended=()):
    """A-CI.035 and A-CI.031: the identifiers of the checks that fail, in
    ascending order of their numbers (A-CI.037)."""
    failed = []
    for check in CHECKS:
        lacks = any(need in not_produced for need in NEEDS.get(check, []))
        if check in own_failures or lacks or check in not_ended:
            failed.append(check)
    return sorted(failed, key=rule_number)


def report_lines(failed, time_limit=False, entry_lines=0):
    """A-CI.037: the count of lines of the report without the lines of
    A-CI.019, and the count of lines `failed:`."""
    shown = len(failed) + (1 if time_limit else 0)
    return 1 + shown + entry_lines, shown


def exit_code(failed, time_limit=False):
    """A-CI.036, A-CI.037"""
    return 1 if failed or time_limit else 0


def comparison_order(comparisons):
    """A-CI.037: the order of the groups of lines of several comparisons.
    A comparison is None for the comparison of A-CI.018, or the pair (name of
    the rule file, case number) of a determinism case. Python compares two
    texts character by character by character code."""
    return sorted(comparisons, key=lambda comparison: (0, "", 0) if comparison is None else (1, comparison[0], comparison[1]))


def names_compiler_version(text):
    """A-CI.045: `text` is the content of rust-toolchain.toml, None if the
    file is absent."""
    if text is None:
        return False
    channel = tomllib.loads(text).get("toolchain", {}).get("channel", "")
    return isinstance(channel, str) and len(channel) > 0


def names_godot_version(text):
    """A-CI.045: `text` is the content of tools/setup.sh, None if the file
    is absent."""
    if text is None:
        return False
    return any(re.fullmatch(r'GODOT_TAG="(.+)"', line) for line in text.split("\n"))


def parts_that_fail_without_version(toolchain_text):
    """A-CI.045, part (a): without a named version of the compiler the check
    program makes no build, and every build of the machine fails."""
    return [] if names_compiler_version(toolchain_text) else list(PARTS)


def dependency_check(named):
    """A-CI.032: `named` maps a part to the parts that its manifest names."""
    for part, others in named.items():
        if any(other not in ALLOWED_PARTS[part] for other in others):
            return 1
    return 0


def sim_test_check(rule_in_sim, test_in_sim):
    """A-CI.033"""
    return 1 if rule_in_sim and not test_in_sim else 0


def runs(pushes):
    """A-CI.001: one run for the newest commit of each push."""
    return sum(1 for commits in pushes if commits > 0)


def commit_of_run(commits):
    """A-CI.038: the position, counted from 1, of the commit of the run in
    the list of commits that reached the branch together: the last."""
    return commits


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


def build_check(parts_that_fail=(), rule_failures=(), reading_failures=()):
    """A-CI.004: the count of parts built, and the failure of the check. A
    failed reading of A-CI.022 to A-CI.024 fails the build of `sim`."""
    if rule_failures:
        return 0, 1
    failing = list(parts_that_fail) + (["sim"] if reading_failures else [])
    built = [part for part in PARTS if part not in parts_not_built(failing)]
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
    """A-CI.007: the test compares the count with the expected number. A
    case that states no count has `expected_build_failures` None."""
    count = 1 if build_fails else 0
    if expected_build_failures is None:
        return count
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


SIGN_OF_PLACE = {"function": "///", "test function": "//", "script function": "#"}


def rule_line_check(text_after_sign, sign="///", place="function"):
    """A-CI.010: `text_after_sign` is the comment line without its comment
    sign, `sign` the comment sign, `place` what the comment block of the line
    stands above (None for no function). A line that is no rule line, and
    the text of a block comment, is not read."""
    if sign == "/*" or not text_after_sign.startswith(" Rule:"):
        return 0
    if place is None or SIGN_OF_PLACE[place] != sign:
        return 1
    rest = text_after_sign[len(" Rule:"):]
    if not rest.startswith(" "):
        return 1
    for identifier in rest[1:].split(", "):
        if identifier not in ACTIVE_RULES:
            return 1
    return 0


def test_line_check(has_line, empty_line_between, ignored=False):
    """A-CI.011"""
    return 0 if has_line and not empty_line_between and not ignored else 1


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


def case_test_check(has_gdd_number, rules_of_case, implemented_rules, cases_named, case,
                    existing_cases=None, rules_of_lines=None):
    """A-CI.013: `cases_named` are the cases that case lines name,
    `existing_cases` the cases that the commit holds, `rules_of_lines` the
    rules of the rule line above each case line."""
    needs_test = has_gdd_number and all(rule in implemented_rules for rule in rules_of_case)
    if needs_test and case not in cases_named:
        return 1
    if existing_cases is not None and any(named not in existing_cases for named in cases_named):
        return 1
    if rules_of_lines is not None:
        for named, rules in zip(cases_named, rules_of_lines):
            if named == case and any(rule not in rules for rule in rules_of_case):
                return 1
    return 0


def build_match_check(tick_count, interval_ticks, stamps=(), readable=True):
    """A-CI.014: a stamp that is not above 0 is rejected by F-TICK.007,
    because every command is received before the first tick."""
    if not readable:
        return 1
    rejected = any(stamp <= 0 for stamp in stamps)
    return 1 if tick_count < interval_ticks or rejected else 0


MATCH_FILE_KEYS = ("setup", "tick_count", "commands")
COMMAND_KEYS = ("stamp", "player", "arrival", "kind")
KNOWN_KINDS = {"add": ("content",), "create": ("content",), "order": ("content",)}


def match_file_readable(file):
    """A-CI.041: `file` is None for an absent file, else a dictionary."""
    if file is None:
        return False
    if any(key not in file for key in MATCH_FILE_KEYS) or any(key not in MATCH_FILE_KEYS for key in file):
        return False
    if not isinstance(file["tick_count"], int):
        return False
    for command in file["commands"]:
        if any(key not in command for key in COMMAND_KEYS) or command["kind"] not in KNOWN_KINDS:
            return False
        arguments = KNOWN_KINDS[command["kind"]]
        if any(argument not in command for argument in arguments):
            return False
        if any(key not in COMMAND_KEYS and key not in arguments for key in command):
            return False
    return True


def compute_match(tick_count, commands, interval_ticks, rejected_in_step=()):
    """A-CI.043, with the probe commands of F2: `commands` is a list of
    (kind, stamp, content) in the order of the list. `rejected_in_step`
    names the kinds that a probe rejects in `step_commands`: such a command
    is applied, covers its kind (A-CI.015) and changes no state value.
    Returns the tick numbers of the records (A-CI.016), the count of ticks
    outside a replay, the count of replayed ticks, `sim.tick` at the stop,
    `probe.value`, the list of applied kinds (A-CI.015), the count of
    rejected commands, `snapshot.replaying` at the stop and the count of
    probe things."""
    sim_tick = 0
    stored = []
    rejected = 0
    for command in commands:
        if command[1] <= sim_tick:
            rejected += 1
        else:
            stored.append(command)
    records = [0]
    not_replayed = 0
    replayed = 0
    probe_value = 0
    saved_probe_value = {0: 0}
    things = 0
    saved_things = {0: 0}
    applied_kinds = []
    while tick_count >= 1:
        sim_tick += 1
        not_replayed += 1
        target = None
        for kind, stamp, content in stored:
            if stamp == sim_tick:
                applied_kinds.append(kind)
                if kind in rejected_in_step:
                    continue
                if kind == "add":
                    probe_value += content
                if kind == "create":
                    things += 1
                if kind == "order":
                    target = content
        if sim_tick % interval_ticks == 0:
            saved_probe_value[sim_tick] = probe_value
            saved_things[sim_tick] = things
        records.append(sim_tick)
        if target is not None and 0 <= target <= sim_tick:
            snapshot_tick = (target // interval_ticks) * interval_ticks
            probe_value = saved_probe_value[snapshot_tick]
            things = saved_things[snapshot_tick]
            stored = [command for command in stored if command[1] <= target]
            sim_tick = snapshot_tick
            while sim_tick < target:
                sim_tick += 1
                replayed += 1
                for kind, stamp, content in stored:
                    if stamp == sim_tick and kind not in rejected_in_step:
                        if kind == "add":
                            probe_value += content
                        if kind == "create":
                            things += 1
                records.append(sim_tick)
        if sim_tick == tick_count:
            break
    return records, not_replayed, replayed, sim_tick, probe_value, applied_kinds, rejected, 0, things


def command_kind_check(kinds, applied_kinds):
    """A-CI.015: `kinds` maps a kind to whether its rules are implemented;
    `applied_kinds` is the list of applied kinds."""
    need = [kind for kind, is_implemented in kinds.items() if is_implemented]
    uncovered = [kind for kind in need if kind not in applied_kinds]
    return len(need), 1 if uncovered else 0


def written_form(value):
    """A-CI.017: the written form of a value. A fixed-point number is given
    as its raw value, a pair as a tuple, a text as a string."""
    if value is True:
        return "1"
    if value is False:
        return "0"
    if isinstance(value, int):
        return str(value)
    if isinstance(value, str):
        return '"' + value + '"'
    if isinstance(value, list):
        return "[" + ",".join(written_form(entry) for entry in value) + "]"
    if isinstance(value, dict):
        return "{" + ",".join(written_form(key) + ":" + written_form(value[key]) for key in sorted(value)) + "}"
    if isinstance(value, tuple):
        return "(" + ",".join(written_form(part) for part in value) + ")"
    raise ValueError(value)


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


# A-CI.022: where a file stands, and whether it belongs to the source text
# of the simulation.
IN_SIMULATION = {
    "crates/sim/src": True,
    "crates/sim/build.rs": True,
    "crates/sim/src, read for another operating system only": True,
    "src of a library that crates/sim depends on": True,
    "crates/sim/tests": False,
    "crates/sim/probes": False,
    "crates/server": False,
}


def float_check(tokens, place="crates/sim/src"):
    """A-CI.022: `tokens` are the tokens of the line, as (kind, text); the
    text of a comment and of a string is no token. A number in base sixteen
    and a number directly after a token that is one dot are no literals."""
    if not IN_SIMULATION[place]:
        return 0
    previous = None
    for kind, text in tokens:
        if kind == "identifier" and text in FLOAT_NAMES:
            return 1
        if kind == "number" and previous != ("sign", "."):
            body = text.lower()
            if not body.startswith("0x"):
                ending = any(body.endswith(name) for name in FLOAT_NAMES)
                if ending or "." in body or "e" in body:
                    return 1
        previous = (kind, text)
    return 0


REJECTED_COLLECTIONS = ("HashMap", "HashSet", "HashTable")


def collection_check(tokens, place="crates/sim/src"):
    """A-CI.023"""
    if not IN_SIMULATION[place]:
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


def tool_check(exit_code, built=True):
    """A-CI.026: `exit_code` is None if the tool could not be built."""
    return 1 if not built or exit_code != 0 else 0


def index_check(written, committed):
    """A-CI.027"""
    return 1 if written != committed else 0


def godot_start_check(library_loaded, exit_code, process_started=True):
    """A-CI.028, last sentence."""
    return 1 if not process_started or not library_loaded or exit_code != 0 else 0


def scripted_match_exit_code(tick_count, stamps=(), readable=True):
    """A-CI.028: the exit code with which the script ends the process."""
    if not readable or tick_count < 1 or any(stamp <= 0 for stamp in stamps):
        return 1
    return 0


def view_check(views):
    """A-CI.029: `views` is None if no count file was written (A-CI.035)."""
    return 1 if views is None or views < 1 else 0


def allowed_nanoseconds(speed_factor=None):
    """A-CI.030: the allowed real time of a window, exact and not rounded.
    None if the speed factor is not above 0."""
    factor = param("sim.server.speed_factor") if speed_factor is None else Fraction(speed_factor)
    if factor <= 0:
        return None
    return param("snapshot.save.interval") * 10**9 / factor


def speed_check(tick_times, gaps=None, speed_factor=None, has_factor=True):
    """A-CI.030 and A-CI.042: `tick_times` holds the nanoseconds of each
    tick, `gaps` the nanoseconds between the end of a tick and the start of
    the next one. Returns the ticks of a window, the count of windows, the
    limit in nanoseconds, the slowest window and the failure."""
    gaps = gaps or {}
    window = snapshot_interval_ticks(param("snapshot.save.interval"))
    limit = allowed_nanoseconds(speed_factor) if has_factor else None
    if limit is None or len(tick_times) < window:
        return window, 0, limit, None, 1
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


def speed_test(tick_times, program_built=True, program_stopped=True, below_largest=(0, 0, 0)):
    """A-CI.030 and A-CI.042: the failure of the speed test. The check fails
    if its build produces no program, if the program ends before it has
    stopped, or if the table `setup` of the speed match names a width, a
    height or a count of players below the largest; `below_largest` holds
    the largest value minus the named value for the three."""
    if not program_built or not program_stopped:
        return 1
    if any(difference > 0 for difference in below_largest):
        return 1
    return speed_check(tick_times)[4]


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
    """A-CI.031: the checks evaluated, the run failure and the count of
    lines `failed:` of a run that evaluates no check. `minutes` is None for
    an entry without a value."""
    if minutes is None or Fraction(minutes) <= 0:
        return 0, 1, 1
    failure = time_limit_check(end_second, time_limit_seconds(minutes))[0]
    return len(CHECKS), failure, 0


# ---------------------------------------------------------------------------
# The cases
# ---------------------------------------------------------------------------

# Case 1
show(1, "runs_for_three_changes", runs([1, 1, 1]))
show(1, "runs_for_two_commits_together", runs([2]))
show(1, "commit_of_run_for_two", commit_of_run(2))
show(1, "first_run_failures", run_result(own_failures=["A-CI.026"], not_produced=["index"])[2])
show(1, "second_run_failures", run_result()[2])

# Case 2: in a test repository in which the two entries have a value, the
# count of A-CI.005 is 0, and the report holds no line of that rule.
evaluated, failed, failure = run_result()
show(2, "checks_evaluated", evaluated)
show(2, "checks_failed", failed)
show(2, "run_failures", failure)
entries_of_repository = [name for name in REPOSITORY_VALUES if REPOSITORY_VALUES[name] is None]
ENTRY_LINES = 0 if not entries_of_repository else len(entries_of_repository) + 1
show(2, "report_lines", report_lines(failed_checks(), entry_lines=ENTRY_LINES)[0])
show(2, "exit_code", exit_code(failed_checks()))

# Case 3
evaluated, failed, failure = run_result(own_failures=["A-CI.027"])
shown = failed_checks(own_failures=["A-CI.027"])
show(3, "checks_evaluated", evaluated)
show(3, "checks_failed", failed)
show(3, "rules_shown", report_lines(shown)[1])
show(3, "report_lines", report_lines(shown, entry_lines=ENTRY_LINES)[0])
show(3, "run_failures", failure)
show(3, "exit_code", exit_code(shown))

# Case 4: the count file of A-CI.029 is not written, because the check of
# A-CI.028 starts no Godot process without the library.
parts_built, build_failure = build_check(parts_that_fail=["godot-bridge"])
not_produced = ["lib:godot-bridge", "tests:godot-bridge", "count-file"]
evaluated, failed, failure = run_result(
    own_failures=["A-CI.004"] if build_failure else [], not_produced=not_produced,
)
shown = failed_checks(own_failures=["A-CI.004"] if build_failure else [], not_produced=not_produced)
show(4, "build_check_failures", build_failure)
show(4, "checks_evaluated", evaluated)
show(4, "checks_failed", failed)
show(4, "shown_position_of_build_check", shown.index("A-CI.004") + 1)
show(4, "shown_position_of_test_check", shown.index("A-CI.009") + 1)
show(4, "shown_position_of_godot_start_check", shown.index("A-CI.028") + 1)
show(4, "shown_position_of_view_check", shown.index("A-CI.029") + 1)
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
not_ended = failed_checks(not_ended=["A-CI.030", "A-CI.039"] if late_failure else [])
show(7, "checks_failed", len(not_ended))
show(7, "rules_shown", report_lines(not_ended, time_limit=bool(late_failure))[1])
show(7, "checks_evaluated", len(CHECKS))
show(7, "run_failures", exit_code(not_ended, time_limit=bool(late_failure)))
show(7, "checks_failed_without_machine_file", len(failed_checks(not_produced=["machine-file:macos"])))

# Case 8
machines, machines_of_tests, tests_on_linux, server_builds, received = machines_of_a_run()
show(8, "machines", machines)
show(8, "machines_that_ran_the_tests", machines_of_tests)
show(8, "tests_on_linux", tests_on_linux)
show(8, "server_builds", server_builds)
show(8, "programs_received", received)
show(8, "machine_files", machines - 1)
TOOLCHAIN = '[toolchain]\nchannel = "1.0.0"\n'
SETUP = '#!/usr/bin/env bash\nGODOT_TAG="1.0-stable"\n'
assert parts_that_fail_without_version(TOOLCHAIN) == [] and names_godot_version(SETUP)
# Second start: the file is absent. No build is made, so the tool is not
# built (A-CI.026) and the speed test has no program (A-CI.030).
failing = parts_that_fail_without_version(None)
parts_built, build_failure = build_check(parts_that_fail=failing)
show(8, "builds_made_without_compiler_version", parts_built)
show(8, "build_check_failures_without_compiler_version", build_failure)
show(8, "tool_failures_without_compiler_version", tool_check(None, built=not failing))
show(8, "speed_failures_without_compiler_version",
     speed_test([1] * 400, program_built="server" not in parts_not_built(failing)))
# Third start: the file holds no key `channel`.
show(8, "build_check_failures_without_channel",
     build_check(parts_that_fail=parts_that_fail_without_version('[toolchain]\nprofile = "minimal"\n'))[1])
# Fourth start: no line names the version of Godot. No Godot process
# starts, and no count file is written.
started = names_godot_version('#!/usr/bin/env bash\nset -euo pipefail\n')
show(8, "godot_start_failures_without_godot_version", godot_start_check(True, 0, process_started=started))
show(8, "view_failures_without_godot_version", view_check(1 if started else None))
show(8, "build_check_failures_without_godot_version",
     build_check(parts_that_fail=parts_that_fail_without_version(TOOLCHAIN))[1])
# Fifth start: the file is absent.
show(8, "godot_start_failures_without_setup_file",
     godot_start_check(True, 0, process_started=names_godot_version(None)))
# Sixth start: the file names a version, and no Godot process starts.
show(8, "godot_start_failures_without_godot_process",
     godot_start_check(True, 0, process_started=False))
# Seventh start: the value of the key `channel` holds no character.
show(8, "build_check_failures_with_empty_channel",
     build_check(parts_that_fail=parts_that_fail_without_version('[toolchain]\nchannel = ""\n'))[1])
# Eighth start: the line of `tools/setup.sh` names a version with no character.
show(8, "godot_start_failures_with_empty_godot_version",
     godot_start_check(True, 0, process_started=names_godot_version('#!/usr/bin/env bash\nGODOT_TAG=""\n')))

# Case 9
parts_built, build_failure = build_check()
show(9, "parts_built", parts_built)
show(9, "static_library_built", 1 if "sim-ffi" not in parts_not_built([]) else 0)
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
show(11, "entry_lines", 0 if counted == 0 else counted + 1)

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
show(12, "entry_lines", 0 if counted == 0 else counted + 1)
show(12, "first_entry_is_update_interval",
     1 if sorted(["soil.slide.tick_count_max", "sim.slow_update.interval"])[0] == "sim.slow_update.interval" else 0)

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
show(14, "update_interval_in_third_test", TEST_FILE_VALUES["sim.slow_update.interval"])
show(14, "update_interval_in_run", REPOSITORY_VALUES["sim.slow_update.interval"])
# The second and the third test have the same three inputs (A-CI.006).
inputs_of_second_and_third = {("no entry named", (), ()), ("no entry named", (), ())}
show(14, "builds_for_second_and_third_test", len(inputs_of_second_and_third))
show(14, "probes_in_run", 0)

# Case 15
reports = test_reports_failure(build_fails=True, expected_build_failures=1)
show(15, "tests_that_report_a_failure", reports)
show(15, "test_check_failures", test_check(failing_tests=reports))
show(15, "build_check_failures", build_check()[1])
show(15, "test_check_failures_with_other_expectation",
     test_check(failing_tests=test_reports_failure(build_fails=True, expected_build_failures=0)))
show(15, "test_check_failures_without_count",
     test_check(failing_tests=test_reports_failure(build_fails=True, expected_build_failures=None)))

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
show(16, "build_check_failures",
     build_check(reading_failures=[name for name, fails in (("A-CI.022", float_failures), ("A-CI.023", collection_failures), ("A-CI.024", static_failures)) if fails])[1])

# Case 17
show(17, "parts_tested", len(PARTS))
test_functions, of_determinism_cases = 12, 1
show(17, "tests_run", test_functions - of_determinism_cases)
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
show(18, "rule_line_failures_with_sign_of_test", rule_line_check(" Rule: F-FIX.001", sign="//"))
show(18, "rule_line_failures_in_block_comment", rule_line_check(" Rule: F-FIX.unknown */", sign="/*"))
show(18, "rule_line_failures_with_inner_sign", rule_line_check(" Rule: F-FIX.001", sign="//!", place=None))
show(18, "rule_line_failures_above_no_function", rule_line_check(" Rule: F-FIX.001", place=None))
show(18, "rule_line_failures_in_script", rule_line_check(" Rule: F-FIX.unknown", sign="#", place="script function"))

# Case 19
show(19, "test_line_failures", test_line_check(True, False))
show(19, "test_line_failures_without_line", test_line_check(False, False))
show(19, "test_line_failures_with_empty_line", test_line_check(True, True))
show(19, "test_line_failures_with_line_first_in_block", test_line_check(True, False))
show(19, "test_line_failures_with_ignore", test_line_check(True, False, ignored=True))
# A test in a documentation comment is no test function (A-CI.044).
show(19, "test_line_failures_with_documentation_test", test_line_check(True, False))

# Case 20
show(20, "implemented", implemented("F-FIX.004", [["F-FIX.004"]]))
show(20, "rule_test_failures", rule_test_check([["F-FIX.004"]], [["F-FIX.004"]]))
show(20, "rule_test_failures_without_test",
     rule_test_check([["F-FIX.004"], ["F-FIX.001"]], [["F-FIX.001"], ["F-FIX.001"]]))
show(20, "implemented_without_line", implemented("F-FIX.004", [["F-FIX.001"]]))
show(20, "rule_test_failures_not_implemented", rule_test_check([["F-FIX.001"]], [["F-FIX.001"], ["F-FIX.001"]]))
# A script function is a function of the checked source text and never a
# test function (A-CI.044).
show(20, "implemented_by_script", implemented("F-FIX.004", [["F-FIX.004"]]))
show(20, "rule_test_failures_with_script", rule_test_check([["F-FIX.004"]], [["F-FIX.004"]]))
show(20, "rule_test_failures_with_test_in_script", rule_test_check([["F-FIX.004"], ["F-FIX.004"]], []))

# Case 21
rules_of_case_71 = ["F-TICK.003", "F-TICK.032"]
case_71 = ("F1-numbers-time-jobs.md", 71)
show(21, "case_test_failures", case_test_check(True, rules_of_case_71, rules_of_case_71, [case_71], case_71))
show(21, "case_test_failures_without_line", case_test_check(True, rules_of_case_71, rules_of_case_71, [], case_71))
show(21, "case_test_failures_not_implemented", case_test_check(True, rules_of_case_71, ["F-TICK.003"], [], case_71))
show(21, "case_test_failures_with_other_number",
     case_test_check(True, rules_of_case_71, rules_of_case_71, [("F1-numbers-time-jobs.md", 70)], case_71))
existing = [("F1-numbers-time-jobs.md", number) for number in range(1, 80)]
show(21, "case_test_failures_with_unknown_case",
     case_test_check(True, rules_of_case_71, rules_of_case_71, [case_71, ("F1-numbers-time-jobs.md", 999)], case_71,
                     existing_cases=existing))
show(21, "case_test_failures_with_missing_rule",
     case_test_check(True, rules_of_case_71, rules_of_case_71, [case_71, case_71], case_71,
                     existing_cases=existing, rules_of_lines=[rules_of_case_71, ["F-TICK.003"]]))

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
computed = compute_match(interval, [("add", 0, 1)], interval)
show(25, "ticks_computed_with_rejected_command", computed[3])
show(25, "determinism_run_failures", 0 if computed[3] == interval else 1)
show(25, "build_match_failures_with_stamp_1", build_match_check(interval, interval, stamps=[1]))

# Case 26
kinds = {"test_order": True, "test_plan": False}
need, failure = command_kind_check(kinds, [])
show(26, "kinds_that_need_covering", need)
show(26, "command_kind_failures", failure)
show(26, "command_kind_failures_with_command", command_kind_check(kinds, ["test_order"])[1])
show(26, "command_kind_failures_with_command_not_applied", command_kind_check(kinds, [])[1])

# Case 27
numbers = tick_numbers_of_records(interval)
for machine in ("windows", "macos", "linux"):
    show(27, f"records_on_{machine}", len(numbers))
show(27, "first_tick_number", numbers[0])
show(27, "last_tick_number", numbers[-1])
# The first record is written before the server receives the command.
show(27, "commands_in_first_record", 0)
show(27, "commands_in_second_record", 1)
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
show(29, "state_differences", determinism_case(lists, 0)[0])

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
# The names of the state registry of "The small record": the names of the
# state entries and `probe.thing_value`, which has no state entry while no
# thing exists (F2, section 9).
NAMES = sorted({key[0] for key in small_record(0)["entries"]} | {"probe.thing_value"})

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
difference = first_difference(lists, NAMES)
show(33, "shown_position_with_other_tick_number", difference["position"])
show(33, "shown_tick_number_on_windows", difference["ticks"][WINDOWS])
show(33, "shown_tick_number_on_macos", difference["ticks"][MACOS])
show(33, "shown_tick_number_on_linux", difference["ticks"][LINUX])
show(33, "state_entry_lines_shown", 1 if "name_position" in difference else 0)

# Case 34
lists = lists_of_case_31()
lists[MACOS].pop()
show(34, "comparison_failures", comparison_check(lists))
counts = first_difference(lists, NAMES)["counts"]
show(34, "shown_records_on_windows", counts[WINDOWS])
show(34, "shown_records_on_macos", counts[MACOS])
show(34, "shown_records_on_linux", counts[LINUX])
# A machine without a list: the check fails by A-CI.035, and the word `none`
# stands for the machine.
show(34, "comparison_failures_without_list", len(failed_checks(not_produced=["records"])))
show(34, "none_shown_for_macos", 1)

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
show(36, "shown_map_entry_none_on_linux", 1 if entries[LINUX] is None else 0)
lists = lists_of_case_31()
del lists[MACOS][2]["entries"][("probe.ledger_value", 0)]
difference = first_difference(lists, NAMES)
show(36, "absent_shown_for_macos", 0 if difference["present"][MACOS] else 1)
position, entries = first_list_difference([(7, 8, 9, 4), (7, 8, 9), (7, 8, 9, 4)])
show(36, "shown_list_position_with_short_list", position)
show(36, "none_shown_for_short_list", 1 if entries[MACOS] is None else 0)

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
show(37, "state_differences_with_probe", count)
show(37, "determinism_case_failures_with_probe", failure)
# A test build that fails on one machine, and a determinism case without
# the line `state_differences`, fail the check (A-CI.020).
show(37, "determinism_case_failures_without_test_build", 1)
show(37, "determinism_case_failures_without_expected_line", 1)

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
show(39, "float_check_failures_with_field_positions",
     float_check([("identifier", "a"), ("identifier", "pair"), ("sign", "."), ("number", "0.1")]))
show(39, "float_check_failures_with_base_sixteen",
     float_check([("identifier", "a"), ("number", "0x1f32"), ("sign", "+"), ("number", "0x2e3")]))
F64_LINE = [("identifier", "a"), ("identifier", "f64"), ("identifier", "x")]
show(39, "float_check_failures_in_test_of_library", float_check(F64_LINE))
show(39, "float_check_failures_in_build_script", float_check(F64_LINE, place="crates/sim/build.rs"))
show(39, "float_check_failures_in_file_of_other_system",
     float_check(F64_LINE, place="crates/sim/src, read for another operating system only"))
show(39, "float_check_failures_in_dependency", float_check(F64_LINE, place="src of a library that crates/sim depends on"))
show(39, "float_check_failures_in_test_directory", float_check(F64_LINE, place="crates/sim/tests"))
show(39, "float_check_failures_in_server", float_check(F64_LINE, place="crates/server"))
reading = float_check([("identifier", "a"), ("identifier", "f32"), ("identifier", "x")])
show(39, "build_check_failures_with_type", build_check(reading_failures=["A-CI.022"] if reading else [])[1])
# The build of the program for A-CI.030 makes the same reading (A-CI.004).
show(39, "speed_failures_with_type",
     speed_test([1] * 400, program_built="server" not in parts_not_built(["sim"] if reading else [])))

# Case 40
show(40, "collection_check_failures_with_hash_map", collection_check([("identifier", "m"), ("identifier", "HashMap")]))
show(40, "collection_check_failures_with_longer_name", collection_check([("identifier", "m"), ("identifier", "FxHashMap")]))
show(40, "collection_check_failures_with_hash_set", collection_check([("identifier", "s"), ("identifier", "HashSet")]))
show(40, "collection_check_failures_with_hash_table", collection_check([("identifier", "t"), ("identifier", "HashTable")]))
show(40, "collection_check_failures_with_ordered_map", collection_check([("identifier", "m"), ("identifier", "BTreeMap")]))
show(40, "collection_check_failures_in_comment", collection_check([]))
show(40, "collection_check_failures_with_other_name", collection_check([("identifier", "hash_map_count"), ("number", "0")]))
show(40, "collection_check_failures_in_server",
     collection_check([("identifier", "m"), ("identifier", "HashMap")], place="crates/server"))
show(40, "collection_check_failures_in_dependency",
     collection_check([("identifier", "m"), ("identifier", "HashMap")], place="src of a library that crates/sim depends on"))
reading = collection_check([("identifier", "m"), ("identifier", "HashMap")])
show(40, "build_check_failures_with_hash_map", build_check(reading_failures=["A-CI.023"] if reading else [])[1])

# Case 41
show(41, "static_check_failures_with_mut", static_check({"kind": "static", "mut": True, "type_names": ["i64"]}))
show(41, "static_check_failures_inside_function",
     static_check({"kind": "static", "mut": True, "type_names": ["i64"], "inside_function": True}))
show(41, "static_check_failures_with_atomic", static_check({"kind": "static", "type_names": ["AtomicI64"]}))
show(41, "static_check_failures_with_mutex", static_check({"kind": "static", "type_names": ["Mutex", "i64"]}))
show(41, "static_check_failures_with_thread_local", static_check({"macro": "thread_local"}))
show(41, "static_check_failures_with_table", static_check({"kind": "static", "type_names": ["i64"]}))
show(41, "static_check_failures_with_constant", static_check({"kind": "const", "type_names": ["i64"]}))
reading = static_check({"kind": "static", "mut": True, "type_names": ["i64"]})
show(41, "build_check_failures_with_mut", build_check(reading_failures=["A-CI.024"] if reading else [])[1])

# Case 42
show(42, "tool_test_failures", tool_test_check(0))
show(42, "tool_test_failures_with_changed_value", tool_test_check(1))

# Case 43
show(43, "tool_failures", tool_check(0))
show(43, "tool_failures_with_duplicate", tool_check(1))
show(43, "tool_failures_with_script", tool_check(1))
show(43, "tool_failures_without_build", tool_check(None, built=False))

# Case 44
index = ["line 1", "line 2", "line 3"]
show(44, "index_failures", index_check(index, index))
show(44, "index_failures_with_old_index", index_check(index, index[:-1]))
failed_count = run_result(own_failures=["A-CI.026"], not_produced=["index"])[1]
show(44, "index_failures_without_tool_output", failed_count - tool_check(1))

# Case 45
show(45, "ticks_of_scripted_match", 20)
show(45, "godot_start_failures", godot_start_check(True, 0))
show(45, "godot_start_failures_without_library", godot_start_check(False, 0))
show(45, "godot_start_failures_with_exit_code", godot_start_check(True, 3))
for tick_count in (0, 1, 2):
    show(45, f"godot_start_failures_with_tick_count_{tick_count}",
         godot_start_check(True, scripted_match_exit_code(tick_count)))
show(45, "godot_start_failures_with_rejected_command", godot_start_check(True, scripted_match_exit_code(20, stamps=[0])))
show(45, "godot_start_failures_without_match_file", godot_start_check(True, scripted_match_exit_code(20, readable=False)))

# Cases 46 to 48
for case, views in ((46, 0), (47, 1), (48, 2)):
    show(case, "views_counted", views)
    show(case, "view_failures", view_check(views))
# Case 46: the count does not change the exit code (A-CI.029).
show(46, "godot_start_failures", godot_start_check(True, scripted_match_exit_code(20)))
show(46, "view_failures_without_count_file", view_check(None))
# Third start: the script writes the count before it ends the process.
views = 1
show(46, "views_counted_with_rejected_command", views)
show(46, "view_failures_with_rejected_command", view_check(views))
show(46, "godot_start_failures_with_rejected_command", godot_start_check(True, scripted_match_exit_code(20, stamps=[0])))

# Cases 49 to 51: 400 ticks of 1000000 nanoseconds; the tick 250 is slower.
TICK = 1000000


def times_with_slow_tick(ticks, slow_tick, slow_time):
    return [slow_time if tick == slow_tick else TICK for tick in range(1, ticks + 1)]


window, windows, limit, _, _ = speed_check(times_with_slow_tick(400, 250, TICK))
at_limit = limit - (window - 1) * TICK
show(49, "window_ticks", window)
show(49, "windows", windows)
show(49, "limit_nanoseconds", limit)
show(50, "limit_seconds", window_limit_seconds())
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
show(52, "speed_failures_one_tick_below_interval", speed_check([TICK] * (window - 1))[4])
_, windows, _, _, failure = speed_check([TICK] * (window + 1))
show(52, "windows_one_tick_above_interval", windows)
show(52, "speed_failures_one_tick_above_interval", failure)

# Case 53
evaluated, failure, shown = run_with_time_limit("0", 0)
show(53, "checks_evaluated_with_zero", evaluated)
show(53, "run_failures_with_zero", failure)
show(53, "rules_shown_with_zero", shown)
evaluated, failure, _ = run_with_time_limit(None, 0)
show(53, "checks_evaluated_without_value", evaluated)
show(53, "run_failures_without_value", failure)
half_minute = time_limit_seconds("0.5")
show(53, "half_minute_limit_seconds", half_minute)
evaluated, failure, _ = run_with_time_limit("0.5", half_minute)
show(53, "checks_evaluated_with_half_minute", evaluated)
show(53, "run_failures_with_half_minute", failure)
evaluated, failure, _ = run_with_time_limit("-1", 0)
show(53, "checks_evaluated_below_zero", evaluated)
show(53, "run_failures_below_zero", failure)

# Case 54
show(54, "sim_test_failures", sim_test_check(rule_in_sim=True, test_in_sim=True))
show(54, "sim_test_failures_with_test_in_server", sim_test_check(rule_in_sim=True, test_in_sim=False))
show(54, "rule_test_failures_with_test_in_server", rule_test_check([["F-FIX.004"]], [["F-FIX.004"]]))
show(54, "sim_test_failures_for_rule_of_server", sim_test_check(rule_in_sim=False, test_in_sim=False))

# Case 55
named = {part: list(others) for part, others in ALLOWED_PARTS.items()}
show(55, "dependency_failures", dependency_check(named))
show(55, "dependency_failures_with_server_in_sim_ffi", dependency_check(dict(named, **{"sim-ffi": ["sim", "server"]})))
# A library outside the repository is none of the five parts and is not read.
show(55, "dependency_failures_with_outside_library", dependency_check(named))
show(55, "dependency_failures_with_sim_in_bridge",
     dependency_check(dict(named, **{"godot-bridge": ["protocol", "server", "sim"]})))
show(55, "dependency_failures_with_protocol_in_tests_of_sim", dependency_check(dict(named, sim=["protocol"])))

# Cases 56 and 57: the small test parameter file of F2.
small_interval = snapshot_interval_ticks(SMALL_FILE_SNAPSHOT_INTERVAL)
TICK_COUNT = 12
for name, stamp in (("below", TICK_COUNT - 1), ("at", TICK_COUNT), ("above", TICK_COUNT + 1)):
    computed = compute_match(TICK_COUNT, [("add", stamp, 7)], small_interval)
    show(56, f"probe_value_with_stamp_{name}", computed[4])
show(56, "ticks_computed", computed[3])
show(56, "commands_rejected_at_receiving", computed[6])

computed = compute_match(TICK_COUNT, [("order", TICK_COUNT, TICK_COUNT - 1)], small_interval)
show(57, "records", len(computed[0]))
show(57, "ticks_not_replayed", computed[1])
show(57, "replayed_ticks", computed[2])
show(57, "sim_tick_at_stop", computed[3])
computed = compute_match(TICK_COUNT, [("order", TICK_COUNT, TICK_COUNT)], small_interval)
show(57, "records_with_target_at_tick_count", len(computed[0]))
show(57, "replayed_ticks_with_target_at_tick_count", computed[2])
show(57, "replaying_at_stop", computed[7])
computed = compute_match(0, [], small_interval)
show(57, "records_with_tick_count_0", len(computed[0]))
show(57, "ticks_computed_with_tick_count_0", computed[3])

# Case 58
show(58, "limit_nanoseconds_with_factor_40", allowed_nanoseconds("40"))
show(58, "speed_failures_with_factor_40", speed_check([TICK] * 400, speed_factor="40")[4])
show(58, "speed_failures_with_factor_0", speed_check([TICK] * 400, speed_factor="0")[4])
show(58, "speed_failures_with_factor_below_0", speed_check([TICK] * 400, speed_factor="-1")[4])
show(58, "speed_failures_without_factor", speed_check([TICK] * 400, has_factor=False)[4])
third = allowed_nanoseconds("3")
below = third.numerator // third.denominator
for name, slowest in (("below", below), ("above", below + 1)):
    slow_tick = slowest - (window - 1) * TICK
    show(58, f"speed_failures_{name}_limit_without_exact_decimal_text",
         speed_check(times_with_slow_tick(400, 250, slow_tick), speed_factor="3")[4])

# Case 59
show(59, "written_true", int(written_form(True)))
show(59, "written_false", int(written_form(False)))
show(59, "written_whole_number", int(written_form(-5)))
show(59, "written_fixed_point_number", int(written_form(int(Fraction("1.5") * 2**int(param("sim.fixed.fraction_bit_count"))))))
show(59, "characters_of_list", len(written_form([7, 8, 9])))
show(59, "characters_of_ordered_map", len(written_form({5: 50, 2: 20})))
show(59, "characters_of_pair", len(written_form((25, 0))))
show(59, "characters_of_text", len(written_form("add")))

# Case 60: the builds of the five Rust parts in one run (A-CI.040).
builds = {"A-CI.004": len(PARTS), "A-CI.009": len(PARTS), "A-CI.016": machines_of_a_run()[3], "A-CI.021": no_std_check()[0], "A-CI.030": 1}
show(60, "builds_with_release_settings", sum(builds.values()))
show(60, "builds_with_other_settings", 0)
show(60, "test_builds_with_release_settings", 1)

# Case 61
GOOD = {"setup": {}, "tick_count": int(interval), "commands": [{"stamp": 5, "player": 0, "arrival": 0, "kind": "add", "content": 3}]}


def changed(**changes):
    file = {key: value for key, value in GOOD.items()}
    file.update(changes)
    return file


def match_failure(file):
    readable = match_file_readable(file)
    return build_match_check(file["tick_count"] if readable else 0, interval, readable=readable)


show(61, "build_match_failures", match_failure(GOOD))
show(61, "build_match_failures_without_file", match_failure(None))
show(61, "checks_failed_without_build_match",
     len(failed_checks(own_failures=["A-CI.014"], not_produced=["build-match", "records", "applied-kinds"])))
without_tick_count = {key: value for key, value in GOOD.items() if key != "tick_count"}
show(61, "build_match_failures_without_tick_count", match_failure(without_tick_count))
show(61, "build_match_failures_with_unknown_kind",
     match_failure(changed(commands=[{"stamp": 5, "player": 0, "arrival": 0, "kind": "test_unknown", "content": 3}])))
show(61, "build_match_failures_with_unknown_argument",
     match_failure(changed(commands=[{"stamp": 5, "player": 0, "arrival": 0, "kind": "add", "amount": 3}])))
show(61, "build_match_failures_with_text_as_tick_count", match_failure(changed(tick_count="200")))
# A-CI.042: a width, a height or a count of players below the largest fails
# the check of A-CI.030. Each triple holds the largest value minus the named
# value of the width, of the height and of the count of players.
show(61, "speed_failures_with_smaller_map", speed_test([TICK] * 400, below_largest=(1, 0, 0)))
show(61, "speed_failures_with_smaller_height", speed_test([TICK] * 400, below_largest=(0, 1, 0)))
show(61, "speed_failures_with_fewer_players", speed_test([TICK] * 400, below_largest=(0, 0, 1)))
assert speed_test([TICK] * 400) == 0
show(61, "build_match_failures_with_fourth_key", match_failure(changed(notes="a text")))
show(61, "build_match_failures_with_additional_argument",
     match_failure(changed(commands=[{"stamp": 5, "player": 0, "arrival": 0, "kind": "add", "content": 3, "amount": 3}])))
show(61, "build_match_failures_without_argument",
     match_failure(changed(commands=[{"stamp": 5, "player": 0, "arrival": 0, "kind": "add"}])))

# Case 62
show(62, "check_program_test_failures", test_check())
show(62, "check_program_test_failures_with_failing_test", test_check(failing_tests=1))
show(62, "check_program_test_failures_without_build", test_check(parts_without_test_build=1))

# Case 63
computed = compute_match(
    TICK_COUNT, [("add", 13, 1), ("create", 9, 4), ("order", 6, 5), ("create", 0, 4)], small_interval
)
applied = sorted(set(computed[5]))
show(63, "kinds_applied", len(applied))
for kind in ("order", "add", "create"):
    show(63, f"{kind}_covered", 1 if kind in applied else 0)
# Second start: a probe in `step_commands` rejects the one command, of the
# kind `create`. The command is applied and covers its kind (A-CI.015).
computed = compute_match(TICK_COUNT, [("create", 3, 4)], small_interval, rejected_in_step=["create"])
applied = sorted(set(computed[5]))
show(63, "kinds_applied_with_rejected_command", len(applied))
show(63, "create_covered_with_rejected_command", 1 if "create" in applied else 0)
show(63, "things_with_rejected_command", computed[8])

# Case 64
show(64, "speed_failures_without_program", speed_test([TICK] * 400, program_built=False))
show(64, "speed_failures_with_early_end", speed_test([TICK] * 150, program_stopped=False))

# Case 65: five comparisons that find a difference, in the order in which
# they end. Each finds lists of different length, which is one line
# `records:` (A-CI.019, part (d)); a determinism case has its line `case`
# before it.
A1_FILE, B1_FILE, F1_FILE = "A1-automated-build.md", "B1-test.md", "F1-numbers-time-jobs.md"
ended = [(B1_FILE, 10), None, (F1_FILE, 72), (A1_FILE, 29), (B1_FILE, 2)]
# The order in which the comparisons end is neither the order of A-CI.037
# nor its reverse.
assert ended != comparison_order(ended) and ended != comparison_order(ended)[::-1]
without_last_of_macos = lists_of_case_31()
without_last_of_macos[MACOS].pop()
without_last_of_linux = lists_of_case_31()
without_last_of_linux[LINUX].pop()
own = []
if comparison_check(without_last_of_macos):
    own.append("A-CI.018")
if determinism_case(without_last_of_linux, 0)[1]:
    own.append("A-CI.020")
shown = failed_checks(own_failures=own)
show(65, "checks_failed", len(shown))
lines, rules_shown = report_lines(shown, entry_lines=ENTRY_LINES)
show(65, "rules_shown", rules_shown)
line_of = {}
for comparison in comparison_order(ended):
    lists = without_last_of_macos if comparison is None else without_last_of_linux
    assert "counts" in first_difference(lists, NAMES)
    line_of[comparison] = lines + 1
    lines += 1 if comparison is None else 2
show(65, "report_lines", lines)
show(65, "line_of_build_match_difference", line_of[None])
show(65, "line_of_case_29_of_first_file", line_of[(A1_FILE, 29)])
show(65, "line_of_case_2_of_second_file", line_of[(B1_FILE, 2)])
show(65, "line_of_case_10_of_second_file", line_of[(B1_FILE, 10)])
show(65, "line_of_case_72_of_third_file", line_of[(F1_FILE, 72)])
