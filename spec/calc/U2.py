"""Expected numbers of the tests of U2-movement.md.

The script holds a small model of the rules of U2-movement.md: places of open
ground, steps, amounts per tick, falls, the route search and the move command.
It computes every number of the file marked "computed U2.py" from params.toml.
"""
import sys
import tomllib
from fractions import Fraction

with open(sys.argv[1], "rb") as file:
    PARAMS = tomllib.load(file)


def entry(identifier):
    node = PARAMS
    for part in identifier.split("."):
        node = node[part]
    return node


def param(identifier):
    """The value of an entry of params.toml as an exact fraction."""
    return Fraction(entry(identifier)["value"])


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
    value = param(identifier)
    if value.denominator != 1:
        raise ValueError(f"{identifier} is not a whole number")
    return value.numerator


# F1: number formats and the exponential (copied from F1.py).
BITS = whole_param("sim.number.bit_count")
FRACTION_BITS = whole_param("sim.fixed.fraction_bit_count")
WORK_BITS = whole_param("sim.function.work_bit_count")
TERMS = whole_param("sim.function.term_count")
TICK_RATE = param("sim.tick.rate")
LARGEST = 2 ** (BITS - 1) - 1
SMALLEST = -LARGEST
ONE = 2**FRACTION_BITS
WORK_ONE = 2**WORK_BITS


def limited(value):
    return max(SMALLEST, min(LARGEST, value))


def round_down(value):
    value = Fraction(value)
    return value.numerator // value.denominator


def round_nearest(value):
    """F-FIX.004"""
    value = Fraction(value)
    if value >= 0:
        return round_down(value + Fraction(1, 2))
    return -round_down(-value + Fraction(1, 2))


def round_to_fixed(value):
    """F-FIX.019"""
    return limited(round_nearest(Fraction(value) * ONE))


def multiply(a, b):
    """F-FIX.005, two raw values."""
    return limited(round_nearest(Fraction(a * b, ONE)))


def divide(a, b):
    """F-FIX.006, two raw values."""
    if b == 0:
        return LARGEST if a > 0 else SMALLEST if a < 0 else 0
    return limited(round_nearest(Fraction(a * ONE, b)))


def fixed_of_whole(whole):
    """F-FIX.020"""
    return limited(whole * ONE)


def reference_ln2():
    total = 0
    power = 2**256 // 3
    j = 0
    while power > 0:
        total += power // (2 * j + 1)
        power //= 9
        j += 1
    return 2 * total


LN2 = Fraction(reference_ln2(), 2**256)
LN2_WORK = round_nearest(LN2 * WORK_ONE)


def exp(raw):
    """F-FIX.012"""
    scaled = raw * 2 ** (WORK_BITS - FRACTION_BITS)
    k = scaled // LN2_WORK
    r = scaled - k * LN2_WORK
    total = WORK_ONE
    term = WORK_ONE
    for i in range(1, TERMS + 1):
        term = (term * r) // WORK_ONE
        term = term // i
        total += term
    return limited(round_nearest(Fraction(total) * Fraction(2) ** k / 2 ** (WORK_BITS - FRACTION_BITS)))


def integer_root(value):
    low, high = 0, 1
    while high * high <= value:
        high *= 2
    while high - low > 1:
        middle = (low + high) // 2
        if middle * middle <= value:
            low = middle
        else:
            high = middle
    return low


def sqrt(raw):
    """F-FIX.014"""
    return 0 if raw <= 0 else integer_root(raw * ONE)


SQRT2 = sqrt(fixed_of_whole(1 + 1))
# The probe of section 9 of U2-movement.md: a speed factor that a rule of another
# file states for a half of a step in water, with the value of the entry
# unit.move.water_factor; the hill factor is 1 in such a half (U-MOVE.011).
WATER_FACTOR = param("unit.move.water_factor")


class Config:
    """The parameters that the rules of this file read; a case can change them."""

    def __init__(self, **changes):
        texts = {
            "speed": entry("unit.move.speed")["value"],
            "uphill": entry("unit.move.uphill_percent")["value"],
            "downhill": entry("unit.move.downhill_percent")["value"],
            "mud": entry("unit.move.mud_factor")["value"],
            "step_max": entry("unit.move.step_levels_max")["value"],
            "fall_percent": entry("unit.fall.damage_percent")["value"],
            "free_levels": entry("unit.fall.free_levels")["value"],
            "weight": entry("unit.route.estimate_weight_percent")["value"],
            "node_max": entry("unit.route.node_max")["value"],
            "join_count": entry("unit.route.join_step_count")["value"],
            "join_node_max": entry("unit.route.join_node_max")["value"],
        }
        texts.update(changes)
        self.texts = texts
        self.speed = Fraction(texts["speed"])
        self.uphill = Fraction(texts["uphill"]) / 100
        self.downhill = Fraction(texts["downhill"]) / 100
        self.mud = Fraction(texts["mud"])
        self.step_max = round_down(Fraction(texts["step_max"]))
        self.fall_percent = Fraction(texts["fall_percent"]) / 100
        self.free_levels = round_down(Fraction(texts["free_levels"]))
        self.weight = Fraction(texts["weight"]) / 100
        self.node_max = round_down(Fraction(texts["node_max"]))
        self.join_count = round_down(Fraction(texts["join_count"]))
        self.join_node_max = round_down(Fraction(texts["join_node_max"]))

    def amount(self, factor):
        """U-MOVE.010: a rate formed from parameters alone, F-TICK.004 part (a)."""
        return round_to_fixed(self.speed * factor / TICK_RATE)

    def flat_amount(self):
        return self.amount(Fraction(1))

    def build_failures(self):
        """U-MOVE.030"""
        t = self.texts
        whole_texts = [t["step_max"], t["free_levels"], t["node_max"], t["join_count"], t["join_node_max"]]
        if any("." in text for text in whole_texts):
            return 1
        if self.speed <= 0 or self.uphill <= 0 or self.downhill <= 0 or self.mud <= 0:
            return 1
        if self.step_max < 0 or self.free_levels < 0 or self.fall_percent < 0 or self.weight < 0:
            return 1
        if self.node_max < 1 or self.join_count < 1 or self.join_node_max < 1:
            return 1
        if self.flat_amount() == 0:
            return 1
        return 0


HIT_POINTS = param("soldier.base.hit_points")
HEIGHT_BASE = whole_param("unit.height.base")
SOLDIERS_PER_LEVEL = whole_param("unit.height.soldiers_per_level")
SIZE_MAX = whole_param("unit.size.soldiers_max")


def unit_height(size):
    """U-UNIT.015, U-UNIT.017: a worker (size 0) has the height of a single."""
    return HEIGHT_BASE + max(size, 1) // SOLDIERS_PER_LEVEL


def full_size(size):
    """U-UNIT.016, U-UNIT.017"""
    return size <= 1 or size % SOLDIERS_PER_LEVEL == 0


def largest_normal_size(height):
    """n_G of U-MOVE.007: the largest full size whose unit height is at most G."""
    best = 0
    for size in range(1, SIZE_MAX + 1):
        if full_size(size) and unit_height(size) <= height:
            best = size
    return best


def ducking_soldiers(size, height):
    """The ducking count k of U-MOVE.007"""
    return max(0, size - largest_normal_size(height))


class Unit:
    def __init__(self, ident, x, y, size=1, owner=0, kind="soldier", hit_points=None):
        self.ident = ident
        self.kind = kind
        self.owner = owner
        self.size = size if kind == "soldier" else 0
        self.max_hp = round_to_fixed(self.size * HIT_POINTS) if kind == "soldier" else round_to_fixed(100)
        self.hp = self.max_hp if hit_points is None else round_to_fixed(hit_points)
        self.x, self.y, self.level = x, y, 0
        self.nx, self.ny, self.nlevel = x, y, 0
        self.progress = 0
        self.route = []
        self.order = "none"
        self.goal = (x, y)
        self.cut = False

    def place(self):
        return (self.x, self.y, self.level)

    def next_place(self):
        return (self.nx, self.ny, self.nlevel)

    def in_step(self):
        return self.place() != self.next_place()

    def height(self):
        return unit_height(self.size)


ORDER_NUMBER = {"none": 0, "move": 1, "room": 2}


class World:
    def __init__(self, width, height, config=None, teams=(0, 1)):
        self.width, self.height = width, height
        self.config = config or Config()
        self.elevation = {(x, y): 0 for x in range(width) for y in range(height)}
        self.mud = set()
        self.water = set()
        self.structures = set()
        self.openings = {}
        self.teams = teams
        self.units = {}
        self.next_identifier = 1
        self.tick_number = 0
        self.commands = {}
        self.terrain_changes = {}
        self.falls = {}

    # Units and places
    def create(self, x, y, **values):
        unit = Unit(self.next_identifier, x, y, **values)
        unit.level = unit.nlevel = self.elevation[(x, y)]
        self.units[unit.ident] = unit
        self.next_identifier += 1
        return unit

    def has_place(self, cell):
        """U-MOVE.002: the cell has an open ground place."""
        return cell in self.elevation and cell not in self.structures

    def place_of(self, cell):
        """U-MOVE.002: the ground place of a cell of the map."""
        return (cell[0], cell[1], self.elevation[cell])

    def enemies(self, a, b):
        """U-MOVE.008 with F-SETUP.009: teams stand for the cooperation levels."""
        return a.owner != b.owner and self.teams[a.owner] != self.teams[b.owner]

    def holders(self, place):
        """U-MOVE.008"""
        return [u for u in self.sorted_units() if u.place() == place or u.next_place() == place]

    def ducks(self, unit, cell):
        """U-MOVE.007: the unit ducks in the opening of the cell."""
        return cell in self.openings and ducking_soldiers(unit.size, self.openings[cell]) > 0

    def sorted_units(self):
        return [self.units[i] for i in sorted(self.units)]

    # Steps
    def neighbours(self, cell):
        """U-MOVE.003, in ascending row and column."""
        x, y = cell
        found = []
        for dy in (-1, 0, 1):
            for dx in (-1, 0, 1):
                if (dx, dy) != (0, 0) and (x + dx, y + dy) in self.elevation:
                    found.append((x + dx, y + dy))
        return found

    def level_step_possible(self, a, b):
        """U-MOVE.005"""
        return abs(b[2] - a[2]) <= self.config.step_max

    def step_possible(self, unit, a, b):
        """U-MOVE.006, with the passing rule of U-MOVE.007"""
        if (b[0], b[1]) not in self.neighbours((a[0], a[1])) or not self.has_place((b[0], b[1])):
            return False
        if b[2] != self.elevation[(b[0], b[1])]:
            return False
        if not self.level_step_possible(a, b):
            return False
        dx, dy = b[0] - a[0], b[1] - a[1]
        if dx != 0 and dy != 0:
            for side in ((a[0] + dx, a[1]), (a[0], a[1] + dy)):
                if not self.has_place(side) or not self.level_step_possible(a, self.place_of(side)):
                    return False
        if (b[0], b[1]) in self.openings and self.openings[(b[0], b[1])] < unit.height():
            return False
        return True

    def length(self, a, b):
        """U-MOVE.004"""
        return SQRT2 if a[0] != b[0] and a[1] != b[1] else ONE

    def half_amount(self, unit, a, b, second):
        """U-MOVE.009 to U-MOVE.013: the amount per tick of one half of the step from a to b."""
        cell = (b[0], b[1]) if second else (a[0], a[1])
        factor = Fraction(1)
        if cell in self.water:
            factor *= WATER_FACTOR
        elif b[2] > a[2]:
            factor *= self.config.uphill
        elif b[2] < a[2]:
            factor *= self.config.downhill
        if cell in self.mud:
            factor *= self.config.mud
        amount = self.config.amount(factor)
        if cell in self.openings:
            k = ducking_soldiers(unit.size, self.openings[cell])
            amount = multiply(amount, exp(-fixed_of_whole(k)))
        return amount

    def step_time(self, unit, a, b):
        """U-MOVE.025"""
        half = round_nearest(Fraction(self.length(a, b), 2))
        return divide(half, self.half_amount(unit, a, b, False)) + divide(half, self.half_amount(unit, a, b, True))

    # Route search
    def octile(self, cell, goal):
        """U-MOVE.026"""
        a, b = abs(cell[0] - goal[0]), abs(cell[1] - goal[1])
        return (max(a, b) - min(a, b)) * ONE + min(a, b) * SQRT2

    def estimate(self, cell, goal):
        """U-MOVE.026"""
        return round_nearest(Fraction(self.octile(cell, goal)) * self.config.weight * ONE / self.config.flat_amount())

    def search(self, unit, start, goal, node_max, target=None, use_estimate=True):
        """U-MOVE.027, U-MOVE.028: (route, reached, cut)."""
        if target is None:
            def target(place):
                return (place[0], place[1]) == goal

        def h(place):
            return self.estimate((place[0], place[1]), goal) if use_estimate else 0

        open_places = {start: (0, h(start), None)}
        closed = []
        g_of = {}
        parent = {}
        reached = None
        cut = False
        while open_places:
            place = min(open_places, key=lambda q: (open_places[q][0] + open_places[q][1], open_places[q][1], q[1], q[0], q[2]))
            g, _, before = open_places.pop(place)
            closed.append(place)
            g_of[place] = g
            parent[place] = before
            if target(place):
                reached = place
                break
            if len(closed) == node_max:
                cut = True
                break
            for cell in self.neighbours((place[0], place[1])):
                if not self.has_place(cell):
                    continue
                other = self.place_of(cell)
                if other in g_of or not self.step_possible(unit, place, other):
                    continue
                if any(self.enemies(unit, v) for v in self.holders(other)):
                    continue
                new_g = g + self.step_time(unit, place, other)
                if other not in open_places or new_g < open_places[other][0]:
                    open_places[other] = (new_g, h(other), place)
        if reached is not None:
            end = reached
        elif target is None or use_estimate:
            end = min(closed, key=lambda q: (self.octile((q[0], q[1]), goal), g_of[q], q[1], q[0], q[2]))
        else:
            end = None
        if end is None:
            return None, False, cut
        route = []
        while end != start:
            route.append(end)
            end = parent[end]
        route.reverse()
        return route, reached is not None, cut

    # Rules of the steps of a tick
    def end_of_route(self, unit, by_step):
        """U-MOVE.015"""
        if any(v is not unit and not v.in_step() and v.place() == unit.place() for v in self.sorted_units()):
            unit.order = "room"
        elif by_step and unit.order == "move" and unit.cut:
            pass
        else:
            unit.order = "none"

    def command_move(self, player, identifiers, goal):
        """U-MOVE.016 to U-MOVE.018"""
        if goal not in self.elevation:
            return
        units = [self.units[i] for i in sorted(set(identifiers)) if i in self.units and self.units[i].owner == player]
        for unit in units:
            unit.order = "move"
            unit.goal = goal
        lead = lead_route = None
        lead_reached = False
        for unit in units:
            start = unit.next_place()
            route = None
            if lead is None:
                route, reached, cut = self.search(unit, start, goal, self.config.node_max)
                lead, lead_route, lead_reached = unit, route, reached
            elif lead_reached and lead_route and unit.height() <= lead.height():
                index = min(self.config.join_count, len(lead_route)) - 1
                join = lead_route[index]
                joining, joined, _ = self.search(unit, start, (join[0], join[1]), self.config.join_node_max,
                                                 target=lambda q, join=join: q == join)
                if joined:
                    route, cut = joining + lead_route[index + 1:], False
            if route is None:
                route, reached, cut = self.search(unit, start, goal, self.config.node_max)
            unit.route, unit.cut = route, cut
            if not route and not unit.in_step():
                self.end_of_route(unit, False)

    def behaviour(self):
        """U-MOVE.019, then U-MOVE.020"""
        for unit in self.sorted_units():
            if unit.order == "move" and not unit.in_step() and not unit.route:
                unit.route, _, unit.cut = self.search(unit, unit.place(), unit.goal, self.config.node_max)
                if not unit.route:
                    self.end_of_route(unit, False)
        for unit in self.sorted_units():
            if unit.order == "room" and not unit.in_step() and not unit.route:
                def free(place, unit=unit):
                    return all(v is unit for v in self.holders(place))
                route, _, unit.cut = self.search(unit, unit.place(), (unit.x, unit.y), self.config.node_max,
                                                 target=free, use_estimate=False)
                if route is None:
                    unit.order = "none"
                else:
                    unit.route = route
                    if not route:
                        self.end_of_route(unit, False)

    def fall_damage(self, unit, levels):
        """U-MOVE.014, with U-UNIT.013 for damage without a damage type and no damage factor"""
        if levels > self.config.free_levels:
            damage = round_to_fixed(levels * self.config.fall_percent * Fraction(unit.max_hp, ONE))
            unit.hp = max(0, unit.hp - damage)

    def movement(self):
        for unit in self.sorted_units():
            """U-MOVE.021"""
            ground = self.elevation[(unit.x, unit.y)]
            if ground < unit.level:
                fall = unit.level - ground
                if not unit.in_step():
                    unit.nlevel = ground
                unit.level = ground
                self.fall_damage(unit, fall)
            elif ground > unit.level:
                if not unit.in_step():
                    unit.nlevel = ground
                unit.level = ground
        for unit in self.sorted_units():
            """U-MOVE.022"""
            if unit.in_step():
                unit.nlevel = self.elevation[(unit.nx, unit.ny)]
                if not self.step_possible(unit, unit.place(), unit.next_place()):
                    unit.nx, unit.ny, unit.nlevel = unit.place()
                    unit.progress = 0
                    unit.route = []
        for unit in self.sorted_units():
            """U-MOVE.023"""
            if unit.in_step():
                a, b = unit.place(), unit.next_place()
                length = self.length(a, b)
                second = 2 * unit.progress >= length
                unit.progress += self.half_amount(unit, a, b, second)
                if unit.progress >= length:
                    unit.x, unit.y, unit.level = b
                    unit.progress -= length
                    if not unit.route:
                        self.end_of_route(unit, True)
        for unit in self.sorted_units():
            """U-MOVE.024"""
            if unit.in_step():
                continue
            if unit.route:
                target = unit.route[0]
                possible = self.step_possible(unit, unit.place(), target)
                holders = [v for v in self.holders(target) if v is not unit]
                enemy = any(self.enemies(unit, v) for v in holders)
                ducking_holder = any(self.ducks(v, (target[0], target[1])) for v in holders)
                if possible and not enemy and not ducking_holder:
                    unit.nx, unit.ny, unit.nlevel = target
                    unit.route = unit.route[1:]
                    continue
                if not (possible and not enemy):
                    unit.route = []
            unit.progress = 0

    def run_tick(self):
        self.tick_number += 1
        t = self.tick_number
        for player, identifiers, goal in self.commands.get(t, []):
            self.command_move(player, identifiers, goal)
        self.behaviour()
        self.movement()
        for unit, levels in self.falls.get(t, []):
            self.fall_damage(unit, levels)
        for change in self.terrain_changes.get(t, []):
            change()

    def run_to(self, tick):
        while self.tick_number < tick:
            self.run_tick()


def amount_of(world, unit, a, b, second=False):
    return world.half_amount(unit, a, b, second)


CONFIG = Config()
FLAT = CONFIG.flat_amount()
UP = CONFIG.amount(CONFIG.uphill)
DOWN = CONFIG.amount(CONFIG.downhill)


def percent(raw, base, digits):
    value = Fraction(raw, base) * 100
    return Fraction(round_nearest(value * 10**digits), 10**digits)


def rounded(value, digits):
    return Fraction(round_nearest(Fraction(value) * 10**digits), 10**digits)


def per_second(raw):
    return Fraction(raw, ONE) * TICK_RATE


# Case 1: the flat speed of every unit
w = World(4, 1)
a = w.create(0, 0, size=1)
b = w.create(1, 0, size=6)
c = w.create(2, 0, kind="worker")
show(1, "flat_amount_raw_of_a", amount_of(w, a, a.place(), (1, 0, 0)))
show(1, "flat_amount_raw_of_b", amount_of(w, b, b.place(), (2, 0, 0)))
show(1, "flat_amount_raw_of_c", amount_of(w, c, c.place(), (3, 0, 0)))
show(1, "flat_speed_of_a", rounded(per_second(FLAT), 0))

# Case 2: a unit crosses three cells on flat ground
w = World(6, 3)
a = w.create(1, 1)
w.commands[2] = [(0, [1], (4, 1))]
w.run_to(2)
show(2, "route_places_of_a_after_tick_2", len(a.route))
show(2, "move_order_of_a_after_tick_2", ORDER_NUMBER[a.order])
reads = {}
for t in range(3, 34):
    w.run_to(t)
    reads[t] = (a.x, a.progress, a.order)
show(2, "cell_x_of_a_after_tick_11", reads[11][0])
show(2, "cell_x_of_a_after_tick_12", reads[12][0])
show(2, "progress_raw_of_a_after_tick_12", reads[12][1])
show(2, "cell_x_of_a_after_tick_31", reads[31][0])
show(2, "cell_x_of_a_after_tick_32", reads[32][0])
show(2, "progress_raw_of_a_after_tick_32", reads[32][1])
show(2, "move_order_of_a_after_tick_32", ORDER_NUMBER[reads[32][2]])

# Case 3: the hill speeds
show(3, "uphill_amount_raw", UP)
show(3, "downhill_amount_raw", DOWN)
show(3, "uphill_speed", rounded(per_second(UP), 3))
show(3, "downhill_speed", rounded(per_second(DOWN), 3))
show(3, "uphill_percent_of_flat_speed", percent(UP, FLAT, 1))
show(3, "downhill_percent_of_flat_speed", percent(DOWN, FLAT, 1))
show(3, "product_of_the_hill_factors", rounded(Fraction(UP * DOWN, FLAT * FLAT), 0))
average = 2 / (Fraction(1, UP) + Fraction(1, DOWN))
show(3, "average_percent_of_flat_speed", percent(average, FLAT, 1))
show(3, "average_speed", rounded(per_second(average), 3))
show(3, "flat_cells_in_the_time_of_ten_cells_up_and_down", rounded(10 * Fraction(FLAT, UP) + 10 * Fraction(FLAT, DOWN), 2))

# Case 4: two levels up and two levels down
w = World(4, 2)
for y in range(2):
    w.elevation[(1, y)] = 1
    w.elevation[(2, y)] = 2
    w.elevation[(3, y)] = 2
a = w.create(0, 0)
b = w.create(2, 1)
w.commands[2] = [(0, [1], (2, 0)), (0, [2], (0, 1))]
arrival = {}
while len(arrival) < 2:
    w.run_tick()
    if a.x == 2 and "a" not in arrival:
        arrival["a"] = w.tick_number
    if b.x == 0 and "b" not in arrival:
        arrival["b"] = w.tick_number
show(4, "arrival_tick_of_a", arrival["a"])
show(4, "arrival_tick_of_b", arrival["b"])
show(4, "level_of_a", a.level)
show(4, "level_of_b", b.level)

# Case 5: the level limit of a step
w = World(5, 5)
w.elevation[(3, 2)] = 1
w.elevation[(2, 1)] = 2
w.elevation[(2, 3)] = -2
w.elevation[(1, 2)] = 0
a = w.create(2, 2)
for cell in [(3, 2), (1, 2), (2, 1), (2, 3)]:
    show(5, f"step_possible_to_{cell[0]}_{cell[1]}", 1 if w.step_possible(a, a.place(), w.place_of(cell)) else 0)
w2 = World(5, 5, Config(step_max="2"))
w2.elevation = dict(w.elevation)
a2 = w2.create(2, 2)
show(5, "step_possible_to_2_1_with_two_levels", 1 if w2.step_possible(a2, a2.place(), w2.place_of((2, 1))) else 0)

# Case 6: diagonal steps
w = World(5, 5)
w.elevation[(2, 3)] = 2
a = w.create(2, 2)
show(6, "step_possible_to_3_3", 1 if w.step_possible(a, a.place(), w.place_of((3, 3))) else 0)
show(6, "step_possible_to_1_1", 1 if w.step_possible(a, a.place(), w.place_of((1, 1))) else 0)
show(6, "step_possible_to_3_2", 1 if w.step_possible(a, a.place(), w.place_of((3, 2))) else 0)
show(6, "length_raw_to_1_1", w.length(a.place(), w.place_of((1, 1))))
show(6, "length_raw_to_3_2", w.length(a.place(), w.place_of((3, 2))))
w.structures.add((1, 2))
show(6, "step_possible_to_1_1_beside_a_structure", 1 if w.step_possible(a, a.place(), w.place_of((1, 1))) else 0)
show(6, "step_possible_to_1_2_onto_a_structure", 1 if w.has_place((1, 2)) else 0)

# Case 7: the edge of the map
w = World(5, 5)
show(7, "neighbouring_cells_of_0_0", len(w.neighbours((0, 0))))
show(7, "neighbouring_cells_of_0_2", len(w.neighbours((0, 2))))
show(7, "neighbouring_cells_of_2_2", len(w.neighbours((2, 2))))
show(7, "neighbouring_cells_of_4_4", len(w.neighbours((4, 4))))

# Case 8: mud
w = World(4, 1)
w.mud.add((1, 0))
a = w.create(0, 0)
mud_half = amount_of(w, a, a.place(), (1, 0, 0), second=True)
show(8, "mud_half_amount_raw", mud_half)
show(8, "mud_fraction_of_land_speed", Fraction(round_nearest(Fraction(mud_half, FLAT) * 100), 100))
w.commands[2] = [(0, [1], (2, 0))]
reads = {}
while a.x != 2:
    w.run_tick()
    reads[w.tick_number] = a.x
show(8, "arrival_tick_at_1_0", min(t for t, x in reads.items() if x == 1))
show(8, "arrival_tick_at_2_0", w.tick_number)

# Case 9: the passing rule at openings of height 1 to 3
for size in range(1, 7):
    for gate in range(1, 4):
        w = World(3, 1)
        w.openings[(1, 0)] = gate
        u = w.create(0, 0, size=size)
        passes = w.step_possible(u, u.place(), (1, 0, 0))
        show(9, f"passes_size_{size}_height_{gate}", 1 if passes else 0)
        if passes:
            ratio = Fraction(amount_of(w, u, u.place(), (1, 0, 0), second=True), FLAT)
            show(9, f"speed_percent_size_{size}_height_{gate}", round_nearest(ratio * 100))
            show(9, f"ducking_soldiers_size_{size}_height_{gate}", ducking_soldiers(size, gate))

# Case 10: the ducking factor
show(10, "ducking_factor_raw_one_soldier_over", exp(-fixed_of_whole(1)))
show(10, "ducking_factor_raw_two_soldiers_over", exp(-fixed_of_whole(2)))
duck_one = multiply(FLAT, exp(-fixed_of_whole(1)))
duck_two = multiply(FLAT, exp(-fixed_of_whole(2)))
show(10, "ducking_amount_raw_one_soldier_over", duck_one)
show(10, "ducking_amount_raw_two_soldiers_over", duck_two)
show(10, "ducking_percent_one_soldier_over", percent(duck_one, FLAT, 2))
show(10, "ducking_percent_two_soldiers_over", percent(duck_two, FLAT, 2))
show(10, "ducking_whole_percent_one_soldier_over", percent(duck_one, FLAT, 0))
show(10, "ducking_whole_percent_two_soldiers_over", percent(duck_two, FLAT, 0))
w = World(3, 1)
w.openings[(1, 0)] = 1
worker = w.create(0, 0, kind="worker")
show(10, "amount_raw_of_a_worker_in_an_opening_of_height_1", amount_of(w, worker, worker.place(), (1, 0, 0), True))

# Case 11: one unit at a time in an opening
w = World(6, 3)
w.structures.update({(2, 0), (2, 2)})
w.openings[(2, 1)] = 1
a = w.create(1, 1, size=2)
b = w.create(0, 1, size=1)
w.commands[2] = [(0, [1, 2], (5, 1))]
w.run_to(2)
show(11, "route_places_of_b_after_tick_2", len(b.route))
history = {}
for t in range(3, 120):
    w.run_to(t)
    history[t] = (a.place(), a.next_place(), b.place(), b.next_place(), len(b.route), b.order, a.order)
a_leaves = min(t for t, s in history.items() if s[0][0] == 3)
b_enters = min(t for t, s in history.items() if s[3][0] == 2)
show(11, "tick_in_which_a_reaches_3_1", a_leaves)
show(11, "tick_in_which_b_starts_its_step_into_2_1", b_enters)
show(11, "route_places_of_b_after_tick_12", history[12][4])
b_at_2 = min(t for t, s in history.items() if s[2][0] == 2)
show(11, "tick_in_which_b_reaches_2_1", b_at_2)
a_end = min(t for t, s in history.items() if s[0][0] == 5)
show(11, "tick_in_which_a_reaches_5_1", a_end)

# Case 12: units of one order that share the goal cell
w = World(5, 3)
a = w.create(1, 1)
b = w.create(0, 1)
w.commands[2] = [(0, [1, 2], (3, 1))]
w.run_to(2)
show(12, "route_places_of_b_after_tick_2", len(b.route))
w.run_to(32)
show(12, "cell_x_of_b_after_tick_32", b.x)
show(12, "move_order_of_b_after_tick_32", ORDER_NUMBER[b.order])
show(12, "move_order_of_a_after_tick_32", ORDER_NUMBER[a.order])
w.run_to(33)
show(12, "next_x_of_b_after_tick_33", b.nx)
show(12, "next_y_of_b_after_tick_33", b.ny)
w.run_to(43)
show(12, "cell_x_of_b_after_tick_43", b.x)
show(12, "cell_y_of_b_after_tick_43", b.y)
show(12, "move_order_of_b_after_tick_43", ORDER_NUMBER[b.order])
show(12, "cell_x_of_a_after_tick_43", a.x)
show(12, "cell_y_of_a_after_tick_43", a.y)

# Case 13: an enemy unit blocks a place, a teammate's unit does not
for teams, label in (((0, 1), "enemy"), ((0, 0), "teammate")):
    w = World(5, 3, teams=teams)
    a = w.create(0, 1, owner=0)
    b = w.create(2, 1, owner=1)
    w.commands[2] = [(0, [1], (4, 1))]
    w.run_to(2)
    route = [a.next_place()] + a.route
    show(13, f"planned_places_of_a_{label}", len(route))
    for index, place in enumerate(route, start=1):
        show(13, f"planned_cell_x_{index}_of_a_{label}", place[0])
        show(13, f"planned_cell_y_{index}_of_a_{label}", place[1])
    w.run_to(80)
    show(13, f"cell_x_of_a_after_tick_80_{label}", a.x)

# Case 14: a cliff closes the route
w = World(5, 1)


def dig_cell_2():
    w.elevation[(2, 0)] = -2


w.terrain_changes[5] = [dig_cell_2]
a = w.create(0, 0)
w.commands[2] = [(0, [1], (4, 0))]
w.run_to(12)
show(14, "cell_x_of_a_after_tick_12", a.x)
show(14, "route_places_of_a_after_tick_12", len(a.route))
show(14, "move_order_of_a_after_tick_12", ORDER_NUMBER[a.order])
w.run_to(13)
show(14, "move_order_of_a_after_tick_13", ORDER_NUMBER[a.order])
w.run_to(40)
show(14, "cell_x_of_a_after_tick_40", a.x)

# Case 15: the next place becomes a cliff during the step
w = World(5, 1)


def dig_cell_1():
    w.elevation[(1, 0)] = -2


w.terrain_changes[4] = [dig_cell_1]
a = w.create(0, 0)
w.commands[2] = [(0, [1], (4, 0))]
w.run_to(4)
show(15, "progress_raw_of_a_after_tick_4", a.progress)
w.run_to(5)
show(15, "progress_raw_of_a_after_tick_5", a.progress)
show(15, "next_x_of_a_after_tick_5", a.nx)
w.run_to(6)
show(15, "move_order_of_a_after_tick_6", ORDER_NUMBER[a.order])
w.run_to(30)
show(15, "cell_x_of_a_after_tick_30", a.x)

# Case 16: falls when the ground gives way
w = World(7, 1)
units = {
    "a": w.create(0, 0),
    "b": w.create(2, 0),
    "c": w.create(4, 0),
    "d": w.create(6, 0, size=6),
}


def give_way():
    w.elevation[(0, 0)] = -1
    w.elevation[(2, 0)] = -2
    w.elevation[(6, 0)] = -2


w.terrain_changes[2] = [give_way]
w.run_to(2)
show(16, "level_of_a_after_tick_2", units["a"].level)
w.run_to(3)
for name, unit in units.items():
    show(16, f"level_of_{name}_after_tick_3", unit.level)
    show(16, f"hit_points_raw_of_{name}_after_tick_3", unit.hp)
w3 = World(3, 1, Config(free_levels="0"))
e = w3.create(0, 0)


def give_way_one():
    w3.elevation[(0, 0)] = -1


w3.terrain_changes[2] = [give_way_one]
w3.run_to(3)
show(16, "hit_points_raw_of_e_with_no_free_level", e.hp)

# Case 17: the fall damage of 1, 2, 10, 20 and 21 levels
w = World(6, 1)
a = w.create(0, 0)
b = w.create(1, 0)
c = w.create(2, 0)
d = w.create(3, 0, size=4)
e = w.create(4, 0)
f = w.create(5, 0)
w.falls[2] = [(a, 10), (b, 20), (c, 21), (d, 10), (e, 1), (f, 2)]
w.run_to(2)
show(17, "hit_points_raw_of_e", e.hp)
show(17, "hit_points_raw_of_f", f.hp)
show(17, "lost_fraction_of_f", Fraction(f.max_hp - f.hp, f.max_hp))
show(17, "hit_points_raw_of_a", a.hp)
show(17, "hit_points_raw_of_b", b.hp)
show(17, "hit_points_raw_of_c", c.hp)
show(17, "hit_points_raw_of_d", d.hp)
show(17, "lost_fraction_of_a", Fraction(a.max_hp - a.hp, a.max_hp))
show(17, "lost_fraction_of_b", Fraction(b.max_hp - b.hp, b.max_hp))

# Case 18: the ground rises under a unit
w = World(3, 1)
a = w.create(1, 0)


def raise_cell():
    w.elevation[(1, 0)] = 2


w.terrain_changes[2] = [raise_cell]
w.run_to(3)
show(18, "level_of_a_after_tick_3", a.level)
show(18, "hit_points_raw_of_a_after_tick_3", a.hp)

# Case 19: the node limit
for limit in ("3", "5", "6", "7"):
    w = World(6, 1, Config(node_max=limit))
    a = w.create(0, 0)
    w.commands[2] = [(0, [1], (5, 0))]
    w.run_to(2)
    show(19, f"route_cut_of_a_with_limit_{limit}", 1 if a.cut else 0)
    show(19, f"planned_places_of_a_with_limit_{limit}", len(a.route) + (1 if a.in_step() else 0))
    arrived = None
    while w.tick_number < 200:
        w.run_tick()
        if a.x == 5 and arrived is None:
            arrived = w.tick_number
    show(19, f"arrival_tick_of_a_with_limit_{limit}", arrived)
    show(19, f"move_order_of_a_after_tick_200_with_limit_{limit}", ORDER_NUMBER[a.order])

# Case 20: units of one order follow the route of the first unit
w = World(8, 5, Config(join_count="2"))
a = w.create(0, 0)
b = w.create(0, 4)
c = w.create(1, 4, size=6)
w.commands[2] = [(0, [3, 2, 1], (7, 2))]
w.run_to(2)
for name, unit in (("a", a), ("b", b), ("c", c)):
    route = [unit.next_place()] + unit.route
    show(20, f"planned_places_of_{name}", len(route))
    for index, place in enumerate(route, start=1):
        show(20, f"planned_cell_x_{index}_of_{name}", place[0])
        show(20, f"planned_cell_y_{index}_of_{name}", place[1])

# Case 21: the command move
w = World(4, 2)
a = w.create(0, 0, owner=0)
b = w.create(1, 0, owner=1)
c = w.create(0, 1, owner=0)
w.commands[2] = [(0, [2, 1, 99, 1], (3, 0)), (0, [3], (4, 0)), (0, [3], (0, -1))]
w.run_to(2)
show(21, "move_order_of_a", ORDER_NUMBER[a.order])
show(21, "goal_x_of_a", a.goal[0])
show(21, "move_order_of_b", ORDER_NUMBER[b.order])
show(21, "move_order_of_c", ORDER_NUMBER[c.order])
show(21, "goal_x_of_c", c.goal[0])
show(21, "goal_y_of_c", c.goal[1])

# Case 22: the centre of a unit
w = World(5, 6)
a = w.create(1, 1)
b = w.create(1, 3)
w.commands[2] = [(0, [1], (2, 1)), (0, [2], (2, 4))]
w.run_to(6)


def centre(unit):
    """U-MOVE.029"""
    if not unit.in_step():
        q = 0
    else:
        q = divide(unit.progress, w.length(unit.place(), unit.next_place()))
    half = ONE // 2
    x = fixed_of_whole(unit.x) + half + multiply(fixed_of_whole(unit.nx - unit.x), q)
    y = fixed_of_whole(unit.y) + half + multiply(fixed_of_whole(unit.ny - unit.y), q)
    return x, y


show(22, "progress_raw_of_a_after_tick_6", a.progress)
show(22, "centre_x_raw_of_a_after_tick_6", centre(a)[0])
show(22, "centre_y_raw_of_a_after_tick_6", centre(a)[1])
show(22, "progress_raw_of_b_after_tick_6", b.progress)
show(22, "centre_x_raw_of_b_after_tick_6", centre(b)[0])
show(22, "centre_y_raw_of_b_after_tick_6", centre(b)[1])
w.run_to(12)
show(22, "centre_x_raw_of_a_after_tick_12", centre(a)[0])

# Case 23: the build checks the parameters of this file
show(23, "build_failures", CONFIG.build_failures())
for label, changes in (
    ("speed_0", {"speed": "0"}),
    ("speed_tiny", {"speed": "0.000000001"}),
    ("uphill_0", {"uphill": "0"}),
    ("mud_below_0", {"mud": "-0.5"}),
    ("step_max_below_0", {"step_max": "-1"}),
    ("step_max_with_point", {"step_max": "1.5"}),
    ("free_levels_below_0", {"free_levels": "-1"}),
    ("fall_percent_below_0", {"fall_percent": "-5"}),
    ("node_max_0", {"node_max": "0"}),
    ("node_max_1", {"node_max": "1"}),
    ("join_count_0", {"join_count": "0"}),
    ("join_count_1", {"join_count": "1"}),
    ("join_node_max_0", {"join_node_max": "0"}),
    ("step_max_0", {"step_max": "0"}),
    ("free_levels_0", {"free_levels": "0"}),
    ("weight_below_0", {"weight": "-1"}),
    ("weight_0", {"weight": "0"}),
    ("downhill_0", {"downhill": "0"}),
    ("node_max_with_point", {"node_max": "20000.5"}),
):
    show(23, f"build_failures_{label}", Config(**changes).build_failures())

# Case 24: an enemy unit steps into the route
w = World(5, 3)
a = w.create(0, 1, owner=0)
b = w.create(2, 0, owner=1)
w.commands[2] = [(0, [1], (4, 1)), (1, [2], (2, 1))]
w.run_to(2)
show(24, "planned_places_of_a_after_tick_2", len(a.route) + 1)
w.run_to(12)
show(24, "cell_x_of_a_after_tick_12", a.x)
show(24, "cell_x_of_b_after_tick_12", b.x)
show(24, "cell_y_of_b_after_tick_12", b.y)
show(24, "route_places_of_a_after_tick_12", len(a.route))
w.run_to(13)
route = [a.next_place()] + a.route
show(24, "planned_places_of_a_after_tick_13", len(route))
for index, place in enumerate(route, start=1):
    show(24, f"planned_cell_x_{index}_of_a_after_tick_13", place[0])
    show(24, f"planned_cell_y_{index}_of_a_after_tick_13", place[1])
arrived = None
while arrived is None:
    w.run_tick()
    if a.place() == (4, 1, 0):
        arrived = w.tick_number
show(24, "arrival_tick_of_a_at_4_1", arrived)

# Case 25: a movement factor of another file, and the hill factor in water
w = World(4, 1)
w.water.update({(1, 0), (2, 0)})
w.elevation[(2, 0)] = -1
a = w.create(0, 0)
show(25, "amount_raw_into_water", amount_of(w, a, a.place(), (1, 0, 0), True))
show(25, "amount_raw_out_of_dry_ground", amount_of(w, a, a.place(), (1, 0, 0), False))
show(25, "amount_raw_down_a_step_in_water", amount_of(w, a, (1, 0, 0), (2, 0, -1), True))
show(25, "amount_raw_up_a_step_out_of_water", amount_of(w, a, (2, 0, -1), (3, 0, 0), True))

# Case 26: no free place
w = World(1, 1)
a = w.create(0, 0)
b = w.create(0, 0)
w.commands[2] = [(0, [2], (0, 0))]
w.run_to(2)
show(26, "move_order_of_b_after_tick_2", ORDER_NUMBER[b.order])
w.run_to(3)
show(26, "move_order_of_b_after_tick_3", ORDER_NUMBER[b.order])
show(26, "move_order_of_a_after_tick_3", ORDER_NUMBER[a.order])

# Case 27: the estimate and the time of a step
w = World(8, 8)
w.elevation[(2, 1)] = 1
w.mud.add((0, 1))
a = w.create(1, 1)
show(27, "estimate_raw_of_1_1_to_4_1", w.estimate((1, 1), (4, 1)))
show(27, "estimate_raw_of_1_1_to_4_3", w.estimate((1, 1), (4, 3)))
show(27, "estimate_raw_of_1_1_to_1_1", w.estimate((1, 1), (1, 1)))
show(27, "step_time_raw_to_1_2", w.step_time(a, a.place(), (1, 2, 0)))
show(27, "step_time_raw_to_2_2", w.step_time(a, a.place(), (2, 2, 0)))
show(27, "step_time_raw_to_2_1", w.step_time(a, a.place(), (2, 1, 1)))
show(27, "step_time_raw_to_0_1", w.step_time(a, a.place(), (0, 1, 0)))
w2 = World(8, 8, Config(weight="100"))
show(27, "estimate_raw_of_1_1_to_4_3_with_weight_100", w2.estimate((1, 1), (4, 3)))


def opening_run(size_a, size_b, height):
    """Two units of player 0 walk from the west through an opening at the cell 2_1."""
    w = World(6, 3)
    w.structures.update({(2, 0), (2, 2)})
    w.openings[(2, 1)] = height
    a = w.create(1, 1, size=size_a)
    b = w.create(0, 1, size=size_b)
    w.commands[2] = [(0, [1, 2], (5, 1))]
    history = {}
    for t in range(2, 200):
        w.run_to(t)
        history[t] = (a.place(), a.next_place(), b.place(), b.next_place())
    a_enters = min(t for t, s in history.items() if s[1][0] == 2)
    a_leaves = min(t for t, s in history.items() if s[0][0] == 3)
    b_enters = min(t for t, s in history.items() if s[3][0] == 2)
    return a_enters, a_leaves, b_enters


# Case 28: units at normal speed pass each other in an opening
enters, leaves, b_enters = opening_run(1, 1, 1)
show(28, "tick_in_which_a_starts_its_step_into_2_1", enters)
show(28, "tick_in_which_a_reaches_3_1", leaves)
show(28, "tick_in_which_b_starts_its_step_into_2_1", b_enters)

# Case 29: a unit that ducks with two soldiers over holds the opening
enters, leaves, b_enters = opening_run(5, 1, 2)
show(29, "tick_in_which_a_starts_its_step_into_2_1", enters)
show(29, "tick_in_which_a_reaches_3_1", leaves)
show(29, "tick_in_which_b_starts_its_step_into_2_1", b_enters)
show(29, "seconds_in_which_a_holds_2_1", Fraction(leaves - enters, 1) / TICK_RATE)
enters, leaves, b_enters = opening_run(2, 1, 1)
show(29, "seconds_in_which_a_holds_2_1_with_one_soldier_over", Fraction(leaves - enters, 1) / TICK_RATE)
