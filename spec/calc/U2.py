"""Expected numbers of the tests of U2-movement.md.

The script holds a small model of the rules of U2-movement.md on hexagonal
cells: walkable places, steps to the six neighbouring cells, amounts per tick,
falls, areas, the fastest route with its tie order, the substitute place and
the move command. It computes every number of the file marked "computed U2.py"
from params.toml. The route is computed from its definition in U-MOVE.027:
the remaining time of every place by Dijkstra's search backward from the
targets, then the walk from the start place along the first neighbouring place
in the order of W-TERRAIN.021 that keeps the time. The script checks that the
time of each route equals the time that a search forward from the start finds.
A route search counts no unit (Q-GEN-085); a unit that an enemy unit blocks
waits and then makes the detour search of U-MOVE.032. A unit walks by time
(U-MOVE.023): the time walked in a step rises by one tick in every tick, and
the step completes when it reaches the step time.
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
            "wait_time": entry("unit.detour.wait_time")["value"],
            "distance_max": entry("unit.detour.distance_max")["value"],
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
        self.wait_time = Fraction(texts["wait_time"])
        self.distance_max = round_down(Fraction(texts["distance_max"]))

    def wait_ticks(self):
        """U-MOVE.024 with part (a) of F-TICK.003: a duration from parameters alone, rounded up."""
        ticks = self.wait_time * TICK_RATE
        return max(0, -((-ticks.numerator) // ticks.denominator))

    def amount(self, factor):
        """U-MOVE.010: a rate formed from parameters alone, F-TICK.004 part (a)."""
        return round_to_fixed(self.speed * factor / TICK_RATE)

    def flat_amount(self):
        return self.amount(Fraction(1))

    def build_failures(self):
        """U-MOVE.030"""
        t = self.texts
        if any("." in text for text in (t["step_max"], t["free_levels"], t["distance_max"])):
            return 1
        if self.speed <= 0 or self.uphill <= 0 or self.downhill <= 0 or self.mud <= 0:
            return 1
        if self.step_max < 0 or self.free_levels < 0 or self.fall_percent < 0:
            return 1
        if self.distance_max < 1 or self.wait_time < 0:
            return 1
        if self.flat_amount() == 0:
            return 1
        if divide(round_nearest(Fraction(ONE, 2)), LARGEST) == 0:
            return 1
        return 0


HIT_POINTS = param("soldier.base.hit_points")
HEIGHT_BASE = whole_param("unit.height.base")
SOLDIERS_PER_LEVEL = whole_param("unit.height.soldiers_per_level")
SIZE_MAX = whole_param("unit.size.soldiers_max")
LEVEL_MIN = whole_param("terrain.level.min")
LEVEL_MAX = whole_param("terrain.level.max")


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


def axial(cell):
    """W-TERRAIN.020"""
    x, y = cell
    return x - y // 2, y


def neighbouring_positions(cell):
    """W-TERRAIN.021: east, west, upper right, upper left, lower right, lower left."""
    x, y = cell
    if y % 2 == 0:
        return [(x + 1, y), (x - 1, y), (x, y - 1), (x - 1, y - 1), (x, y + 1), (x - 1, y + 1)]
    return [(x + 1, y), (x - 1, y), (x + 1, y - 1), (x, y - 1), (x + 1, y + 1), (x, y + 1)]


def hex_distance(a, b):
    """U-MOVE.026"""
    qa, ra = axial(a)
    qb, rb = axial(b)
    dq, dr = qb - qa, rb - ra
    return (abs(dq) + abs(dr) + abs(dq + dr)) // 2


def squared_centre_distance(a, b):
    """W-TERRAIN.022"""
    qa, ra = axial(a)
    qb, rb = axial(b)
    dq, dr = qb - qa, rb - ra
    return dq * dq + dq * dr + dr * dr


class Unit:
    def __init__(self, ident, x, y, size=1, owner=0, kind="soldier"):
        self.ident = ident
        self.kind = kind
        self.owner = owner
        self.size = size if kind == "soldier" else 0
        self.max_hp = round_to_fixed(self.size * HIT_POINTS) if kind == "soldier" else round_to_fixed(100)
        self.hp = self.max_hp
        self.x, self.y, self.level = x, y, 0
        self.nx, self.ny, self.nlevel = x, y, 0
        self.progress = 0
        self.route = []
        self.order = "none"
        self.goal = (x, y, 0)
        self.wait = 0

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
        self.elevation = {(x, y): 0 for y in range(height) for x in range(width)}
        self.mud = set()
        self.water = set()
        self.structures = set()
        self.openings = {}
        self.tunnel = {}
        self.teams = teams
        self.units = {}
        self.next_identifier = 1
        self.tick_number = 0
        self.commands = {}
        self.terrain_changes = {}
        self.falls = {}
        self.searches = []
        self.detours = []
        self.start_elevation = dict(self.elevation)

    # Units and places
    def create(self, x, y, **values):
        unit = Unit(self.next_identifier, x, y, **values)
        unit.level = unit.nlevel = self.elevation[(x, y)]
        unit.goal = (x, y, unit.level)
        self.units[unit.ident] = unit
        self.next_identifier += 1
        return unit

    def ground_place(self, cell):
        """U-MOVE.002"""
        return (cell[0], cell[1], self.elevation[cell])

    def is_tunnel_place(self, place):
        return place in self.tunnel

    def walkable_places(self, cell):
        """U-MOVE.002: the ground place and the places of part (b), in ascending level."""
        if cell not in self.elevation:
            return []
        places = [self.ground_place(cell)] + [p for p in self.tunnel if (p[0], p[1]) == cell]
        return sorted(places, key=lambda p: p[2])

    def is_open_walkable(self, place):
        """U-MOVE.002"""
        cell = (place[0], place[1])
        if cell not in self.elevation:
            return False
        if place in self.tunnel:
            return True
        return place == self.ground_place(cell) and cell not in self.structures

    def opening_height(self, place):
        """U-MOVE.007: the opening height of an opening, or None."""
        if place in self.tunnel:
            return self.tunnel[place]
        cell = (place[0], place[1])
        if cell in self.openings and place == self.ground_place(cell):
            return self.openings[cell]
        return None

    def enemies(self, a, b):
        """U-MOVE.008 with F-SETUP.009: teams stand for the cooperation levels."""
        return a.owner != b.owner and self.teams[a.owner] != self.teams[b.owner]

    def holders(self, place):
        """U-MOVE.008"""
        return [u for u in self.sorted_units() if u.place() == place or u.next_place() == place]

    def enemy_holds(self, unit, place):
        return any(self.enemies(unit, v) for v in self.holders(place))

    def ducks(self, unit, place):
        """U-MOVE.007: the unit ducks in the opening."""
        g = self.opening_height(place)
        return g is not None and ducking_soldiers(unit.size, g) > 0

    def sorted_units(self):
        return [self.units[i] for i in sorted(self.units)]

    # Steps
    def neighbours(self, cell):
        """U-MOVE.003 with W-TERRAIN.021"""
        return [c for c in neighbouring_positions(cell) if c in self.elevation]

    def neighbouring_places(self, place):
        """U-MOVE.003: neighbouring cells in order, within one cell by ascending level."""
        result = []
        for cell in self.neighbours((place[0], place[1])):
            result.extend(self.walkable_places(cell))
        return result

    def step_possible(self, unit, a, b):
        """U-MOVE.006, with the step limit of U-MOVE.005 and the passing rule of U-MOVE.007"""
        if (b[0], b[1]) not in self.neighbours((a[0], a[1])):
            return False
        if not self.is_open_walkable(b):
            return False
        if abs(b[2] - a[2]) > self.config.step_max:
            return False
        g = self.opening_height(b)
        if g is not None and g < unit.height():
            return False
        return True

    def half_amount(self, unit, a, b, second):
        """U-MOVE.009 to U-MOVE.013: the amount per tick of one half of the step from a to b."""
        place = b if second else a
        cell = (place[0], place[1])
        factor = Fraction(1)
        if cell in self.water:
            factor *= WATER_FACTOR
        elif b[2] > a[2]:
            factor *= self.config.uphill
        elif b[2] < a[2]:
            factor *= self.config.downhill
        if cell in self.mud and not self.is_tunnel_place(place) and place == self.ground_place(cell):
            factor *= self.config.mud
        amount = self.config.amount(factor)
        g = self.opening_height(place)
        if g is not None:
            k = ducking_soldiers(unit.size, g)
            amount = multiply(amount, exp(-fixed_of_whole(k)))
        return amount

    def half_time(self, unit, a, b, second):
        """U-MOVE.025: the half time of one half of the step from a to b, in raw ticks."""
        half = round_nearest(Fraction(ONE, 2))
        return divide(half, self.half_amount(unit, a, b, second))

    def step_time(self, unit, a, b):
        """U-MOVE.025, with the length of U-MOVE.004"""
        return self.half_time(unit, a, b, False) + self.half_time(unit, a, b, True)

    # Areas
    def all_places(self):
        result = []
        for y in range(self.height):
            for x in range(self.width):
                result.extend(self.walkable_places((x, y)))
        return result

    def joined(self, a, b):
        """U-MOVE.031"""
        return (b[0], b[1]) in self.neighbours((a[0], a[1])) and self.is_open_walkable(a) \
            and self.is_open_walkable(b) and abs(a[2] - b[2]) <= self.config.step_max

    def area(self, place):
        """U-MOVE.031: the set of places joined to the place by chains."""
        seen = {place}
        todo = [place]
        while todo:
            p = todo.pop()
            for q in self.neighbouring_places(p):
                if q not in seen and self.joined(p, q):
                    seen.add(q)
                    todo.append(q)
        return seen

    def start_area(self, place):
        """U-MOVE.031: the area of an open place; for a place that is not open, the union of the
        areas of the open neighbouring places within the step limit."""
        if self.is_open_walkable(place):
            return self.area(place)
        result = set()
        for q in self.neighbouring_places(place):
            if self.is_open_walkable(q) and abs(q[2] - place[2]) <= self.config.step_max:
                result |= self.area(q)
        return result

    def area_number(self, place):
        """U-MOVE.031: row, column and level of the first place of the area."""
        first = min(self.area(place), key=lambda p: (p[1], p[0], p[2]))
        return first[1], first[0], first[2]

    # Route search
    def search_steps(self, unit, allowed=None):
        """U-MOVE.027 part (a): every search step with its step time. A route search counts no
        unit; a detour search (U-MOVE.032) passes a filter of the places that it may enter."""
        edges = {}
        for p in self.all_places():
            edges[p] = []
            for q in self.neighbouring_places(p):
                if self.step_possible(unit, p, q) and (allowed is None or allowed(q)):
                    edges[p].append((q, self.step_time(unit, p, q)))
        return edges

    @staticmethod
    def dijkstra(sources, edges):
        """Smallest times from the sources over the given edges (exact whole numbers)."""
        best = {s: 0 for s in sources}
        done = set()
        while True:
            open_places = [p for p in best if p not in done]
            if not open_places:
                return best
            p = min(open_places, key=lambda q: (best[q], q[1], q[0], q[2]))
            done.add(p)
            for q, t in edges.get(p, []):
                if q not in best or best[p] + t < best[q]:
                    best[q] = best[p] + t

    def route_to(self, unit, start, is_target, allowed=None):
        """U-MOVE.027: the route, or None if no target is reachable from the start place."""
        edges = self.search_steps(unit, allowed)
        edges.setdefault(start, [])
        forward = self.dijkstra([start], edges)
        targets = [p for p in edges if is_target(p)]
        if not any(t in forward for t in targets):
            return None, forward
        reverse = {}
        for p, out in edges.items():
            for q, t in out:
                reverse.setdefault(q, []).append((p, t))
        remaining = self.dijkstra(targets, reverse)
        route = []
        place = start
        while not is_target(place):
            for q in self.neighbouring_places(place):
                steps = [t for r, t in edges[place] if r == q]
                if steps and q in remaining and steps[0] + remaining[q] == remaining[place]:
                    route.append(q)
                    place = q
                    break
            else:
                raise AssertionError("no next place")
        time = sum(self.step_time(unit, a, b) for a, b in zip([start] + route, route))
        best_forward = min(forward[t] for t in targets if t in forward)
        assert time == remaining[start] == best_forward, "route time differs from the forward search"
        return route, forward

    def target_of(self, goal):
        """U-MOVE.027: the walkable place of the goal cell at the goal level, else its ground place."""
        cell = (goal[0], goal[1])
        for place in self.walkable_places(cell):
            if place[2] == goal[2]:
                return place
        return self.ground_place(cell)

    def substitute(self, start, goal):
        """U-MOVE.028: the first place of the rings around the goal cell that lies in the start area."""
        area = self.start_area(start)
        cells = sorted(self.elevation, key=lambda c: (hex_distance(c, (goal[0], goal[1])), c[1], c[0]))
        for cell in cells:
            for place in self.walkable_places(cell):
                if place in area:
                    return place
        return None

    def full_goal(self, goal):
        """A goal of a case that names no level has the terrain elevation of its cell at the start."""
        if len(goal) == 2:
            return (goal[0], goal[1], self.start_elevation.get(goal, 0))
        return goal

    def search(self, unit, start, goal):
        """U-MOVE.027 with U-MOVE.028: the route toward the target of the goal."""
        goal = self.full_goal(goal)
        target = self.target_of(goal)
        route, forward = self.route_to(unit, start, lambda p: p == target)
        self.searches.append((unit.ident, start, goal, route is not None))
        if route is not None:
            return route
        substitute = self.substitute(start, goal)
        if substitute is None:
            return []
        route, _ = self.route_to(unit, start, lambda p: p == substitute)
        return route if route is not None else []

    def room_search(self, unit):
        """U-MOVE.020"""
        def free(place):
            return self.is_open_walkable(place) and all(v is unit for v in self.holders(place))
        route, _ = self.route_to(unit, unit.place(), free)
        return route

    def detour(self, unit):
        """U-MOVE.032: the detour search around enemy units near the unit."""
        centre_cell = (unit.x, unit.y)
        limit = self.config.distance_max
        target_index = len(unit.route) - 1
        for index, place in enumerate(unit.route):
            if hex_distance((place[0], place[1]), centre_cell) == limit:
                target_index = index
                break
        target = unit.route[target_index]

        def allowed(q):
            return hex_distance((q[0], q[1]), centre_cell) <= limit and not self.enemy_holds(unit, q)
        route, _ = self.route_to(unit, unit.place(), lambda p: p == target, allowed)
        if route is not None:
            unit.route = route + unit.route[target_index + 1:]
            self.detours.append((self.tick_number, unit.ident))

    # Rules of the steps of a tick
    def end_of_route(self, unit):
        """U-MOVE.015"""
        if any(v is not unit and not v.in_step() and v.place() == unit.place() for v in self.sorted_units()):
            unit.order = "room"
        else:
            unit.order = "none"

    def command_move(self, player, identifiers, goal):
        """U-MOVE.016 to U-MOVE.018. A goal of a case that names no level has as its level the
        terrain elevation of its cell at the start of the case (section 9 of U2-movement.md)."""
        goal = self.full_goal(goal)
        if (goal[0], goal[1]) not in self.elevation or not LEVEL_MIN <= goal[2] <= LEVEL_MAX:
            return
        units = [self.units[i] for i in sorted(set(identifiers)) if i in self.units and self.units[i].owner == player]
        for unit in units:
            unit.order = "move"
            unit.goal = goal
        for unit in units:
            unit.route = self.search(unit, unit.next_place(), goal)
            unit.wait = 0
            if not unit.route and not unit.in_step():
                self.end_of_route(unit)

    def behaviour(self):
        """U-MOVE.019, then U-MOVE.020"""
        for unit in self.sorted_units():
            if unit.order == "move" and not unit.in_step() and not unit.route:
                unit.route = self.search(unit, unit.place(), unit.goal)
                if not unit.route:
                    self.end_of_route(unit)
        for unit in self.sorted_units():
            if unit.order == "room" and not unit.in_step() and not unit.route:
                route = self.room_search(unit)
                if route is None:
                    unit.order = "none"
                else:
                    unit.route = route
                    if not route:
                        self.end_of_route(unit)

    def fall_damage(self, unit, levels):
        """U-MOVE.014, with U-UNIT.013 for damage without a damage type and no damage factor"""
        if levels > self.config.free_levels:
            damage = round_to_fixed(levels * self.config.fall_percent * Fraction(unit.max_hp, ONE))
            unit.hp = max(0, unit.hp - damage)

    def movement(self):
        for unit in self.sorted_units():
            """U-MOVE.021"""
            if self.is_tunnel_place(unit.place()):
                continue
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
                if not self.is_tunnel_place(unit.next_place()):
                    unit.nlevel = self.elevation[(unit.nx, unit.ny)]
                if not self.step_possible(unit, unit.place(), unit.next_place()):
                    unit.nx, unit.ny, unit.nlevel = unit.place()
                    unit.progress = 0
                    unit.route = []
        for unit in self.sorted_units():
            """U-MOVE.023: the time walked rises by one tick; the step completes at its step time."""
            if unit.in_step():
                a, b = unit.place(), unit.next_place()
                unit.progress += ONE
                time = self.step_time(unit, a, b)
                if unit.progress >= time:
                    unit.x, unit.y, unit.level = b
                    unit.progress -= time
                    if not unit.route:
                        self.end_of_route(unit)
        for unit in self.sorted_units():
            """U-MOVE.024, with U-MOVE.032"""
            if unit.in_step():
                continue
            if not unit.route:
                unit.progress = 0
                unit.wait = 0
                continue
            target = unit.route[0]
            holders = [v for v in self.holders(target) if v is not unit]
            if not self.step_possible(unit, unit.place(), target):
                unit.route = []
                unit.progress = 0
                unit.wait = 0
            elif any(self.enemies(unit, v) for v in holders):
                unit.progress = 0
                if unit.wait < self.config.wait_ticks():
                    unit.wait += 1
                else:
                    self.detour(unit)
                    unit.wait = 0
            elif any(self.ducks(v, target) for v in holders):
                unit.progress = 0
                unit.wait = 0
            else:
                unit.nx, unit.ny, unit.nlevel = target
                unit.route = unit.route[1:]
                unit.wait = 0

    def run_tick(self):
        self.tick_number += 1
        t = self.tick_number
        if t == 1:
            self.start_elevation = dict(self.elevation)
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


def planned(unit):
    """The planned places of section 9: the next place first if the unit is in a step."""
    return ([unit.next_place()] if unit.in_step() else []) + unit.route


def show_planned(case, label, unit):
    route = planned(unit)
    show(case, f"planned_places_{label}", len(route))
    for index, place in enumerate(route, start=1):
        show(case, f"planned_cell_x_{index}_{label}", place[0])
        show(case, f"planned_cell_y_{index}_{label}", place[1])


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
    show(5, f"step_possible_to_{cell[0]}_{cell[1]}", 1 if w.step_possible(a, a.place(), w.ground_place(cell)) else 0)
w2 = World(5, 5, Config(step_max="2"))
w2.elevation = dict(w.elevation)
a2 = w2.create(2, 2)
show(5, "step_possible_to_2_1_with_two_levels", 1 if w2.step_possible(a2, a2.place(), w2.ground_place((2, 1))) else 0)

# Case 7: the edge of the map
w = World(5, 5)
for cell in [(0, 0), (0, 1), (0, 2), (2, 2), (4, 1), (4, 4)]:
    show(7, f"neighbouring_cells_of_{cell[0]}_{cell[1]}", len(w.neighbours(cell)))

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

def wait_history(w, unit, last):
    """The value of unit.wait_ticks, the place and the planned places after every tick up to last."""
    history = {}
    while w.tick_number < last:
        w.run_tick()
        history[w.tick_number] = (unit.wait, unit.place(), planned(unit), len(unit.route))
    return history


def show_planned_list(case, label, route):
    show(case, f"planned_places_{label}", len(route))
    for index, place in enumerate(route, start=1):
        show(case, f"planned_cell_x_{index}_{label}", place[0])
        show(case, f"planned_cell_y_{index}_{label}", place[1])


# Case 13: an enemy unit blocks a place, a teammate's unit does not
for teams, label in (((0, 1), "enemy"), ((0, 0), "teammate")):
    w = World(5, 3, teams=teams)
    a = w.create(0, 1, owner=0)
    b = w.create(2, 1, owner=1)
    w.commands[2] = [(0, [1], (4, 1))]
    w.run_to(2)
    show_planned_list(13, f"of_a_{label}", planned(a))
    history = wait_history(w, a, 80)
    if label == "enemy":
        reach = min(t for t, h in history.items() if h[1][:2] == (1, 1))
        detour_tick = w.detours[0][0]
        assert detour_tick == reach + CONFIG.wait_ticks()
        show(13, "tick_in_which_a_reaches_1_1_enemy", reach)
        show(13, "detour_tick_of_a_enemy", detour_tick)
        show(13, "wait_ticks_of_a_two_ticks_before_the_detour_tick_enemy", history[detour_tick - 2][0])
        show(13, "wait_ticks_of_a_one_tick_before_the_detour_tick_enemy", history[detour_tick - 1][0])
        show(13, "wait_ticks_of_a_after_the_detour_tick_enemy", history[detour_tick][0])
        show(13, "cell_x_of_a_after_the_detour_tick_enemy", history[detour_tick][1][0])
        show_planned_list(13, "of_a_after_the_detour_tick_enemy", history[detour_tick][2])
    show(13, f"cell_x_of_a_after_tick_80_{label}", a.x)
w = World(5, 3)
a = w.create(0, 1, owner=0)
b = w.create(2, 1, owner=1)
w.commands[2] = [(0, [1], (2, 1))]
history = wait_history(w, a, 80)
detour_tick = min(t for t, h in history.items() if h[1][:2] == (1, 1)) + CONFIG.wait_ticks()
assert not w.detours and history[detour_tick - 1][0] == CONFIG.wait_ticks()
show(13, "route_places_of_a_after_the_detour_tick_goal_held", history[detour_tick][3])
show(13, "wait_ticks_of_a_after_the_detour_tick_goal_held", history[detour_tick][0])
show(13, "cell_x_of_a_after_tick_80_goal_held", a.x)
show(13, "wait_ticks_of_a_after_tick_80_goal_held", a.wait)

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

# Case 21: the command move
w = World(4, 2)
a = w.create(0, 0, owner=0)
b = w.create(1, 0, owner=1)
c = w.create(0, 1, owner=0)
w.commands[2] = [(0, [2, 1, 99, 1], (3, 0)), (0, [3], (4, 0)), (0, [3], (0, -1)), (0, [3], (1, 1, LEVEL_MAX + 1)),
                 (0, [3], (1, 1, LEVEL_MIN - 1))]
w.run_to(2)
show(21, "move_order_of_a", ORDER_NUMBER[a.order])
show(21, "goal_x_of_a", a.goal[0])
show(21, "goal_level_of_a", a.goal[2])
show(21, "move_order_of_b", ORDER_NUMBER[b.order])
show(21, "move_order_of_c", ORDER_NUMBER[c.order])
show(21, "goal_x_of_c", c.goal[0])
show(21, "goal_y_of_c", c.goal[1])
show(21, "goal_level_of_c", c.goal[2])

# Case 22: the centre of a unit
w = World(5, 6)
a = w.create(1, 1)
b = w.create(1, 3)
w.commands[2] = [(0, [1], (2, 1)), (0, [2], (2, 4))]
w.run_to(6)


def centre(unit):
    """U-MOVE.029: the axial coordinates of the centre, two raw values."""
    half = round_nearest(Fraction(ONE, 2))
    if unit.in_step():
        a, b = unit.place(), unit.next_place()
        first = w.half_time(unit, a, b, False)
        if unit.progress < first:
            s = multiply(divide(unit.progress, first), half)
        else:
            s = half + multiply(divide(unit.progress - first, w.half_time(unit, a, b, True)), half)
    else:
        s = 0
    q0, r0 = axial((unit.x, unit.y))
    q1, r1 = axial((unit.nx, unit.ny))
    cq = fixed_of_whole(q0) + multiply(fixed_of_whole(q1 - q0), s)
    cr = fixed_of_whole(r0) + multiply(fixed_of_whole(r1 - r0), s)
    return cq, cr


show(22, "progress_raw_of_a_after_tick_6", a.progress)
show(22, "centre_q_raw_of_a_after_tick_6", centre(a)[0])
show(22, "centre_r_raw_of_a_after_tick_6", centre(a)[1])
show(22, "progress_raw_of_b_after_tick_6", b.progress)
show(22, "centre_q_raw_of_b_after_tick_6", centre(b)[0])
show(22, "centre_r_raw_of_b_after_tick_6", centre(b)[1])
w.run_to(12)
show(22, "centre_q_raw_of_a_after_tick_12", centre(a)[0])
show(22, "centre_r_raw_of_b_after_tick_12", centre(b)[1])
show(22, "centre_q_raw_of_b_after_tick_12", centre(b)[0])

# Case 23: the build checks the parameters of this file
show(23, "build_failures", CONFIG.build_failures())
for label, changes in (
    ("speed_0", {"speed": "0"}),
    ("speed_tiny", {"speed": "0.000000001"}),
    ("uphill_0", {"uphill": "0"}),
    ("downhill_0", {"downhill": "0"}),
    ("mud_below_0", {"mud": "-0.5"}),
    ("step_max_below_0", {"step_max": "-1"}),
    ("step_max_with_point", {"step_max": "1.5"}),
    ("step_max_0", {"step_max": "0"}),
    ("free_levels_below_0", {"free_levels": "-1"}),
    ("free_levels_0", {"free_levels": "0"}),
    ("fall_percent_below_0", {"fall_percent": "-5"}),
    ("detour_distance_0", {"distance_max": "0"}),
    ("detour_distance_1", {"distance_max": "1"}),
    ("detour_distance_with_point", {"distance_max": "1.5"}),
    ("wait_time_below_0", {"wait_time": "-1"}),
    ("wait_time_0", {"wait_time": "0"}),
):
    show(23, f"build_failures_{label}", Config(**changes).build_failures())

# Case 24: an enemy unit steps into the route
w = World(5, 3)
a = w.create(0, 1, owner=0)
b = w.create(2, 0, owner=1)
w.commands[2] = [(0, [1], (4, 1)), (1, [2], (2, 1))]
w.run_to(2)
show(24, "planned_places_of_a_after_tick_2", len(planned(a)))
history = wait_history(w, a, 12)
show(24, "cell_x_of_a_after_tick_12", a.x)
show(24, "cell_x_of_b_after_tick_12", b.x)
show(24, "cell_y_of_b_after_tick_12", b.y)
show(24, "route_places_of_a_after_tick_12", len(a.route))
history.update(wait_history(w, a, 200))
show(24, "wait_ticks_of_a_after_tick_13", history[13][0])
detour_tick = w.detours[0][0]
show(24, "detour_tick_of_a", detour_tick)
show_planned_list(24, "of_a_after_the_detour_tick", history[detour_tick][2])
arrived = min(t for t, h in history.items() if h[1] == (4, 1, 0))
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

# Case 27: the step time
w = World(8, 8)
w.elevation[(2, 1)] = 1
w.mud.add((0, 1))
a = w.create(1, 1)
show(27, "step_time_raw_to_1_2", w.step_time(a, a.place(), (1, 2, 0)))
show(27, "step_time_raw_to_2_2", w.step_time(a, a.place(), (2, 2, 0)))
show(27, "step_time_raw_to_2_1", w.step_time(a, a.place(), (2, 1, 1)))
show(27, "step_time_raw_to_0_1", w.step_time(a, a.place(), (0, 1, 0)))
show(27, "step_time_raw_from_2_1_to_1_1", w.step_time(a, (2, 1, 1), a.place()))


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


# Case 30: steps to the six neighbouring cells
w = World(5, 5)
w.structures.add((1, 2))
a = w.create(2, 2)
for cell in [(3, 2), (2, 1), (1, 1), (2, 3), (1, 3), (3, 1), (3, 3), (1, 2)]:
    show(30, f"step_possible_to_{cell[0]}_{cell[1]}", 1 if w.step_possible(a, a.place(), w.ground_place(cell)) else 0)
b = w.create(2, 1)
for cell in [(3, 0), (2, 0), (1, 0), (3, 2), (1, 2)]:
    show(30, f"step_possible_of_b_to_{cell[0]}_{cell[1]}", 1 if w.step_possible(b, b.place(), w.ground_place(cell)) else 0)
show(30, "length_raw_to_3_2", ONE)
show(30, "length_raw_to_2_1", ONE)

# Case 31: a route between two slanted directions is longer than the straight distance
w = World(6, 3)
a = w.create(0, 0)
route = w.search(a, a.place(), (1, 1))
show(31, "route_steps_from_0_0_to_1_1", len(route))
show(31, "squared_centre_distance_from_0_0_to_1_1", squared_centre_distance((0, 0), (1, 1)))
SCALE = 10**30
straight = integer_root(squared_centre_distance((0, 0), (1, 1)) * SCALE * SCALE)
show(31, "route_longer_than_straight_percent", rounded(Fraction(len(route) * SCALE * 100, straight) - 100, 1))
route = w.search(a, a.place(), (4, 0))
show(31, "route_steps_from_0_0_to_4_0", len(route))

# Case 32: the tie order among fastest routes
w = World(6, 5)
a = w.create(0, 0)
w.commands[2] = [(0, [1], (3, 2))]
w.run_to(2)
show_planned(32, "of_a", a)
w = World(6, 3)
w.mud.update({(2, 1), (3, 1)})
b = w.create(1, 1)
w.commands[2] = [(0, [1], (4, 1))]
w.run_to(2)
show_planned(32, "of_b", b)
w = World(6, 5)
c = w.create(3, 2)
w.commands[2] = [(0, [1], (0, 0))]
w.run_to(2)
show_planned(32, "of_c", c)
w = World(6, 3)
w.mud.add((2, 1))
d = w.create(1, 1)
w.commands[2] = [(0, [1], (3, 1))]
w.run_to(2)
show_planned(32, "of_d", d)
show(32, "route_time_raw_of_d", sum(w.step_time(d, p, q) for p, q in zip([d.place()] + planned(d), planned(d))))
show(32, "route_time_raw_of_d_around_the_mud", w.step_time(d, (1, 1, 0), (2, 0, 0)) + w.step_time(d, (2, 0, 0), (3, 0, 0)) + w.step_time(d, (3, 0, 0), (3, 1, 0)))
route_time_d = sum(w.step_time(d, p, q) for p, q in zip([d.place()] + planned(d), planned(d)))
while d.place() != (3, 1, 0):
    w.run_tick()
# U-MOVE.023: the step starts in the tick 2 with no time walked, so the unit arrives in the
# first tick after the tick 2 in which the ticks walked reach the time of the route.
assert w.tick_number == 2 + -((-route_time_d) // ONE)
show(32, "arrival_tick_of_d", w.tick_number)

# Case 33: a goal in another area
def walled_world():
    w = World(6, 3)
    w.structures.update({(3, 0), (3, 1), (3, 2)})
    return w


w = walled_world()
show(33, "same_area_0_1_and_5_1", 1 if w.area_number(w.ground_place((0, 1))) == w.area_number(w.ground_place((5, 1))) else 0)
show(33, "same_area_0_1_and_2_2", 1 if w.area_number(w.ground_place((0, 1))) == w.area_number(w.ground_place((2, 2))) else 0)
number = w.area_number(w.ground_place((5, 1)))
show(33, "area_row_of_5_1", number[0])
show(33, "area_column_of_5_1", number[1])
show(33, "area_level_of_5_1", number[2])
a = w.create(0, 1)
w.commands[2] = [(0, [1], (5, 2))]
w.run_to(2)
show_planned(33, "of_a", a)
w.run_to(60)
show(33, "cell_x_of_a_after_tick_60", a.x)
show(33, "cell_y_of_a_after_tick_60", a.y)
show(33, "move_order_of_a_after_tick_60", ORDER_NUMBER[a.order])
for name, start in (("b", (0, 2)), ("c", (0, 0))):
    w = walled_world()
    u = w.create(*start)
    w.commands[2] = [(0, [1], (5, 2))]
    w.run_to(2)
    show_planned(33, f"of_{name}", u)

# Case 34: a route through a tunnel
def tunnel_world():
    w = World(6, 3)
    w.structures.update({(3, 0), (3, 1), (3, 2)})
    w.elevation[(3, 1)] = 1
    w.tunnel[(3, 1, -1)] = 1
    return w


w = tunnel_world()
a = w.create(0, 1)
show(34, "same_area_0_1_and_5_1", 1 if w.area_number(w.ground_place((0, 1))) == w.area_number(w.ground_place((5, 1))) else 0)
w.commands[2] = [(0, [1], (5, 1))]
w.run_to(2)
show_planned(34, "of_a", a)
show(34, "planned_level_3_of_a", planned(a)[2][2])
arrived = None
while arrived is None:
    w.run_tick()
    if a.place() == (5, 1, 0):
        arrived = w.tick_number
    if w.tick_number == 30:
        show(34, "level_of_a_after_tick_30", a.level)
show(34, "arrival_tick_of_a", arrived)
w = tunnel_world()
b = w.create(0, 1, size=3)
w.commands[2] = [(0, [1], (5, 1))]
w.run_to(2)
show_planned(34, "of_b", b)
show(34, "move_order_of_b_after_tick_2", ORDER_NUMBER[b.order])
w = tunnel_world()
c = w.create(0, 1)
w.commands[2] = [(0, [1], (3, 1, -1))]
w.run_to(2)
show_planned(34, "of_c", c)
show(34, "planned_level_3_of_c", planned(c)[2][2])
w.run_to(60)
show(34, "cell_x_of_c_after_tick_60", c.x)
show(34, "level_of_c_after_tick_60", c.level)
show(34, "move_order_of_c_after_tick_60", ORDER_NUMBER[c.order])
w = tunnel_world()
d = w.create(0, 1)
w.commands[2] = [(0, [1], (5, 1, -3))]
w.run_to(2)
show_planned(34, "of_d", d)
show(34, "planned_level_5_of_d", planned(d)[4][2])

# Case 35: each unit of a command takes its own fastest route
w = World(8, 5)
a = w.create(0, 0)
b = w.create(0, 4)
c = w.create(1, 4, size=6)
w.commands[2] = [(0, [3, 2, 1], (7, 2))]
w.run_to(2)
show_planned(35, "of_a", a)
show_planned(35, "of_b", b)
show_planned(35, "of_c", c)

# Case 36: a route search reads the terrain of the moment of the search
w = World(5, 1)
w.elevation[(2, 0)] = -2
a = w.create(0, 0)


def fill_cell_2():
    w.elevation[(2, 0)] = 0


w.terrain_changes[2] = [fill_cell_2]
w.run_to(1)
show(36, "same_area_0_0_and_4_0_after_tick_1", 1 if w.area_number(w.ground_place((0, 0))) == w.area_number(w.ground_place((4, 0))) else 0)
w.run_to(2)
show(36, "same_area_0_0_and_4_0_after_tick_2", 1 if w.area_number(w.ground_place((0, 0))) == w.area_number(w.ground_place((4, 0))) else 0)
w.commands[3] = [(0, [1], (4, 0))]
w.run_to(3)
show_planned(36, "of_a_after_tick_3", a)


# Case 37: the limits of the half of a step and of the end of a step
w = World(4, 1, Config(speed="2.5"))
a = w.create(0, 0)
assert w.half_time(a, (0, 0, 0), (1, 0, 0), False) == 4 * ONE and w.step_time(a, (0, 0, 0), (1, 0, 0)) == 8 * ONE
w.commands[2] = [(0, [1], (1, 0))]
for t in (5, 6, 7):
    w.run_to(t)
    show(37, f"progress_raw_of_a_after_tick_{t}", a.progress)
    show(37, f"centre_q_raw_of_a_after_tick_{t}", centre(a)[0])
w.run_to(9)
show(37, "cell_x_of_a_after_tick_9", a.x)
show(37, "progress_raw_of_a_after_tick_9", a.progress)
w.run_to(10)
show(37, "cell_x_of_a_after_tick_10", a.x)
show(37, "progress_raw_of_a_after_tick_10", a.progress)

# Case 38: the route depends on the size of the unit
for name, size in (("a", 1), ("b", 2), ("c", 3)):
    w = World(6, 3)
    w.openings[(2, 1)] = 1
    u = w.create(0, 1, size=size)
    w.commands[2] = [(0, [1], (5, 1))]
    w.run_to(2)
    show_planned(38, f"of_{name}", u)
    if name == "b":
        through = [(1, 1, 0), (2, 1, 0), (3, 1, 0), (4, 1, 0), (5, 1, 0)]
        show(38, "route_time_raw_of_b", sum(w.step_time(u, p, q) for p, q in zip([u.place()] + planned(u), planned(u))))
        show(38, "route_time_raw_of_b_through_the_opening", sum(w.step_time(u, p, q) for p, q in zip([u.place()] + through, through)))

# Case 39: a route from a place that is not open
for name, closed, goal in (("a", [(0, 0)], (3, 0)), ("b", [(0, 0), (3, 0)], (4, 0))):
    w = World(5, 1)
    w.structures.update(closed)
    u = w.create(0, 0)
    if name == "a":
        show(39, "same_area_0_0_and_1_0", 1 if w.area_number(w.ground_place((0, 0))) == w.area_number(w.ground_place((1, 0))) else 0)
    w.commands[2] = [(0, [1], goal)]
    w.run_to(2)
    show_planned(39, f"of_{name}", u)

# Case 40: the reach of the detour search
for value in ("1", "2", "3"):
    w = World(5, 3, Config(distance_max=value))
    a = w.create(0, 1, owner=0)
    b = w.create(2, 1, owner=1)
    w.commands[2] = [(0, [1], (4, 1))]
    history = wait_history(w, a, 80)
    detour_tick = min(t for t, h in history.items() if h[1][:2] == (1, 1)) + w.config.wait_ticks()
    show_planned_list(40, f"of_a_after_the_detour_tick_with_distance_{value}", history[detour_tick][2])
