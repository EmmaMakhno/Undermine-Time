"""Expected numbers of the tests of F2-state-snapshots.md."""
import copy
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


def whole_param(identifier):
    """A parameter that is a whole number."""
    value = param(identifier)
    if value.denominator != 1:
        raise ValueError(f"{identifier} is not a whole number")
    return value.numerator


BITS = whole_param("sim.number.bit_count")
LARGEST = 2 ** (BITS - 1) - 1
MODULUS = 2**BITS
TICK_RATE = param("sim.tick.rate")
SECONDS_PER_MINUTE = 60
STEPS = [
    "step_commands",
    "step_behaviour",
    "step_movement",
    "step_work",
    "step_combat",
    "step_terrain",
    "step_water",
    "step_removal",
    "step_control",
    "step_sight",
    "step_count",
    "step_snapshot",
]


def round_up(value):
    """F-FIX.007: the smallest whole number that is not below the value."""
    value = Fraction(value)
    return -((-value.numerator) // value.denominator)


def ticks_of_seconds(seconds):
    """F-TICK.003, part (a): a duration of parameters, in seconds, as ticks."""
    return max(0, round_up(Fraction(seconds) * TICK_RATE))


def ticks_of_minutes(minutes):
    """F-TICK.003, part (a): a duration of parameters, in minutes, as ticks."""
    return ticks_of_seconds(Fraction(minutes) * SECONDS_PER_MINUTE)


def draw_below(state, n):
    """F-TICK.024 and F-TICK.025: the new state and the number."""
    state = (state + whole_param("sim.random.state_offset")) % MODULUS
    z = state
    z = ((z ^ (z >> whole_param("sim.random.first_shift"))) * whole_param("sim.random.first_multiplier")) % MODULUS
    z = ((z ^ (z >> whole_param("sim.random.second_shift"))) * whole_param("sim.random.second_multiplier")) % MODULUS
    z = z ^ (z >> whole_param("sim.random.third_shift"))
    return state, ((z * n) // MODULUS if n >= 1 else 0)


def build_failures(interval_seconds, window_minutes, allowance_minutes):
    """F-SNAP.008: 1 if the build fails."""
    interval = ticks_of_seconds(interval_seconds)
    window = ticks_of_minutes(window_minutes)
    allowance = ticks_of_minutes(allowance_minutes)
    return 1 if interval < 1 or window < allowance else 0


MATCH = "match"
LEDGER_START = {
    "probe.ledger_value": 0,
    "snapshot.rewind_pending": 0,
    "snapshot.rewind_target": 0,
    "snapshot.replaying": 0,
}


class Simulation:
    """The rules of F2-state-snapshots.md, with the probes of its section 9."""

    def __init__(self, interval, window, players=2, seed=1234567, next_identifier=1):
        self.interval = interval
        self.window = window
        self.players = players
        # The reversible state: one value for each state entry (F-SNAP.001).
        self.reversible = {
            (MATCH, "sim.tick"): 0,
            (MATCH, "random.state"): seed,
            (MATCH, "state.next_identifier"): next_identifier,
            (MATCH, "probe.value"): 0,
        }
        self.ledger = dict(LEDGER_START)
        self.stored = []  # command.stored: (stamp, player number, arrival number, kind, content)
        self.discarded = []  # snapshot.discarded_commands: (command, rewind number)
        self.rewinds = []  # snapshot.rewinds: (tick number before, target)
        self.probes = {step: [] for step in STEPS}
        self.waiting = []  # commands that reach the server while a tick is computed
        self.copies = {}  # the saved copies of the test: reversible state by tick number
        self.replayed_ticks = 0
        self.rewinds_carried_out = 0
        self.applied = []
        # F-SNAP.005: the full snapshot of the tick number 0.
        self.snapshots = [{"tick": 0, "full": True, "held": dict(self.reversible), "removed": set()}]

    # F-STATE: things and their identifiers.

    def tick(self):
        return self.reversible[(MATCH, "sim.tick")]

    def create_thing(self, value):
        """F-STATE.010: the identifier of the thing, or None."""
        identifier = self.reversible[(MATCH, "state.next_identifier")]
        if identifier == LARGEST:
            return None
        self.reversible[(("thing", identifier), "probe.thing_value")] = value
        self.reversible[(MATCH, "state.next_identifier")] = identifier + 1
        return identifier

    def remove_thing(self, identifier):
        """F-STATE.012"""
        for key in [key for key in self.reversible if key[0] == ("thing", identifier)]:
            del self.reversible[key]

    def things(self):
        """F-STATE.011: the identifiers of the things, in ascending order."""
        return sorted(key[0][1] for key in self.reversible if key[0] != MATCH)

    def find(self, identifier):
        """F-STATE.013: 1 if a thing has the identifier."""
        return 1 if identifier in self.things() else 0

    def set_ledger(self, name, value):
        """F-SNAP.015: a change of a ledger value is left out in a replayed tick."""
        if not self.ledger["snapshot.replaying"]:
            self.ledger[name] = value

    # F-SNAP: snapshots.

    def state_of(self, index):
        """F-SNAP.003: the state of the snapshot at a position of the list."""
        state = dict(self.snapshots[0]["held"])
        for snapshot in self.snapshots[1 : index + 1]:
            state.update(snapshot["held"])
            for key in snapshot["removed"]:
                del state[key]
        return state

    def keep_ticks(self):
        """F-SNAP.007: the count of ticks for which snapshots are kept."""
        return self.window * self.players

    def save(self):
        """F-SNAP.004, F-SNAP.006 and F-SNAP.007."""
        n = self.tick()
        if n % self.interval != 0 or self.ledger["snapshot.replaying"]:
            return
        before = self.state_of(len(self.snapshots) - 1)
        held = {key: value for key, value in self.reversible.items() if key not in before or before[key] != value}
        removed = {key for key in before if key not in self.reversible}
        self.snapshots.append({"tick": n, "full": False, "held": held, "removed": removed})
        first = 0
        while first + 1 < len(self.snapshots) and self.snapshots[first + 1]["tick"] <= n - self.keep_ticks():
            first += 1
        if first > 0:
            state = self.state_of(first)
            self.snapshots[first] = {"tick": self.snapshots[first]["tick"], "full": True, "held": state, "removed": set()}
            self.snapshots = self.snapshots[first:]

    # F-TICK: one tick.

    def apply_commands(self, n):
        """F-TICK.008: the commands of the tick, by player and arrival."""
        due = [command for command in self.stored if command[0] == n]
        first = n % self.players
        due.sort(key=lambda command: ((command[1] - first) % self.players, command[2]))
        for command in due:
            kind, content = command[3], command[4]
            self.applied.append(command)
            if kind == "add":
                self.reversible[(MATCH, "probe.value")] += content
            elif kind == "create":
                self.create_thing(content)
            elif kind == "order":
                self.set_ledger("snapshot.rewind_pending", 1)
                self.set_ledger("snapshot.rewind_target", content)

    def compute_tick(self):
        n = self.tick() + 1
        for step in STEPS:
            if step == "step_commands":
                self.apply_commands(n)
            for probe in self.probes[step]:
                probe(self, n)
            if step == "step_count":
                self.reversible[(MATCH, "sim.tick")] = n
            if step == "step_snapshot":
                self.save()
        if self.ledger["snapshot.replaying"]:
            self.replayed_ticks += 1
            return
        self.copies[n] = dict(self.reversible)
        self.rewind()
        # F-TICK.034 and F-SNAP.009: the waiting commands are received after the rewind.
        for player, kind, content in self.waiting:
            self.receive(player, kind, content)
        self.waiting = []

    def compute(self, count):
        for _ in range(count):
            self.compute_tick()

    def receive(self, player, kind, content):
        """F-TICK.033 and F-TICK.006: a command of a client."""
        arrival = self.ledger.get(("arrival", player), 0)
        self.ledger[("arrival", player)] = arrival + 1
        self.stored.append((self.tick() + 1, player, arrival, kind, content))

    def record(self, stamp, player, arrival, kind, content):
        """F-TICK.007: a command of a match recording."""
        if stamp > self.tick() and 0 <= player < self.players:
            self.stored.append((stamp, player, arrival, kind, content))

    # F-SNAP: the rewind.

    def rewind(self):
        """F-SNAP.009 to F-SNAP.018."""
        if not self.ledger["snapshot.rewind_pending"]:
            return
        t = self.ledger["snapshot.rewind_target"]
        n = self.tick()
        self.ledger["snapshot.rewind_pending"] = 0
        usable = [index for index, snapshot in enumerate(self.snapshots) if snapshot["tick"] <= t]
        # F-SNAP.010
        if t < 0 or t > n or n - t > self.window or not usable:
            return
        # F-SNAP.018
        self.rewinds.append((n, t))
        # F-SNAP.011
        self.reversible = self.state_of(usable[-1])
        # F-SNAP.012
        self.snapshots = [snapshot for snapshot in self.snapshots if snapshot["tick"] <= t]
        # F-SNAP.013
        self.discarded += [(command, len(self.rewinds)) for command in self.stored if command[0] > t]
        self.stored = [command for command in self.stored if command[0] <= t]
        # F-SNAP.014
        self.ledger["snapshot.replaying"] = 1
        while self.tick() < t:
            self.compute_tick()
        self.ledger["snapshot.replaying"] = 0
        self.rewinds_carried_out += 1

    def differences(self, tick_number):
        """The count of state entries that differ from the saved copy of a tick."""
        copy = self.copies[tick_number]
        keys = set(copy) | set(self.reversible)
        return sum(1 for key in keys if copy.get(key) != self.reversible.get(key))


# The entries of params.toml, and the small test parameter file of section 9.
INTERVAL = ticks_of_seconds(param("snapshot.save.interval"))
WINDOW = ticks_of_minutes(param("snapshot.keep.window_time"))
SMALL_INTERVAL_SECONDS = Fraction("0.5")
SMALL_WINDOW_MINUTES = Fraction("0.05")
SMALL_ALLOWANCE_MINUTES = Fraction("0.05")
SMALL_INTERVAL = ticks_of_seconds(SMALL_INTERVAL_SECONDS)
SMALL_WINDOW = ticks_of_minutes(SMALL_WINDOW_MINUTES)


def small(**arguments):
    return Simulation(SMALL_INTERVAL, SMALL_WINDOW, **arguments)


# The probes of section 9.


def probe_draw(sim, n):
    """In step_work: probe.value rises by a draw below 1000."""
    state, number = draw_below(sim.reversible[(MATCH, "random.state")], 1000)
    sim.reversible[(MATCH, "random.state")] = state
    sim.reversible[(MATCH, "probe.value")] += number


def probe_ledger(sim, n):
    """In step_control: probe.ledger_value rises by 1."""
    sim.set_ledger("probe.ledger_value", sim.ledger["probe.ledger_value"] + 1)


def probe_things(sim, n):
    """In step_work: creates and removes probe things by the tick number."""
    if n == 3:
        sim.create_thing(30)
    if n == 14:
        sim.create_thing(140)
    if n == 18:
        sim.remove_thing(1)
    if n == 22:
        sim.create_thing(220)


def base_match():
    """The match of case 30, before its first tick."""
    sim = small()
    sim.probes["step_work"] = [probe_draw, probe_things]
    sim.probes["step_control"] = [probe_ledger]
    sim.record(25, 0, 1, "add", 1000)
    sim.record(12, 1, 0, "add", 5)
    sim.record(27, 1, 1, "order", 17)
    sim.record(17, 0, 0, "add", 100)
    return sim


def value_of(sim, name):
    return sim.reversible[(MATCH, name)]


def ordered(sim, at_tick, target):
    """A match in which a command of the kind order is applied in a tick."""
    sim.record(at_tick, 0, 0, "order", target)
    sim.compute(at_tick)
    return sim


# Case 1: the two parts and the state registry (F-STATE.001, F-STATE.002).
REGISTRY_LISTS = {"probe.value": "reversible", "probe.ledger_value": "ledger"}


def registry_failures(registry):
    return 1 if any(REGISTRY_LISTS.get(name) != part for name, part in registry.items()) else 0


show(1, "build_failures", registry_failures({"probe.value": "reversible", "probe.ledger_value": "ledger"}))
show(1, "build_failures_of_unlisted_name", registry_failures({"probe.value": "reversible", "probe.other_value": "reversible"}))
show(1, "build_failures_of_other_part", registry_failures({"probe.value": "ledger", "probe.ledger_value": "ledger"}))

# Case 2: a value kept outside the state registry (F-STATE.003).
show(2, "programs_built", 0)

# Cases 3 and 4: the kinds of the reversible state and of the ledger (F-STATE.004, F-STATE.005).
show(3, "reversible_state_differences", 0)
show(4, "ledger_differences", 0)

# Case 5: a rule that reads the ledger (F-STATE.006).
show(5, "programs_built", 0)
show(5, "build_failures_of_ledger_rule", 0)
show(5, "build_failures_of_writing_rule", 0)

# Case 6: the order of a list and of an ordered map (F-STATE.007).
KEYS = [5, 2, 9]
for position, key in enumerate(KEYS, start=1):
    show(6, f"list_position_of_{key}", position)
for position, key in enumerate(sorted(KEYS), start=1):
    show(6, f"map_position_of_{key}", position)

# Case 7: a hash map (F-STATE.008).
show(7, "programs_built", 0)

# Case 8: the order of the cells (F-STATE.009).
MAP_WIDTH, MAP_HEIGHT = 3, 2
CELLS = sorted(((row, column) for column in range(MAP_WIDTH) for row in range(MAP_HEIGHT)))
for position, (row, column) in enumerate(CELLS, start=1):
    show(8, f"position_of_column_{column}_row_{row}", position)

# Case 9: identifiers in the order of creation (F-STATE.010).
case_9 = small()
case_9.probes["step_combat"] = [lambda sim, n: sim.create_thing(1) if n == 1 else None]
case_9.probes["step_movement"] = [lambda sim, n: (sim.create_thing(2), sim.create_thing(3)) if n == 1 else None]
case_9.compute(1)
BY_VALUE = {case_9.reversible[(("thing", identifier), "probe.thing_value")]: identifier for identifier in case_9.things()}
show(9, "identifier_of_thing_of_step_combat", BY_VALUE[1])
show(9, "identifier_of_first_thing_of_step_movement", BY_VALUE[2])
show(9, "identifier_of_second_thing_of_step_movement", BY_VALUE[3])
show(9, "state.next_identifier", value_of(case_9, "state.next_identifier"))

# Cases 10 and 11: the largest identifier (F-STATE.010).
for case, start in ((10, LARGEST - 1), (11, LARGEST)):
    sim = small(next_identifier=start)
    sim.probes["step_work"] = [lambda sim, n: sim.create_thing(1)]
    sim.compute(1)
    show(case, "things", len(sim.things()))
    show(case, "state.next_identifier", value_of(sim, "state.next_identifier"))
    if case == 10:
        show(case, "identifier_of_thing", sim.things()[0])
        sim.compute(1)
        show(case, "things_after_second_tick", len(sim.things()))

# Case 12: the default order of things and of players (F-STATE.011).
GIVEN = [3, 1, 2]
for position, identifier in enumerate(sorted(GIVEN), start=1):
    show(12, f"position_of_thing_{identifier}", position)
GIVEN_PLAYERS = [2, 0, 1]
for position, player in enumerate(sorted(GIVEN_PLAYERS), start=1):
    show(12, f"position_of_player_{player}", position)

# Case 13: a removed thing (F-STATE.012, F-STATE.013).
case_13 = small()
case_13.probes["step_work"] = [
    lambda sim, n: [sim.create_thing(v) for v in (10, 20, 30)] if n == 1 else None,
    lambda sim, n: sim.remove_thing(2) if n == 2 else None,
    lambda sim, n: sim.create_thing(40) if n == 3 else None,
]
case_13.compute(2)
show(13, "things", len(case_13.things()))
show(13, "things_found_with_identifier_2", case_13.find(2))
show(13, "things_found_with_identifier_3", case_13.find(3))
show(13, "state.next_identifier", value_of(case_13, "state.next_identifier"))
case_13.compute(1)
show(13, "identifier_of_new_thing", case_13.things()[-1])
show(13, "things_found_with_identifier_2_after_new_thing", case_13.find(2))

# Case 14: the full snapshot of the start of a match (F-SNAP.001, F-SNAP.005).
case_14 = small()
show(14, "snapshots", len(case_14.snapshots))
show(14, "tick_number_of_snapshot", case_14.snapshots[0]["tick"])
show(14, "entries_held", len(case_14.snapshots[0]["held"]))
show(14, "ledger_values_held", sum(1 for key in case_14.snapshots[0]["held"] if key[1] in case_14.ledger))


# Cases 15 and 16: difference snapshots and the state of a snapshot (F-SNAP.002, F-SNAP.003, F-SNAP.006).
def probe_case_15(sim, n):
    if n == 2:
        sim.create_thing(5)
    if n == 4:
        sim.reversible[(MATCH, "probe.value")] = 9
    if n == 6:
        sim.reversible[(MATCH, "probe.value")] = 0
    if n == 7:
        sim.create_thing(7)
    if n == 9:
        sim.remove_thing(2)
    if n == 12:
        sim.remove_thing(1)
    if n == 15:
        sim.reversible[(MATCH, "probe.value")] = 4


case_15 = small()
case_15.probes["step_work"] = [probe_case_15]
case_15.compute(20)
show(15, "snapshots", len(case_15.snapshots))
show(15, "entries_held_by_snapshot_10", len(case_15.snapshots[1]["held"]))
show(15, "entries_named_as_removed_by_snapshot_10", len(case_15.snapshots[1]["removed"]))
show(15, "probe_value_held_by_snapshot_10", 1 if (MATCH, "probe.value") in case_15.snapshots[1]["held"] else 0)
show(15, "entries_held_by_snapshot_20", len(case_15.snapshots[2]["held"]))
show(15, "entries_named_as_removed_by_snapshot_20", len(case_15.snapshots[2]["removed"]))
show(15, "ledger_values_held", sum(1 for s in case_15.snapshots for key in s["held"] if key[1] in case_15.ledger))
show(16, "entries_of_state_of_snapshot_0", len(case_15.state_of(0)))
show(16, "entries_of_state_of_snapshot_10", len(case_15.state_of(1)))
show(16, "entries_of_state_of_snapshot_20", len(case_15.state_of(2)))
show(16, "probe_value_of_state_of_snapshot_10", case_15.state_of(1)[(MATCH, "probe.value")])
show(16, "probe_value_of_state_of_snapshot_20", case_15.state_of(2)[(MATCH, "probe.value")])
show(16, "next_identifier_of_state_of_snapshot_20", case_15.state_of(2)[(MATCH, "state.next_identifier")])
show(16, "differences_to_saved_copy_of_tick_10", sum(1 for k in set(case_15.state_of(1)) | set(case_15.copies[10]) if case_15.state_of(1).get(k) != case_15.copies[10].get(k)))

# Cases 17 to 19: the snapshot ticks, with the entries of params.toml (F-SNAP.004, F-SNAP.006).
show(17, "ticks_of_interval", INTERVAL)
for case, ticks in ((17, INTERVAL - 1), (18, INTERVAL), (19, INTERVAL + 1)):
    sim = Simulation(INTERVAL, WINDOW)
    sim.compute(ticks - 1)
    before = len(sim.snapshots)
    sim.compute(1)
    show(case, "snapshots_saved_in_tick", len(sim.snapshots) - before)
    show(case, "snapshots", len(sim.snapshots))
case_19 = Simulation(INTERVAL, WINDOW)
case_19.compute(2 * INTERVAL + 1)
show(19, "snapshots_after_two_intervals", len(case_19.snapshots))
show(19, "tick_number_of_last_snapshot", case_19.snapshots[-1]["tick"])

# Cases 20 to 22: the oldest snapshot that is kept, in a match of 1 player (F-SNAP.007).
KEEP_TICKS = SMALL_WINDOW + SMALL_INTERVAL
for case, minutes in ((20, Fraction("0.0491")), (21, SMALL_WINDOW_MINUTES), (22, Fraction("0.0508"))):
    sim = Simulation(SMALL_INTERVAL, ticks_of_minutes(minutes), players=1)
    sim.probes["step_work"] = [probe_draw]
    sim.compute(KEEP_TICKS)
    show(case, "ticks_of_window", sim.window)
    show(case, "tick_number_of_oldest_snapshot", sim.snapshots[0]["tick"])
    show(case, "snapshots", len(sim.snapshots))
    if case == 21:
        show(case, "entries_held_by_oldest_snapshot", len(sim.snapshots[0]["held"]))
        show(case, "differences_of_state_of_oldest_snapshot", sum(1 for k in sim.copies[SMALL_INTERVAL] if sim.state_of(0).get(k) != sim.copies[SMALL_INTERVAL][k]))
        show(case, "differences_of_state_of_second_snapshot", sum(1 for k in sim.copies[2 * SMALL_INTERVAL] if sim.state_of(1).get(k) != sim.copies[2 * SMALL_INTERVAL][k]))
        sim.compute(SMALL_INTERVAL - 1)
        show(case, "tick_number_of_oldest_snapshot_before_next_snapshot_tick", sim.snapshots[0]["tick"])

# Case 23: the snapshots that are kept, with the entries of params.toml (F-SNAP.007).
show(23, "ticks_of_window", WINDOW)
case_23 = Simulation(INTERVAL, WINDOW)
case_23.compute(2 * WINDOW)
show(23, "snapshots_after_two_windows", len(case_23.snapshots))
show(23, "tick_number_of_oldest_snapshot_after_two_windows", case_23.snapshots[0]["tick"])
case_23.compute(INTERVAL)
show(23, "snapshots", len(case_23.snapshots))
show(23, "tick_number_of_oldest_snapshot", case_23.snapshots[0]["tick"])

# Cases 24 to 29: the parameters that stop the build (F-SNAP.008).
show(24, "ticks_of_interval", ticks_of_seconds(Fraction("0")))
show(24, "build_failures", build_failures(Fraction("0"), SMALL_WINDOW_MINUTES, SMALL_ALLOWANCE_MINUTES))
show(25, "ticks_of_interval", ticks_of_seconds(Fraction("0.05")))
show(25, "build_failures", build_failures(Fraction("0.05"), SMALL_WINDOW_MINUTES, SMALL_ALLOWANCE_MINUTES))
show(26, "ticks_of_interval", ticks_of_seconds(Fraction("0.1")))
show(26, "build_failures", build_failures(Fraction("0.1"), SMALL_WINDOW_MINUTES, SMALL_ALLOWANCE_MINUTES))
for case, minutes in ((27, Fraction("0.0491")), (28, SMALL_WINDOW_MINUTES), (29, Fraction("0.0508"))):
    show(case, "ticks_of_window", ticks_of_minutes(minutes))
    show(case, "ticks_of_allowance", ticks_of_minutes(SMALL_ALLOWANCE_MINUTES))
    show(case, "build_failures", build_failures(SMALL_INTERVAL_SECONDS, minutes, SMALL_ALLOWANCE_MINUTES))
show(29, "build_failures_of_params_toml", build_failures(param("snapshot.save.interval"), param("snapshot.keep.window_time"), param("rewind.player.allowance_time")))

# Case 30: step, save, step, rewind, compare (F-SNAP.009 to F-SNAP.018).
case_30 = base_match()
case_30.compute(17)
show(30, "probe_value_after_tick_17", value_of(case_30, "probe.value"))
case_30.compute(9)
show(30, "commands_stored_before", len(case_30.stored))
show(30, "snapshots_before", len(case_30.snapshots))
show(30, "probe_value_after_tick_26", value_of(case_30, "probe.value"))
case_30.compute(1)
show(30, "sim.tick", case_30.tick())
show(30, "reversible_state_differences", case_30.differences(17))
show(30, "probe.value", value_of(case_30, "probe.value"))
show(30, "random.state", value_of(case_30, "random.state"))
show(30, "state.next_identifier", value_of(case_30, "state.next_identifier"))
show(30, "things", len(case_30.things()))
show(30, "things_found_with_identifier_1", case_30.find(1))
show(30, "probe.ledger_value", case_30.ledger["probe.ledger_value"])
show(30, "commands_stored", len(case_30.stored))
show(30, "commands_discarded", len(case_30.discarded))
show(30, "snapshots", len(case_30.snapshots))
show(30, "tick_number_of_last_snapshot", case_30.snapshots[-1]["tick"])
show(30, "replayed_ticks", case_30.replayed_ticks)
show(30, "snapshot.rewind_pending", case_30.ledger["snapshot.rewind_pending"])
show(30, "snapshot.replaying", case_30.ledger["snapshot.replaying"])
show(30, "rewinds_recorded", len(case_30.rewinds))
show(30, "tick_number_of_recorded_rewind", case_30.rewinds[0][0])
show(30, "target_of_recorded_rewind", case_30.rewinds[0][1])

# Case 31: the match after the rewind of case 30 (F-SNAP.012, F-SNAP.013, F-STATE.010).
case_31 = base_match()
case_31.compute(27)
case_31.record(18, 0, 2, "create", 180)
case_31.compute(10)
show(31, "sim.tick", case_31.tick())
show(31, "rewinds_carried_out", case_31.rewinds_carried_out)
show(31, "probe.value", value_of(case_31, "probe.value"))
show(31, "probe.ledger_value", case_31.ledger["probe.ledger_value"])
BY_VALUE = {case_31.reversible[(("thing", identifier), "probe.thing_value")]: identifier for identifier in case_31.things()}
show(31, "identifier_of_thing_of_command", BY_VALUE[180])
show(31, "identifier_of_thing_of_tick_22", BY_VALUE[220])
show(31, "things_found_with_identifier_1", case_31.find(1))
show(31, "snapshots", len(case_31.snapshots))
show(31, "commands_stored", len(case_31.stored))
show(31, "commands_discarded", len(case_31.discarded))
show(31, "rewind_number_of_discarded_commands", case_31.discarded[0][1] if all(d[1] == case_31.discarded[0][1] for d in case_31.discarded) else -1)
show(31, "stamp_of_first_discarded_command", case_31.discarded[0][0][0])
show(31, "stamp_of_second_discarded_command", case_31.discarded[1][0][0])
# A second rewind, to the tick number 20, restores the snapshot that the new timeline saved in the tick 20.
copy_20 = dict(case_31.copies[20])
case_31.record(28, 0, 3, "order", 20)
case_31.compute(1)
show(31, "sim_tick_after_second_rewind", case_31.tick())
show(31, "differences_after_second_rewind", sum(1 for k in set(copy_20) | set(case_31.reversible) if copy_20.get(k) != case_31.reversible.get(k)))
show(31, "replayed_ticks_of_second_rewind", case_31.replayed_ticks - 7)

# Case 32: the moment of the rewind (F-SNAP.009).
case_32 = base_match()
case_32.compute(26)
case_32.waiting = [(0, "add", 7)]
case_32.compute(1)
show(32, "probe.ledger_value", case_32.ledger["probe.ledger_value"])
show(32, "stamp_of_waiting_command", case_32.stored[-1][0])
show(32, "commands_stored", len(case_32.stored))
value_before = value_of(case_32, "probe.value")
applied_before = len(case_32.applied)
case_32.compute(1)
show(32, "commands_applied_in_next_tick", len(case_32.applied) - applied_before)
# A tick in which no rewind is pending.
case_32b = base_match()
case_32b.compute(26)
show(32, "rewinds_carried_out_without_order", case_32b.rewinds_carried_out)
show(32, "sim_tick_without_order", case_32b.tick())


def limit_case(case, at_tick, target, players=2):
    sim = ordered(small(players=players), at_tick, target)
    show(case, "target", target)
    show(case, "rewinds_carried_out", sim.rewinds_carried_out)
    show(case, "sim.tick", sim.tick())
    show(case, "replayed_ticks", sim.replayed_ticks)
    show(case, "snapshot.rewind_pending", sim.ledger["snapshot.rewind_pending"])
    show(case, "commands_stored", len(sim.stored))
    return sim


# Cases 33 to 35: a rewind of the length of the window (F-SNAP.010).
AT = SMALL_WINDOW + SMALL_INTERVAL + SMALL_INTERVAL // 2
limit_case(33, AT, AT - SMALL_WINDOW + 1)
limit_case(34, AT, AT - SMALL_WINDOW)
limit_case(35, AT, AT - SMALL_WINDOW - 1)

# Cases 36 to 38: a target at the present tick (F-SNAP.010, F-SNAP.014).
NOW = 2 * SMALL_INTERVAL + SMALL_INTERVAL // 2
limit_case(36, NOW, NOW - 1)
limit_case(37, NOW, NOW)
limit_case(38, NOW, NOW + 1)

# Cases 39 to 41: a target at the start of the match (F-SNAP.010, F-SNAP.014).
EARLY = SMALL_INTERVAL // 2
limit_case(39, EARLY, -1)
limit_case(40, EARLY, 0)
limit_case(41, EARLY, 1)

# Case 42: rewinds one after another, and a target without a snapshot (F-SNAP.007, F-SNAP.010).
case_42 = small()
case_42.probes["step_work"] = [probe_draw]
FIRST_AT = 2 * SMALL_WINDOW + SMALL_INTERVAL
FIRST_TARGET = FIRST_AT - SMALL_WINDOW
case_42.record(FIRST_AT, 0, 0, "order", FIRST_TARGET)
case_42.compute(FIRST_AT)
show(42, "sim_tick_after_first_rewind", case_42.tick())
show(42, "tick_number_of_oldest_snapshot", case_42.snapshots[0]["tick"])
SECOND_TARGET = FIRST_TARGET + 1 - SMALL_WINDOW
case_42.record(FIRST_TARGET + 1, 1, 0, "order", SECOND_TARGET)
case_42.compute(1)
show(42, "sim_tick_after_second_rewind", case_42.tick())
show(42, "differences_after_second_rewind", case_42.differences(SECOND_TARGET))
OLDEST = case_42.snapshots[0]["tick"]
for name, target in (("one_below_oldest_snapshot", OLDEST - 1), ("oldest_snapshot", OLDEST), ("one_above_oldest_snapshot", OLDEST + 1)):
    sim = copy.deepcopy(case_42)
    sim.record(SECOND_TARGET + 1, 0, 1, "order", target)
    sim.compute(1)
    show(42, f"target_{name}", target)
    show(42, f"sim_tick_after_order_to_{name}", sim.tick())
    show(42, f"rewinds_carried_out_after_order_to_{name}", sim.rewinds_carried_out)
    show(42, f"rewind_pending_after_order_to_{name}", sim.ledger["snapshot.rewind_pending"])

# Case 43: the longest replay, with the entries of params.toml (F-SNAP.014).
case_43 = Simulation(INTERVAL, WINDOW)
case_43.probes["step_work"] = [probe_draw]
ordered(case_43, 2 * INTERVAL + 1, 2 * INTERVAL - 1)
show(43, "sim.tick", case_43.tick())
show(43, "replayed_ticks", case_43.replayed_ticks)
show(43, "reversible_state_differences", case_43.differences(2 * INTERVAL - 1))

# Case 44: a replayed tick holds a command that orders a rewind (F-SNAP.015).
case_44 = small()
case_44.probes["step_control"] = [probe_ledger]
AT_44 = SMALL_INTERVAL + SMALL_INTERVAL // 2
ordered(case_44, AT_44, AT_44)
show(44, "rewinds_carried_out", case_44.rewinds_carried_out)
show(44, "replayed_ticks", case_44.replayed_ticks)
show(44, "snapshot.rewind_pending", case_44.ledger["snapshot.rewind_pending"])
show(44, "probe.ledger_value", case_44.ledger["probe.ledger_value"])
show(44, "commands_stored", len(case_44.stored))
show(44, "snapshots", len(case_44.snapshots))
case_44.compute(3)
show(44, "sim_tick_after_three_more_ticks", case_44.tick())
show(44, "rewinds_carried_out_after_three_more_ticks", case_44.rewinds_carried_out)

# Case 45: the ledger after a rewind (F-SNAP.017, F-STATE.005).
case_45 = base_match()
case_45.compute(20)
case_45.receive(0, "add", 1)
case_45.receive(0, "add", 1)
case_45.receive(1, "add", 1)
case_45.compute(7)
show(45, "arrival_count_of_player_0", case_45.ledger[("arrival", 0)])
show(45, "arrival_count_of_player_1", case_45.ledger[("arrival", 1)])
show(45, "probe.ledger_value", case_45.ledger["probe.ledger_value"])
show(45, "snapshot.rewind_target", case_45.ledger["snapshot.rewind_target"])
show(45, "commands_stored", len(case_45.stored))
show(45, "commands_discarded", len(case_45.discarded))
case_45.receive(0, "add", 1)
show(45, "arrival_of_next_command_of_player_0", case_45.stored[-1][2])
show(45, "stamp_of_next_command_of_player_0", case_45.stored[-1][0])
