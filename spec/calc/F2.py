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
# The names of the state registry of a test build that holds no probe collection.
REGISTRY_NAMES = ["sim.tick", "random.state", "state.next_identifier", "probe.value", "probe.thing_value"]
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
        self.waiting = []  # commands that reach the server while a tick is computed (F-TICK.034)
        self.during_rewind = []  # (moment, command): commands that reach the server during a rewind (F-SNAP.020)
        self.rejected = 0  # commands of clients that F-SNAP.021 rejected
        self.view_events = 0  # probe events that the view has received (F-SNAP.022)
        self.event_list = []  # F-STATE.018: the event list of the tick; no state value
        self.names = list(REGISTRY_NAMES)  # the names of the state registry of the test build
        self.copies = {}  # the saved copies of the test: reversible state by tick number
        self.replayed_ticks = 0
        self.rewinds_carried_out = 0
        self.applied = []
        # F-SNAP.005: the full snapshot of the tick number 0.
        self.snapshots = [{"tick": 0, "full": True, "held": dict(self.reversible), "removed": set()}]
        # The saved copy of the tick 0: the reversible state at the end of match setup.
        self.copies[0] = dict(self.reversible)

    def add_probe_collection(self, name, start):
        """A test build that holds a probe collection: one more state entry of the match, which starts empty."""
        self.names.append(name)
        self.reversible[(MATCH, name)] = start
        self.snapshots = [{"tick": 0, "full": True, "held": dict(self.reversible), "removed": set()}]
        self.copies[0] = dict(self.reversible)

    def add_probe_list(self):
        """probe.list: a list, held as a row of its entries in the order in which they were added."""
        self.add_probe_collection("probe.list", ())

    def add_probe_map(self):
        """probe.map: an ordered map, held as a row of pairs of key and value in ascending order of the keys."""
        self.add_probe_collection("probe.map", ())

    def set_map(self, key, value):
        """F-STATE.007: an ordered map holds one entry for each key, in ascending order of the keys."""
        entries = dict(self.reversible[(MATCH, "probe.map")])
        entries[key] = value
        self.reversible[(MATCH, "probe.map")] = tuple(sorted(entries.items()))

    def remove_from_map(self, key):
        self.reversible[(MATCH, "probe.map")] = tuple(entry for entry in self.reversible[(MATCH, "probe.map")] if entry[0] != key)

    def add_to_list(self, entry):
        """F-STATE.007: a list keeps its entries in the order in which they were added."""
        self.reversible[(MATCH, "probe.list")] += (entry,)

    def remove_from_list(self, entry):
        self.reversible[(MATCH, "probe.list")] = tuple(e for e in self.reversible[(MATCH, "probe.list")] if e != entry)

    def walk_collection(self, name, act):
        """F-STATE.007 and F-STATE.016: the entries that the list or the ordered map holds when the
        walk starts, in the order of the collection; an entry removed before the walk reaches it is
        left out, and an entry added during the walk is not reached. The entries of a case differ
        from one another, so an entry is known by its value. The count of entries reached."""
        reached = 0
        for entry in self.reversible[(MATCH, name)]:
            if entry in self.reversible[(MATCH, name)]:
                act(entry)
                reached += 1
        return reached

    @staticmethod
    def equal(first, second):
        """F-SNAP.024: two values that are no collections are equal if they are the same in every
        bit. Two lists, or two ordered maps, are equal if they hold the same count of entries and
        the entries at each position of the walk are the same: for a list the entry, for an ordered
        map the key and the entry. A collection is held here as a row in the order of its walk."""
        if isinstance(first, tuple) and isinstance(second, tuple):
            return len(first) == len(second) and all(a == b for a, b in zip(first, second))
        return first == second

    # F-STATE: things and their identifiers.

    def tick(self):
        return self.reversible[(MATCH, "sim.tick")]

    def create_thing(self, value):
        """F-STATE.010: the identifier of the thing, or None. At the largest whole number
        the creating changes no state value; the rule that creates goes on."""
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

    def walk_things(self, act):
        """F-STATE.011 and F-STATE.016: the things that exist when the walk starts, in ascending
        order of their identifiers; a thing removed before the walk reaches it is left out, and
        a thing created during the walk is not reached. The count of things acted on."""
        acted = 0
        for identifier in self.things():
            if self.find(identifier):
                act(identifier)
                acted += 1
        return acted

    def entry_key(self, key):
        """F-SNAP.023: the key of a state entry, a row of three whole numbers."""
        owner, name = key
        position = sorted(self.names).index(name)
        if owner == MATCH:
            return (position, 0, 0)
        return (position, owner[1], 0)

    def ordered_entries(self, entries):
        """F-SNAP.023: state entries in ascending order of their keys."""
        return sorted(entries, key=self.entry_key)

    def report_to_view(self):
        """F-SNAP.022: an event to the view is reported in a replayed tick as in every other tick."""
        self.view_events += 1

    def report_to_system(self, content=0):
        """F-STATE.018: an event to another system is added to the end of the event list of the tick.
        F-SNAP.022: this holds in a replayed tick as in every other tick."""
        self.event_list.append(content)

    def received_events(self):
        """F-STATE.018: a rule of the receiving system receives every event of the list, in the
        order of the list. The receiving removes no event."""
        return list(self.event_list)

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
        if n % self.interval != 0:
            return
        # F-SNAP.015 leaves out a change of snapshot.stored in a replayed tick. No replayed tick
        # is a snapshot tick: the restored snapshot is the last one that is not above the target.
        if self.ledger["snapshot.replaying"]:
            raise ValueError("a replayed tick is a snapshot tick")
        before = self.state_of(len(self.snapshots) - 1)
        held = {key: value for key, value in self.reversible.items() if key not in before or not self.equal(before[key], value)}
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
        # F-STATE.018: the event list of a tick is empty when step_commands starts.
        self.event_list = []
        for step in STEPS:
            if step == "step_commands":
                self.apply_commands(n)
            for probe in self.probes[step]:
                probe(self, n)
            if step == "step_count":
                self.reversible[(MATCH, "sim.tick")] = n
            if step == "step_snapshot":
                self.save()
        # F-STATE.018: no event is kept when step_snapshot has ended.
        self.event_list = []
        if self.ledger["snapshot.replaying"]:
            self.replayed_ticks += 1
            return
        self.copies[n] = dict(self.reversible)
        # F-SNAP.009: the rewind is carried out before a waiting command is received.
        carried_out = self.rewind()
        # F-SNAP.021: the waiting commands, in the order in which they reached the server.
        waiting, self.waiting = self.waiting, []
        for command in waiting:
            if command[0] == "client":
                if carried_out:
                    self.rejected += 1
                else:
                    self.receive(*command[1:])
            else:
                self.record(*command[1:])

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
        """F-SNAP.009 to F-SNAP.020. True if a rewind was carried out."""
        if not self.ledger["snapshot.rewind_pending"]:
            return False
        t = self.ledger["snapshot.rewind_target"]
        n = self.tick()
        self.ledger["snapshot.rewind_pending"] = 0
        usable = [index for index, snapshot in enumerate(self.snapshots) if snapshot["tick"] <= t]
        # F-SNAP.010
        if t < 0 or t > n or n - t > self.window or not usable:
            return False
        # F-SNAP.018
        self.rewinds.append((n, t))
        # F-SNAP.011
        self.reversible = self.state_of(usable[-1])
        # F-SNAP.012
        self.snapshots = [snapshot for snapshot in self.snapshots if snapshot["tick"] <= t]
        # F-SNAP.013 and F-SNAP.019
        self.discarded += [(command, len(self.rewinds)) for command in self.stored if command[0] > t]
        self.stored = [command for command in self.stored if command[0] <= t]
        # F-SNAP.020: a command that reaches the server during the rewind waits.
        self.waiting += [command for moment, command in self.during_rewind if moment == "before_replay"]
        # F-SNAP.014
        self.ledger["snapshot.replaying"] = 1
        while self.tick() < t:
            self.compute_tick()
            self.waiting += [command for moment, command in self.during_rewind if moment == self.tick()]
        self.ledger["snapshot.replaying"] = 0
        self.during_rewind = []
        self.rewinds_carried_out += 1
        return True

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
    """F-STATE.002: an entry without a row, or with another part, stops the build;
    a row without an entry does not."""
    return 1 if any(REGISTRY_LISTS.get(name) != part for name, part in registry.items()) else 0


show(1, "build_failures", registry_failures({"probe.value": "reversible", "probe.ledger_value": "ledger"}))
show(1, "build_failures_of_unlisted_name", registry_failures({"probe.value": "reversible", "probe.other_value": "reversible"}))
show(1, "build_failures_of_other_part", registry_failures({"probe.value": "ledger", "probe.ledger_value": "ledger"}))
show(1, "build_failures_of_row_without_entry", registry_failures({"probe.value": "reversible"}))

# Case 2: a value kept outside the state registry (F-STATE.003).
show(2, "programs_built", 0)

# Cases 3 and 4: the kinds of the reversible state and of the ledger (F-STATE.004, F-STATE.005).
# The marks of the rows of the sections "State" of F1 and F2, and the named values of the two rules.
MARKS = {
    "sim.tick": "reversible",
    "random.state": "reversible",
    "state.next_identifier": "reversible",
    "command.stored": "ledger",
    "command.arrival_count": "ledger",
    "snapshot.stored": "ledger",
    "snapshot.rewind_pending": "ledger",
    "snapshot.rewind_target": "ledger",
    "snapshot.replaying": "ledger",
    "snapshot.rewinds": "ledger",
    "snapshot.discarded_commands": "ledger",
}
NAMED_REVERSIBLE = {
    "sim.tick": "sim_tick",
    "random.state": "random_state",
    "state.next_identifier": "next_identifier",
}
NAMED_LEDGER = {
    "command.stored": "stored_commands",
    "command.arrival_count": "arrival_count",
    "snapshot.stored": "snapshot_stored",
    "snapshot.rewind_pending": "rewind_pending",
    "snapshot.rewind_target": "rewind_target",
    "snapshot.replaying": "replaying",
}
OTHER_PART = {"reversible": "ledger", "ledger": "reversible"}


def row_failures(rows, registry):
    """F-STATE.002: 1 if an entry of the state registry has a name that no row holds, or a part
    that differs from the mark of the row of that name."""
    return 1 if any(rows.get(name) != part for name, part in registry.items()) else 0


def named_value_failures(registry):
    """F-STATE.004 and F-STATE.005: 1 if the state registry places a named value in the other part.
    The check reads the state registry and no row."""
    in_ledger = any(registry.get(name) == "ledger" for name in NAMED_REVERSIBLE)
    in_reversible = any(registry.get(name) == "reversible" for name in NAMED_LEDGER)
    return 1 if in_ledger or in_reversible else 0


def build_with_other_mark(name):
    """A test build whose row of one name carries the other mark, and whose state registry
    agrees with every row. The check of F-STATE.002 does not fail for it; the build fails
    only if the check of F-STATE.004 or of F-STATE.005 fails."""
    rows = dict(MARKS, **{name: OTHER_PART[MARKS[name]]})
    registry = dict(rows)
    if row_failures(rows, registry) != 0:
        raise ValueError("the check of F-STATE.002 fails for a registry that agrees with its rows")
    return 1 if row_failures(rows, registry) or named_value_failures(registry) else 0


show(3, "reversible_state_differences", 0)
show(3, "named_values_in_reversible_state", sum(1 for name in NAMED_REVERSIBLE if MARKS[name] == "reversible"))
for name, text in NAMED_REVERSIBLE.items():
    show(3, f"build_failures_with_{text}_in_ledger", build_with_other_mark(name))
show(4, "ledger_differences", 0)
show(4, "named_values_in_ledger", sum(1 for name in NAMED_LEDGER if MARKS[name] == "ledger"))
for name, text in NAMED_LEDGER.items():
    show(4, f"build_failures_with_{text}_in_reversible_state", build_with_other_mark(name))

# Case 5: a rule that reads the ledger (F-STATE.006).
def ledger_reading_failures(reads, changes):
    """F-STATE.006: 1 if a rule of a step changes the reversible state and reads the ledger."""
    parts = {"probe.value": "reversible", "probe.ledger_value": "ledger"}
    reads_ledger = any(parts[name] == "ledger" for name in reads)
    changes_reversible = any(parts[name] == "reversible" for name in changes)
    return 1 if reads_ledger and changes_reversible else 0


show(5, "programs_built", 1 - ledger_reading_failures(["probe.ledger_value"], ["probe.value"]))
show(5, "build_failures_of_ledger_rule", ledger_reading_failures(["probe.value", "probe.ledger_value"], ["probe.ledger_value"]))
show(5, "build_failures_of_writing_rule", ledger_reading_failures(["probe.value"], ["probe.value", "probe.ledger_value"]))

# Case 6: the order of a list and of an ordered map (F-STATE.007).
def key_name(key):
    numbers = key if isinstance(key, tuple) else (key,)
    return "_".join(f"minus_{-number}" if number < 0 else str(number) for number in numbers)


KEYS = [5, 2, 9, -4]
for position, key in enumerate(KEYS, start=1):
    show(6, f"list_position_of_{key_name(key)}", position)
for position, key in enumerate(sorted(KEYS), start=1):
    show(6, f"map_position_of_{key_name(key)}", position)
ROW_KEYS = [(2, 9), (10, 1), (2, 3), (-1, 5)]
for position, key in enumerate(sorted(ROW_KEYS), start=1):
    show(6, f"row_map_position_of_{key_name(key)}", position)

# Case 7: a hash map (F-STATE.008).
show(7, "programs_built", 0)
show(7, "programs_built_with_hash_map_outside_world_state", 0)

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
def probe_add_and_create(sim, n):
    """In step_work: probe.value rises by 5, and then one probe thing is created."""
    sim.reversible[(MATCH, "probe.value")] += 5
    sim.create_thing(1)


for case, start in ((10, LARGEST - 1), (11, LARGEST)):
    sim = small(next_identifier=start)
    sim.probes["step_work"] = [probe_add_and_create]
    sim.compute(1)
    show(case, "things", len(sim.things()))
    show(case, "state.next_identifier", value_of(sim, "state.next_identifier"))
    show(case, "probe.value", value_of(sim, "probe.value"))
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
    lambda sim, n: [sim.create_thing(v) for v in (10, 20, 2)] if n == 1 else None,
    lambda sim, n: sim.remove_thing(2) if n == 2 else None,
    lambda sim, n: sim.create_thing(40) if n == 3 else None,
]
case_13.compute(2)
show(13, "things", len(case_13.things()))
show(13, "things_found_with_identifier_2", case_13.find(2))
show(13, "things_found_with_identifier_3", case_13.find(3))
show(13, "state.next_identifier", value_of(case_13, "state.next_identifier"))
show(13, "thing_value_of_thing_3", case_13.reversible[(("thing", 3), "probe.thing_value")])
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
ORDER_15 = case_15.ordered_entries(case_15.snapshots[1]["held"])
show(15, "position_of_thing_value_in_snapshot_10", ORDER_15.index((("thing", 1), "probe.thing_value")) + 1)
show(15, "position_of_sim_tick_in_snapshot_10", ORDER_15.index((MATCH, "sim.tick")) + 1)
show(15, "position_of_next_identifier_in_snapshot_10", ORDER_15.index((MATCH, "state.next_identifier")) + 1)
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
    sim.compute(KEEP_TICKS - 1)
    if case == 20:
        show(case, "tick_number_of_oldest_snapshot_after_tick_69", sim.snapshots[0]["tick"])
    sim.compute(1)
    show(case, "ticks_of_window", sim.window)
    show(case, "tick_number_of_oldest_snapshot", sim.snapshots[0]["tick"])
    show(case, "snapshots", len(sim.snapshots))
    if case == 21:
        show(case, "entries_held_by_oldest_snapshot", len(sim.snapshots[0]["held"]))
        show(case, "differences_of_state_of_oldest_snapshot", sum(1 for k in sim.copies[SMALL_INTERVAL] if sim.state_of(0).get(k) != sim.copies[SMALL_INTERVAL][k]))
        show(case, "differences_of_state_of_second_snapshot", sum(1 for k in sim.copies[2 * SMALL_INTERVAL] if sim.state_of(1).get(k) != sim.copies[2 * SMALL_INTERVAL][k]))
        sim.compute(SMALL_INTERVAL - 1)
        show(case, "tick_number_of_oldest_snapshot_before_next_snapshot_tick", sim.snapshots[0]["tick"])
    if case == 22:
        sim.compute(1)
        show(case, "tick_number_of_oldest_snapshot_after_tick_71", sim.snapshots[0]["tick"])
        show(case, "snapshots_after_tick_71", len(sim.snapshots))

# Case 23: the snapshots that are kept, with the entries of params.toml (F-SNAP.007).
show(23, "ticks_of_window", WINDOW)
case_23 = Simulation(INTERVAL, WINDOW)
case_23.compute(2 * WINDOW)
show(23, "snapshots_after_two_windows", len(case_23.snapshots))
show(23, "tick_number_of_oldest_snapshot_after_two_windows", case_23.snapshots[0]["tick"])
case_23.compute(INTERVAL)
show(23, "snapshots", len(case_23.snapshots))
show(23, "tick_number_of_oldest_snapshot", case_23.snapshots[0]["tick"])
show(23, "kept_ticks", case_23.keep_ticks())
show(23, "kept_ticks_of_8_players", Simulation(INTERVAL, WINDOW, players=8).keep_ticks())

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
show(31, "snapshots_after_second_rewind", len(case_31.snapshots))
show(31, "tick_number_of_last_snapshot_after_second_rewind", case_31.snapshots[-1]["tick"])

# Case 32: the moment of the rewind, and the commands that waited during its tick (F-SNAP.009, F-SNAP.021).
case_32 = base_match()
case_32.compute(26)
case_32.waiting = [("client", 0, "add", 7)]
case_32.compute(1)
show(32, "probe.ledger_value", case_32.ledger["probe.ledger_value"])
show(32, "commands_stored", len(case_32.stored))
show(32, "commands_discarded", len(case_32.discarded))
show(32, "commands_rejected", case_32.rejected)
show(32, "arrival_count_of_player_0", case_32.ledger.get(("arrival", 0), 0))
applied_before = len(case_32.applied)
case_32.compute(1)
show(32, "commands_applied_in_next_tick", len(case_32.applied) - applied_before)
# A tick in which no rewind is pending.
case_32b = base_match()
case_32b.compute(26)
show(32, "rewinds_carried_out_without_order", case_32b.rewinds_carried_out)
show(32, "sim_tick_without_order", case_32b.tick())
# A rewind that is ordered and not carried out: the target lies above the present tick.
case_32c = small()
case_32c.probes["step_work"] = [probe_draw, probe_things]
case_32c.probes["step_control"] = [probe_ledger]
case_32c.record(25, 0, 1, "add", 1000)
case_32c.record(12, 1, 0, "add", 5)
case_32c.record(27, 1, 1, "order", 28)
case_32c.record(17, 0, 0, "add", 100)
case_32c.compute(26)
case_32c.waiting = [("client", 0, "add", 7)]
case_32c.compute(1)
show(32, "rewinds_carried_out_with_target_28", case_32c.rewinds_carried_out)
show(32, "stamp_of_waiting_command_with_target_28", case_32c.stored[-1][0])
show(32, "commands_stored_with_target_28", len(case_32c.stored))
show(32, "arrival_count_of_player_0_with_target_28", case_32c.ledger.get(("arrival", 0), 0))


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
case_40 = small()
case_40.probes["step_work"] = [probe_draw, probe_things]
ordered(case_40, EARLY, 0)
show(40, "target", 0)
show(40, "rewinds_carried_out", case_40.rewinds_carried_out)
show(40, "sim.tick", case_40.tick())
show(40, "replayed_ticks", case_40.replayed_ticks)
show(40, "snapshot.rewind_pending", case_40.ledger["snapshot.rewind_pending"])
show(40, "commands_stored", len(case_40.stored))
show(40, "reversible_state_differences", case_40.differences(0))
show(40, "things", len(case_40.things()))
show(40, "snapshots", len(case_40.snapshots))
show(40, "tick_number_of_last_snapshot", case_40.snapshots[-1]["tick"])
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
REPLAYED_GAME_TIME = Fraction(case_43.replayed_ticks) / TICK_RATE
GAME_TIME_OF_INTERVAL = Fraction(INTERVAL) / TICK_RATE
show(43, "replayed_game_time", REPLAYED_GAME_TIME)
show(43, "game_time_of_snapshot_interval", GAME_TIME_OF_INTERVAL)
show(43, "replay_shorter_than_snapshot_interval", 1 if REPLAYED_GAME_TIME < GAME_TIME_OF_INTERVAL else 0)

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
case_45.record(18, 0, 7, "add", 3)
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
show(45, "stamp_of_third_discarded_command", case_45.discarded[2][0][0])
case_45.receive(0, "add", 1)
show(45, "arrival_of_next_command_of_player_0", case_45.stored[-1][2])
show(45, "stamp_of_next_command_of_player_0", case_45.stored[-1][0])

# Case 46: the declaration of a rule (F-STATE.015).
def declaration_failures(declared_reads, declared_changes, reads, changes):
    """1 if a rule reads or changes a state value that its declaration does not name."""
    return 1 if set(reads) - set(declared_reads) or set(changes) - set(declared_changes) else 0


show(46, "build_failures_of_declared_rule", declaration_failures(["probe.value"], ["probe.value"], ["probe.value"], ["probe.value"]))
show(46, "build_failures_of_undeclared_change", declaration_failures(["probe.value"], [], ["probe.value"], ["probe.value"]))
show(46, "build_failures_of_undeclared_reading", declaration_failures([], ["probe.value"], ["probe.ledger_value"], ["probe.value"]))

# Case 47: a walk during which things are created and removed (F-STATE.016, F-STATE.011).
case_47 = small()


def probe_case_47(sim, n):
    if n == 1:
        for value in (10, 20, 30):
            sim.create_thing(value)
    if n == 2:
        def act(identifier):
            sim.reversible[(MATCH, "probe.value")] += 1
            sim.create_thing(100 + identifier)
            if identifier == 1:
                sim.remove_thing(2)
        sim.walked = sim.walk_things(act)


case_47.probes["step_work"] = [probe_case_47]
case_47.compute(2)
show(47, "things_acted_on", case_47.walked)
show(47, "probe.value", value_of(case_47, "probe.value"))
show(47, "things", len(case_47.things()))
show(47, "state.next_identifier", value_of(case_47, "state.next_identifier"))
show(47, "things_found_with_identifier_2", case_47.find(2))

# Second run: a walk of probe.list during which entries are added and one entry is removed.
case_47_list = small()
case_47_list.add_probe_list()


def probe_case_47_list(sim, n):
    if n == 1:
        for entry in (5, 2, 9, -4):
            sim.add_to_list(entry)
    if n == 2:
        def act(entry):
            sim.reversible[(MATCH, "probe.value")] += 1
            sim.add_to_list(entry + 100)
            if entry == 5:
                sim.remove_from_list(2)
        sim.walk_collection("probe.list", act)


case_47_list.probes["step_work"] = [probe_case_47_list]
case_47_list.compute(2)
show(47, "list_entries_reached", value_of(case_47_list, "probe.value"))
show(47, "list_entries", len(value_of(case_47_list, "probe.list")))

# Third run: a walk of probe.map during which entries are added and one entry is removed.
case_47_map = small()
case_47_map.add_probe_map()


def probe_case_47_map(sim, n):
    if n == 1:
        for key in (5, 2, 9):
            sim.set_map(key, 0)
    if n == 2:
        def act(entry):
            key = entry[0]
            sim.reversible[(MATCH, "probe.value")] += 1
            sim.set_map(key + 100, 0)
            if key == 2:
                sim.remove_from_map(5)
        sim.walk_collection("probe.map", act)


case_47_map.probes["step_work"] = [probe_case_47_map]
case_47_map.compute(2)
show(47, "map_entries_reached", value_of(case_47_map, "probe.value"))
show(47, "map_entries", len(value_of(case_47_map, "probe.map")))

# Case 48: the ledger and things (F-STATE.017, F-STATE.013).
def ledger_owner_failures(registry):
    """F-STATE.017: 1 if an entry of the ledger has a thing as its owner."""
    return 1 if any(part == "ledger" and owner == "thing" for part, owner in registry.values()) else 0


show(48, "build_failures", ledger_owner_failures({"probe.value": ("reversible", "match"), "probe.ledger_value": ("ledger", "match"), "probe.thing_value": ("reversible", "thing")}))
show(48, "build_failures_of_ledger_value_of_a_thing", ledger_owner_failures({"probe.value": ("reversible", "match"), "probe.thing_ledger_value": ("ledger", "thing")}))
case_48 = small()
AT_48 = SMALL_INTERVAL + SMALL_INTERVAL // 2
CREATED_48 = SMALL_INTERVAL + 2


def probe_case_48_work(sim, n):
    if n == CREATED_48:
        sim.create_thing(120)


def probe_case_48_control(sim, n):
    """In step_control: probe.ledger_value becomes 1, the identifier of the first thing of the match."""
    if n == CREATED_48:
        sim.set_ledger("probe.ledger_value", 1)


def thing_value_found(sim, identifier):
    """F-STATE.013: the probe.thing_value of the thing found, or -1 if no thing is found."""
    return sim.reversible.get((("thing", identifier), "probe.thing_value"), -1)


case_48.probes["step_work"] = [probe_case_48_work]
case_48.probes["step_control"] = [probe_case_48_control]
ordered(case_48, AT_48, CREATED_48 - 1)
show(48, "probe.ledger_value", case_48.ledger["probe.ledger_value"])
show(48, "things_found_with_identifier_of_ledger", case_48.find(case_48.ledger["probe.ledger_value"]))
case_48.record(CREATED_48, 1, 0, "create", 7)
case_48.compute(1)
show(48, "things_found_with_identifier_of_ledger_after_next_tick", case_48.find(case_48.ledger["probe.ledger_value"]))
show(48, "thing_value_of_thing_found", thing_value_found(case_48, case_48.ledger["probe.ledger_value"]))
show(48, "things", len(case_48.things()))

# Case 49: targets one tick below a snapshot tick, at it and one tick above it (F-SNAP.012).
AT_49 = 2 * SMALL_INTERVAL + 7
for name, target in (("one_below_snapshot_tick", 2 * SMALL_INTERVAL - 1), ("snapshot_tick", 2 * SMALL_INTERVAL), ("one_above_snapshot_tick", 2 * SMALL_INTERVAL + 1)):
    sim = small()
    sim.probes["step_work"] = [probe_draw]
    ordered(sim, AT_49, target)
    show(49, f"target_{name}", target)
    show(49, f"sim_tick_for_target_{name}", sim.tick())
    show(49, f"snapshots_for_target_{name}", len(sim.snapshots))
    show(49, f"tick_number_of_last_snapshot_for_target_{name}", sim.snapshots[-1]["tick"])
    show(49, f"replayed_ticks_for_target_{name}", sim.replayed_ticks)

# Case 50: the longest rewind, with the entries of params.toml (F-SNAP.010).
AT_50 = WINDOW + 1
show(50, "ticks_of_window", WINDOW)
LONGEST_50 = 0
for name, target in (("one_tick_shorter", 2), ("of_the_window", 1), ("one_tick_longer", 0)):
    sim = Simulation(INTERVAL, WINDOW)
    ordered(sim, AT_50, target)
    show(50, f"target_of_rewind_{name}", target)
    show(50, f"rewinds_carried_out_for_rewind_{name}", sim.rewinds_carried_out)
    show(50, f"sim_tick_for_rewind_{name}", sim.tick())
    for before, to in sim.rewinds:
        LONGEST_50 = max(LONGEST_50, before - to)
show(50, "ticks_of_longest_rewind", LONGEST_50)
show(50, "longest_rewind", Fraction(LONGEST_50) / TICK_RATE / SECONDS_PER_MINUTE)

# Case 51: commands that reach the server during a rewind (F-SNAP.020, F-SNAP.021).
case_51 = base_match()
case_51.compute(26)
case_51.waiting = [("client", 0, "add", 7)]
case_51.during_rewind = [
    ("before_replay", ("recording", 15, 0, 5, "add", 50)),
    (12, ("recording", 18, 1, 5, "add", 3)),
    (14, ("client", 1, "add", 9)),
]
case_51.compute(1)
show(51, "sim.tick", case_51.tick())
show(51, "reversible_state_differences", case_51.differences(17))
show(51, "probe.value", value_of(case_51, "probe.value"))
show(51, "commands_stored", len(case_51.stored))
show(51, "commands_rejected", case_51.rejected)
show(51, "stamp_of_last_stored_command", case_51.stored[-1][0])
show(51, "arrival_count_of_player_0", case_51.ledger.get(("arrival", 0), 0))
show(51, "arrival_count_of_player_1", case_51.ledger.get(("arrival", 1), 0))
case_51.receive(0, "add", 1)
show(51, "stamp_of_command_after_rewind", case_51.stored[-1][0])
show(51, "arrival_of_command_after_rewind", case_51.stored[-1][2])
applied_before = len(case_51.applied)
case_51.compute(1)
show(51, "commands_applied_in_next_tick", len(case_51.applied) - applied_before)

# Case 52: events in a replayed tick (F-SNAP.022).
def probe_case_52_report(sim, n):
    """In step_work: one event to the view and one event to the receiving probe."""
    sim.report_to_view()
    sim.report_to_system()


def probe_case_52_receive(sim, n):
    """In step_combat: probe.value rises by 1 for each event received in the tick."""
    sim.reversible[(MATCH, "probe.value")] += len(sim.received_events())


case_52 = small()
case_52.probes["step_work"] = [probe_case_52_report]
case_52.probes["step_combat"] = [probe_case_52_receive]
AT_52 = SMALL_INTERVAL + SMALL_INTERVAL // 2
ordered(case_52, AT_52, AT_52)
show(52, "replayed_ticks", case_52.replayed_ticks)
show(52, "view_events", case_52.view_events)
show(52, "probe.value", value_of(case_52, "probe.value"))
show(52, "reversible_state_differences", case_52.differences(AT_52))

# Case 53: the order of the state entries of a snapshot, and equal lists (F-SNAP.023, F-SNAP.024, F-SNAP.002).
def probe_case_53(sim, n):
    if n == 3:
        for value in (30, 20, 10):
            sim.create_thing(value)
        sim.reversible[(MATCH, "probe.list")] = (5, 2)
    if n == 12:
        sim.reversible[(MATCH, "probe.list")] = ()
        sim.reversible[(MATCH, "probe.list")] = (5, 2)
    if n == 22:
        sim.reversible[(MATCH, "probe.list")] = (2, 5)


case_53 = small()
case_53.add_probe_list()
case_53.probes["step_work"] = [probe_case_53]
case_53.compute(3 * SMALL_INTERVAL)
ORDER_53 = case_53.ordered_entries(case_53.snapshots[1]["held"])
show(53, "entries_held_by_snapshot_10", len(ORDER_53))
show(53, "position_of_probe_list", ORDER_53.index((MATCH, "probe.list")) + 1)
show(53, "position_of_thing_value_of_thing_1", ORDER_53.index((("thing", 1), "probe.thing_value")) + 1)
show(53, "position_of_thing_value_of_thing_2", ORDER_53.index((("thing", 2), "probe.thing_value")) + 1)
show(53, "position_of_thing_value_of_thing_3", ORDER_53.index((("thing", 3), "probe.thing_value")) + 1)
show(53, "position_of_sim_tick", ORDER_53.index((MATCH, "sim.tick")) + 1)
show(53, "position_of_next_identifier", ORDER_53.index((MATCH, "state.next_identifier")) + 1)
show(53, "probe_list_held_by_snapshot_20", 1 if (MATCH, "probe.list") in case_53.snapshots[2]["held"] else 0)
show(53, "probe_list_held_by_snapshot_30", 1 if (MATCH, "probe.list") in case_53.snapshots[3]["held"] else 0)

# Case 54: the event list of the tick (F-STATE.018).
EVENTS_54 = (5, 2, 9)
WEIGHT_OF_EARLIER_STEP = 100


def probe_case_54_report(sim, n):
    """In step_work: three events to the second probe, with the contents 5, 2 and 9."""
    for content in EVENTS_54:
        sim.report_to_system(content)


def probe_case_54_movement(sim, n):
    """In step_movement, before the report: probe.value rises by 100 for each event received."""
    sim.reversible[(MATCH, "probe.value")] += WEIGHT_OF_EARLIER_STEP * len(sim.received_events())


def probe_case_54_combat(sim, n):
    """In step_combat: the content of each event received is added to probe.list."""
    for content in sim.received_events():
        sim.add_to_list(content)


def probe_case_54_control(sim, n):
    """In step_control: probe.value rises by 1 for each event received."""
    sim.reversible[(MATCH, "probe.value")] += len(sim.received_events())


case_54 = small()
case_54.add_probe_list()
case_54.probes["step_movement"] = [probe_case_54_movement]
case_54.probes["step_work"] = [probe_case_54_report]
case_54.probes["step_combat"] = [probe_case_54_combat]
case_54.probes["step_control"] = [probe_case_54_control]
case_54.compute(1)
for content in EVENTS_54:
    show(54, f"list_position_of_{content}", value_of(case_54, "probe.list").index(content) + 1)
case_54.compute(1)
show(54, "probe.value", value_of(case_54, "probe.value"))
show(54, "list_entries", len(value_of(case_54, "probe.list")))
show(54, "state_entries", len(case_54.reversible))


# Case 55: equal ordered maps (F-SNAP.024, F-SNAP.002).
def probe_case_55(sim, n):
    if n == 3:
        sim.set_map(5, 50)
        sim.set_map(2, 20)
    if n == SMALL_INTERVAL + 2:
        sim.remove_from_map(5)
        sim.remove_from_map(2)
        sim.set_map(2, 20)
        sim.set_map(5, 50)
    if n == 2 * SMALL_INTERVAL + 2:
        sim.set_map(5, 51)
    if n == 3 * SMALL_INTERVAL + 2:
        sim.remove_from_map(5)
        sim.set_map(6, 51)


case_55 = small()
case_55.add_probe_map()
case_55.probes["step_work"] = [probe_case_55]
case_55.compute(4 * SMALL_INTERVAL)
for index in (2, 3, 4):
    show(55, f"probe_map_held_by_snapshot_{case_55.snapshots[index]['tick']}", 1 if (MATCH, "probe.map") in case_55.snapshots[index]["held"] else 0)
