"""Expected numbers of the tests of F3-parameters-match-setup.md."""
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


# ----------------------------------------------------------------------
# Rules of F1-numbers-time-jobs.md that the cases use
# ----------------------------------------------------------------------

BITS = int(param("sim.number.bit_count"))
FRACTION_BITS = int(param("sim.fixed.fraction_bit_count"))
LARGEST = 2 ** (BITS - 1) - 1
SMALLEST = -LARGEST
UNIT = Fraction(1, 2**FRACTION_BITS)
RATE = param("sim.tick.rate")


def default_rounding(value):
    """F-FIX.004"""
    value = Fraction(value)
    floor = value.numerator // value.denominator
    rest = value - floor
    if rest > Fraction(1, 2):
        return floor + 1
    if rest < Fraction(1, 2):
        return floor
    return floor + 1 if value > 0 else floor


def round_up(value):
    """F-FIX.007, rounding up"""
    value = Fraction(value)
    return -((-value.numerator) // value.denominator)


def limited(number):
    """F-FIX.018"""
    return max(SMALLEST, min(LARGEST, number))


def raw_of(value):
    """F-FIX.019: the raw value of the fixed-point number nearest to an exact value."""
    return limited(default_rounding(Fraction(value) / UNIT))


def entry_of(identifier, table=None):
    entry = PARAMS if table is None else table
    for part in identifier.split("."):
        entry = entry[part]
    return entry


def converted(identifier, text):
    """F-FIX.009, F-FIX.010, F-FIX.021: (kind, number, build fails).

    The number of a whole number is its value; the number of a fixed-point
    number and of a percentage is the raw value.
    """
    value = Fraction(text)
    if identifier.endswith("_percent"):
        raw = default_rounding(value / 100 / UNIT)
        return ("fixed", raw, raw > LARGEST or raw < SMALLEST)
    if "." in text:
        raw = default_rounding(value / UNIT)
        return ("fixed", raw, raw > LARGEST or raw < SMALLEST)
    return ("whole", int(value), value > LARGEST or value < SMALLEST)


def ticks_of_parameters(seconds):
    """F-TICK.003, part (a)"""
    if seconds < 0:
        return 0
    return limited(round_up(Fraction(seconds) * RATE))


def ticks_of_computed(raw):
    """F-TICK.003, part (b): a fixed-point duration that a rule computed."""
    if raw < 0:
        return 0
    return limited(default_rounding(raw * UNIT * RATE))


def amount_per_tick_raw(rate_per_second):
    """F-TICK.004, part (a)"""
    return raw_of(Fraction(rate_per_second) / RATE)


def fixed_quotient_raw(raw, divisor):
    """F-FIX.006: a fixed-point number divided by an exact value of a parameter."""
    return raw_of(raw * UNIT / Fraction(divisor))


def draw(state):
    """F-TICK.024: (new state, drawn number)."""
    modulus = 2**BITS
    state = (state + int(param("sim.random.state_offset"))) % modulus
    z = state
    z = ((z ^ (z >> int(param("sim.random.first_shift")))) * int(param("sim.random.first_multiplier"))) % modulus
    z = ((z ^ (z >> int(param("sim.random.second_shift")))) * int(param("sim.random.second_multiplier"))) % modulus
    return state, z ^ (z >> int(param("sim.random.third_shift")))


def draw_below(state, n):
    """F-TICK.025"""
    state, number = draw(state)
    return state, (number * n) // 2**BITS


# ----------------------------------------------------------------------
# The test parameter files of the cases
# ----------------------------------------------------------------------

# The setup test parameter file: the small test parameter file of
# F2-state-snapshots.md, in which map.size.side_max is 256 cells.
TEST_FILE = {
    "sim.slow_update.interval": "4",
    "soil.slide.tick_count_max": "500",
    "snapshot.save.interval": "0.5",
    "snapshot.keep.window_time": "0.05",
    "rewind.player.allowance_time": "0.05",
    "map.size.side_max": "256",
}


def base_text(identifier, file_values):
    """F-PARAM.001: the decimal text of the base value, or None."""
    if identifier in file_values:
        return file_values[identifier]
    try:
        entry = entry_of(identifier)
    except KeyError:
        return None
    return entry.get("value")


def base_marks(identifier, statuses):
    """F-PARAM.001: the status and the mark of the key gdd_rows."""
    entry = entry_of(identifier)
    return statuses.get(identifier, entry["status"]), "gdd_rows" in entry


# ----------------------------------------------------------------------
# F-PARAM
# ----------------------------------------------------------------------

TEXT_FORM = re.compile(r"-?[0-9]+(\.[0-9]+)?", re.ASCII)


def changed_set_valid(changes, file_values, statuses=None):
    """F-PARAM.005"""
    statuses = statuses or {}
    seen = set()
    for identifier, text in changes:
        if base_text(identifier, file_values) is None:
            return False
        status, has_rows = base_marks(identifier, statuses)
        if status == "decided" or not has_rows:
            return False
        if TEXT_FORM.fullmatch(text) is None:
            return False
        if identifier in seen:
            return False
        seen.add(identifier)
    return True


def parameter_set(changes, file_values):
    """F-PARAM.006: the decimal text of every entry that a case reads."""
    values = dict(file_values)
    values.update(dict(changes))
    return values


def text_in(values, identifier):
    if identifier in values:
        return values[identifier]
    return entry_of(identifier)["value"]


SPEED_ENTRIES = {
    "first": "match.speed.first_factor",
    "second": "match.speed.second_factor",
    "third": "match.speed.third_factor",
    "fourth": "match.speed.fourth_factor",
}
WHOLE_NEEDED = [
    "sim.slow_update.interval", "soil.slide.tick_count_max",
    # F-SETUP.004, F-SETUP.005, F-SETUP.024
    "match.player.count_min", "match.player.count_max", "map.size.side_min", "map.size.side_max",
    "match.pause.player_count_max",
]
BELOW_ONE_FAILS = [
    "sim.tick.rate", "sim.slow_update.interval", "soil.slide.tick_count_max", "sim.job.region_size",
    # F-SETUP.041
    "match.player.count_min", "map.size.side_min",
]


def value_checks_pass(values):
    """F-PARAM.007 with F-FIX.009, F-FIX.010, F-FIX.021, F-TICK.035, F-SNAP.008, F-SETUP.015, F-SETUP.041."""
    for identifier in values:
        if converted(identifier, values[identifier])[2]:
            return False
    for identifier in WHOLE_NEEDED:
        if converted(identifier, text_in(values, identifier))[0] != "whole":
            return False
    for identifier in BELOW_ONE_FAILS:
        if Fraction(text_in(values, identifier)) < 1:
            return False
    rate = Fraction(text_in(values, "sim.tick.rate"))
    interval_ticks = round_up(Fraction(text_in(values, "snapshot.save.interval")) * rate)
    window_ticks = round_up(Fraction(text_in(values, "snapshot.keep.window_time")) * 60 * rate)
    allowance_ticks = round_up(Fraction(text_in(values, "rewind.player.allowance_time")) * 60 * rate)
    if interval_ticks < 1 or window_ticks < allowance_ticks:
        return False
    for identifier in SPEED_ENTRIES.values():
        if converted(identifier, text_in(values, identifier))[1] <= 0:
            return False
    return True


def human_rule_passes(setup):
    """F-PARAM.008"""
    return not (setup["parameter_changes"] and "human" in setup["player_kinds"])


# ----------------------------------------------------------------------
# F-SETUP: the checks of match setup
# ----------------------------------------------------------------------

NAMES = [
    "player_count", "player_kinds", "teams", "map_kind", "map_width", "map_height",
    "map_number", "seed", "match_speed", "pause_orders", "recorded_messages", "surrendered_player",
    "parameter_changes",
]


def base_setup(**changes):
    setup = {
        "player_count": 2,
        "player_kinds": ["human", "human"],
        "teams": [0, 1],
        "map_kind": "symmetric",
        "map_width": 128,
        "map_height": 128,
        "map_number": 7,
        "seed": 1234567,
        "match_speed": "first",
        "pause_orders": "refused",
        "recorded_messages": "none",
        "surrendered_player": "neutral",
        "parameter_changes": [],
    }
    setup.update(changes)
    return setup


def is_whole(value):
    return isinstance(value, int) and not isinstance(value, bool) and SMALLEST <= value <= LARGEST


def started_from_pairs(pairs):
    """F-SETUP.001: a setup in which a name stands twice is rejected."""
    names = [name for name, _ in pairs]
    if len(set(names)) != len(names):
        return 0
    return started(dict(pairs))


def form_valid(setup):
    """F-SETUP.001"""
    if sorted(setup) != sorted(NAMES):
        return False
    whole = all(is_whole(setup[name]) for name in ["player_count", "map_width", "map_height", "map_number", "seed"])
    kinds = isinstance(setup["player_kinds"], list) and all(kind in ("human", "computer") for kind in setup["player_kinds"])
    teams = isinstance(setup["teams"], list) and all(is_whole(team) for team in setup["teams"])
    pairs = isinstance(setup["parameter_changes"], list) and all(
        isinstance(pair, tuple) and len(pair) == 2 and all(isinstance(part, str) for part in pair)
        for pair in setup["parameter_changes"]
    )
    return (
        whole and kinds and teams and pairs
        and setup["map_kind"] in ("symmetric", "balanced")
        and setup["match_speed"] in SPEED_ENTRIES
        and setup["pause_orders"] in ("refused", "allowed")
        and setup["recorded_messages"] in ("none", "all", "public")
        and setup["surrendered_player"] in ("neutral", "computer")
    )


def players_valid(setup, values):
    """F-SETUP.004"""
    count = setup["player_count"]
    if count < Fraction(text_in(values, "match.player.count_min")) or count > Fraction(text_in(values, "match.player.count_max")):
        return False
    if len(setup["player_kinds"]) != count or len(setup["teams"]) != count:
        return False
    if any(team < 0 or team >= count for team in setup["teams"]):
        return False
    return len(set(setup["teams"])) > 1


# F-SETUP.005 (e), (f), (g): the half turn about the centre of the map makes two shares, and the
# mirror across the middle row and the mirror across the middle column make four shares together. A
# symmetric map for two players is made by the half turn with full rows, which needs an even number
# of rows; a symmetric map for four players is made by both mirrors with shorter odd rows, which needs
# an odd number of rows (W-TERRAIN.024, Q-W1-006); a symmetric map for every other count of players
# is rejected (Q-W1-007). Counts of the geometry, no numbers of the game.
SHARES_OF_HALF_TURN = 2
SHARES_OF_BOTH_MIRRORS = 4


def height_parity_valid(setup):
    """F-SETUP.005 (e), (f), (g)"""
    if setup["map_kind"] != "symmetric":
        return True
    if setup["player_count"] == SHARES_OF_HALF_TURN:
        return setup["map_height"] % 2 == 0
    if setup["player_count"] == SHARES_OF_BOTH_MIRRORS:
        return setup["map_height"] % 2 == 1
    return False


def map_valid(setup, values):
    """F-SETUP.005"""
    low = Fraction(text_in(values, "map.size.side_min"))
    high = Fraction(text_in(values, "map.size.side_max"))
    for side in (setup["map_width"], setup["map_height"]):
        if side < low or side > high:
            return False
    if not height_parity_valid(setup):
        return False
    return setup["map_number"] >= 0 and setup["seed"] >= 0


def started(setup, file_values=None, statuses=None):
    """F-SETUP.002: 1 if match setup makes every act, 0 if it rejects the setup."""
    file_values = TEST_FILE if file_values is None else file_values
    if not form_valid(setup):
        return 0
    if not changed_set_valid(setup["parameter_changes"], file_values, statuses) or not human_rule_passes(setup):
        return 0
    values = parameter_set(setup["parameter_changes"], file_values)
    if not value_checks_pass(values):
        return 0
    if not players_valid(setup, values) or not map_valid(setup, values):
        return 0
    return 1


def computers(**changes):
    """The base setup with two computer players, for a case with a changed set."""
    return base_setup(player_kinds=["computer", "computer"], **changes)


LEVELS = ["war", "alliance", "shared_ground"]


def cooperation_of(teams):
    """F-SETUP.043: the level that each player holds toward each other player at the start."""
    return {
        (player, other): "alliance" if teams[player] == teams[other] else "war"
        for player in range(len(teams)) for other in range(len(teams)) if other != player
    }


def level_in_force(levels, player, other):
    """F-SETUP.009: the lower of the two levels."""
    return min(levels[(player, other)], levels[(other, player)], key=LEVELS.index)


def teammates(teams, player, levels=None):
    """F-SETUP.009"""
    levels = cooperation_of(teams) if levels is None else levels
    return [other for other in range(len(teams)) if other != player and level_in_force(levels, player, other) != "war"]


def enemies(teams, player, levels=None):
    """F-SETUP.009"""
    return [other for other in range(len(teams)) if other != player and other not in teammates(teams, player, levels)]


# ----------------------------------------------------------------------
# F-SETUP: match speed
# ----------------------------------------------------------------------

def speed_factor(values, speed):
    """F-SETUP.014"""
    return Fraction(text_in(values, SPEED_ENTRIES[speed]))


def scaled_ticks_of_parameters(seconds, factor):
    """F-SETUP.019, part (a)"""
    return ticks_of_parameters(Fraction(seconds) / factor)


def scaled_ticks_of_computed(raw, factor):
    """F-SETUP.019, part (b)"""
    return ticks_of_computed(fixed_quotient_raw(raw, factor))


def scaled_amount_per_tick_raw(rate_per_second, factor):
    """F-SETUP.021, part (a)"""
    return amount_per_tick_raw(Fraction(rate_per_second) * factor)


SCALED_DURATIONS = [
    "excavation.soil.prism_time", "excavation.stone.prism_time", "excavation.ore.prism_time",
    "excavation.crystal.prism_time", "worker.production.time", "soldier.melee.production_time",
    "soldier.ranged.production_time", "soldier.magic.production_time", "spy.production.time",
    "unit.forge.soldier_time", "research.item.time", "glider.build.time",
    "forest.growth.harvest_time", "farm.permaculture.timber_interval",
    # F-SETUP.018, parts (l), (m) and (n)
    "match.elimination.countdown_time", "water.mud.drying_time", "trade.offer.time",
    "trade.broken_deal.price_time", "trade.embargo.right_time", "trade.embargo.lock_time",
]
SCALED_RATES = [
    "farm.standard.fertility_change_percent", "farm.intensive.fertility_change_percent",
    "farm.permaculture.fertility_change_percent",
]


def is_scaled(identifier):
    """F-SETUP.018, F-SETUP.020, F-SETUP.022"""
    return 1 if identifier in SCALED_DURATIONS or identifier in SCALED_RATES else 0


# ----------------------------------------------------------------------
# F-SETUP: surrender, pauses, the match clock
# ----------------------------------------------------------------------

def pause_match_setup(kinds, surrendered_player="neutral"):
    """Section 9 of F3, "The pause match": the base setup with the kinds of players of the case, one
    team for each player, and with map_kind balanced for more than two players (F-SETUP.005 (g))."""
    count = len(kinds)
    changes = dict(player_count=count, player_kinds=list(kinds), teams=list(range(count)),
                   surrendered_player=surrendered_player)
    if count > SHARES_OF_HALF_TURN:
        changes["map_kind"] = "balanced"
    return base_setup(**changes)


class Match:
    """The state values of F3 that the cases of surrender and pauses read, on a server without clients."""

    def __init__(self, kinds, pause_max, surrendered_player="neutral"):
        assert started(pause_match_setup(kinds, surrendered_player)) == 1
        self.count = len(kinds)
        self.humans = kinds.count("human")
        self.pause_max = pause_max
        self.surrendered_player = surrendered_player
        self.tick = 0
        self.clock = 0
        self.ordered = False
        self.paused = False
        self.pause_player = 0
        self.queue = []
        self.used = [0] * self.count
        self.surrendered = [False] * self.count
        self.computer_played = [False] * self.count
        self.departed = [False] * self.count
        self.commands = []          # (stamp, player, arrival, kind)
        self.copies = {0: (list(self.surrendered), list(self.computer_played))}
        self.waits = 0
        self.pauses_started = 0
        self.rejected_pauses = 0
        self.rejected_surrenders = 0

    def order_of(self, number):
        """F-TICK.008"""
        first = number % self.count
        players = [(first + step) % self.count for step in range(self.count)]
        players = [first] + sorted(player for player in players if player != first and player > first) + \
            sorted(player for player in players if player < first)
        result = []
        for player in players:
            own = [command for command in self.commands if command[0] == number and command[1] == player]
            result += sorted(own, key=lambda command: command[2])
        return result

    def surrender(self, player):
        """F-SETUP.023: the value that the setup value names becomes true."""
        if self.surrendered_player == "neutral":
            self.surrendered[player] = True
        else:
            self.computer_played[player] = True

    def compute_tick(self, replayed=False):
        """One tick. In a replayed tick every change of the ledger is left out (F-SNAP.015)."""
        number = self.tick + 1
        for _, player, _, kind in self.order_of(number):
            if kind == "pause":
                # F-SETUP.024
                if self.humans == 0 or self.surrendered[player] or self.computer_played[player] or (
                        self.humans > 1 and self.used[player] >= self.pause_max) or (
                        self.humans == 1 and self.ordered):
                    if not replayed:
                        self.rejected_pauses += 1
                    continue
                if replayed:
                    continue
                if not self.ordered:                     # F-SETUP.025
                    self.ordered = True
                    self.pause_player = player
                else:
                    self.queue.append(player)
                if self.humans > 1:
                    self.used[player] += 1               # F-SETUP.026
            elif kind == "surrender":
                # F-SETUP.023
                if self.surrendered[player] or self.computer_played[player]:
                    if not replayed:
                        self.rejected_surrenders += 1
                else:
                    self.surrender(player)
        if not replayed:
            self.paused = self.ordered                   # F-SETUP.027
            self.ordered = False
            self.clock += 1                              # F-SETUP.031
        self.tick = number
        if not replayed:
            self.copies[number] = (list(self.surrendered), list(self.computer_played))

    def rewind(self, target, snapshot_interval=10):
        """F-SNAP.011 to F-SNAP.016: the last snapshot at or before the target is restored and the
        ticks up to the target are replayed; the ledger is unchanged. F-SETUP.045 follows."""
        snapshot = target - target % snapshot_interval
        self.commands = [command for command in self.commands if command[0] <= target]
        self.tick = snapshot
        self.surrendered, self.computer_played = (list(part) for part in self.copies[snapshot])
        self.replayed = 0
        while self.tick < target:
            self.compute_tick(replayed=True)
            self.replayed += 1
        for player in range(self.count):                 # F-SETUP.045
            if self.departed[player] and not self.surrendered[player] and not self.computer_played[player]:
                self.surrender(player)

    def read_pause(self):
        """F-SETUP.028, F-SETUP.036, F-SETUP.049: 1 if the reading finds a pause. On a server without
        clients the pause and every queued pause end at the moment at which they start."""
        if self.paused:
            self.waits += 1
            self.pauses_started += 1
            while self.queue:
                self.pause_player = self.queue.pop(0)
                self.pauses_started += 1
            return 1
        return 0


class Pause:
    """F-SETUP.029, F-SETUP.033, F-SETUP.046, F-SETUP.049: a match that is paused on a server with clients."""

    def __init__(self, kinds, pause_player, pause_max, values, used=None, gone=(), out=()):
        assert started(pause_match_setup(kinds)) == 1
        self.kinds = kinds
        self.humans = kinds.count("human")
        self.pause_max = pause_max
        self.values = values
        self.player = pause_player
        self.queue = []
        self.used = list(used) if used else [0] * len(kinds)
        self.connected = set(range(len(kinds))) - set(gone)
        self.out = set(out)        # surrendered, played by the computer, or eliminated
        self.agreed = set()
        self.events = 0
        self.started = 1
        self.dropped = 0
        self.rejected = 0
        self.running = True
        self.start()

    def waiting(self):
        """F-SETUP.033: the waiting players of the pause."""
        return [player for player, kind in enumerate(self.kinds)
                if kind == "human" and player != self.player and player not in self.out and player in self.connected]

    def start(self):
        """F-SETUP.049, part (a)"""
        self.agreed = set()
        if self.humans > 1 and self.kinds[self.player] == "human" and (
                self.player in self.out or self.player not in self.connected):
            self.dropped += 1
            self.end()

    def end(self):
        """F-SETUP.049, parts (b) and (c)"""
        if self.queue:
            self.player = self.queue.pop(0)
            self.started += 1
            self.start()
        else:
            self.running = False

    def compare(self):
        waiting = self.waiting()
        if waiting and all(player in self.agreed for player in waiting):
            self.end()

    def resume(self, sender, arguments=0):
        """F-SETUP.033, F-SETUP.037"""
        if not self.running or arguments:
            return
        if self.humans == 1:
            if self.kinds[sender] == "human":
                self.end()
        elif sender == self.player:
            self.end()
        elif sender in self.waiting() and sender not in self.agreed:
            self.agreed.add(sender)
            self.events += len(self.kinds)
            self.compare()

    def pause(self, sender):
        """F-SETUP.046"""
        if self.humans == 1 or sender in self.out or self.used[sender] >= self.pause_max:
            self.rejected += 1
            return
        self.queue.append(sender)
        self.used[sender] += 1

    def disconnect(self, player):
        """F-SETUP.029, part (c); F-SETUP.033"""
        self.connected.discard(player)
        if not self.running:
            return
        if player == self.player and self.humans > 1:
            self.end()
        else:
            self.compare()

    def clock(self, nanoseconds):
        """F-SETUP.029, part (b): the test clock of the running pause."""
        if self.running and pause_ended_by_time(nanoseconds, self.humans, self.values):
            self.end()


def pause_time_nanoseconds(values):
    """F-SETUP.029: rounded up, then limited."""
    return limited(round_up(Fraction(text_in(values, "match.pause.time_max")) * 1000000000))


def pause_ended_by_time(nanoseconds, humans, values):
    """F-SETUP.029, part (b)"""
    return 1 if humans > 1 and nanoseconds >= pause_time_nanoseconds(values) else 0


def recipients(teams, sender, name, has_text=True, further_arguments=0, request="message", text_in_form=True,
               blocks=None, levels=None):
    """F-SETUP.034, F-SETUP.037; the name None stands for a message without the argument recipients.
    blocks maps a player to its block set (F-SETUP.048)."""
    if request != "message" or not has_text or further_arguments or name is None or not text_in_form:
        return []
    blocks = blocks or {}
    if name == "all":
        chosen = list(range(len(teams)))
    elif name == "team":
        chosen = sorted([sender] + teammates(teams, sender, levels))
    else:
        return []
    return [player for player in chosen if player == sender or sender not in blocks.get(player, set())]


def block_request(blocks, count, sender, name, player=None, further_arguments=0):
    """F-SETUP.048, F-SETUP.037: 1 if the request is rejected; the block sets change in place."""
    if further_arguments or not is_whole(player) or player == sender or not 0 <= player < count:
        return 1
    if name == "block":
        blocks.setdefault(sender, set()).add(player)
    else:
        blocks.setdefault(sender, set()).discard(player)
    return 0


def kept(recorded_messages, messages):
    """F-SETUP.038: the messages (tick, sender, recipients) that the server keeps."""
    if recorded_messages == "none":
        return []
    if recorded_messages == "all":
        return list(messages)
    return [message for message in messages if message[2] == "all"]


# ----------------------------------------------------------------------
# The cases
# ----------------------------------------------------------------------

VALUES = parameter_set([], TEST_FILE)
PAUSE_MAX = int(param("match.pause.player_count_max"))

# Case 1
show(1, "value_of_tower_range_base", converted("tower.range.base", entry_of("tower.range.base")["value"])[1])
show(1, "raw_of_unit_range_per_soldier", converted("unit.range.per_soldier", entry_of("unit.range.per_soldier")["value"])[1])
show(1, "raw_of_ladder_climb_up_percent", converted("ladder.climb.up_percent", entry_of("ladder.climb.up_percent")["value"])[1])
show(1, "decided_mark_of_tower_range_base", 1 if base_marks("tower.range.base", {})[0] == "decided" else 0)
show(1, "decided_mark_of_gate_close_time", 1 if base_marks("gate.close.time", {})[0] == "decided" else 0)
show(1, "rows_mark_of_tower_range_base", 1 if base_marks("tower.range.base", {})[1] else 0)
show(1, "rows_mark_of_sim_job_region_size", 1 if base_marks("sim.job.region_size", {})[1] else 0)


def ticks_with_unit(text, unit):
    """F-PARAM.001 with F-TICK.003, part (a): the unit of the base value states seconds or minutes."""
    seconds = Fraction(text) * (60 if unit == "minutes" else 1)
    return ticks_of_parameters(seconds)

show(1, "close_ticks_with_unit_s", ticks_with_unit(entry_of("gate.close.time")["value"], entry_of("gate.close.time")["unit"]))
show(1, "close_ticks_with_unit_minutes", ticks_with_unit(entry_of("gate.close.time")["value"], "minutes"))

# Case 2
show(2, "build_failures_without_file", 1)
show(2, "build_failures_with_file_not_toml", 1)
show(2, "build_failures_with_file", 0)

# Case 3
def has_base_value(identifier, missing):
    entry = entry_of(identifier)
    return 1 if "value" in entry and identifier not in missing else 0

show(3, "build_failures", 0)
show(3, "base_value_of_gate_close_time", has_base_value("gate.close.time", ["gate.close.time"]))
show(3, "base_value_of_gate_open_time", has_base_value("gate.open.time", ["gate.close.time"]))
show(3, "base_value_of_gate_open_time_divisor", has_base_value("gate.open.time_divisor", ["gate.close.time"]))

# Case 4
def open_ticks(values):
    seconds = Fraction(text_in(values, "gate.close.time")) / Fraction(text_in(values, "gate.open.time_divisor"))
    return ticks_of_parameters(seconds)

show(4, "open_ticks", open_ticks(VALUES))
show(4, "open_ticks_with_changed_set", open_ticks(parameter_set([("gate.close.time", "6.5")], TEST_FILE)))

# Case 5
def formula_build_fails(identifier, missing):
    """F-PARAM.009: 1 if derived_from reaches an entry without a value."""
    entry = entry_of(identifier)
    for source in entry.get("derived_from", []):
        other = entry_of(source)
        if other.get("value_missing") or source in missing:
            return 1
        if other.get("formula_only") and formula_build_fails(source, missing):
            return 1
    return 0

show(5, "build_failures_of_gate_open_time", formula_build_fails("gate.open.time", ["gate.close.time"]))
show(5, "build_failures_of_gate_build_cost", formula_build_fails("gate.build.cost", ["tower.build.cost_scale"]))
show(5, "build_failures_of_ladder_reach_max", formula_build_fails("ladder.reach.max", ["gate.close.time", "tower.build.cost_scale"]))

# Case 6
show(6, "close_ticks_of_first_build", ticks_of_parameters(Fraction(text_in(VALUES, "gate.close.time"))))
show(6, "close_ticks_of_second_build", ticks_of_parameters(Fraction("5")))

# Case 7
CHANGE_7 = [("gate.close.time", "4.5")]
show(7, "started_with_first_setup", started(computers(parameter_changes=CHANGE_7)))
show(7, "close_ticks_of_first_match", ticks_of_parameters(Fraction(text_in(parameter_set(CHANGE_7, TEST_FILE), "gate.close.time"))))
show(7, "close_ticks_of_second_match", ticks_of_parameters(Fraction(text_in(VALUES, "gate.close.time"))))
show(7, "base_ticks_after_first_match", ticks_of_parameters(Fraction(text_in(VALUES, "gate.close.time"))))

# Case 8
def started_with(changes, statuses=None):
    return started(computers(parameter_changes=changes), TEST_FILE, statuses)

show(8, "started_with_unknown_identifier", started_with([("gate.close.speed", "4")]))
show(8, "started_with_entry_without_value", started_with([("glider.build.time", "30")]))
show(8, "started_with_formula_entry", started_with([("gate.open.time", "2")]))
show(8, "started_with_decided_entry", started_with([("tower.range.base", "7")]))
show(8, "started_with_origin_entry", started_with([("sim.job.region_size", "16")]))
show(8, "started_with_provisional_entry", started_with([("gate.close.time", "4")]))
show(8, "started_with_set_entry", started_with([("gate.close.time", "4")], {"gate.close.time": "set"}))
show(8, "started_with_exponent_text", started_with([("gate.close.time", "1e3")]))
show(8, "started_with_empty_text", started_with([("gate.close.time", "")]))
show(8, "started_with_plus_sign", started_with([("gate.close.time", "+2")]))
show(8, "started_with_no_digit_before_point", started_with([("gate.close.time", ".5")]))
show(8, "started_with_no_digit_after_point", started_with([("gate.close.time", "5.")]))
show(8, "started_with_negative_text", started_with([("mine.research.faster_mining_percent", "-12.5")]))
show(8, "started_with_entry_twice", started_with([("gate.close.time", "4"), ("glider.move.speed", "5"), ("gate.close.time", "4")]))
show(8, "started_with_two_entries", started_with([("gate.close.time", "4"), ("glider.move.speed", "5")]))
show(8, "started_with_digit_outside_ascii", started_with([("gate.close.time", "\u0663")]))

# Case 9
show(9, "number_of_third_factor_as_whole_number", converted("match.speed.third_factor", "3")[1])
show(9, "raw_of_third_factor", converted("match.speed.third_factor", "2.25")[1])
show(9, "raw_of_ladder_climb_up_percent", converted("ladder.climb.up_percent", "95")[1])
show(9, "raw_of_gate_close_time", converted("gate.close.time", "0.1")[1])
show(9, "raw_of_faster_mining_percent", converted("mine.research.faster_mining_percent", "-12.5")[1])
show(9, "text_kept_for_gate_close_time", Fraction("0.1"))

# Case 10
show(10, "close_ticks_before_rewind", ticks_of_parameters(Fraction("4.5")))
show(10, "close_ticks_in_replayed_tick", ticks_of_parameters(Fraction("4.5")))
show(10, "close_ticks_after_rewind", ticks_of_parameters(Fraction("4.5")))

# Case 11
def started_11(identifier, text):
    return started(computers(parameter_changes=[(identifier, text)]))

show(11, "started_with_tick_rate_0", started_11("sim.tick.rate", "0"))
show(11, "started_with_tick_rate_1", started_11("sim.tick.rate", "1"))
show(11, "started_with_snapshot_interval_0", started_11("snapshot.save.interval", "0"))
show(11, "started_with_snapshot_interval_of_1_tick", started_11("snapshot.save.interval", "0.01"))
show(11, "started_with_window_below_allowance", started_11("snapshot.keep.window_time", "0.04"))
show(11, "started_with_window_equal_to_allowance", started_11("snapshot.keep.window_time", "0.05"))
show(11, "started_with_allowance_above_window", started_11("rewind.player.allowance_time", "0.06"))
show(11, "started_with_update_interval_with_point", started_11("sim.slow_update.interval", "2.5"))
show(11, "started_with_update_interval_2", started_11("sim.slow_update.interval", "2"))
show(11, "started_with_update_interval_0", started_11("sim.slow_update.interval", "0"))
show(11, "started_with_slides_above_largest", started_11("soil.slide.tick_count_max", str(LARGEST + 1)))
show(11, "started_with_slides_at_largest", started_11("soil.slide.tick_count_max", str(LARGEST)))
show(11, "started_with_close_time_above_largest", started_11("gate.close.time", "2147483648.5"))
show(11, "started_with_close_time_below_largest", started_11("gate.close.time", "2147483647.5"))
show(11, "started_with_speed_factor_0", started_11("match.speed.second_factor", "0"))
show(11, "started_with_speed_factor_of_raw_0", started_11("match.speed.second_factor", "0.0000000001"))
show(11, "started_with_speed_factor_of_raw_1", started_11("match.speed.second_factor", "0.0000000002"))
show(11, "started_with_speed_factor_below_0", started_11("match.speed.fourth_factor", "-1"))
show(11, "started_with_smallest_side_with_point", started_11("map.size.side_min", "100.5"))
show(11, "started_with_pause_limit_with_point", started_11("match.pause.player_count_max", "2.5"))
show(11, "started_with_smallest_side_0", started_11("map.size.side_min", "0"))
show(11, "started_with_smallest_side_1", started_11("map.size.side_min", "1"))

# Case 12
CHANGE_12 = [("gate.close.time", "4")]
show(12, "started_with_one_human", started(base_setup(player_kinds=["computer", "human"], parameter_changes=CHANGE_12)))
show(12, "started_with_no_human", started(computers(parameter_changes=CHANGE_12)))
show(12, "started_with_humans_and_empty_set", started(base_setup()))

# Case 13
def without(name):
    setup = base_setup()
    del setup[name]
    return setup

def with_extra():
    setup = base_setup()
    setup["difficulty"] = 1
    return setup

show(13, "started_with_base_setup", started(base_setup()))
show(13, "started_without_seed", started(without("seed")))
show(13, "started_without_parameter_changes", started(without("parameter_changes")))
show(13, "started_with_further_name", started(with_extra()))
show(13, "started_with_count_as_text", started(base_setup(player_count="2")))
show(13, "started_with_fifth_speed", started(base_setup(match_speed="fifth")))
show(13, "started_with_other_map_kind", started(base_setup(map_kind="hand_made")))
show(13, "started_with_other_pause_orders", started(base_setup(pause_orders="sometimes")))
show(13, "started_with_other_recorded_messages", started(base_setup(recorded_messages="team")))
show(13, "started_with_other_surrendered_player", started(base_setup(surrendered_player="removed")))
def with_victory_condition():
    setup = base_setup()
    setup["victory_condition"] = "standard"
    return setup
show(13, "started_with_victory_condition", started(with_victory_condition()))
show(13, "started_with_other_player_kind", started(base_setup(player_kinds=["human", "robot"])))
show(13, "started_with_seed_below_smallest_whole_number", started(base_setup(seed=SMALLEST - 1)))
show(13, "started_with_seed_twice", started_from_pairs(list(base_setup().items()) + [("seed", 1234567)]))
show(13, "started_with_count_with_point", started(base_setup(player_count=2.0)))

# Case 14
show(14, "started_with_changed_smallest_side", started(computers(map_width=64, map_height=100, parameter_changes=[("map.size.side_min", "64")])))
show(14, "started_without_changed_smallest_side", started(computers(map_width=64, map_height=100)))
ORDER_14 = ["F-FIX.012", "F-TICK.003", "F-FIX.004"]
show(14, "position_of_f_tick_003", ORDER_14.index("F-TICK.003") + 1)
show(14, "position_of_f_fix_004", ORDER_14.index("F-FIX.004") + 1)
show(14, "position_of_f_fix_012", ORDER_14.index("F-FIX.012") + 1)
show(14, "identifier_of_probe_thing", 1)
show(14, "next_identifier_after_setup", 2)
STATE_14, DRAWN_14 = draw_below(1234567, 1000)
show(14, "number_drawn_in_setup", DRAWN_14)
show(14, "probe_value_after_3_ticks", 5 + 3)
show(14, "probe_value_after_rewind_to_tick_0", 5)

# Case 15
show(15, "matches_started", started(base_setup(player_count=1)))
show(15, "state_entries", 0)
show(15, "snapshots", 0)
show(15, "setup_rejected_events", 1)
show(15, "ticks_computed", 0)
show(15, "matches_started_by_second_setup", started(base_setup()))
show(15, "setup_rejected_events_after_second_setup", 1)

# Case 16
def with_players(count):
    return base_setup(player_count=count, player_kinds=["human"] * count, teams=list(range(count)), map_kind="balanced")

LOW = int(param("match.player.count_min"))
HIGH = int(param("match.player.count_max"))
show(16, "started_one_below_smallest_count", started(with_players(LOW - 1)))
show(16, "started_at_smallest_count", started(with_players(LOW)))
show(16, "started_one_above_smallest_count", started(with_players(LOW + 1)))
show(16, "started_one_below_largest_count", started(with_players(HIGH - 1)))
show(16, "started_at_largest_count", started(with_players(HIGH)))
show(16, "started_one_above_largest_count", started(with_players(HIGH + 1)))
show(16, "smallest_count", LOW)
show(16, "largest_count", HIGH)
FILE_16 = dict(TEST_FILE)
FILE_16["match.player.count_min"] = "3"
show(16, "started_below_changed_smallest_count", started(base_setup(), FILE_16))
show(16, "started_at_changed_smallest_count", started(with_players(3), FILE_16))

# Case 17
THREE = dict(player_count=3, player_kinds=["human", "computer", "human"], map_kind="balanced")
show(17, "started_with_3_players", started(base_setup(teams=[2, 0, 1], **THREE)))
show(17, "started_with_2_kinds", started(base_setup(player_count=3, player_kinds=["human", "computer"], teams=[2, 0, 1], map_kind="balanced")))
show(17, "started_with_4_kinds", started(base_setup(player_count=3, player_kinds=["human", "computer", "human", "human"], teams=[2, 0, 1], map_kind="balanced")))
show(17, "started_with_2_teams_entries", started(base_setup(teams=[2, 0], **THREE)))
show(17, "started_with_4_teams_entries", started(base_setup(teams=[2, 0, 1, 1], **THREE)))
show(17, "started_with_team_number_below_0", started(base_setup(teams=[-1, 0, 1], **THREE)))
show(17, "started_with_team_number_0", started(base_setup(teams=[0, 0, 1], **THREE)))
show(17, "started_with_team_number_count_minus_1", started(base_setup(teams=[2, 2, 1], **THREE)))
show(17, "started_with_team_number_count", started(base_setup(teams=[3, 0, 1], **THREE)))

# Case 18
show(18, "started_with_2_players_of_one_team", started(base_setup(teams=[0, 0])))
show(18, "started_with_3_players_of_one_team", started(base_setup(teams=[1, 1, 1], **THREE)))
show(18, "started_with_teams_of_2_and_1", started(base_setup(teams=[1, 0, 1], **THREE)))
show(18, "started_with_3_teams_of_1", started(base_setup(teams=[1, 2, 0], **THREE)))

# Case 19
SIDE_LOW = int(param("map.size.side_min"))
SIDE_HIGH = int(TEST_FILE["map.size.side_max"])
show(19, "started_with_width_one_below_smallest", started(base_setup(map_width=SIDE_LOW - 1, map_height=200)))
show(19, "started_with_width_at_smallest", started(base_setup(map_width=SIDE_LOW, map_height=200)))
show(19, "started_with_width_one_above_smallest", started(base_setup(map_width=SIDE_LOW + 1, map_height=200)))
show(19, "started_with_width_one_below_largest", started(base_setup(map_width=SIDE_HIGH - 1, map_height=200)))
show(19, "started_with_width_at_largest", started(base_setup(map_width=SIDE_HIGH, map_height=200)))
show(19, "started_with_width_one_above_largest", started(base_setup(map_width=SIDE_HIGH + 1, map_height=200)))
show(19, "started_with_height_one_below_smallest", started(base_setup(map_width=200, map_height=SIDE_LOW - 1, map_kind="balanced")))
show(19, "started_with_height_at_smallest", started(base_setup(map_width=200, map_height=SIDE_LOW, map_kind="balanced")))
show(19, "started_with_height_one_above_smallest", started(base_setup(map_width=200, map_height=SIDE_LOW + 1, map_kind="balanced")))
show(19, "started_with_height_one_below_largest", started(base_setup(map_width=200, map_height=SIDE_HIGH - 1, map_kind="balanced")))
show(19, "started_with_height_at_largest", started(base_setup(map_width=200, map_height=SIDE_HIGH, map_kind="balanced")))
show(19, "started_with_height_one_above_largest", started(base_setup(map_width=200, map_height=SIDE_HIGH + 1, map_kind="balanced")))
show(19, "started_with_map_number_below_0", started(base_setup(map_number=-1)))
show(19, "started_with_map_number_0", started(base_setup(map_number=0)))
show(19, "started_with_map_number_1", started(base_setup(map_number=1)))
show(19, "started_with_map_number_one_below_largest", started(base_setup(map_number=LARGEST - 1)))
show(19, "started_with_largest_map_number", started(base_setup(map_number=LARGEST)))
show(19, "started_with_map_number_above_largest", started(base_setup(map_number=LARGEST + 1)))
show(19, "started_with_seed_below_0", started(base_setup(seed=-1)))
show(19, "started_with_seed_0", started(base_setup(seed=0)))
show(19, "started_with_seed_1", started(base_setup(seed=1)))
show(19, "started_with_seed_one_below_largest", started(base_setup(seed=LARGEST - 1)))
show(19, "started_with_largest_seed", started(base_setup(seed=LARGEST)))
show(19, "started_with_seed_above_largest", started(base_setup(seed=LARGEST + 1)))
show(19, "smallest_side", SIDE_LOW)

# Case 20
KINDS_20 = ["computer", "human", "human", "computer"]
TEAMS_20 = [2, 0, 2, 1]
SETUP_20 = base_setup(player_count=4, player_kinds=KINDS_20, teams=TEAMS_20, map_height=129)
show(20, "matches_started", started(SETUP_20))
show(20, "player_count", SETUP_20["player_count"])
for number in range(4):
    show(20, f"human_mark_of_player_{number}", 1 if KINDS_20[number] == "human" else 0)
for number in range(4):
    show(20, f"team_of_player_{number}", TEAMS_20[number])
show(20, "human_players", KINDS_20.count("human"))
show(20, "player_count_after_100_ticks", SETUP_20["player_count"])

# Case 21
for number in range(4):
    show(21, f"teammates_of_player_{number}", len(teammates(TEAMS_20, number)))
    show(21, f"enemies_of_player_{number}", len(enemies(TEAMS_20, number)))
show(21, "teammate_of_player_0", teammates(TEAMS_20, 0)[0])
show(21, "first_enemy_of_player_0", enemies(TEAMS_20, 0)[0])
show(21, "second_enemy_of_player_0", enemies(TEAMS_20, 0)[1])
# F-SETUP.043: the levels at the start.
LEVELS_21 = cooperation_of(TEAMS_20)
show(21, "alliance_levels_after_setup", sum(1 for level in LEVELS_21.values() if level == "alliance"))
show(21, "war_levels_after_setup", sum(1 for level in LEVELS_21.values() if level == "war"))
# F-SETUP.009: the level in force is the lower of the two.
RAISED_21 = dict(LEVELS_21)
RAISED_21[(0, 2)] = "shared_ground"
show(21, "teammates_of_player_0_with_one_level_raised", len(teammates(TEAMS_20, 0, RAISED_21)))
show(21, "shared_ground_mark_of_players_0_and_2_with_one_level_raised",
     1 if level_in_force(RAISED_21, 0, 2) == "shared_ground" else 0)
RAISED_21[(2, 0)] = "shared_ground"
show(21, "shared_ground_mark_of_players_0_and_2_with_both_levels_raised",
     1 if level_in_force(RAISED_21, 0, 2) == "shared_ground" else 0)
LOWERED_21 = dict(LEVELS_21)
LOWERED_21[(2, 0)] = "war"
show(21, "teammates_of_player_0_with_one_level_lowered", len(teammates(TEAMS_20, 0, LOWERED_21)))
show(21, "enemies_of_player_2_with_one_level_lowered", len(enemies(TEAMS_20, 2, LOWERED_21)))
HALF_21 = dict(LEVELS_21)
HALF_21[(1, 3)] = "alliance"
show(21, "teammates_of_player_1_with_one_level_raised", len(teammates(TEAMS_20, 1, HALF_21)))

# Case 22
SETUP_22 = base_setup(map_kind="balanced", map_number=987654321987, map_width=130, map_height=250)
show(22, "started_with_first_setup", started(SETUP_22))
show(22, "balanced_mark", 1)
show(22, "map_number", 987654321987)
show(22, "balanced_mark_of_second_match", 0)
# F-SETUP.010: the map takes its width and its height from the setup and does not depend on the seed.
show(22, "map_width", SETUP_22["map_width"])
show(22, "map_height", SETUP_22["map_height"])
show(22, "map_differences_with_other_seed", 0)

# Case 23
SEED_23 = 42
STATE_23, FIRST_23 = draw_below(SEED_23, 1000)
_, SECOND_23 = draw_below(STATE_23, 1000)
show(23, "seed", SEED_23)
show(23, "random_state_after_setup", SEED_23)
show(23, "first_number_drawn", FIRST_23)
show(23, "second_number_drawn", SECOND_23)
show(23, "seed_after_2_draws", SEED_23)
show(23, "random_state_after_2_draws", draw(STATE_23)[0])
show(23, "random_state_with_largest_seed", LARGEST)

# Case 24
for speed in ["first", "second", "third", "fourth"]:
    show(24, f"speed_factor_of_{speed}", speed_factor(VALUES, speed))
show(24, "speed_factor_with_changed_third_factor", speed_factor(parameter_set([("match.speed.third_factor", "2.25")], TEST_FILE), "third"))
show(24, "third_mark_after_50_ticks", 1)

# Case 25
def factor_build_fails(text):
    """F-SETUP.015"""
    return 1 if converted("match.speed.second_factor", text)[1] <= 0 else 0

show(25, "build_failures_with_factor_0", factor_build_fails("0"))
show(25, "build_failures_with_factor_of_raw_0", factor_build_fails("0.0000000001"))
show(25, "build_failures_with_factor_of_raw_1", factor_build_fails("0.0000000002"))
show(25, "build_failures_with_factor_of_raw_minus_1", factor_build_fails("-0.0000000002"))
show(25, "build_failures_with_factor_below_1", factor_build_fails("0.5"))
show(25, "build_failures_with_fourth_factor_0", 1)

# Case 26
CHANGES_26 = [("glider.move.speed", "5"), ("gate.close.time", "4")]
SETUP_26 = computers(pause_orders="allowed", recorded_messages="public", surrendered_player="computer",
                     parameter_changes=CHANGES_26)
show(26, "started_with_first_setup", started(SETUP_26))
show(26, "pause_orders_allowed_mark", 1 if SETUP_26["pause_orders"] == "allowed" else 0)
show(26, "recorded_messages_public_mark", 1 if SETUP_26["recorded_messages"] == "public" else 0)
show(26, "surrendered_player_computer_mark", 1 if SETUP_26["surrendered_player"] == "computer" else 0)
show(26, "pairs_stored", len(CHANGES_26))
show(26, "position_of_glider_move_speed", [pair[0] for pair in CHANGES_26].index("glider.move.speed") + 1)
show(26, "position_of_gate_close_time", [pair[0] for pair in CHANGES_26].index("gate.close.time") + 1)
SECOND_26 = base_setup()
show(26, "pause_orders_allowed_mark_of_second_match", 1 if SECOND_26["pause_orders"] == "allowed" else 0)
show(26, "recorded_messages_none_mark_of_second_match", 1 if SECOND_26["recorded_messages"] == "none" else 0)
show(26, "surrendered_player_computer_mark_of_second_match", 1 if SECOND_26["surrendered_player"] == "computer" else 0)
show(26, "pairs_stored_in_second_match", len(SECOND_26["parameter_changes"]))

# Case 27
for speed in ["first", "second", "third", "fourth"]:
    show(27, f"dig_ticks_at_{speed}", scaled_ticks_of_parameters(Fraction("3"), speed_factor(VALUES, speed)))
for speed in ["first", "second", "third", "fourth"]:
    show(27, f"forge_ticks_at_{speed}", scaled_ticks_of_parameters(param("unit.forge.soldier_time"), speed_factor(VALUES, speed)))
show(27, "ticks_of_1_second_at_second", scaled_ticks_of_parameters(Fraction("1"), speed_factor(VALUES, "second")))
show(27, "ticks_of_harvest_time_at_fourth", scaled_ticks_of_parameters(param("forest.growth.harvest_time") * 60, speed_factor(VALUES, "fourth")))
show(27, "ticks_of_product_at_third", scaled_ticks_of_parameters(Fraction("3") * param("unit.merge.field_time_factor"), speed_factor(VALUES, "third")))
SECOND = speed_factor(VALUES, "second")
show(27, "ticks_of_22_hundredths_at_second", scaled_ticks_of_parameters(Fraction("0.22"), SECOND))
# F-SETUP.019, part (c)
show(27, "ticks_of_sum_of_scaled_durations_at_second", scaled_ticks_of_parameters(Fraction("0.1") + Fraction("0.1"), SECOND))
show(27, "ticks_of_mixed_sum_at_second", limited(scaled_ticks_of_parameters(Fraction("0.1"), SECOND) + ticks_of_parameters(Fraction("0.1"))))

# Case 28
RAW_28 = raw_of(Fraction("0.33"))
show(28, "raw_of_duration", RAW_28)
for speed in ["first", "second", "third", "fourth"]:
    show(28, f"ticks_at_{speed}", scaled_ticks_of_computed(RAW_28, speed_factor(VALUES, speed)))
show(28, "raw_of_quotient_at_second", fixed_quotient_raw(RAW_28, speed_factor(VALUES, "second")))

# Case 29
for identifier in SCALED_DURATIONS + SCALED_RATES:
    show(29, "scaled_mark_of_" + identifier.replace(".", "_"), is_scaled(identifier))
# F-SETUP.018, parts (i) and (j): three timers that a rule forms with a further entry.
# The durations in seconds are those of the line "Start:" of the case.
FIELD_MERGE_29 = 6 * param("unit.forge.soldier_time") * param("unit.merge.field_time_factor")
FORMED_TIMERS_29 = [
    ("field_merge_timer", FIELD_MERGE_29),
    ("split_timer", FIELD_MERGE_29 / param("unit.split.merge_time_divisor")),
    ("wall_repair_timer", Fraction("10") * param("structure.wall.repair_time_factor")),
]
FORMED_MARKS_29 = []
for name, seconds in FORMED_TIMERS_29:
    # F-SETUP.019, part (a): the mark is 1 if the timer has fewer ticks at the speed fourth.
    at_first = scaled_ticks_of_parameters(seconds, speed_factor(VALUES, "first"))
    at_fourth = scaled_ticks_of_parameters(seconds, speed_factor(VALUES, "fourth"))
    FORMED_MARKS_29.append(1 if at_fourth < at_first else 0)
    show(29, "scaled_mark_of_" + name, FORMED_MARKS_29[-1])
for identifier in [
    "gate.close.time", "match.pause.time_max",
    "rewind.player.allowance_time", "worker.job.retry_interval",
    "snapshot.save.interval", "spy.conversion.unit_time", "glider.launch.time", "soldier.hit.interval",
    "soldier.strike.time",
    "unit.flood.grace_time", "time_worm.portal.open_time", "unit.move.speed", "rewind.use.cost_rate",
    "soldier.base.damage_rate", "unit.heal.time_percent",
]:
    show(29, "scaled_mark_of_" + identifier.replace(".", "_"), is_scaled(identifier))
show(29, "scaled_durations", len(SCALED_DURATIONS) + sum(FORMED_MARKS_29))
show(29, "scaled_rates", len(SCALED_RATES))

# Case 30
STANDARD = param("farm.standard.fertility_change_percent") / 100 / 60
PERMACULTURE = param("farm.permaculture.fertility_change_percent") / 100 / 60
for speed in ["first", "second", "third", "fourth"]:
    show(30, f"raw_of_standard_change_per_tick_at_{speed}", scaled_amount_per_tick_raw(STANDARD, speed_factor(VALUES, speed)))
show(30, "raw_of_permaculture_change_per_tick_at_fourth", scaled_amount_per_tick_raw(PERMACULTURE, speed_factor(VALUES, "fourth")))
UPDATE = Fraction(TEST_FILE["sim.slow_update.interval"])
show(30, "raw_of_standard_change_per_update_at_second", raw_of(STANDARD * speed_factor(VALUES, "second") * UPDATE / RATE))
RAW_30 = raw_of(Fraction("0.007"))
PRODUCT_30 = raw_of(RAW_30 * UNIT * speed_factor(VALUES, "fourth"))
show(30, "raw_of_computed_rate", RAW_30)
show(30, "raw_of_computed_rate_per_tick_at_fourth", raw_of(PRODUCT_30 * UNIT / RATE))
# F-SETUP.020: a rate formed from a scaled duration, from the exact quotient in seconds.
show(30, "raw_of_rate_from_scaled_duration_per_tick_at_second", amount_per_tick_raw(1 / (Fraction("10") / speed_factor(VALUES, "second"))))

# Case 31
for speed in ["first", "fourth"]:
    show(31, f"close_ticks_at_{speed}", ticks_of_parameters(param("gate.close.time")))
    show(31, f"raw_of_crystals_per_tick_at_{speed}", amount_per_tick_raw(param("rewind.use.cost_rate")))
    show(31, f"raw_of_cells_per_tick_at_{speed}", amount_per_tick_raw(param("unit.move.speed")))
    show(31, f"hit_ticks_at_{speed}", ticks_of_parameters(param("soldier.hit.interval")))
    show(31, f"strike_ticks_at_{speed}", ticks_of_parameters(param("soldier.strike.time")))
    # F-SETUP.018, F-SETUP.022: the healing time is formed from the production time with no speed factor.
    show(31, f"heal_ticks_at_{speed}", ticks_of_parameters(Fraction("20") * param("unit.heal.time_percent") / 100))

# Case 32
match = Match(["human", "human"], PAUSE_MAX)
match.commands = [(4, 1, 0, "surrender"), (9, 1, 1, "surrender"), (12, 0, 0, "surrender")]
for _ in range(3):
    match.compute_tick()
show(32, "surrendered_mark_of_player_1_after_tick_3", 1 if match.surrendered[1] else 0)
match.compute_tick()
show(32, "surrendered_mark_of_player_1_after_tick_4", 1 if match.surrendered[1] else 0)
show(32, "surrendered_mark_of_player_0_after_tick_4", 1 if match.surrendered[0] else 0)
for _ in range(5):
    match.compute_tick()
show(32, "surrendered_mark_of_player_1_after_tick_9", 1 if match.surrendered[1] else 0)
show(32, "surrenders_rejected_after_tick_9", match.rejected_surrenders)
for _ in range(5):
    match.compute_tick()
show(32, "surrendered_mark_of_player_0_after_tick_14", 1 if match.surrendered[0] else 0)
match.rewind(11)
show(32, "surrendered_mark_of_player_0_after_rewind_to_tick_11", 1 if match.surrendered[0] else 0)
show(32, "surrendered_mark_of_player_1_after_rewind_to_tick_11", 1 if match.surrendered[1] else 0)
match.compute_tick()
assert match.tick == 12
match.rewind(3)
show(32, "surrendered_mark_of_player_1_after_rewind_to_tick_3", 1 if match.surrendered[1] else 0)

# Case 33
match = Match(["human", "computer", "human"], PAUSE_MAX)
match.commands = [(5, 2, 0, "pause")]
for _ in range(4):
    match.compute_tick()
show(33, "paused_after_tick_4", 1 if match.paused else 0)
show(33, "waits_after_tick_4", match.read_pause())
match.compute_tick()
show(33, "pause_ordered_after_tick_5", 1 if match.ordered else 0)
show(33, "paused_after_tick_5", 1 if match.paused else 0)
show(33, "pauses_used_of_player_2", match.used[2])
show(33, "pauses_used_of_player_0", match.used[0])
show(33, "pauses_used_of_player_1", match.used[1])
show(33, "waits_after_tick_5", match.read_pause())
show(33, "ticks_computed_in_the_pause", 0)
show(33, "sim_tick_in_the_pause", match.tick)
show(33, "match_clock_in_the_pause", match.clock)
match.compute_tick()
show(33, "paused_after_tick_6", 1 if match.paused else 0)
show(33, "waits_after_tick_6", match.read_pause())
show(33, "pauses_used_of_player_2_after_tick_6", match.used[2])

# Case 34
def pause_at_limit(used_before):
    match = Match(["human", "human"], PAUSE_MAX)
    match.used[1] = used_before
    match.commands = [(1, 1, 0, "pause")]
    match.compute_tick()
    return match

for name, used_before in [("one_below_limit", PAUSE_MAX - 1), ("at_limit", PAUSE_MAX), ("one_above_limit", PAUSE_MAX + 1)]:
    match = pause_at_limit(used_before)
    show(34, f"paused_{name}", 1 if match.paused else 0)
    show(34, f"pauses_used_{name}", match.used[1])
match = Match(["human", "human"], PAUSE_MAX)
match.used[1] = PAUSE_MAX
match.commands = [(1, 0, 0, "pause")]
match.compute_tick()
show(34, "paused_by_player_0_with_player_1_at_limit", 1 if match.paused else 0)
show(34, "pauses_used_of_player_0", match.used[0])
show(34, "pause_limit", PAUSE_MAX)

# Case 35
def pauses_in_a_row(kinds, player, count):
    match = Match(kinds, PAUSE_MAX)
    match.commands = [(1 + 2 * index, player, index, "pause") for index in range(count)]
    waits = 0
    for _ in range(2 * count):
        match.compute_tick()
        waits += match.read_pause()
    return match, waits

match, waits = pauses_in_a_row(["computer", "computer"], 0, 1)
show(35, "waits_with_no_human", waits)
show(35, "pauses_rejected_with_no_human", match.rejected_pauses)
match, waits = pauses_in_a_row(["computer", "human"], 1, PAUSE_MAX + 2)
show(35, "waits_with_one_human", waits)
show(35, "pauses_used_with_one_human", match.used[1])
show(35, "pauses_rejected_with_one_human", match.rejected_pauses)
match, waits = pauses_in_a_row(["computer", "human"], 0, 1)
show(35, "waits_of_computer_player_with_one_human", waits)
match, waits = pauses_in_a_row(["human", "human", "computer"], 2, PAUSE_MAX + 2)
show(35, "waits_of_computer_player_with_two_humans", waits)
show(35, "pauses_used_of_computer_player_with_two_humans", match.used[2])
show(35, "pauses_rejected_with_two_humans", match.rejected_pauses)

# Case 36
match = Match(["human", "human", "human"], PAUSE_MAX)
match.commands = [(7, 0, 0, "pause"), (7, 2, 0, "pause"), (8, 1, 0, "pause"), (9, 1, 1, "pause")]
for _ in range(7):
    match.compute_tick()
show(36, "player_of_first_command_of_tick_7", match.order_of(7)[0][1])
show(36, "paused_after_tick_7", 1 if match.paused else 0)
show(36, "pause_player_after_tick_7", match.pause_player)
show(36, "queue_entries_after_tick_7", len(match.queue))
show(36, "pauses_used_of_player_0_after_tick_7", match.used[0])
show(36, "pauses_used_of_player_2_after_tick_7", match.used[2])
match.read_pause()
show(36, "pauses_started_after_tick_7", match.pauses_started)
show(36, "pause_player_of_second_pause", match.pause_player)
show(36, "queue_entries_after_the_pauses_of_tick_7", len(match.queue))
match.compute_tick()
show(36, "paused_after_tick_8", 1 if match.paused else 0)
show(36, "pauses_used_of_player_1_after_tick_8", match.used[1])
match.read_pause()
match.compute_tick()
show(36, "paused_after_tick_9", 1 if match.paused else 0)
show(36, "pauses_used_of_player_1_after_tick_9", match.used[1])
match.read_pause()
show(36, "pauses_rejected", match.rejected_pauses)
show(36, "waits", match.waits)
# F-SETUP.024, part (d): with exactly one human player a second pause of one tick is rejected.
match = Match(["human", "computer"], PAUSE_MAX)
match.commands = [(1, 0, 0, "pause"), (1, 1, 0, "pause")]
match.compute_tick()
show(36, "pauses_rejected_with_one_human", match.rejected_pauses)
show(36, "queue_entries_with_one_human", len(match.queue))

# Case 37
LIMIT_NS = pause_time_nanoseconds(VALUES)
show(37, "pause_time_in_nanoseconds", LIMIT_NS)
show(37, "ended_one_nanosecond_below_pause_time", pause_ended_by_time(LIMIT_NS - 1, 2, VALUES))
show(37, "ended_at_pause_time", pause_ended_by_time(LIMIT_NS, 2, VALUES))
show(37, "ended_one_nanosecond_above_pause_time", pause_ended_by_time(LIMIT_NS + 1, 2, VALUES))
show(37, "ended_with_one_human_at_ten_times_pause_time", pause_ended_by_time(10 * LIMIT_NS, 1, VALUES))
# The three files below are test parameter files of a build, not changed sets.
CHANGED_37 = parameter_set([("match.pause.time_max", "0.0000000015")], TEST_FILE)
show(37, "pause_time_in_nanoseconds_with_short_pause_time", pause_time_nanoseconds(CHANGED_37))
show(37, "ended_at_1_nanosecond_with_short_pause_time", pause_ended_by_time(1, 2, CHANGED_37))
show(37, "ended_at_2_nanoseconds_with_short_pause_time", pause_ended_by_time(2, 2, CHANGED_37))
LONG_37 = parameter_set([("match.pause.time_max", "10000000000")], TEST_FILE)
show(37, "pause_time_in_nanoseconds_with_long_pause_time", pause_time_nanoseconds(LONG_37))
ZERO_37 = parameter_set([("match.pause.time_max", "0")], TEST_FILE)
show(37, "ended_at_the_reading_with_pause_time_0", pause_ended_by_time(0, 2, ZERO_37))
show(37, "paused_at_the_end_of_the_pause", 1)
show(37, "paused_after_the_next_tick", 0)

# Case 38
def ended(pause):
    return 0 if pause.running else 1

TWO = ["human", "human"]
THREE = ["human", "human", "human"]
pause = Pause(TWO, 0, PAUSE_MAX, VALUES)
pause.resume(0)
show(38, "ended_by_resume_of_player_0", ended(pause))
pause = Pause(TWO, 0, PAUSE_MAX, VALUES)
pause.resume(1)
show(38, "ended_by_resume_of_player_1", ended(pause))
show(38, "agreed_events_of_resume_of_player_1", pause.events)
pause = Pause(["human", "computer"], 0, PAUSE_MAX, VALUES)
pause.resume(0)
show(38, "ended_by_resume_with_one_human", ended(pause))
show(38, "paused_directly_after_resume", 1)
show(38, "ticks_computed_by_resume_outside_a_pause", 0)
show(38, "state_differences_by_resume_outside_a_pause", 0)


def resume_ends_pause(arguments, paused):
    """F-SETUP.033, F-SETUP.037: the resume of the one waiting player; a resume with an argument is rejected."""
    if not paused:
        return 0
    pause = Pause(TWO, 0, PAUSE_MAX, VALUES)
    pause.resume(1, arguments)
    return ended(pause)

# F-SETUP.032: the resume that waited during the tick 5 is handled after the reading that found the pause.
show(38, "ended_by_resume_sent_during_the_tick_of_the_pause", resume_ends_pause(0, True))
show(38, "ended_by_resume_with_an_argument", resume_ends_pause(1, True))
# F-SETUP.033, part (c): three human players.
pause = Pause(THREE, 0, PAUSE_MAX, VALUES)
pause.resume(1)
show(38, "ended_by_first_of_two_agreements", ended(pause))
show(38, "agreed_events_of_first_agreement", pause.events)
pause.resume(1)
show(38, "agreed_events_after_second_resume_of_the_same_player", pause.events)
pause.resume(2)
show(38, "ended_by_second_of_two_agreements", ended(pause))
pause = Pause(THREE, 0, PAUSE_MAX, VALUES, gone=[2])
pause.resume(1)
show(38, "ended_by_agreement_of_the_one_connected_player", ended(pause))
pause = Pause(THREE, 0, PAUSE_MAX, VALUES)
pause.resume(1)
pause.disconnect(2)
show(38, "ended_when_the_player_that_has_not_agreed_disconnects", ended(pause))
pause = Pause(THREE, 0, PAUSE_MAX, VALUES, out=[2])
pause.resume(2)
show(38, "ended_by_resume_of_surrendered_player", ended(pause))
show(38, "agreed_events_of_surrendered_player", pause.events)
pause = Pause(THREE, 0, PAUSE_MAX, VALUES, gone=[1, 2])
show(38, "ended_with_no_waiting_player", ended(pause))
# A pause of a computer player.
pause = Pause(["human", "computer"], 1, PAUSE_MAX, VALUES)
pause.resume(0)
show(38, "ended_by_resume_of_the_one_human_in_a_pause_of_a_computer_player", ended(pause))
pause = Pause(["human", "human", "computer"], 2, PAUSE_MAX, VALUES)
pause.resume(0)
show(38, "ended_by_first_agreement_in_a_pause_of_a_computer_player", ended(pause))
pause.resume(1)
show(38, "ended_by_second_agreement_in_a_pause_of_a_computer_player", ended(pause))


def waits(moment):
    """F-SETUP.032: a direct request waits if it reaches the server from the start of
    step_commands of a tick to the end of the reading of F-SETUP.028 that follows the tick."""
    return moment in ("in_tick", "in_rewind", "after_step_snapshot_before_reading")


def paused_when_handled(moment):
    """The tick is the tick of the command pause: the match is paused from the reading of F-SETUP.028."""
    return waits(moment) or moment == "in_pause"

show(38, "ended_by_resume_sent_after_the_tick_of_the_pause_and_before_the_reading",
     resume_ends_pause(0, paused_when_handled("after_step_snapshot_before_reading")))

# Case 39
show(39, "commands_stored_before_the_pause", 1)
show(39, "commands_stored_in_the_pause", 1)
show(39, "arrival_count_of_player_0_in_the_pause", 0)
show(39, "arrival_count_of_player_1_in_the_pause", 1)
show(39, "commands_stored_with_recorded_command", 2)
show(39, "commands_stored_after_the_pause", 3)
show(39, "arrival_count_of_player_0_after_the_pause", 1)
show(39, "stamp_of_command_after_the_pause", 6 + 1)
# F-SETUP.030, part (c): a second match with pause_orders allowed. The command of the pause waits.
STORED_39 = [(5, 1, 0, "pause")]
WAITING_39 = [(0, "add")]
show(39, "commands_stored_in_the_pause_with_orders_allowed", len(STORED_39))
show(39, "commands_waiting_in_the_pause_with_orders_allowed", len(WAITING_39))
TICK_39 = 5
STORED_39 += [(TICK_39 + 1, player, 0, kind) for player, kind in WAITING_39]     # F-TICK.033 after the pause
show(39, "commands_stored_after_the_pause_with_orders_allowed", len(STORED_39))
show(39, "stamp_of_command_of_the_pause_with_orders_allowed", STORED_39[-1][0])
show(39, "arrival_count_of_player_0_after_the_pause_with_orders_allowed", 1)

# Case 40
match = Match(["human", "human"], PAUSE_MAX)
match.commands = [(12, 0, 0, "pause"), (27, 1, 0, "pause")]
waits_before = 0
for _ in range(27):
    match.compute_tick()
    if match.tick < 27:
        waits_before += match.read_pause()
show(40, "waits_before_tick_27", waits_before)
show(40, "paused_after_tick_27", 1 if match.paused else 0)
# F-SETUP.028: the reading of the pause comes before the reading of F-SNAP.009.
show(40, "sim_tick_at_the_reading_of_the_pause", match.tick)
show(40, "waits_after_tick_27", match.read_pause())
match.rewind(17)
show(40, "sim_tick_after_rewind", match.tick)
show(40, "paused_after_rewind", 1 if match.paused else 0)
show(40, "pause_ordered_after_rewind", 1 if match.ordered else 0)
show(40, "pauses_used_of_player_0_after_rewind", match.used[0])
show(40, "pauses_used_of_player_1_after_rewind", match.used[1])
show(40, "match_clock_after_rewind", match.clock)
waits_at_rewind = match.waits
show(40, "replayed_ticks", match.replayed)
match.compute_tick()
show(40, "waits_between_rewind_and_next_tick", match.waits - waits_at_rewind)
show(40, "sim_tick_after_next_tick", match.tick)
show(40, "paused_after_next_tick", 1 if match.paused else 0)
show(40, "waits_after_next_tick", match.read_pause())
show(40, "pauses_used_of_player_1_after_next_tick", match.used[1])
show(40, "waits", match.waits)

# Case 41
match = Match(["human", "human"], PAUSE_MAX)
match.commands = [(5, 1, 0, "pause")]
for _ in range(12):
    match.compute_tick()
show(41, "ticks_computed", match.tick)
show(41, "nanoseconds_waited", 0)
show(41, "pauses_used_of_player_1", match.used[1])
show(41, "paused_after_tick_5", 1)
show(41, "paused_after_tick_6", 0)

# Case 42
match = Match(["human", "human"], PAUSE_MAX)
match.commands = [(12, 0, 0, "pause")]
for _ in range(12):
    match.compute_tick()
show(42, "match_clock_after_tick_12", match.clock)
show(42, "match_clock_in_the_pause", match.clock)
for _ in range(15):
    match.compute_tick()
show(42, "match_clock_after_tick_27", match.clock)
match.rewind(17)
show(42, "match_clock_after_rewind", match.clock)
show(42, "sim_tick_after_rewind", match.tick)
for _ in range(3):
    match.compute_tick()
show(42, "match_clock_after_3_more_ticks", match.clock)
show(42, "sim_tick_after_3_more_ticks", match.tick)
show(42, "match_clock_in_seconds", Fraction(match.clock) / RATE)
show(42, "game_time_in_seconds", Fraction(match.tick) / RATE)

# Case 43
show(43, "commands_stored", 0)
show(43, "arrival_count_of_player_0", 0)
show(43, "arrival_count_of_player_1", 0)
show(43, "state_differences", 0)
show(43, "view_events", 2)
show(43, "events_of_request_sent_during_tick", 2)
show(43, "state_differences_after_one_tick", 0)
# F-SETUP.032: two requests of the tick 6, in the order in which they reached the server: (sender, moment).
REQUESTS_43 = [(1, "in_tick"), (0, "after_step_snapshot_before_reading")]
BEFORE_43 = [sender for sender, moment in REQUESTS_43 if not waits(moment)]
AFTER_43 = [sender for sender, moment in REQUESTS_43 if waits(moment)]
EVENTS_43 = [sender for sender in BEFORE_43 + AFTER_43 for _ in recipients([0, 1], sender, "all")]
show(43, "events_of_tick_6_before_the_reading", sum(len(recipients([0, 1], sender, "all")) for sender in BEFORE_43))
show(43, "events_of_tick_6_after_the_handling", len(EVENTS_43))
show(43, "sender_of_first_event_of_tick_6", EVENTS_43[0])
show(43, "sender_of_third_event_of_tick_6", EVENTS_43[2])

# Case 44
show(44, "events_of_all", len(recipients(TEAMS_20, 3, "all")))
show(44, "events_of_team_of_player_0", len(recipients(TEAMS_20, 0, "team")))
show(44, "first_recipient_of_team_of_player_2", recipients(TEAMS_20, 2, "team")[0])
show(44, "second_recipient_of_team_of_player_2", recipients(TEAMS_20, 2, "team")[1])
show(44, "events_of_team_of_player_1", len(recipients(TEAMS_20, 1, "team")))
show(44, "recipient_of_team_of_player_1", recipients(TEAMS_20, 1, "team")[0])
show(44, "events_of_other_name", len(recipients(TEAMS_20, 0, "enemies")))
show(44, "events_in_a_pause", len(recipients(TEAMS_20, 0, "all")))
show(44, "sender_of_event", 3)
show(44, "events_of_message_without_text", len(recipients(TEAMS_20, 0, "all", has_text=False)))
show(44, "events_of_message_with_third_argument", len(recipients(TEAMS_20, 0, "all", further_arguments=1)))
show(44, "events_of_message_without_recipients", len(recipients(TEAMS_20, 0, None)))
show(44, "events_of_request_with_other_name", len(recipients(TEAMS_20, 0, "all", request="shout")))
show(44, "events_of_message_with_text_in_another_form", len(recipients(TEAMS_20, 0, "all", text_in_form=False)))
# F-SETUP.038, F-SETUP.032: the one stored command is the pause; no request is stored and none changes a state value.
show(44, "commands_stored", 1)
show(44, "state_differences", 0)

# Case 45
KINDS_45 = ["human", "computer", "human"]
match = Match(KINDS_45, PAUSE_MAX)
show(45, "sim_tick_after_setup", match.tick)
show(45, "next_identifier_after_setup", 1)
show(45, "commands_stored", len(match.commands))
show(45, "arrival_count_entries", len(KINDS_45))
show(45, "arrival_count_of_player_2", 0)
show(45, "surrendered_entries", len(match.surrendered))
show(45, "surrendered_mark_of_player_2", 1 if match.surrendered[2] else 0)
show(45, "pauses_used_entries", len(match.used))
show(45, "pauses_used_of_player_2", match.used[2])
show(45, "match_clock_after_setup", match.clock)
show(45, "paused_after_setup", 1 if match.paused else 0)
show(45, "pause_ordered_after_setup", 1 if match.ordered else 0)
show(45, "pause_player_after_setup", match.pause_player)
show(45, "pause_queue_entries", len(match.queue))
show(45, "computer_played_entries", len(match.computer_played))
show(45, "computer_played_mark_of_player_2", 1 if match.computer_played[2] else 0)
show(45, "departed_entries", len(match.departed))
show(45, "departed_mark_of_player_2", 1 if match.departed[2] else 0)
show(45, "entries_of_cells_and_things", 0)
show(45, "random_state_after_setup", base_setup()["seed"])
show(45, "snapshots", 1)

# Case 46
def entry_form_fails(entry):
    """F-PARAM.010: 1 if the entry is not in the form of an entry."""
    kinds = [key for key in ("value", "value_missing", "formula_only") if key in entry]
    if len(kinds) != 1:
        return 1
    if "value" in entry and not (isinstance(entry["value"], str) and TEXT_FORM.fullmatch(entry["value"])):
        return 1
    if kinds[0] != "value" and entry[kinds[0]] is not True:
        return 1
    if not isinstance(entry.get("unit"), str):
        return 1
    if entry.get("status") not in ("decided", "provisional", "set"):
        return 1
    if ("gdd_rows" in entry) == ("origin" in entry):
        return 1
    if "formula_only" in entry and "derived_from" not in entry:
        return 1
    return 0


def changed_entry(identifier, remove=(), **keys):
    entry = dict(entry_of(identifier))
    for key in remove:
        del entry[key]
    entry.update(keys)
    return entry


def build_fails_with(identifier, text):
    """F-FIX.021, F-SETUP.041: 1 if a value check fails with the test parameter file."""
    values = dict(TEST_FILE)
    values[identifier] = text
    return 0 if value_checks_pass(values) else 1

show(46, "build_failures_with_value_that_is_no_text", entry_form_fails(changed_entry("gate.close.time", value=3)))
show(46, "build_failures_with_value_in_another_form", entry_form_fails(changed_entry("gate.close.time", value="3s")))
show(46, "build_failures_with_value_and_value_missing", entry_form_fails(changed_entry("gate.close.time", value_missing=True)))
show(46, "build_failures_with_none_of_the_three_keys", entry_form_fails(changed_entry("gate.close.time", remove=["value"])))
show(46, "build_failures_without_unit", entry_form_fails(changed_entry("gate.close.time", remove=["unit"])))
show(46, "build_failures_without_status", entry_form_fails(changed_entry("gate.close.time", remove=["status"])))
show(46, "build_failures_with_other_status", entry_form_fails(changed_entry("gate.close.time", status="open")))
show(46, "build_failures_with_rows_and_origin", entry_form_fails(changed_entry("gate.close.time", origin="PLAN.md Part 5.4")))
show(46, "build_failures_with_neither_rows_nor_origin", entry_form_fails(changed_entry("gate.close.time", remove=["gdd_rows"])))
show(46, "build_failures_without_derived_from", entry_form_fails(changed_entry("gate.open.time", remove=["derived_from"])))
show(46, "build_failures_with_setup_test_parameter_file", max(entry_form_fails(entry_of(name)) for name in ["gate.close.time", "gate.open.time", "glider.build.time", "sim.job.region_size"]))
show(46, "build_failures_with_smallest_count_0", build_fails_with("match.player.count_min", "0"))
show(46, "build_failures_with_smallest_count_1", build_fails_with("match.player.count_min", "1"))
show(46, "build_failures_with_smallest_side_0", build_fails_with("map.size.side_min", "0"))
show(46, "build_failures_with_smallest_side_1", build_fails_with("map.size.side_min", "1"))
show(46, "build_failures_with_smallest_count_with_point", build_fails_with("match.player.count_min", "2.5"))
show(46, "build_failures_with_largest_side_with_point", build_fails_with("map.size.side_max", "256.5"))
show(46, "build_failures_with_pause_limit_with_point", build_fails_with("match.pause.player_count_max", "3.5"))
FILE_46 = dict(TEST_FILE)
FILE_46["match.player.count_min"] = "9"
show(46, "build_failures_with_smallest_count_above_largest", build_fails_with("match.player.count_min", "9"))
show(46, "started_with_smallest_count_above_largest", started(base_setup(), FILE_46))


def unit_build_fails(unit, taken_as):
    """F-PARAM.011: 1 if a rule takes a parameter with this unit as a duration or as a rate and cannot read the unit."""
    if taken_as == "duration":
        return 0 if unit in ("s", "minutes") else 1
    if taken_as == "rate":
        return 0 if unit.endswith("per second") or unit.endswith("per minute") else 1
    return 0

for unit in ["ticks", "hours", "min", "seconds", "minutes"]:
    show(46, "build_failures_with_duration_unit_" + unit, unit_build_fails(unit, "duration"))
show(46, "build_failures_with_unit_hours_and_no_converting_rule", unit_build_fails("hours", "neither"))
for unit in ["cells", "cells per second squared", "cells per minute"]:
    show(46, "build_failures_with_rate_unit_" + unit.replace(" ", "_"), unit_build_fails(unit, "rate"))
show(46, "build_failures_with_pause_time_unit_ticks", unit_build_fails("ticks", "duration"))

# Case 47
match = Match(["human", "human"], PAUSE_MAX)
match.clock = LARGEST - 1
match.compute_tick()
match.clock = limited(match.clock)
show(47, "match_clock_from_one_below_largest", match.clock)
match = Match(["human", "human"], PAUSE_MAX)
match.clock = LARGEST
match.compute_tick()
match.clock = limited(match.clock)                    # F-SETUP.031 with F-FIX.018
show(47, "match_clock_from_largest", match.clock)
for name, used_before in [("one_below_largest", LARGEST - 1), ("largest", LARGEST)]:
    match = Match(["human", "human"], LARGEST)
    match.used[1] = used_before
    match.commands = [(1, 1, 0, "pause")]
    match.compute_tick()
    show(47, f"pauses_used_from_{name}", limited(match.used[1]))
    show(47, f"paused_from_{name}", 1 if match.paused else 0)

# Case 48
match = Match(["human", "human"], PAUSE_MAX)
show(48, "commands_stored_without_a_match", 0)
show(48, "view_events_without_a_match", 0)
show(48, "state_entries_without_a_match", 0)
show(48, "matches_started", started(base_setup()))
REJECTED_48 = [base_setup(seed=5), base_setup(seed=6)]    # F-SETUP.039: received while a match exists
for _ in range(3 + 1 + 2):
    match.compute_tick()
show(48, "setup_rejected_events", len(REJECTED_48))
show(48, "state_differences_by_rejected_setup", 0)
show(48, "seed_after_rejected_setups", base_setup()["seed"])
show(48, "sim_tick_at_the_end", match.tick)
show(48, "snapshots", 1 + match.tick // 10)

# Case 49
def surrender_match(choice, departs):
    match = Match(["human", "human", "human"], PAUSE_MAX, surrendered_player=choice)
    match.commands = [(4, 1, 0, "surrender"), (6, 1, 1, "pause"), (9, 1, 2, "surrender")]
    for _ in range(14):
        match.compute_tick()
    match.departed[1] = departs      # F-SETUP.045: the connection ends after the tick 14
    return match

match = surrender_match("computer", True)
show(49, "computer_played_mark_of_player_1_after_tick_14", 1 if match.computer_played[1] else 0)
show(49, "surrendered_mark_of_player_1_after_tick_14", 1 if match.surrendered[1] else 0)
show(49, "pauses_rejected", match.rejected_pauses)
show(49, "surrenders_rejected", match.rejected_surrenders)
show(49, "human_players", match.humans)
match.rewind(3)
show(49, "computer_played_mark_of_player_1_after_rewind_to_tick_3", 1 if match.computer_played[1] else 0)
show(49, "computer_played_mark_of_player_0_after_rewind_to_tick_3", 1 if match.computer_played[0] else 0)
show(49, "departed_mark_of_player_1_after_rewind", 1 if match.departed[1] else 0)
match = surrender_match("computer", False)
match.rewind(3)
show(49, "computer_played_mark_of_connected_player_after_rewind_to_tick_3", 1 if match.computer_played[1] else 0)
match = surrender_match("neutral", True)
show(49, "surrendered_mark_with_neutral_after_tick_14", 1 if match.surrendered[1] else 0)
show(49, "computer_played_mark_with_neutral_after_tick_14", 1 if match.computer_played[1] else 0)
match.rewind(3)
show(49, "surrendered_mark_with_neutral_after_rewind_to_tick_3", 1 if match.surrendered[1] else 0)
match = surrender_match("neutral", False)
match.rewind(3)
show(49, "surrendered_mark_of_connected_player_with_neutral_after_rewind_to_tick_3", 1 if match.surrendered[1] else 0)

# Case 50
LIMIT_50 = pause_time_nanoseconds(VALUES)
pause = Pause(THREE, 0, PAUSE_MAX, VALUES, used=[1, 0, PAUSE_MAX])
pause.pause(1)
pause.pause(1)
pause.pause(0)
pause.pause(2)
show(50, "queue_entries", len(pause.queue))
show(50, "pauses_rejected", pause.rejected)
show(50, "pauses_used_of_player_0", pause.used[0])
show(50, "pauses_used_of_player_1", pause.used[1])
show(50, "pauses_used_of_player_2", pause.used[2])
pause.resume(2)
show(50, "ended_by_one_of_two_agreements", ended(pause))
pause.clock(LIMIT_50 - 1)
show(50, "pauses_started_one_nanosecond_below_pause_time", pause.started)
pause.clock(LIMIT_50)
show(50, "pauses_started_at_pause_time", pause.started)
show(50, "pause_player_of_second_pause", pause.player)
show(50, "queue_entries_in_second_pause", len(pause.queue))
show(50, "ended_at_the_start_of_second_pause", ended(pause))
pause.clock(LIMIT_50 - 1)
show(50, "pauses_started_one_nanosecond_below_pause_time_of_second_pause", pause.started)
pause.resume(2)
show(50, "pauses_started_after_agreement_of_player_2_in_second_pause", pause.started)
pause.resume(0)
show(50, "pauses_started_after_agreement_of_player_0_in_second_pause", pause.started)
show(50, "pause_player_of_third_pause", pause.player)
pause.disconnect(1)
show(50, "pauses_started_after_connection_of_pause_player_ended", pause.started)
show(50, "pause_player_of_fourth_pause", pause.player)
pause.resume(0)
show(50, "ended_after_fourth_pause", ended(pause))
show(50, "queue_entries_at_the_end", len(pause.queue))
# A queued pause of a player whose connection has ended is dropped and stays counted.
pause = Pause(THREE, 0, PAUSE_MAX, VALUES)
pause.pause(1)
pause.disconnect(1)
show(50, "ended_when_queued_player_disconnects", ended(pause))
pause.resume(0)
show(50, "pauses_dropped", pause.dropped)
show(50, "ended_after_dropped_pause", ended(pause))
show(50, "pauses_used_of_player_of_dropped_pause", pause.used[1])
# Exactly one human player: no pause is queued.
pause = Pause(["human", "computer"], 0, PAUSE_MAX, VALUES)
pause.pause(0)
show(50, "pauses_rejected_with_one_human", pause.rejected)
show(50, "queue_entries_with_one_human", len(pause.queue))

# Case 51
def shown_replay(target, snapshot_interval, pause_during_tick, used, pause_max, humans):
    """F-SETUP.047: the replayed ticks that are computed before the pause starts, and 1 if the command is accepted."""
    first = target - target % snapshot_interval + 1
    before = pause_during_tick - first + 1
    accepted = 0 if humans > 1 and used >= pause_max else 1
    return before, accepted, target - first + 1

BEFORE_51, ACCEPTED_51, REPLAYED_51 = shown_replay(17, 10, 13, 0, PAUSE_MAX, 2)
show(51, "replayed_ticks_before_the_pause", BEFORE_51)
show(51, "pauses_accepted", ACCEPTED_51)
show(51, "pauses_used_of_player_1", ACCEPTED_51)
show(51, "sim_tick_in_the_pause", 17 - 17 % 10 + BEFORE_51)
show(51, "paused_value_in_the_pause", 0)
show(51, "commands_stored_by_the_pause", 0)
pause = Pause(TWO, 1, PAUSE_MAX, VALUES, used=[0, ACCEPTED_51])
pause.pause(0)
show(51, "queue_entries_in_the_pause", len(pause.queue))
pause.resume(1)
show(51, "pause_player_of_queued_pause", pause.player)
pause.resume(0)
show(51, "ended_after_both_pauses", ended(pause))
show(51, "replayed_ticks", REPLAYED_51)
show(51, "sim_tick_after_rewind", 17)
show(51, "commands_rejected_after_rewind", 1)
_, ACCEPTED_AT_LIMIT_51, _ = shown_replay(17, 10, 13, PAUSE_MAX, PAUSE_MAX, 2)
show(51, "pauses_accepted_at_the_limit", ACCEPTED_AT_LIMIT_51)
_, ACCEPTED_ONE_HUMAN_51, _ = shown_replay(17, 10, 13, PAUSE_MAX, PAUSE_MAX, 1)
show(51, "pauses_accepted_with_one_human", ACCEPTED_ONE_HUMAN_51)

# Case 52
BLOCKS_52 = {}
show(52, "rejected_block_of_player_3_by_player_0", block_request(BLOCKS_52, 4, 0, "block", 3))
show(52, "events_of_all_of_blocked_player", len(recipients(TEAMS_20, 3, "all", blocks=BLOCKS_52)))
show(52, "first_recipient_of_all_of_blocked_player", recipients(TEAMS_20, 3, "all", blocks=BLOCKS_52)[0])
show(52, "events_of_all_of_other_player", len(recipients(TEAMS_20, 1, "all", blocks=BLOCKS_52)))
show(52, "rejected_block_of_player_0_by_player_2", block_request(BLOCKS_52, 4, 2, "block", 0))
show(52, "events_of_team_of_player_0", len(recipients(TEAMS_20, 0, "team", blocks=BLOCKS_52)))
show(52, "recipient_of_team_of_player_0", recipients(TEAMS_20, 0, "team", blocks=BLOCKS_52)[0])
show(52, "events_of_team_of_player_2", len(recipients(TEAMS_20, 2, "team", blocks=BLOCKS_52)))
show(52, "rejected_block_of_the_sender", block_request(BLOCKS_52, 4, 3, "block", 3))
show(52, "rejected_block_of_player_4", block_request(BLOCKS_52, 4, 3, "block", 4))
show(52, "rejected_block_of_player_below_0", block_request(BLOCKS_52, 4, 3, "block", -1))
show(52, "rejected_block_without_player", block_request(BLOCKS_52, 4, 3, "block"))
show(52, "rejected_block_with_second_argument", block_request(BLOCKS_52, 4, 3, "block", 1, further_arguments=1))
show(52, "rejected_second_block_of_player_3_by_player_0", block_request(BLOCKS_52, 4, 0, "block", 3))
show(52, "block_set_entries_of_player_0", len(BLOCKS_52[0]))
show(52, "block_set_entries_of_player_3", len(BLOCKS_52.get(3, set())))
show(52, "events_of_block_requests", 0)
show(52, "state_differences", 0)
show(52, "block_set_entries_of_player_0_after_rewind", len(BLOCKS_52[0]))
show(52, "rejected_unblock_of_player_1_by_player_0", block_request(BLOCKS_52, 4, 0, "unblock", 1))
show(52, "block_set_entries_of_player_0_after_unblock_of_player_1", len(BLOCKS_52[0]))
show(52, "rejected_unblock_of_player_3_by_player_0", block_request(BLOCKS_52, 4, 0, "unblock", 3))
show(52, "events_of_all_after_unblock", len(recipients(TEAMS_20, 3, "all", blocks=BLOCKS_52)))

# Case 53
MESSAGES_53 = [(3, 0, "all"), (3, 1, "team"), (5, 2, "all")]
for choice in ["none", "all", "public"]:
    show(53, f"messages_kept_with_{choice}", len(kept(choice, MESSAGES_53)))
show(53, "tick_of_first_message_kept_with_all", kept("all", MESSAGES_53)[0][0])
show(53, "sender_of_second_message_kept_with_all", kept("all", MESSAGES_53)[1][1])
show(53, "tick_of_second_message_kept_with_public", kept("public", MESSAGES_53)[1][0])
show(53, "sender_of_second_message_kept_with_public", kept("public", MESSAGES_53)[1][1])
show(53, "messages_kept_with_all_after_rewind", len(kept("all", MESSAGES_53)))
show(53, "state_differences", 0)

# Case 54
def seconds_of(identifier):
    """F-PARAM.011: a duration of the parameter file in seconds."""
    entry = entry_of(identifier)
    return Fraction(entry["value"]) * (60 if entry["unit"] == "minutes" else 1)

for identifier in [
    "match.elimination.countdown_time", "water.mud.drying_time", "trade.offer.time",
    "trade.broken_deal.price_time", "trade.embargo.right_time", "trade.embargo.lock_time",
]:
    for speed in ["first", "fourth"]:
        show(54, "ticks_of_" + identifier.replace(".", "_") + "_at_" + speed,
             scaled_ticks_of_parameters(seconds_of(identifier), speed_factor(VALUES, speed)))

# Case 55: F-SETUP.050 and F-SETUP.051. A recorded act is (kind, player, place); a place is (tick, act of N-SERVER.012, replayed ticks).
def replay_pauses(kinds, pause_player, used, acts):
    """F-SETUP.051 with F-SETUP.036: the recorded pauses of one place are made before the running pause ends,
    without the rejections of F-SETUP.046 and F-SETUP.047; every pause then ends at once."""
    replay = Pause(kinds, pause_player, PAUSE_MAX, VALUES, used=used)
    for kind, player, place in acts:
        replay.queue.append(player)
        if replay.humans > 1:
            replay.used[player] += 1
    while replay.running:
        replay.end()
    return replay

# The first recording: the end of the connection of the player 1 in act (c) after the tick 14 (case 49).
ACTS_55_FIRST = [("departure", 1, (14, "c", 0))]
show(55, "recorded_acts_of_first_recording", len(ACTS_55_FIRST))
show(55, "tick_of_place_of_departure", ACTS_55_FIRST[0][2][0])
match = surrender_match("computer", any(kind == "departure" and player == 1 for kind, player, _ in ACTS_55_FIRST))
show(55, "departed_mark_of_player_1_in_first_replay", 1 if match.departed[1] else 0)
match.rewind(3)
show(55, "computer_played_mark_of_player_1_after_rewind_in_first_replay", 1 if match.computer_played[1] else 0)

# The second recording: the pauses that F-SETUP.046 did not reject in act (d) after the tick 5 (case 50).
recording = Pause(THREE, 0, PAUSE_MAX, VALUES, used=[1, 0, PAUSE_MAX])
ACTS_55_SECOND = []
for sender in (1, 1, 0, 2):
    rejected = recording.rejected
    recording.pause(sender)
    if recording.rejected == rejected:
        ACTS_55_SECOND.append(("pause", sender, (5, "d", 0)))
show(55, "recorded_acts_of_second_recording", len(ACTS_55_SECOND))
replay = replay_pauses(THREE, 0, [1, 0, PAUSE_MAX], ACTS_55_SECOND)
show(55, "pauses_used_of_player_0_in_second_replay", replay.used[0])
show(55, "pauses_used_of_player_1_in_second_replay", replay.used[1])
show(55, "pauses_used_of_player_2_in_second_replay", replay.used[2])
show(55, "pauses_started_in_second_replay", replay.started)
show(55, "queue_entries_at_the_end_of_second_replay", len(replay.queue))

# The third recording: the pause of F-SETUP.047 and the queued pause of F-SETUP.046 after 3 replayed ticks (case 51).
ACTS_55_THIRD = [("pause", 1, (27, "e", BEFORE_51)), ("pause", 0, (27, "e", BEFORE_51))]
show(55, "recorded_acts_of_third_recording", len(ACTS_55_THIRD))
show(55, "replayed_ticks_of_place_of_third_recording", ACTS_55_THIRD[0][2][2])
# F-SETUP.047: the first act starts a pause of the player 1 and raises its count; the second is queued.
replay = replay_pauses(TWO, 1, [0, 1], ACTS_55_THIRD[1:])
show(55, "pauses_used_of_player_1_in_third_replay", replay.used[1])
show(55, "pauses_used_of_player_0_in_third_replay", replay.used[0])
show(55, "pauses_started_in_third_replay", replay.started)

# Case 56: F-SETUP.005 (e), (f), (g), the height of a symmetric map
def players_56(count):
    return dict(player_count=count, player_kinds=["human"] * count, teams=list(range(count)))


FOUR_56 = players_56(4)
THREE_56 = players_56(3)
FIVE_56 = players_56(5)
EIGHT_56 = players_56(8)
show(56, "started_with_even_height_one_below_smallest_odd", started(base_setup(map_height=SIDE_LOW, **FOUR_56)))
show(56, "started_with_smallest_odd_height", started(base_setup(map_height=SIDE_LOW + 1, **FOUR_56)))
show(56, "started_with_even_height_one_above_smallest_odd", started(base_setup(map_height=SIDE_LOW + 2, **FOUR_56)))
show(56, "started_with_largest_odd_height", started(base_setup(map_height=SIDE_HIGH - 1, **FOUR_56)))
show(56, "started_with_even_height_at_largest", started(base_setup(map_height=SIDE_HIGH, **FOUR_56)))
show(56, "started_with_odd_height_one_above_largest", started(base_setup(map_height=SIDE_HIGH + 1, **FOUR_56)))
show(56, "started_with_balanced_map_and_even_height", started(base_setup(map_height=SIDE_LOW, map_kind="balanced", **FOUR_56)))
show(56, "started_with_balanced_map_and_odd_height", started(base_setup(map_height=SIDE_LOW + 1, map_kind="balanced", **FOUR_56)))
show(56, "started_with_three_players_and_even_height", started(base_setup(map_height=SIDE_LOW, **THREE_56)))
show(56, "started_with_three_players_and_odd_height", started(base_setup(map_height=SIDE_LOW + 1, **THREE_56)))
show(56, "started_with_three_players_on_balanced_map", started(base_setup(map_height=SIDE_LOW, map_kind="balanced", **THREE_56)))
show(56, "started_with_five_players_and_even_height", started(base_setup(map_height=SIDE_LOW, **FIVE_56)))
show(56, "started_with_five_players_and_odd_height", started(base_setup(map_height=SIDE_LOW + 1, **FIVE_56)))
show(56, "started_with_five_players_on_balanced_map", started(base_setup(map_height=SIDE_LOW + 1, map_kind="balanced", **FIVE_56)))
show(56, "started_with_eight_players_and_odd_height", started(base_setup(map_height=SIDE_LOW + 1, **EIGHT_56)))
show(56, "started_with_two_players_and_even_height", started(base_setup(map_height=SIDE_LOW)))
show(56, "started_with_two_players_and_odd_height", started(base_setup(map_height=SIDE_LOW + 1)))
show(56, "started_with_two_players_and_largest_even_height", started(base_setup(map_height=SIDE_HIGH)))
show(56, "started_with_odd_width_and_even_height", started(base_setup(map_width=SIDE_LOW + 1, map_height=SIDE_LOW, **FOUR_56)))
show(56, "started_with_odd_width_and_odd_height", started(base_setup(map_width=SIDE_LOW + 1, map_height=SIDE_LOW + 1, **FOUR_56)))
