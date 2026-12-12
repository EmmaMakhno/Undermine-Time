"""Expected numbers of the tests of W2-water.md (hexagonal cells, offset coordinates)."""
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


def order_key(prism):
    """W-WATER.015: prism order, by row number, then column number, then level."""
    x, y, z = prism
    return (y, x, z)


def neighbouring_cells(x, y):
    """W-TERRAIN.021: the neighbouring positions of the cell (x, y) in offset
    coordinates; every odd row is shifted half a cell to the right. A position
    outside the map is dropped by the caller (W-TERRAIN.019)."""
    if y % 2 == 0:
        return [(x + 1, y), (x - 1, y), (x - 1, y - 1), (x, y - 1), (x - 1, y + 1), (x, y + 1)]
    return [(x + 1, y), (x - 1, y), (x, y - 1), (x + 1, y - 1), (x, y + 1), (x + 1, y + 1)]


class Match:
    """A water match: cells, `water.full`, `water.changed`, `water.sources`.

    With every_body set, the match holds the every-body probe of section 9:
    directly before W-WATER.019 reads `water.changed` in a flow, the probe sets
    the value of every cell to true, so that every body of water is due."""

    def __init__(self, width, height, every_body=False):
        self.width = width
        self.height = height
        self.every_body = every_body
        self.cells = [(x, y) for y in range(height) for x in range(width)]
        # W-TERRAIN.006: soil to 0. W-WATER.002: every entry false, the flag true.
        self.material = {c: soil_to(0) for c in self.cells}
        self.water = {c: [False for _ in LEVELS] for c in self.cells}
        self.changed = {c: True for c in self.cells}
        # Key (row number, column number, level) -> [inflow raw, counted inflow raw].
        self.sources = {}
        self.terrain_steps = {}
        self.tick = 0
        # The body count probe: tick number -> count of bodies taken in its flow.
        self.bodies_taken = {}
        # Bodies formed in each flow (not a test value; a check of W-WATER.016).
        self.bodies_formed = {}

    # The water probe and the column probe (match setup: no flag is set, the
    # flags are true from W-WATER.002).
    def set_column(self, x, y, column):
        self.material[(x, y)] = list(column)

    def set_entry(self, x, y, z, value=True):
        self.water[(x, y)][z - LOWEST] = value

    def add_source(self, x, y, z, inflow_prisms_per_s, counted=0):
        self.sources[(y, x, z)] = [Fraction(inflow_prisms_per_s) * ONE, counted]

    # Prisms.
    def exists(self, prism):
        x, y, z = prism
        return 0 <= x < self.width and 0 <= y < self.height and LOWEST <= z <= HIGHEST

    def is_open(self, prism):
        x, y, z = prism
        return self.exists(prism) and self.material[(x, y)][z - LOWEST] == OPEN

    def entry(self, prism):
        x, y, z = prism
        return self.water[(x, y)][z - LOWEST]

    def set_water(self, prism, value):
        """A change of an entry of `water.full`; W-WATER.017 sets the flag of the cell."""
        x, y, z = prism
        if self.water[(x, y)][z - LOWEST] != value:
            self.water[(x, y)][z - LOWEST] = value
            self.changed[(x, y)] = True
            return True
        return False

    def set_material(self, prism, material):
        """A change of a material (W-TERRAIN.012 to W-TERRAIN.014); W-WATER.017."""
        x, y, z = prism
        if not self.exists(prism):
            return
        if self.material[(x, y)][z - LOWEST] != material:
            self.material[(x, y)][z - LOWEST] = material
            self.changed[(x, y)] = True

    def full(self, prism):
        """W-WATER.001"""
        return self.is_open(prism) and self.entry(prism)

    def dry_open(self, prism):
        """W-WATER.001: an open prism whose entry is false."""
        return self.is_open(prism) and not self.entry(prism)

    def cell_exists(self, cell):
        x, y = cell
        return 0 <= x < self.width and 0 <= y < self.height

    def neighbours(self, prism):
        """W-WATER.004: the face neighbours that exist."""
        x, y, z = prism
        result = [(x, y, z + 1), (x, y, z - 1)]
        result += [(nx, ny, z) for nx, ny in neighbouring_cells(x, y)]
        return [p for p in result if self.exists(p)]

    def prisms_in_order(self):
        """Prism order (W-WATER.015)."""
        for y in range(self.height):
            for x in range(self.width):
                for z in LEVELS:
                    yield (x, y, z)

    def place_displaced_water(self):
        """W-WATER.005, in step_water of every tick."""
        displaced = [c for c in self.prisms_in_order() if self.entry(c) and not self.is_open(c)]
        for prism in displaced:
            if not (self.entry(prism) and not self.is_open(prism)):
                continue
            # (a)
            self.set_water(prism, False)
            # (b) the joined prisms.
            joined = set()
            queue = deque(n for n in self.neighbours(prism) if self.full(n))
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
            for owner in [prism] + list(joined):
                for n in self.neighbours(owner):
                    if self.dry_open(n) and n[2] <= prism[2]:
                        candidates.add(n)
            # (d) the lowest level, then prism order; without a candidate the
            # water leaves the map.
            if candidates:
                best = min(candidates, key=lambda c: (c[2], order_key(c)))
                self.set_water(best, True)

    def count_inflow(self):
        """W-WATER.007 with W-WATER.018: the key (row, column, level), ascending."""
        for key in sorted(self.sources):
            inflow, counted = self.sources[key]
            per_update = amount_per_update(max(inflow, 0))
            new = limit(min(counted, ONE) + per_update)
            self.sources[key][1] = new
            y, x, z = key
            # W-WATER.018
            if counted < ONE <= new and self.exists((x, y, z)):
                self.changed[(x, y)] = True

    def fill_source_prisms(self):
        """W-WATER.008"""
        for key in sorted(self.sources):
            y, x, z = key
            prism = (x, y, z)
            if self.sources[key][1] >= ONE and self.dry_open(prism):
                self.set_water(prism, True)
                self.sources[key][1] -= ONE

    def form_body(self, start, full_at_start):
        """W-WATER.010: the body of water of the prism start in a flow, formed
        from the full prisms at the start of the flow (full_at_start), so that a
        prism that a move of the same flow filled is left out."""
        body = {start}
        queue = deque([start])
        while queue:
            current = queue.popleft()
            for n in self.neighbours(current):
                if n in full_at_start and n not in body:
                    body.add(n)
                    queue.append(n)
        # The first prism of the body (W-WATER.009): first in prism order.
        return min(body, key=order_key), body

    def flow(self):
        """W-WATER.009, with W-WATER.010, W-WATER.016 and W-WATER.019. The flow
        forms only due bodies: it forms a body only from a full prism at the start
        of the flow that lies in a changed cell or in a neighbouring cell of one."""
        if self.every_body:
            for c in self.cells:
                self.changed[c] = True
        # W-WATER.019: the changed cells of the flow at its start; then every flag false.
        changed_at_start = {c for c in self.cells if self.changed[c]}
        for c in self.cells:
            self.changed[c] = False
        full_at_start = {p for p in self.prisms_in_order() if self.full(p)}
        # W-WATER.016: the changed cells of the moment, which moves of the flow add to.
        hot = set(changed_at_start)
        body_of = {}
        last_first = None
        taken = 0
        self.bodies_formed[self.tick] = 0
        while True:
            # W-WATER.016: the due bodies, found from the full prisms at the start
            # of the flow in the changed cells and their neighbouring cells.
            area = set(hot)
            for (x, y) in hot:
                area |= {n for n in neighbouring_cells(x, y) if self.cell_exists(n)}
            candidates = {}
            for (x, y) in area:
                for z in LEVELS:
                    prism = (x, y, z)
                    if prism not in full_at_start:
                        continue
                    if prism not in body_of:
                        first, members = self.form_body(prism, full_at_start)
                        self.bodies_formed[self.tick] += 1
                        for member in members:
                            body_of[member] = (first, members)
                    first, members = body_of[prism]
                    candidates[first] = members
            # W-WATER.009: the next body is the due body whose first prism comes
            # first in prism order after the first prism of the body taken last.
            later = [f for f in candidates if last_first is None or order_key(f) > order_key(last_first)]
            if not later:
                break
            first = min(later, key=order_key)
            body = candidates[first]
            last_first = first
            taken += 1
            # W-WATER.011: the receiver prisms and their receiving levels.
            receivers = set()
            for prism in body:
                for n in self.neighbours(prism):
                    if self.dry_open(n):
                        receivers.add(n)
            if not receivers:
                continue

            def receiving_level(prism):
                below = (prism[0], prism[1], prism[2] - 1)
                return prism[2] - 1 if self.dry_open(below) else prism[2]

            levels = {r: receiving_level(r) for r in receivers}
            ordered_receivers = sorted(receivers, key=lambda r: (levels[r], r[2], order_key(r)))
            # W-WATER.012: the distances from the first receiver prism.
            first_receiver = ordered_receivers[0]
            distance = {}
            queue = deque()
            for n in self.neighbours(first_receiver):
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
                prisms = [c for c in body if c[2] == level]
                prisms.sort(key=lambda c: (-distance[c], order_key(c)))
                donors.extend(("prism", c) for c in prisms)
                for key in sorted(places):
                    if key[2] + 1 == level:
                        donors.extend(("place", key) for _ in range(places[key]))
            # W-WATER.014: the pairs and the moves.
            for i in range(min(len(donors), len(ordered_receivers))):
                kind, donor = donors[i]
                receiver = ordered_receivers[i]
                if kind == "prism":
                    fits = levels[receiver] < donor[2]
                else:
                    fits = receiver[2] <= donor[2]
                if not fits:
                    break
                self.set_water(receiver, True)
                hot.add((receiver[0], receiver[1]))
                if kind == "prism":
                    self.set_water(donor, False)
                    hot.add((donor[0], donor[1]))
                else:
                    self.sources[donor][1] -= ONE
        self.bodies_taken[self.tick] = taken

    # One tick (F-TICK.009): step_terrain, then step_water.
    def run_tick(self):
        self.tick += 1
        for step in self.terrain_steps.get(self.tick, []):
            kind, prism = step[0], step[1]
            if kind == "move":
                # W-TERRAIN.014: a move of a ground prism to an open prism; the
                # materials of both prisms change, W-WATER.017 sets both flags.
                target = step[2]
                if self.exists(prism) and not self.is_open(prism) and self.is_open(target):
                    x, y, z = prism
                    material = self.material[(x, y)][z - LOWEST]
                    self.set_material(target, material)
                    self.set_material(prism, OPEN)
            elif kind == "add" and self.is_open(prism):
                # W-TERRAIN.013: an addition of soil to an open prism.
                self.set_material(prism, SOIL)
            elif kind == "remove" and self.exists(prism) and not self.is_open(prism):
                # W-TERRAIN.012: a removal of a ground prism.
                self.set_material(prism, OPEN)
        self.place_displaced_water()
        if is_update_tick(self.tick):
            self.count_inflow()
            self.fill_source_prisms()
            self.flow()

    def run_to(self, tick):
        while self.tick < tick:
            self.run_tick()

    # What a test counts.
    def full_at(self, x, y, z):
        return 1 if self.full((x, y, z)) else 0

    def entry_at(self, x, y, z):
        return 1 if self.entry((x, y, z)) else 0

    def changed_at(self, x, y):
        return 1 if self.changed[(x, y)] else 0

    def full_prisms_of(self, x, y):
        return sum(1 for z in LEVELS if self.full((x, y, z)))

    def full_prisms(self):
        return sum(self.full_prisms_of(x, y) for (x, y) in self.cells)

    def counted_raw(self, x, y, z):
        return self.sources[(y, x, z)][1]


def prisms_that_differ(a, b):
    """Section 9: the count of prisms whose entry of `water.full` differs between two matches."""
    return sum(1 for c in a.cells for i in range(len(LEVELS)) if a.water[c][i] != b.water[c][i])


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
show(1, "full_prisms", m.full_prisms())
show(1, "changed_2_1", m.changed_at(2, 1))

# Case 2: full prisms and ground prisms.
m = Match(3, 2)
m.set_entry(0, 0, 1)
m.set_entry(0, 0, 0)
m.set_entry(1, 1, 7)
show(2, "full_0_0_at_1", m.full_at(0, 0, 1))
show(2, "full_0_0_at_0", m.full_at(0, 0, 0))
show(2, "entry_0_0_at_0", m.entry_at(0, 0, 0))
show(2, "full_1_1_at_7", m.full_at(1, 1, 7))
show(2, "full_prisms", m.full_prisms())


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

# Case 4: a prism of water falls.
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
show(4, "full_prisms_after_tick_16", m.full_prisms())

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
show(5, "full_prisms", m.full_prisms())

# Case 6: flat ground and a pit at a corner.
m = Match(2, 2)
m.set_column(1, 1, soil_to(-5))
m.set_entry(0, 0, 1)
m.run_to(8)
show(6, "full_0_0_at_1", m.full_at(0, 0, 1))
show(6, "full_prisms_1_1", m.full_prisms_of(1, 1))
show(6, "full_prisms", m.full_prisms())

# Case 7: water runs over an edge.
m = Match(2, 1)
m.set_column(1, 0, soil_to(-3))
m.set_entry(0, 0, 1)
m.run_to(4)
show(7, "full_0_0_at_1_after_tick_4", m.full_at(0, 0, 1))
show(7, "full_1_0_at_1_after_tick_4", m.full_at(1, 0, 1))
m.run_to(16)
show(7, "full_1_0_at_minus_2_after_tick_16", m.full_at(1, 0, -2))
show(7, "full_prisms_after_tick_16", m.full_prisms())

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
show(8, "full_prisms_0_0_after_tick_16", m.full_prisms_of(0, 0))
show(8, "full_prisms_2_0_after_tick_16", m.full_prisms_of(2, 0))
show(8, "full_1_0_at_minus_3_after_tick_16", m.full_at(1, 0, -3))
show(8, "full_0_0_at_minus_1_after_tick_16", m.full_at(0, 0, -1))
show(8, "full_2_0_at_minus_2_after_tick_16", m.full_at(2, 0, -2))
show(8, "full_prisms_after_tick_16", m.full_prisms())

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
show(9, "full_prisms_0_0_after_tick_24", m.full_prisms_of(0, 0))
show(9, "full_0_0_at_minus_3_after_tick_24", m.full_at(0, 0, -3))
show(9, "full_0_0_at_0_after_tick_24", m.full_at(0, 0, 0))
show(9, "full_prisms_after_tick_24", m.full_prisms())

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
show(10, "full_prisms_0_0_after_tick_20", m.full_prisms_of(0, 0))
show(10, "full_0_0_at_minus_6_after_tick_20", m.full_at(0, 0, -6))
show(10, "full_0_0_at_minus_4_after_tick_20", m.full_at(0, 0, -4))
show(10, "full_0_0_at_minus_3_after_tick_20", m.full_at(0, 0, -3))
show(10, "full_1_0_at_minus_3_after_tick_20", m.full_at(1, 0, -3))
show(10, "full_prisms_after_tick_20", m.full_prisms())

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
show(11, "full_prisms_after_tick_4", m.full_prisms())
m.run_to(20)
show(11, "full_prisms_1_0_after_tick_20", m.full_prisms_of(1, 0))
show(11, "full_1_0_at_minus_3_after_tick_20", m.full_at(1, 0, -3))
show(11, "full_0_0_at_0_after_tick_20", m.full_at(0, 0, 0))
show(11, "full_2_0_at_0_after_tick_20", m.full_at(2, 0, 0))
show(11, "full_prisms_after_tick_20", m.full_prisms())

# Case 12: the first prism of a spring.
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
show(12, "full_prisms_after_tick_60", m.full_prisms())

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
show(13, "full_prisms_after_tick_16", m.full_prisms())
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
show(14, "full_prisms", m.full_prisms())

# Case 15: soil fills full prisms.
m = Match(7, 1)
m.set_column(0, 0, soil_to(0))
m.set_column(1, 0, soil_to(-3))
m.set_column(2, 0, soil_to(-3))
m.set_column(3, 0, soil_to(0))
m.set_column(4, 0, soil_to(-3))
m.set_column(5, 0, soil_to(-2))
m.set_column(6, 0, soil_to(-3))
for prism in ((1, 0, -2), (1, 0, -1), (4, 0, -2), (6, 0, -2), (6, 0, -1)):
    m.set_entry(*prism)
m.terrain_steps[1] = [("add", (1, 0, -1)), ("add", (4, 0, -2)), ("add", (6, 0, -1))]
m.run_to(1)
show(15, "entry_1_0_at_minus_1", m.entry_at(1, 0, -1))
show(15, "full_1_0_at_minus_2", m.full_at(1, 0, -2))
show(15, "full_2_0_at_minus_2", m.full_at(2, 0, -2))
show(15, "full_2_0_at_minus_1", m.full_at(2, 0, -1))
show(15, "entry_4_0_at_minus_2", m.entry_at(4, 0, -2))
show(15, "full_prisms_4_0", m.full_prisms_of(4, 0))
show(15, "entry_6_0_at_minus_1", m.entry_at(6, 0, -1))
show(15, "full_5_0_at_minus_1", m.full_at(5, 0, -1))
show(15, "full_6_0_at_minus_2", m.full_at(6, 0, -2))
show(15, "full_prisms", m.full_prisms())

# Case 16: a source under soil.
m = Match(1, 1)
m.add_source(0, 0, 0, 10)
m.run_to(8)
show(16, "full_prisms", m.full_prisms())
show(16, "counted_raw_0_0_at_0", m.counted_raw(0, 0, 0))

# Case 17: two displaced prisms in one tick.
m = Match(4, 1)
m.set_column(0, 0, soil_to(-2))
m.set_column(1, 0, soil_to(-3))
m.set_column(2, 0, soil_to(-3))
m.set_column(3, 0, soil_to(-3))
for prism in ((1, 0, -2), (1, 0, -1), (3, 0, -2)):
    m.set_entry(*prism)
m.terrain_steps[1] = [("add", (1, 0, -1)), ("add", (3, 0, -2))]
m.run_to(1)
show(17, "entry_1_0_at_minus_1", m.entry_at(1, 0, -1))
show(17, "entry_3_0_at_minus_2", m.entry_at(3, 0, -2))
show(17, "full_1_0_at_minus_2", m.full_at(1, 0, -2))
show(17, "full_2_0_at_minus_2", m.full_at(2, 0, -2))
show(17, "full_0_0_at_minus_1", m.full_at(0, 0, -1))
show(17, "full_2_0_at_minus_1", m.full_at(2, 0, -1))
show(17, "full_3_0_at_minus_1", m.full_at(3, 0, -1))
show(17, "full_prisms", m.full_prisms())

# Case 18: two receiver prisms at one receiving level.
m = Match(3, 3)
m.set_column(1, 0, soil_to(-1))
m.set_column(0, 1, soil_to(-1))
m.set_entry(1, 1, 1)
m.run_to(4)
show(18, "full_1_1_at_1", m.full_at(1, 1, 1))
show(18, "full_1_0_at_1", m.full_at(1, 0, 1))
show(18, "full_0_1_at_1", m.full_at(0, 1, 1))
show(18, "full_prisms", m.full_prisms())

# Case 19: two donor prisms at one distance.
m = Match(3, 1)
m.set_column(1, 0, soil_to(-2))
for x in (0, 1, 2):
    m.set_entry(x, 0, 1)
m.run_to(4)
show(19, "full_0_0_at_1", m.full_at(0, 0, 1))
show(19, "full_1_0_at_1", m.full_at(1, 0, 1))
show(19, "full_2_0_at_1", m.full_at(2, 0, 1))
show(19, "full_1_0_at_0", m.full_at(1, 0, 0))
show(19, "full_prisms", m.full_prisms())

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
show(20, "full_prisms", m.full_prisms())

# Case 21: an inflow of exactly one prism per update.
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
show(21, "full_prisms_after_tick_16", m.full_prisms())

# Case 22: inflow sources outside the map and outside the levels.
m = Match(1, 1)
m.add_source(1, 0, 0, 10)
m.add_source(0, 0, HIGHEST + 1, 10)
m.run_to(8)
show(22, "counted_raw_1_0_at_0", m.counted_raw(1, 0, 0))
show(22, f"counted_raw_0_0_at_{level_name(HIGHEST + 1)}", m.counted_raw(0, 0, HIGHEST + 1))
show(22, "full_prisms", m.full_prisms())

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
show(23, "full_prisms", m.full_prisms())

# Case 24: a donor prism and a donor place at one donor level.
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
show(24, "full_prisms", m.full_prisms())


# Case 25: the neighbouring cells of a cell in an odd row and of a cell in an even row.
def case_25_match():
    m = Match(7, 4)
    for (x, y) in ((1, 1), (5, 2)):
        m.set_column(x, y, soil_to(0))
        for z in range(1, 7):
            m.set_entry(x, y, z)
    # Pits in cells that are no neighbouring cells of the two cells above.
    for (x, y) in ((0, 0), (0, 2), (6, 1), (6, 3)):
        m.set_column(x, y, soil_to(-3))
    return m


m = case_25_match()
m.run_to(4)
for (x, y) in ((1, 0), (2, 0), (0, 1), (2, 1), (1, 2), (2, 2)):
    show(25, f"full_{x}_{y}_at_1", m.full_at(x, y, 1))
show(25, "full_prisms_1_1", m.full_prisms_of(1, 1))
show(25, "full_1_1_at_1", m.full_at(1, 1, 1))
for (x, y) in ((4, 1), (5, 1), (4, 2), (6, 2), (4, 3), (5, 3)):
    show(25, f"full_{x}_{y}_at_1", m.full_at(x, y, 1))
show(25, "full_prisms_5_2", m.full_prisms_of(5, 2))
for (x, y) in ((0, 0), (0, 2), (6, 1), (6, 3)):
    show(25, f"full_prisms_{x}_{y}", m.full_prisms_of(x, y))
show(25, "full_prisms", m.full_prisms())

# Case 26: the flags of changed cells.
m = Match(3, 1)
m.set_column(0, 0, soil_to(-1))
m.set_entry(0, 0, 0)
m.terrain_steps[5] = [("add", (1, 0, 0)), ("remove", (2, 0, 0))]
m.run_to(3)
show(26, "changed_0_0_after_tick_3", m.changed_at(0, 0))
m.run_to(4)
show(26, "changed_0_0_after_tick_4", m.changed_at(0, 0))
show(26, "changed_2_0_after_tick_4", m.changed_at(2, 0))
m.run_to(5)
show(26, "changed_1_0_after_tick_5", m.changed_at(1, 0))
show(26, "changed_2_0_after_tick_5", m.changed_at(2, 0))
show(26, "changed_0_0_after_tick_5", m.changed_at(0, 0))
m.run_to(8)
show(26, "changed_2_0_after_tick_8", m.changed_at(2, 0))
show(26, "full_0_0_at_0_after_tick_8", m.full_at(0, 0, 0))


# Case 27: a map on which most water stands still.
def case_27_match(every_body):
    m = Match(10, 6, every_body)
    # A lake of 16 cells, full to the brim at the level 0.
    for y in range(4):
        for x in range(4):
            m.set_column(x, y, soil_to(-3))
            for z in (-2, -1, 0):
                m.set_entry(x, y, z)
    # An empty basin of 9 cells, 2 levels deep.
    for y in (1, 2, 3):
        for x in (6, 7, 8):
            m.set_column(x, y, soil_to(-2))
    # A spring beside the basin.
    m.set_column(5, 2, soil_to(-1))
    m.add_source(5, 2, 0, 5)
    # Soil added to a prism of the lake in the tick 21.
    m.terrain_steps[21] = [("add", (1, 1, 0))]
    return m


fast = case_27_match(False)
slow = case_27_match(True)
for tick in (4, 20, 24, 28, 60):
    fast.run_to(tick)
    slow.run_to(tick)
    if tick in (20, 60):
        show(27, f"prisms_that_differ_after_tick_{tick}", prisms_that_differ(fast, slow))
show(27, "bodies_taken_in_tick_4", fast.bodies_taken[4])
show(27, "bodies_taken_in_tick_20", fast.bodies_taken[20])
show(27, "bodies_taken_with_every_body_in_tick_20", slow.bodies_taken[20])
show(27, "bodies_taken_in_tick_24", fast.bodies_taken[24])
show(27, "bodies_taken_in_tick_28", fast.bodies_taken[28])
show(27, "bodies_taken_with_every_body_in_tick_28", slow.bodies_taken[28])
show(27, "full_prisms_0_0_after_tick_60", fast.full_prisms_of(0, 0))
show(27, "entry_1_1_at_0_after_tick_60", fast.entry_at(1, 1, 0))
show(27, "full_prisms_1_1_after_tick_60", fast.full_prisms_of(1, 1))
show(27, "full_7_2_at_minus_1_after_tick_60", fast.full_at(7, 2, -1))
show(27, "full_prisms_after_tick_60", fast.full_prisms())
show(27, "full_prisms_with_every_body_after_tick_60", slow.full_prisms())


# Case 28: a move of the same flow makes a later body due.
def case_28_match(every_body):
    m = Match(4, 2, every_body)
    for x in range(4):
        m.set_column(x, 0, soil_to(-1))
        m.set_entry(x, 0, 0)
    m.set_entry(0, 1, 1)
    for x in (1, 2, 3):
        m.set_column(x, 1, soil_to(1))
    m.terrain_steps[5] = [("remove", (3, 0, -1))]
    return m


fast = case_28_match(False)
slow = case_28_match(True)
fast.run_to(4)
slow.run_to(4)
show(28, "full_prisms_after_tick_4", fast.full_prisms())
show(28, "full_0_1_at_1_after_tick_4", fast.full_at(0, 1, 1))
fast.run_to(8)
slow.run_to(8)
show(28, "full_3_0_at_minus_1_after_tick_8", fast.full_at(3, 0, -1))
show(28, "full_0_0_at_0_after_tick_8", fast.full_at(0, 0, 0))
show(28, "full_0_1_at_1_after_tick_8", fast.full_at(0, 1, 1))
show(28, "full_0_0_at_1_after_tick_8", fast.full_at(0, 0, 1))
show(28, "bodies_taken_in_tick_8", fast.bodies_taken[8])
show(28, "prisms_that_differ_after_tick_8", prisms_that_differ(fast, slow))
show(28, "full_prisms_after_tick_8", fast.full_prisms())


# Case 29: a counted inflow that reaches 1 makes its body due.
AMOUNT = amount_per_update(ONE)


def case_29_match(every_body):
    m = Match(8, 1, every_body)
    for x in (0, 1, 3, 4, 6, 7):
        m.set_column(x, 0, soil_to(-1))
    starts = {0: ONE - 2 * AMOUNT, 3: ONE - 2 * AMOUNT - 1, 6: ONE - 2 * AMOUNT + 1}
    for x, counted in starts.items():
        m.set_entry(x, 0, 0)
        m.add_source(x, 0, 0, 1, counted)
    return m


fast = case_29_match(False)
slow = case_29_match(True)
fast.run_to(4)
show(29, "counted_raw_0_0_at_0_after_tick_4", fast.counted_raw(0, 0, 0))
show(29, "full_1_0_at_0_after_tick_4", fast.full_at(1, 0, 0))
show(29, "changed_0_0_after_tick_4", fast.changed_at(0, 0))
fast.run_to(8)
slow.run_to(8)
show(29, "full_1_0_at_0_after_tick_8", fast.full_at(1, 0, 0))
show(29, "full_4_0_at_0_after_tick_8", fast.full_at(4, 0, 0))
show(29, "full_7_0_at_0_after_tick_8", fast.full_at(7, 0, 0))
show(29, "counted_raw_0_0_at_0_after_tick_8", fast.counted_raw(0, 0, 0))
show(29, "counted_raw_3_0_at_0_after_tick_8", fast.counted_raw(3, 0, 0))
show(29, "counted_raw_6_0_at_0_after_tick_8", fast.counted_raw(6, 0, 0))
show(29, "prisms_that_differ_after_tick_8", prisms_that_differ(fast, slow))
fast.run_to(12)
show(29, "full_4_0_at_0_after_tick_12", fast.full_at(4, 0, 0))
show(29, "full_prisms_after_tick_12", fast.full_prisms())


# Case 30: a body formed after a move of the same flow leaves out the prism that the move filled.
def case_30_match(every_body):
    m = Match(4, 1, every_body)
    for x in (0, 2):
        m.set_column(x, 0, soil_to(-1))
        m.set_entry(x, 0, 0)
        m.set_entry(x, 0, 1)
    # A pit from -3 to -1 under a lid of soil at 0 and +1.
    m.set_column(1, 0, [SOIL if level <= -4 or level in (0, 1) else OPEN for level in LEVELS])
    m.set_column(3, 0, soil_to(1))
    m.terrain_steps[5] = [("remove", (1, 0, 1)), ("remove", (1, 0, 0)),
                          ("remove", (3, 0, 1)), ("remove", (3, 0, 0))]
    return m


fast = case_30_match(False)
slow = case_30_match(True)
fast.run_to(4)
slow.run_to(4)
show(30, "bodies_taken_in_tick_4", fast.bodies_taken[4])
show(30, "full_prisms_after_tick_4", fast.full_prisms())
fast.run_to(8)
slow.run_to(8)
show(30, "full_1_0_at_0_after_tick_8", fast.full_at(1, 0, 0))
show(30, "full_0_0_at_1_after_tick_8", fast.full_at(0, 0, 1))
show(30, "full_1_0_at_minus_1_after_tick_8", fast.full_at(1, 0, -1))
show(30, "full_3_0_at_0_after_tick_8", fast.full_at(3, 0, 0))
show(30, "full_2_0_at_1_after_tick_8", fast.full_at(2, 0, 1))
show(30, "full_2_0_at_0_after_tick_8", fast.full_at(2, 0, 0))
show(30, "bodies_taken_in_tick_8", fast.bodies_taken[8])
show(30, "prisms_that_differ_after_tick_8", prisms_that_differ(fast, slow))
fast.run_to(20)
slow.run_to(20)
show(30, "prisms_that_differ_after_tick_20", prisms_that_differ(fast, slow))
show(30, "full_prisms_after_tick_20", fast.full_prisms())
show(30, "full_prisms_with_every_body_after_tick_20", slow.full_prisms())


# Case 31: a move of a ground prism sets the flags of both cells.
def case_31_match(every_body):
    m = Match(6, 1, every_body)
    m.set_column(0, 0, soil_to(-1))
    m.set_entry(0, 0, 0)
    # Open space at -1 under a prism of soil at 0.
    m.set_column(1, 0, [SOIL if level <= -2 or level == 0 else OPEN for level in LEVELS])
    m.terrain_steps[5] = [("move", (1, 0, 0), (5, 0, 1))]
    return m


fast = case_31_match(False)
slow = case_31_match(True)
fast.run_to(4)
slow.run_to(4)
show(31, "full_0_0_at_0_after_tick_4", fast.full_at(0, 0, 0))
fast.run_to(5)
show(31, "changed_1_0_after_tick_5", fast.changed_at(1, 0))
show(31, "changed_5_0_after_tick_5", fast.changed_at(5, 0))
show(31, "changed_0_0_after_tick_5", fast.changed_at(0, 0))
show(31, "changed_3_0_after_tick_5", fast.changed_at(3, 0))
fast.run_to(8)
slow.run_to(8)
show(31, "full_0_0_at_0_after_tick_8", fast.full_at(0, 0, 0))
show(31, "full_1_0_at_0_after_tick_8", fast.full_at(1, 0, 0))
show(31, "bodies_taken_in_tick_8", fast.bodies_taken[8])
show(31, "prisms_that_differ_after_tick_8", prisms_that_differ(fast, slow))
fast.run_to(12)
slow.run_to(12)
show(31, "full_1_0_at_minus_1_after_tick_12", fast.full_at(1, 0, -1))
show(31, "prisms_that_differ_after_tick_12", prisms_that_differ(fast, slow))
show(31, "full_prisms_after_tick_12", fast.full_prisms())
