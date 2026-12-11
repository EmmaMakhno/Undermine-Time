"""Expected numbers of the tests of W2-water.md."""
import sys
import tomllib
from collections import deque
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
LARGEST = 2 ** (BITS - 1) - 1
# F-FIX.002 and F-FIX.020: the raw value of the fixed-point number 1.
ONE = 2 ** int(param("sim.fixed.fraction_bit_count"))
# Section 9 of F1-numbers-time-jobs.md: every test parameter file holds the
# interval 4 ticks; it is a starting value of the cases, as the cases state it.
INTERVAL = 4
TICK_RATE = param("sim.tick.rate")


def limit(raw):
    """F-FIX.018: limiting of a whole number or of a raw value."""
    return max(-LARGEST, min(LARGEST, raw))


def default_rounding(value):
    """F-FIX.004: the nearest whole number; a tie goes away from 0."""
    value = Fraction(value)
    low = value.numerator // value.denominator
    rest = value - low
    if rest > Fraction(1, 2):
        return low + 1
    if rest < Fraction(1, 2):
        return low
    return low + 1 if value > 0 else low


def to_fixed(value):
    """F-FIX.019: an exact value rounded to a fixed-point number, as a raw value."""
    return limit(default_rounding(Fraction(value) * ONE))


def is_update_tick(tick):
    """F-TICK.027: the remainder of the tick number divided by the interval is 0."""
    return tick % INTERVAL == 0


def amount_per_update(rate_raw):
    """F-TICK.028 with part (b) of F-TICK.004: a rate that a rule holds enters with its value."""
    return to_fixed(Fraction(rate_raw, ONE) * INTERVAL / TICK_RATE)


# ----------------------------------------------------------------------
# Rules of W1-terrain.md that the cases use
# ----------------------------------------------------------------------

LOWEST = int(param("terrain.level.min"))
HIGHEST = int(param("terrain.level.max"))
LEVELS = list(range(LOWEST, HIGHEST + 1))
SOIL, OPEN = 0, 4


def soil_to(top):
    """A column of soil from the lowest level to the level top, open space above (W-TERRAIN.007)."""
    return [SOIL if level <= top else OPEN for level in LEVELS]


def open_all():
    return [OPEN for _ in LEVELS]


def soil_except(open_levels):
    return [OPEN if level in open_levels else SOIL for level in LEVELS]


# ----------------------------------------------------------------------
# The water match of section 9 and the rules of W2-water.md
# ----------------------------------------------------------------------


class Match:
    """A water match: cells, `water.full`, `water.sources`."""

    def __init__(self, width, height):
        self.width = width
        self.height = height
        # W-TERRAIN.006: soil to 0. W-WATER.002: every entry false.
        self.material = {(x, y): soil_to(0) for y in range(height) for x in range(width)}
        self.water = {(x, y): [False for _ in LEVELS] for y in range(height) for x in range(width)}
        # Key (row number, column number, level) -> [inflow raw, counted inflow raw].
        self.sources = {}
        self.terrain_steps = {}
        self.tick = 0

    # The water probe.
    def set_column(self, x, y, column):
        self.material[(x, y)] = list(column)

    def set_entry(self, x, y, z, value=True):
        self.water[(x, y)][z - LOWEST] = value

    def add_source(self, x, y, z, inflow_cubes_per_s, counted=0):
        self.sources[(y, x, z)] = [Fraction(inflow_cubes_per_s) * ONE, counted]

    # Cubes.
    def exists(self, cube):
        x, y, z = cube
        return 0 <= x < self.width and 0 <= y < self.height and LOWEST <= z <= HIGHEST

    def is_open(self, cube):
        x, y, z = cube
        return self.exists(cube) and self.material[(x, y)][z - LOWEST] == OPEN

    def entry(self, cube):
        x, y, z = cube
        return self.water[(x, y)][z - LOWEST]

    def set_water(self, cube, value):
        x, y, z = cube
        self.water[(x, y)][z - LOWEST] = value

    def full(self, cube):
        """W-WATER.001"""
        return self.is_open(cube) and self.entry(cube)

    def dry_open(self, cube):
        """W-WATER.001: an open cube whose entry is false."""
        return self.is_open(cube) and not self.entry(cube)

    def neighbours(self, cube):
        """W-WATER.004: the face neighbours that exist."""
        x, y, z = cube
        result = []
        for other in ((x, y, z + 1), (x, y, z - 1), (x + 1, y, z), (x - 1, y, z), (x, y + 1, z), (x, y - 1, z)):
            if self.exists(other):
                result.append(other)
        return result

    def cubes_in_walk_order(self):
        """Ascending row number, then column number, then level (W-WATER.005, W-WATER.009)."""
        for y in range(self.height):
            for x in range(self.width):
                for z in LEVELS:
                    yield (x, y, z)

    def place_displaced_water(self):
        """W-WATER.005, in step_water of every tick."""
        displaced = [c for c in self.cubes_in_walk_order() if self.entry(c) and not self.is_open(c)]
        for cube in displaced:
            if not (self.entry(cube) and not self.is_open(cube)):
                continue
            # (a)
            self.set_water(cube, False)
            # (b) the joined cubes.
            joined = set()
            queue = deque(n for n in self.neighbours(cube) if self.full(n))
            for n in queue:
                joined.add(n)
            while queue:
                current = queue.popleft()
                for n in self.neighbours(current):
                    if self.full(n) and n not in joined:
                        joined.add(n)
                        queue.append(n)
            # (c) the candidates.
            candidates = set()
            for owner in [cube] + list(joined):
                for n in self.neighbours(owner):
                    if self.dry_open(n) and n[2] <= cube[2]:
                        candidates.add(n)
            # (d) the lowest level, then the row number, then the column number;
            # without a candidate the water leaves the map.
            if candidates:
                best = min(candidates, key=lambda c: (c[2], c[1], c[0]))
                self.set_water(best, True)

    def count_inflow(self):
        """W-WATER.007: the key (row, column, level) of W-WATER.006, ascending."""
        for key in sorted(self.sources):
            inflow, counted = self.sources[key]
            per_update = amount_per_update(max(inflow, 0))
            self.sources[key][1] = limit(min(counted, ONE) + per_update)

    def fill_source_cubes(self):
        """W-WATER.008"""
        for key in sorted(self.sources):
            y, x, z = key
            cube = (x, y, z)
            if self.sources[key][1] >= ONE and self.dry_open(cube):
                self.set_water(cube, True)
                self.sources[key][1] -= ONE

    def flow(self):
        """W-WATER.009: one body after another; `examined` holds the cubes of the
        bodies formed earlier in this update and the cubes that a move filled."""
        examined = set()
        for start in self.cubes_in_walk_order():
            if not self.full(start) or start in examined:
                continue
            # W-WATER.010: the body.
            body = {start}
            queue = deque([start])
            while queue:
                current = queue.popleft()
                for n in self.neighbours(current):
                    if self.full(n) and n not in examined and n not in body:
                        body.add(n)
                        queue.append(n)
            examined |= body
            # W-WATER.011: the receiver cubes and their receiving levels.
            receivers = set()
            for cube in body:
                for n in self.neighbours(cube):
                    if self.dry_open(n):
                        receivers.add(n)
            if not receivers:
                continue

            def receiving_level(cube):
                below = (cube[0], cube[1], cube[2] - 1)
                return cube[2] - 1 if self.dry_open(below) else cube[2]

            levels = {r: receiving_level(r) for r in receivers}
            ordered_receivers = sorted(receivers, key=lambda r: (levels[r], r[2], r[1], r[0]))
            # W-WATER.012: the distances from the first receiver cube.
            first = ordered_receivers[0]
            distance = {}
            queue = deque()
            for n in self.neighbours(first):
                if n in body:
                    distance[n] = 1
                    queue.append(n)
            while queue:
                current = queue.popleft()
                for n in self.neighbours(current):
                    if n in body and n not in distance:
                        distance[n] = distance[current] + 1
                        queue.append(n)
            # W-WATER.013: the donors; the counted inflow rounded down (F-FIX.007).
            places = {}
            for key in sorted(self.sources):
                y, x, z = key
                if (x, y, z) in body:
                    count = self.sources[key][1] // ONE
                    if count > 0:
                        places[key] = count
            donor_levels = sorted({c[2] for c in body} | {key[2] + 1 for key in places}, reverse=True)
            donors = []
            for level in donor_levels:
                cubes = [c for c in body if c[2] == level]
                cubes.sort(key=lambda c: (-distance[c], c[1], c[0]))
                donors.extend(("cube", c) for c in cubes)
                for key in sorted(places):
                    if key[2] + 1 == level:
                        donors.extend(("place", key) for _ in range(places[key]))
            # W-WATER.014: the pairs and the moves.
            for i in range(min(len(donors), len(ordered_receivers))):
                kind, donor = donors[i]
                receiver = ordered_receivers[i]
                if kind == "cube":
                    fits = levels[receiver] < donor[2]
                else:
                    fits = receiver[2] <= donor[2]
                if not fits:
                    break
                self.set_water(receiver, True)
                examined.add(receiver)
                if kind == "cube":
                    self.set_water(donor, False)
                else:
                    self.sources[donor][1] -= ONE

    # One tick (F-TICK.009): step_terrain, then step_water.
    def run_tick(self):
        self.tick += 1
        for x, y, z in self.terrain_steps.get(self.tick, []):
            # W-TERRAIN.013: an addition of soil to an open cube.
            if self.is_open((x, y, z)):
                self.material[(x, y)][z - LOWEST] = SOIL
        self.place_displaced_water()
        if is_update_tick(self.tick):
            self.count_inflow()
            self.fill_source_cubes()
            self.flow()

    def run_to(self, tick):
        while self.tick < tick:
            self.run_tick()

    # What a test counts.
    def full_at(self, x, y, z):
        return 1 if self.full((x, y, z)) else 0

    def entry_at(self, x, y, z):
        return 1 if self.entry((x, y, z)) else 0

    def full_cubes_of(self, x, y):
        return sum(1 for z in LEVELS if self.full((x, y, z)))

    def full_cubes(self):
        return sum(self.full_cubes_of(x, y) for y in range(self.height) for x in range(self.width))

    def counted_raw(self, x, y, z):
        return self.sources[(y, x, z)][1]


def level_name(z):
    return f"minus_{-z}" if z < 0 else f"{z}"


# ----------------------------------------------------------------------
# Cases
# ----------------------------------------------------------------------

# Case 1: the water of a new cell.
m = Match(3, 2)
show(1, "water_entries_2_1", len(m.water[(2, 1)]))
show(1, f"entry_2_1_at_{level_name(LOWEST)}", m.entry_at(2, 1, LOWEST))
show(1, f"entry_2_1_at_{level_name(HIGHEST)}", m.entry_at(2, 1, HIGHEST))
show(1, "full_cubes", m.full_cubes())

# Case 2: full cubes and ground cubes.
m = Match(3, 2)
m.set_entry(0, 0, 1)
m.set_entry(0, 0, 0)
m.set_entry(1, 1, 7)
show(2, "full_0_0_at_1", m.full_at(0, 0, 1))
show(2, "full_0_0_at_0", m.full_at(0, 0, 0))
show(2, "entry_0_0_at_0", m.entry_at(0, 0, 0))
show(2, "full_1_1_at_7", m.full_at(1, 1, 7))
show(2, "full_cubes", m.full_cubes())


# Case 3: the depth step.
def build_fails_for_step(text):
    """W-WATER.003, with F-FIX.021 for the decimal point."""
    if "." in text:
        return 1
    return 0 if int(text) == 1 else 1


show(3, "build_failures_with_step_1", build_fails_for_step("1"))
show(3, "build_failures_with_step_0", build_fails_for_step("0"))
show(3, "build_failures_with_step_2", build_fails_for_step("2"))
show(3, "build_failures_with_step_with_point", build_fails_for_step("1.0"))

# Case 4: a cube of water falls.
m = Match(1, 1)
m.set_entry(0, 0, 4)
m.run_to(3)
show(4, "full_0_0_at_4_after_tick_3", m.full_at(0, 0, 4))
m.run_to(4)
show(4, "full_0_0_at_4_after_tick_4", m.full_at(0, 0, 4))
show(4, "full_0_0_at_3_after_tick_4", m.full_at(0, 0, 3))
m.run_to(8)
show(4, "full_0_0_at_2_after_tick_8", m.full_at(0, 0, 2))
m.run_to(12)
show(4, "full_0_0_at_1_after_tick_12", m.full_at(0, 0, 1))
m.run_to(16)
show(4, "full_0_0_at_1_after_tick_16", m.full_at(0, 0, 1))
show(4, "full_cubes_after_tick_16", m.full_cubes())

# Case 5: the edges of the map and of the levels.
m = Match(3, 1)
m.set_column(0, 0, open_all())
m.set_column(2, 0, open_all())
m.set_entry(0, 0, LOWEST)
m.set_entry(0, 0, HIGHEST)
m.set_entry(2, 0, LOWEST + 1)
m.run_to(8)
show(5, f"full_0_0_at_{level_name(LOWEST)}", m.full_at(0, 0, LOWEST))
show(5, f"full_0_0_at_{level_name(HIGHEST)}", m.full_at(0, 0, HIGHEST))
show(5, f"full_0_0_at_{level_name(HIGHEST - 2)}", m.full_at(0, 0, HIGHEST - 2))
show(5, f"full_2_0_at_{level_name(LOWEST)}", m.full_at(2, 0, LOWEST))
show(5, f"full_2_0_at_{level_name(LOWEST + 1)}", m.full_at(2, 0, LOWEST + 1))
show(5, "full_cubes", m.full_cubes())

# Case 6: flat ground and a pit at a corner.
m = Match(2, 2)
m.set_column(1, 1, soil_to(-5))
m.set_entry(0, 0, 1)
m.run_to(8)
show(6, "full_0_0_at_1", m.full_at(0, 0, 1))
show(6, "full_cubes_1_1", m.full_cubes_of(1, 1))
show(6, "full_cubes", m.full_cubes())

# Case 7: water runs over an edge.
m = Match(2, 1)
m.set_column(1, 0, soil_to(-3))
m.set_entry(0, 0, 1)
m.run_to(4)
show(7, "full_0_0_at_1_after_tick_4", m.full_at(0, 0, 1))
show(7, "full_1_0_at_1_after_tick_4", m.full_at(1, 0, 1))
m.run_to(16)
show(7, "full_1_0_at_minus_2_after_tick_16", m.full_at(1, 0, -2))
show(7, "full_cubes_after_tick_16", m.full_cubes())

# Case 8: two shafts joined at the bottom.
m = Match(3, 1)
m.set_column(0, 0, soil_to(-4))
m.set_column(1, 0, soil_except({-3}))
m.set_column(2, 0, soil_to(-4))
for z in range(-3, 2):
    m.set_entry(0, 0, z)
m.set_entry(1, 0, -3)
m.run_to(4)
show(8, "full_0_0_at_1_after_tick_4", m.full_at(0, 0, 1))
show(8, "full_2_0_at_minus_3_after_tick_4", m.full_at(2, 0, -3))
m.run_to(16)
show(8, "full_cubes_0_0_after_tick_16", m.full_cubes_of(0, 0))
show(8, "full_cubes_2_0_after_tick_16", m.full_cubes_of(2, 0))
show(8, "full_1_0_at_minus_3_after_tick_16", m.full_at(1, 0, -3))
show(8, "full_0_0_at_minus_1_after_tick_16", m.full_at(0, 0, -1))
show(8, "full_2_0_at_minus_2_after_tick_16", m.full_at(2, 0, -2))
show(8, "full_cubes_after_tick_16", m.full_cubes())

# Case 9: a channel drains toward its outlet.
m = Match(4, 1)
m.set_column(0, 0, soil_to(-4))
for x in (1, 2, 3):
    m.set_column(x, 0, soil_to(-1))
    m.set_entry(x, 0, 0)
m.run_to(4)
show(9, "full_0_0_at_0_after_tick_4", m.full_at(0, 0, 0))
show(9, "full_1_0_at_0_after_tick_4", m.full_at(1, 0, 0))
show(9, "full_3_0_at_0_after_tick_4", m.full_at(3, 0, 0))
m.run_to(24)
show(9, "full_cubes_0_0_after_tick_24", m.full_cubes_of(0, 0))
show(9, "full_0_0_at_minus_3_after_tick_24", m.full_at(0, 0, -3))
show(9, "full_0_0_at_0_after_tick_24", m.full_at(0, 0, 0))
show(9, "full_cubes_after_tick_24", m.full_cubes())

# Case 10: a tunnel under a ceiling drains into a shaft.
m = Match(4, 1)
m.set_column(0, 0, soil_to(-7))
for x in (1, 2, 3):
    m.set_column(x, 0, soil_except({-3}))
    m.set_entry(x, 0, -3)
m.run_to(4)
show(10, "full_3_0_at_minus_3_after_tick_4", m.full_at(3, 0, -3))
show(10, "full_0_0_at_minus_3_after_tick_4", m.full_at(0, 0, -3))
m.run_to(20)
show(10, "full_cubes_0_0_after_tick_20", m.full_cubes_of(0, 0))
show(10, "full_0_0_at_minus_6_after_tick_20", m.full_at(0, 0, -6))
show(10, "full_0_0_at_minus_4_after_tick_20", m.full_at(0, 0, -4))
show(10, "full_0_0_at_minus_3_after_tick_20", m.full_at(0, 0, -3))
show(10, "full_1_0_at_minus_3_after_tick_20", m.full_at(1, 0, -3))
show(10, "full_cubes_after_tick_20", m.full_cubes())

# Case 11: two bodies in one update.
m = Match(3, 1)
m.set_column(0, 0, soil_to(-1))
m.set_column(1, 0, soil_to(-4))
m.set_column(2, 0, soil_to(-1))
for x in (0, 2):
    m.set_entry(x, 0, 0)
    m.set_entry(x, 0, 1)
m.run_to(4)
show(11, "full_0_0_at_1_after_tick_4", m.full_at(0, 0, 1))
show(11, "full_1_0_at_0_after_tick_4", m.full_at(1, 0, 0))
show(11, "full_1_0_at_1_after_tick_4", m.full_at(1, 0, 1))
show(11, "full_2_0_at_1_after_tick_4", m.full_at(2, 0, 1))
show(11, "full_cubes_after_tick_4", m.full_cubes())
m.run_to(20)
show(11, "full_cubes_1_0_after_tick_20", m.full_cubes_of(1, 0))
show(11, "full_1_0_at_minus_3_after_tick_20", m.full_at(1, 0, -3))
show(11, "full_0_0_at_0_after_tick_20", m.full_at(0, 0, 0))
show(11, "full_2_0_at_0_after_tick_20", m.full_at(2, 0, 0))
show(11, "full_cubes_after_tick_20", m.full_cubes())

# Case 12: the first cube of a spring.
m = Match(1, 1)
m.add_source(0, 0, 1, 1)
m.run_to(20)
show(12, "full_0_0_at_1_after_tick_20", m.full_at(0, 0, 1))
show(12, "counted_raw_0_0_at_1_after_tick_20", m.counted_raw(0, 0, 1))
m.run_to(24)
show(12, "full_0_0_at_1_after_tick_24", m.full_at(0, 0, 1))
show(12, "counted_raw_0_0_at_1_after_tick_24", m.counted_raw(0, 0, 1))
m.run_to(60)
show(12, "counted_raw_0_0_at_1_after_tick_60", m.counted_raw(0, 0, 1))
show(12, "full_cubes_after_tick_60", m.full_cubes())

# Case 13: a spring fills a bowl up to its own level.
m = Match(3, 1)
m.set_column(0, 0, soil_to(-1))
m.set_column(1, 0, soil_to(-3))
m.set_column(2, 0, soil_to(1))
m.add_source(0, 0, 0, 10)
m.run_to(4)
show(13, "full_0_0_at_0_after_tick_4", m.full_at(0, 0, 0))
show(13, "full_1_0_at_0_after_tick_4", m.full_at(1, 0, 0))
show(13, "counted_raw_0_0_at_0_after_tick_4", m.counted_raw(0, 0, 0))
m.run_to(16)
show(13, "full_1_0_at_minus_2_after_tick_16", m.full_at(1, 0, -2))
show(13, "full_1_0_at_0_after_tick_16", m.full_at(1, 0, 0))
show(13, "full_0_0_at_1_after_tick_16", m.full_at(0, 0, 1))
show(13, "full_1_0_at_1_after_tick_16", m.full_at(1, 0, 1))
show(13, "full_cubes_after_tick_16", m.full_cubes())
show(13, "counted_raw_0_0_at_0_after_tick_16", m.counted_raw(0, 0, 0))

# Case 14: inflows at and around 0.
m = Match(1, 1)
m.add_source(0, 0, 1, -1)
m.add_source(0, 0, 3, 0)
m.add_source(0, 0, 5, 1)
m.run_to(8)
show(14, "counted_raw_0_0_at_1", m.counted_raw(0, 0, 1))
show(14, "counted_raw_0_0_at_3", m.counted_raw(0, 0, 3))
show(14, "counted_raw_0_0_at_5", m.counted_raw(0, 0, 5))
show(14, "full_cubes", m.full_cubes())

# Case 15: soil fills full cubes.
m = Match(7, 1)
m.set_column(0, 0, soil_to(0))
m.set_column(1, 0, soil_to(-3))
m.set_column(2, 0, soil_to(-3))
m.set_column(3, 0, soil_to(0))
m.set_column(4, 0, soil_to(-3))
m.set_column(5, 0, soil_to(-2))
m.set_column(6, 0, soil_to(-3))
for cube in ((1, 0, -2), (1, 0, -1), (4, 0, -2), (6, 0, -2), (6, 0, -1)):
    m.set_entry(*cube)
m.terrain_steps[1] = [(1, 0, -1), (4, 0, -2), (6, 0, -1)]
m.run_to(1)
show(15, "entry_1_0_at_minus_1", m.entry_at(1, 0, -1))
show(15, "full_1_0_at_minus_2", m.full_at(1, 0, -2))
show(15, "full_2_0_at_minus_2", m.full_at(2, 0, -2))
show(15, "full_2_0_at_minus_1", m.full_at(2, 0, -1))
show(15, "entry_4_0_at_minus_2", m.entry_at(4, 0, -2))
show(15, "full_cubes_4_0", m.full_cubes_of(4, 0))
show(15, "entry_6_0_at_minus_1", m.entry_at(6, 0, -1))
show(15, "full_5_0_at_minus_1", m.full_at(5, 0, -1))
show(15, "full_6_0_at_minus_2", m.full_at(6, 0, -2))
show(15, "full_cubes", m.full_cubes())

# Case 16: a source under soil.
m = Match(1, 1)
m.add_source(0, 0, 0, 10)
m.run_to(8)
show(16, "full_cubes", m.full_cubes())
show(16, "counted_raw_0_0_at_0", m.counted_raw(0, 0, 0))

# Case 17: two displaced cubes in one tick.
m = Match(4, 1)
m.set_column(0, 0, soil_to(-2))
m.set_column(1, 0, soil_to(-3))
m.set_column(2, 0, soil_to(-3))
m.set_column(3, 0, soil_to(-3))
for cube in ((1, 0, -2), (1, 0, -1), (3, 0, -2)):
    m.set_entry(*cube)
m.terrain_steps[1] = [(1, 0, -1), (3, 0, -2)]
m.run_to(1)
show(17, "entry_1_0_at_minus_1", m.entry_at(1, 0, -1))
show(17, "entry_3_0_at_minus_2", m.entry_at(3, 0, -2))
show(17, "full_1_0_at_minus_2", m.full_at(1, 0, -2))
show(17, "full_2_0_at_minus_2", m.full_at(2, 0, -2))
show(17, "full_0_0_at_minus_1", m.full_at(0, 0, -1))
show(17, "full_2_0_at_minus_1", m.full_at(2, 0, -1))
show(17, "full_3_0_at_minus_1", m.full_at(3, 0, -1))
show(17, "full_cubes", m.full_cubes())

# Case 18: two receiver cubes at one receiving level.
m = Match(3, 3)
m.set_column(1, 0, soil_to(-1))
m.set_column(0, 1, soil_to(-1))
m.set_entry(1, 1, 1)
m.run_to(4)
show(18, "full_1_1_at_1", m.full_at(1, 1, 1))
show(18, "full_1_0_at_1", m.full_at(1, 0, 1))
show(18, "full_0_1_at_1", m.full_at(0, 1, 1))
show(18, "full_cubes", m.full_cubes())

# Case 19: two donor cubes at one distance.
m = Match(3, 1)
m.set_column(1, 0, soil_to(-2))
for x in (0, 1, 2):
    m.set_entry(x, 0, 1)
m.run_to(4)
show(19, "full_0_0_at_1", m.full_at(0, 0, 1))
show(19, "full_1_0_at_1", m.full_at(1, 0, 1))
show(19, "full_2_0_at_1", m.full_at(2, 0, 1))
show(19, "full_1_0_at_0", m.full_at(1, 0, 0))
show(19, "full_cubes", m.full_cubes())

# Case 20: two inflow sources in one body.
m = Match(3, 1)
m.set_column(2, 0, soil_to(-1))
for x in (0, 1):
    m.set_entry(x, 0, 1)
    m.add_source(x, 0, 1, 0, ONE)
m.run_to(4)
show(20, "counted_raw_0_0_at_1", m.counted_raw(0, 0, 1))
show(20, "counted_raw_1_0_at_1", m.counted_raw(1, 0, 1))
show(20, "full_2_0_at_1", m.full_at(2, 0, 1))
show(20, "full_0_0_at_2", m.full_at(0, 0, 2))
show(20, "full_cubes", m.full_cubes())

# Case 21: an inflow of exactly one cube per update.
m = Match(1, 1)
m.add_source(0, 0, 1, 5)
m.run_to(4)
show(21, "full_0_0_at_1_after_tick_4", m.full_at(0, 0, 1))
show(21, "counted_raw_0_0_at_1_after_tick_4", m.counted_raw(0, 0, 1))
m.run_to(8)
show(21, "counted_raw_0_0_at_1_after_tick_8", m.counted_raw(0, 0, 1))
m.run_to(12)
show(21, "counted_raw_0_0_at_1_after_tick_12", m.counted_raw(0, 0, 1))
m.run_to(16)
show(21, "counted_raw_0_0_at_1_after_tick_16", m.counted_raw(0, 0, 1))
show(21, "full_cubes_after_tick_16", m.full_cubes())

# Case 22: inflow sources outside the map and outside the levels.
m = Match(1, 1)
m.add_source(1, 0, 0, 10)
m.add_source(0, 0, HIGHEST + 1, 10)
m.run_to(8)
show(22, "counted_raw_1_0_at_0", m.counted_raw(1, 0, 0))
show(22, f"counted_raw_0_0_at_{level_name(HIGHEST + 1)}", m.counted_raw(0, 0, HIGHEST + 1))
show(22, "full_cubes", m.full_cubes())

# Case 23: receiving levels stay as they were when the body was formed.
m = Match(2, 1)
m.set_column(0, 0, soil_to(-3))
m.set_column(1, 0, soil_to(-4))
for z in (-2, -1, 0):
    m.set_entry(0, 0, z)
m.run_to(4)
show(23, "full_0_0_at_0", m.full_at(0, 0, 0))
show(23, "full_0_0_at_minus_1", m.full_at(0, 0, -1))
show(23, "full_0_0_at_minus_2", m.full_at(0, 0, -2))
show(23, "full_1_0_at_minus_2", m.full_at(1, 0, -2))
show(23, "full_1_0_at_minus_1", m.full_at(1, 0, -1))
show(23, "full_cubes", m.full_cubes())

# Case 24: a donor cube and a donor place at one donor level.
m = Match(2, 1)
m.set_column(0, 0, soil_to(-3))
m.set_column(1, 0, soil_to(-4))
for z in (-2, -1):
    m.set_entry(0, 0, z)
m.add_source(0, 0, -2, 0, ONE)
m.run_to(4)
show(24, "counted_raw_0_0_at_minus_2", m.counted_raw(0, 0, -2))
show(24, "full_0_0_at_minus_1", m.full_at(0, 0, -1))
show(24, "full_1_0_at_minus_2", m.full_at(1, 0, -2))
show(24, "full_1_0_at_minus_1", m.full_at(1, 0, -1))
show(24, "full_cubes", m.full_cubes())
