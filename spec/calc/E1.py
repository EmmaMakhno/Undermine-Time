"""Expected numbers of the tests of E1-resources.md."""
import sys
import tomllib
from fractions import Fraction
from math import ceil

with open(sys.argv[1], "rb") as file:
    PARAMS = tomllib.load(file)


def entry(identifier):
    """The entry of params.toml with this identifier."""
    found = PARAMS
    for part in identifier.split("."):
        found = found[part]
    return found


# The resource test parameter file (section 9): the entries that have no
# value in params.toml receive these values. They are starting values of the
# cases, not proposals.
RESOURCE_TEST_VALUES = {
    "worker.load.resource_amount": "10",
    "storage.granary.amount_max": "200",
    "storage.lumber_mill.amount_max": "150",
    "storage.quarry.amount_max": "120",
    "storage.mine.amount_max": "100",
    "storage.city_center.amount_min": "20",
    "wild_source.foraging.amount": "25",
}


def param(identifier, changes=None):
    """The value of an entry in the resource test parameter file, as an exact
    fraction. `changes` holds the entries that a case changes."""
    if changes and identifier in changes:
        return Fraction(changes[identifier])
    found = entry(identifier)
    if "value" in found:
        return Fraction(found["value"])
    return Fraction(RESOURCE_TEST_VALUES[identifier])


def decimal_text(value):
    """Exact decimal text of a fraction. Fails if the fraction has none."""
    value = Fraction(value)
    digits = 0
    while (value * 10**digits).denominator != 1:
        digits += 1
        if digits > 40:
            raise ValueError(f"{value} has no exact decimal text")
    whole = str(abs(value * 10**digits).numerator).rjust(digits + 1, "0")
    text = whole if digits == 0 else whole[:-digits] + "." + whole[-digits:]
    return ("-" if value < 0 else "") + text


def show(case, name, value):
    print(f"case {case}: {name} = {decimal_text(value)}")


# ----------------------------------------------------------------------
# Rules of F1-numbers-time-jobs.md that the cases use
# ----------------------------------------------------------------------

FRACTION_BITS = int(param("sim.fixed.fraction_bit_count"))
# F-FIX.002: the smallest unit of a fixed-point number.
SMALLEST_UNIT = Fraction(1, 2**FRACTION_BITS)
TICK_RATE = param("sim.tick.rate")


def raw(value):
    """F-FIX.002: the raw value of a fixed-point number."""
    value = Fraction(value) / SMALLEST_UNIT
    assert value.denominator == 1, "the value is no fixed-point number"
    return value.numerator


def from_raw(raw_value):
    return Fraction(raw_value) * SMALLEST_UNIT


def ticks_of_scaled_duration(seconds, speed_factor):
    """F-SETUP.019 (a) and F-TICK.003 (a): the duration is divided exactly by
    the speed factor, multiplied exactly by the tick rate and rounded up."""
    return ceil(Fraction(seconds) / Fraction(speed_factor) * TICK_RATE)


def default_rounding(value):
    """F-FIX.004: the nearest whole number; of two at the same distance, the
    one farther from 0."""
    value = Fraction(value)
    below = value.numerator // value.denominator
    rest = value - below
    if rest > Fraction(1, 2) or (rest == Fraction(1, 2) and value > 0):
        return below + 1
    return below


def to_fixed(value):
    """F-FIX.019: an exact value rounded to a fixed-point number. The values
    of the cases lie far inside the limits of F-FIX.018."""
    return from_raw(default_rounding(Fraction(value) / SMALLEST_UNIT))


def ticks_of_computed_scaled_duration(seconds, speed_factor):
    """F-SETUP.019 (b) and F-TICK.003 (b): the fixed-point duration is divided
    by the number of the speed factor (F-FIX.006), and the quotient times the
    tick rate is rounded by the default rounding."""
    factor = to_fixed(speed_factor)  # F-FIX.009 or F-FIX.020: exact for the four factors
    quotient = to_fixed(Fraction(seconds) / factor)
    return max(default_rounding(quotient * TICK_RATE), 0)


# ----------------------------------------------------------------------
# Rules of E1-resources.md
# ----------------------------------------------------------------------

FOOD, TIMBER, STONE, METAL, CRYSTALS = "food", "timber", "stone", "metal", "crystals"
ORDINARY = [FOOD, TIMBER, STONE, METAL]  # E-RES.001, in the order of E-RES.013

CITY_CENTER, GRANARY, LUMBER_MILL, QUARRY, MINE = "city center", "granary", "lumber mill", "quarry", "mine"
TIME_TOWER, UNIVERSITY = "time tower", "university"

# E-RES.003: the ordinary resources that each storing building type stores.
STORES = {
    CITY_CENTER: [FOOD, TIMBER, STONE, METAL],
    GRANARY: [FOOD],
    LUMBER_MILL: [TIMBER],
    QUARRY: [STONE],
    MINE: [METAL],
}


def load():
    """E-RES.002: a load of a resource."""
    return param("worker.load.resource_amount")


def storage_maximum(kind, resource):
    """E-RES.006: the storage maximum of a resource building, or the bare
    minimum of a city center."""
    if kind == CITY_CENTER:
        return param("storage.city_center.amount_min")
    return {
        GRANARY: param("storage.granary.amount_max"),
        LUMBER_MILL: param("storage.lumber_mill.amount_max"),
        QUARRY: param("storage.quarry.amount_max"),
        MINE: param("storage.mine.amount_max"),
    }[kind]


class Building:
    """A building that the building probe creates (section 9, probe (a))."""

    def __init__(self, identifier, kind, player=0, complete=True, stock=None, crystals_full=False):
        self.identifier = identifier
        self.kind = kind
        self.player = player
        self.complete = complete
        self.destroyed = False
        self.crystals_full = crystals_full  # probe (d)
        # E-RES.005: a storing building has `storage.stock`, with one entry of
        # 0 for each ordinary resource it stores; another building has none.
        self.has_stock = kind in STORES
        self.stock = {resource: Fraction(0) for resource in STORES.get(kind, [])}
        for resource, amount in (stock or {}).items():
            self.stock[resource] = Fraction(amount)

    def stores(self, resource):
        return resource in self.stock

    def room(self, resource):
        """E-RES.007."""
        return max(storage_maximum(self.kind, resource) - self.stock[resource], Fraction(0))

    def full(self, resource):
        """E-RES.007."""
        return self.room(resource) == 0


def usable(building, player):
    """E-RES.004."""
    return building.player == player and building.complete and not building.destroyed


def usable_storing(buildings, player, resource):
    """E-RES.004 and E-RES.008: in ascending order of the identifiers."""
    return [
        building
        for building in sorted(buildings, key=lambda b: b.identifier)
        if usable(building, player) and building.stores(resource)
    ]


def player_stock(buildings, player, resource):
    """E-RES.008."""
    return sum((b.stock[resource] for b in usable_storing(buildings, player, resource)), Fraction(0))


def player_storage(buildings, player, resource):
    """E-RES.008."""
    return sum((storage_maximum(b.kind, resource) for b in usable_storing(buildings, player, resource)), Fraction(0))


def storage_full(buildings, player, resource):
    """E-RES.009."""
    return all(b.full(resource) for b in usable_storing(buildings, player, resource))


def drop_off_buildings(buildings, worker_player, resource):
    """E-RES.010."""
    if resource != CRYSTALS:
        return [b for b in usable_storing(buildings, worker_player, resource) if not b.full(resource)]
    towers = [b for b in buildings if b.kind == TIME_TOWER and usable(b, worker_player)]
    if towers:
        return [b for b in towers if not b.crystals_full]
    centers = [b for b in buildings if b.kind == CITY_CENTER and usable(b, worker_player)]
    return [b for b in centers if not b.crystals_full]


def drop_off_target(buildings, worker_player, resource, routes):
    """E-RES.011: `routes` maps a building identifier to its drop-off
    distance; a building that it does not hold has no route. 0 is no target."""
    reachable = [b for b in drop_off_buildings(buildings, worker_player, resource) if b.identifier in routes]
    if not reachable:
        return 0
    return min(reachable, key=lambda b: (routes[b.identifier], b.identifier)).identifier


def delivery(buildings, worker_player, building, resource, amount):
    """E-RES.012: returns the stored amount and the amount given back."""
    amount = max(Fraction(amount), Fraction(0))  # a number below 0 is 0
    if building in drop_off_buildings(buildings, worker_player, resource):
        stored = min(amount, building.room(resource))
    else:
        stored = Fraction(0)
    if stored:
        building.stock[resource] += stored
    return stored, amount - stored


def payment(buildings, player, amounts):
    """E-RES.013: returns 1 if the payment is covered, 0 otherwise."""
    # A number below 0 counts as 0 for the whole payment.
    amounts = {resource: max(Fraction(amount), Fraction(0)) for resource, amount in amounts.items()}
    for resource, amount in amounts.items():
        if player_stock(buildings, player, resource) < Fraction(amount):
            return 0
    for resource in ORDINARY:
        if resource not in amounts:
            continue
        left = Fraction(amounts[resource])
        for building in usable_storing(buildings, player, resource):
            taken = min(building.stock[resource], left)
            building.stock[resource] -= taken
            left -= taken
    return 1


def destruction(building):
    """E-RES.014, and the destruction of the probe: the building stays a thing."""
    building.destroyed = True
    for resource in building.stock:
        building.stock[resource] = Fraction(0)


MAP_WIDTH, MAP_HEIGHT = 3, 2  # the terrain match of W1-terrain.md


def forage_after_setup(sources=(), amounts=None):
    """E-RES.015, then the foraging probe (g) with E-RES.016."""
    food = {(x, y): Fraction(0) for y in range(MAP_HEIGHT) for x in range(MAP_WIDTH)}
    for cell in sources:
        food[cell] = param("wild_source.foraging.amount")
    for cell, amount in (amounts or {}).items():
        food[cell] = Fraction(amount)
    return food


def gathering(food, cell):
    """E-RES.017: returns the amount taken."""
    if cell not in food:  # a cell outside the map (W-TERRAIN.019)
        return Fraction(0)
    taken = min(load(), food[cell])
    food[cell] -= taken
    return taken


def ticks_of_partial_gathering(load_time, taken, speed_factor):
    """E-RES.022: the gathering time of one load times the amount taken,
    divided by a load, rounded to a fixed-point number (F-FIX.019), then
    converted by F-SETUP.019 (b)."""
    seconds = to_fixed(Fraction(load_time) * Fraction(taken) / load())
    return ticks_of_computed_scaled_duration(seconds, speed_factor)


def as_amount(value):
    """E-RES.002: a parameter read as an amount. A whole number is converted
    by F-FIX.020 and a decimal text by F-FIX.009; the values of the cases are
    whole multiples of the smallest unit, so both conversions are exact."""
    raw(value)  # fails if the value is no fixed-point number
    return Fraction(value)


def build_fails(changes):
    """E-RES.021."""
    if as_amount(param("worker.load.resource_amount", changes)) <= 0:
        return 1
    for identifier in (
        "storage.granary.amount_max",
        "storage.lumber_mill.amount_max",
        "storage.quarry.amount_max",
        "storage.mine.amount_max",
        "storage.city_center.amount_min",
        "wild_source.foraging.amount",
    ):
        if as_amount(param(identifier, changes)) < 0:
            return 1
    for identifier in ("wild_source.foraging.load_time", "wild_source.wild_forest.load_time"):
        # the exact value of the decimal text
        if param(identifier, changes) < 0:
            return 1
    return 0


# ----------------------------------------------------------------------
# W1-terrain.md: the terrain elevation of a cell of the terrain match
# (W-TERRAIN.006, W-TERRAIN.009, W-TERRAIN.012 to W-TERRAIN.014)
# ----------------------------------------------------------------------

LEVEL_MIN = int(param("terrain.level.min"))
LEVEL_MAX = int(param("terrain.level.max"))


def flat_columns():
    """W-TERRAIN.006: ground from the lowest level to level 0, open above."""
    return {
        (x, y): {level: level <= 0 for level in range(LEVEL_MIN, LEVEL_MAX + 1)}
        for y in range(MAP_HEIGHT)
        for x in range(MAP_WIDTH)
    }


def elevation(column):
    """W-TERRAIN.009: the level of the highest ground cube."""
    ground = [level for level, solid in column.items() if solid]
    return max(ground) if ground else LEVEL_MIN - 1


def terrain_operation(columns, food, changes):
    """Applies one removal, addition of soil or move, and E-RES.020.
    `changes` lists (cell, level, solid) in the order of the operation."""
    before = {cell: elevation(columns[cell]) for cell, _, _ in changes}
    for cell, level, solid in changes:
        columns[cell][level] = solid
    for cell in before:
        if elevation(columns[cell]) != before[cell]:
            food[cell] = Fraction(0)


# ----------------------------------------------------------------------
# The cases
# ----------------------------------------------------------------------


def case_1_and_2():
    buildings = [
        Building(1, CITY_CENTER),
        Building(2, GRANARY),
        Building(3, LUMBER_MILL),
        Building(4, QUARRY),
        Building(5, MINE),
        Building(6, UNIVERSITY),
    ]
    by_id = {b.identifier: b for b in buildings}
    for identifier in range(1, 7):
        show(1, f"stock_entries_{identifier}", len(by_id[identifier].stock))
    show(1, "has_stock_1", int(by_id[1].has_stock))
    show(1, "has_stock_6", int(by_id[6].has_stock))
    show(1, "stores_food_2", int(by_id[2].stores(FOOD)))
    show(1, "stores_timber_3", int(by_id[3].stores(TIMBER)))
    show(1, "stores_stone_4", int(by_id[4].stores(STONE)))
    show(1, "stores_metal_5", int(by_id[5].stores(METAL)))
    show(1, "stores_food_3", int(by_id[3].stores(FOOD)))
    show(1, "stock_food_1", by_id[1].stock[FOOD])
    show(1, "stock_metal_1", by_id[1].stock[METAL])
    for resource in ORDINARY:
        show(2, f"max_{resource}_1", storage_maximum(CITY_CENTER, resource))
    show(2, "max_food_2", storage_maximum(GRANARY, FOOD))
    show(2, "max_timber_3", storage_maximum(LUMBER_MILL, TIMBER))
    show(2, "max_stone_4", storage_maximum(QUARRY, STONE))
    show(2, "max_metal_5", storage_maximum(MINE, METAL))


def case_3():
    buildings = [
        Building(1, CITY_CENTER, stock={FOOD: 12, TIMBER: 3}),
        Building(2, GRANARY, stock={FOOD: 150}),
        Building(3, GRANARY, stock={FOOD: 40}),
        Building(4, LUMBER_MILL, stock={TIMBER: 60}),
        Building(5, CITY_CENTER, player=1, stock={FOOD: 7}),
    ]
    show(3, "stock_food_player_0", player_stock(buildings, 0, FOOD))
    show(3, "storage_food_player_0", player_storage(buildings, 0, FOOD))
    show(3, "stock_timber_player_0", player_stock(buildings, 0, TIMBER))
    show(3, "storage_timber_player_0", player_storage(buildings, 0, TIMBER))
    show(3, "stock_stone_player_0", player_stock(buildings, 0, STONE))
    show(3, "storage_stone_player_0", player_storage(buildings, 0, STONE))
    show(3, "storage_metal_player_0", player_storage(buildings, 0, METAL))
    show(3, "stock_food_player_1", player_stock(buildings, 1, FOOD))
    show(3, "storage_food_player_1", player_storage(buildings, 1, FOOD))


def case_4():
    buildings = []
    show(4, "stock_stone_player_1", player_stock(buildings, 1, STONE))
    show(4, "storage_food_player_0", player_storage(buildings, 0, FOOD))
    show(4, "storage_full_food_player_0", int(storage_full(buildings, 0, FOOD)))


def case_5():
    maximum = storage_maximum(GRANARY, FOOD)
    buildings = [
        Building(1, GRANARY, stock={FOOD: maximum}),
        Building(2, GRANARY, stock={FOOD: maximum - SMALLEST_UNIT}),
        Building(3, GRANARY, stock={FOOD: maximum + SMALLEST_UNIT}),
    ]
    assert raw(buildings[1].stock[FOOD]) == 858993459199
    assert raw(buildings[2].stock[FOOD]) == 858993459201
    show(5, "room_food_1", buildings[0].room(FOOD))
    show(5, "full_food_1", int(buildings[0].full(FOOD)))
    show(5, "room_food_2_raw", raw(buildings[1].room(FOOD)))
    show(5, "full_food_2", int(buildings[1].full(FOOD)))
    show(5, "room_food_3", buildings[2].room(FOOD))
    show(5, "full_food_3", int(buildings[2].full(FOOD)))


def case_6():
    buildings = [
        Building(1, CITY_CENTER, stock={FOOD: 20, TIMBER: 4}),
        Building(2, GRANARY, stock={FOOD: 200}),
        Building(3, QUARRY, stock={STONE: 120}),
        Building(4, GRANARY, player=1, stock={FOOD: 199}),
    ]
    for resource in ORDINARY:
        show(6, f"storage_full_{resource}_player_0", int(storage_full(buildings, 0, resource)))
    show(6, "storage_full_food_player_1", int(storage_full(buildings, 1, FOOD)))
    show(6, "storage_full_timber_player_1", int(storage_full(buildings, 1, TIMBER)))


def case_7():
    buildings = [
        Building(1, CITY_CENTER, stock={FOOD: 5}),
        Building(2, GRANARY, complete=False),
        Building(3, GRANARY, player=None, stock={FOOD: 50}),
        Building(4, GRANARY, player=1),
    ]
    by_id = {b.identifier: b for b in buildings}
    for number, target in enumerate([2, 3, 4, 1], start=1):
        stored, back = delivery(buildings, 0, by_id[target], FOOD, 10)
        show(7, f"stored_{number}", stored)
        show(7, f"given_back_{number}", back)
    show(7, "stock_food_1", by_id[1].stock[FOOD])
    show(7, "stock_food_2", by_id[2].stock[FOOD])
    show(7, "stock_food_3", by_id[3].stock[FOOD])
    show(7, "stock_food_player_0", player_stock(buildings, 0, FOOD))
    show(7, "storage_food_player_0", player_storage(buildings, 0, FOOD))


def case_8():
    buildings = [
        Building(1, CITY_CENTER),
        Building(2, GRANARY),
        Building(3, GRANARY),
        Building(4, GRANARY, player=1),
        Building(5, LUMBER_MILL, complete=False),
    ]
    routes = {1: 12, 2: 8, 3: 8, 4: 2, 5: 3}
    show(8, "target_food_worker_6", drop_off_target(buildings, 0, FOOD, routes))
    show(8, "target_timber_worker_6", drop_off_target(buildings, 0, TIMBER, routes))
    show(8, "target_stone_worker_6", drop_off_target(buildings, 0, STONE, routes))


def case_9():
    buildings = [
        Building(1, CITY_CENTER, stock={FOOD: 20}),
        Building(2, GRANARY, stock={FOOD: 200}),
        Building(3, GRANARY, stock={FOOD: 100}),
    ]
    routes = {1: 3, 2: 5, 3: 9}
    show(9, "target_food_worker_4", drop_off_target(buildings, 0, FOOD, routes))
    show(9, "target_timber_worker_4", drop_off_target(buildings, 0, TIMBER, routes))


def case_10():
    buildings = [Building(1, CITY_CENTER), Building(2, GRANARY)]
    routes_3 = {2: 40}
    routes_4 = {}
    show(10, "target_food_worker_3", drop_off_target(buildings, 0, FOOD, routes_3))
    show(10, "target_timber_worker_3", drop_off_target(buildings, 0, TIMBER, routes_3))
    show(10, "target_food_worker_4", drop_off_target(buildings, 1, FOOD, routes_4))


def case_11():
    buildings = [
        Building(1, CITY_CENTER),
        Building(2, TIME_TOWER),
        Building(3, TIME_TOWER, complete=False),
        Building(4, CITY_CENTER, player=1),
        Building(5, TIME_TOWER, player=1, complete=False),
    ]
    show(11, "target_crystals_worker_6", drop_off_target(buildings, 0, CRYSTALS, {1: 3, 2: 10, 3: 6}))
    show(11, "target_crystals_worker_7", drop_off_target(buildings, 1, CRYSTALS, {4: 5, 5: 2}))


def case_12():
    buildings = [Building(1, CITY_CENTER), Building(2, TIME_TOWER, crystals_full=True)]
    routes = {1: 3, 2: 10}
    show(12, "target_crystals_worker_3", drop_off_target(buildings, 0, CRYSTALS, routes))
    show(12, "target_food_worker_3", drop_off_target(buildings, 0, FOOD, routes))


def case_13():
    base = Fraction(190)
    buildings = [
        Building(1, GRANARY, stock={FOOD: base}),
        Building(2, GRANARY, stock={FOOD: base + SMALLEST_UNIT}),
        Building(3, GRANARY, stock={FOOD: base - SMALLEST_UNIT}),
    ]
    assert raw(buildings[1].stock[FOOD]) == 816043786241
    assert raw(buildings[2].stock[FOOD]) == 816043786239
    stored, back = delivery(buildings, 0, buildings[0], FOOD, load())
    show(13, "stored_1", stored)
    show(13, "given_back_1", back)
    show(13, "stock_food_1", buildings[0].stock[FOOD])
    stored, back = delivery(buildings, 0, buildings[1], FOOD, load())
    show(13, "stored_2_raw", raw(stored))
    show(13, "given_back_2_raw", raw(back))
    show(13, "stock_food_2", buildings[1].stock[FOOD])
    stored, back = delivery(buildings, 0, buildings[2], FOOD, load())
    show(13, "stored_3", stored)
    show(13, "given_back_3", back)
    show(13, "stock_food_3_raw", raw(buildings[2].stock[FOOD]))


def case_14():
    buildings = [Building(1, CITY_CENTER), Building(2, GRANARY, stock={FOOD: 196})]
    routes = {1: 9, 2: 4}
    show(14, "target_food_reading_1", drop_off_target(buildings, 0, FOOD, routes))
    stored, back = delivery(buildings, 0, buildings[1], FOOD, 10)
    show(14, "stored_1", stored)
    show(14, "given_back_1", back)
    show(14, "target_food_reading_2", drop_off_target(buildings, 0, FOOD, routes))
    stored, back = delivery(buildings, 0, buildings[0], FOOD, 6)
    show(14, "stored_2", stored)
    show(14, "given_back_2", back)
    show(14, "stock_food_1", buildings[0].stock[FOOD])
    show(14, "stock_food_2", buildings[1].stock[FOOD])


def case_15():
    buildings = [
        Building(1, CITY_CENTER, stock={FOOD: 15, TIMBER: 8}),
        Building(2, GRANARY, stock={FOOD: 100}),
        Building(3, GRANARY, stock={FOOD: 40}),
        Building(4, GRANARY, complete=False, stock={FOOD: 30}),
    ]
    show(15, "covered_1", payment(buildings, 0, {FOOD: 50}))
    show(15, "covered_2", payment(buildings, 0, {FOOD: 120, TIMBER: 8}))
    for identifier in range(1, 5):
        show(15, f"stock_food_{identifier}", buildings[identifier - 1].stock[FOOD])
    show(15, "stock_timber_1", buildings[0].stock[TIMBER])
    show(15, "stock_food_player_0", player_stock(buildings, 0, FOOD))


def case_16():
    buildings = [Building(1, GRANARY, stock={FOOD: 60}), Building(2, GRANARY, player=1, stock={FOOD: 60})]
    above = Fraction(60) + SMALLEST_UNIT
    below = Fraction(60) - SMALLEST_UNIT
    assert raw(above) == 257698037761 and raw(below) == 257698037759
    show(16, "covered_1", payment(buildings, 0, {FOOD: above}))
    show(16, "covered_2", payment(buildings, 0, {FOOD: 60}))
    show(16, "covered_3", payment(buildings, 1, {FOOD: below}))
    show(16, "stock_food_1", buildings[0].stock[FOOD])
    show(16, "stock_food_2_raw", raw(buildings[1].stock[FOOD]))


def case_17():
    buildings = [Building(1, CITY_CENTER, stock={FOOD: 20, TIMBER: 5})]
    show(17, "covered_1", payment(buildings, 0, {FOOD: 10, TIMBER: 10}))
    show(17, "covered_2", payment(buildings, 0, {FOOD: 10, TIMBER: 5}))
    show(17, "stock_food_1", buildings[0].stock[FOOD])
    show(17, "stock_timber_1", buildings[0].stock[TIMBER])


def case_18():
    buildings = [Building(1, GRANARY, stock={FOOD: 120}), Building(2, GRANARY, stock={FOOD: 30})]
    destruction(buildings[0])
    show(18, "stock_food_1", buildings[0].stock[FOOD])
    show(18, "stock_food_player_0", player_stock(buildings, 0, FOOD))
    show(18, "storage_food_player_0", player_storage(buildings, 0, FOOD))
    show(18, "target_food_worker_3", drop_off_target(buildings, 0, FOOD, {1: 2, 2: 8}))


def case_19():
    food = forage_after_setup(sources=[(1, 0)])
    show(19, "forage_food_1_0", food[(1, 0)])
    show(19, "forage_food_0_0", food[(0, 0)])
    show(19, "forage_food_2_1", food[(2, 1)])
    show(19, "foraging_sources", sum(1 for amount in food.values() if amount > 0))


def case_20():
    food = forage_after_setup(sources=[(1, 0)])
    cells = [(1, 0), (1, 0), (1, 0), (1, 0), (5, 5)]
    for number, cell in enumerate(cells, start=1):
        show(20, f"taken_{number}", gathering(food, cell))
    show(20, "forage_food_1_0", food[(1, 0)])
    show(20, "stock_food_player_0", player_stock([], 0, FOOD))


def case_21():
    amount = load()
    food = forage_after_setup(
        amounts={(0, 0): amount, (1, 0): amount + SMALLEST_UNIT, (2, 0): amount - SMALLEST_UNIT}
    )
    assert raw(food[(1, 0)]) == 42949672961 and raw(food[(2, 0)]) == 42949672959
    show(21, "taken_1", gathering(food, (0, 0)))
    show(21, "forage_food_0_0", food[(0, 0)])
    show(21, "taken_2", gathering(food, (1, 0)))
    show(21, "forage_food_1_0_raw", raw(food[(1, 0)]))
    show(21, "taken_3_raw", raw(gathering(food, (2, 0))))
    show(21, "forage_food_2_0", food[(2, 0)])
    show(21, "foraging_sources", sum(1 for amount in food.values() if amount > 0))


def case_22():
    speeds = {
        "first": param("match.speed.first_factor"),
        "second": param("match.speed.second_factor"),
        "fourth": param("match.speed.fourth_factor"),
    }
    for speed, factor in speeds.items():
        show(22, f"ticks_food_{speed}", ticks_of_scaled_duration(param("wild_source.foraging.load_time"), factor))
        show(22, f"ticks_timber_{speed}", ticks_of_scaled_duration(param("wild_source.wild_forest.load_time"), factor))
    changed = param("wild_source.foraging.load_time", {"wild_source.foraging.load_time": "10.01"})
    show(22, "ticks_food_first_with_load_time_with_point", ticks_of_scaled_duration(changed, speeds["first"]))


def case_23():
    columns = flat_columns()
    food = forage_after_setup(amounts={cell: 25 for cell in columns})
    terrain_operation(columns, food, [((0, 0), 0, False)])  # removal
    terrain_operation(columns, food, [((1, 0), -3, False)])  # removal below the surface
    terrain_operation(columns, food, [((2, 0), 1, True)])  # addition of soil
    terrain_operation(columns, food, [((1, 1), 1, True), ((0, 1), 0, False)])  # move
    terrain_operation(columns, food, [((1, 0), -3, True)])  # addition of soil below the surface
    terrain_operation(columns, food, [((0, 0), 0, True), ((2, 1), -2, False)])  # move that changes one cell
    for cell in [(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (2, 1)]:
        show(23, f"forage_food_{cell[0]}_{cell[1]}", food[cell])


def case_24():
    show(24, "build_failures", build_fails({}))
    unit_text = decimal_text(SMALLEST_UNIT)
    values = {"below_0": "-" + unit_text, "0": "0", "above_0": unit_text}
    entries = {
        "load": "worker.load.resource_amount",
        "granary_max": "storage.granary.amount_max",
        "lumber_mill_max": "storage.lumber_mill.amount_max",
        "quarry_max": "storage.quarry.amount_max",
        "mine_max": "storage.mine.amount_max",
        "city_center_min": "storage.city_center.amount_min",
        "foraging_amount": "wild_source.foraging.amount",
        "foraging_load_time": "wild_source.foraging.load_time",
        "wild_forest_load_time": "wild_source.wild_forest.load_time",
    }
    for short, identifier in entries.items():
        for suffix, text in values.items():
            show(24, f"build_failures_with_{short}_{suffix}", build_fails({identifier: text}))


def case_25():
    buildings = [Building(1, GRANARY, stock={FOOD: 100})]
    amounts = [-SMALLEST_UNIT, Fraction(0), SMALLEST_UNIT]
    assert raw(amounts[0]) == -1 and raw(amounts[2]) == 1
    for number, amount in enumerate(amounts, start=1):
        stored, back = delivery(buildings, 0, buildings[0], FOOD, amount)
        if number == 3:
            show(25, f"stored_{number}_raw", raw(stored))
        else:
            show(25, f"stored_{number}", stored)
        show(25, f"given_back_{number}", back)
    show(25, "stock_food_1_raw", raw(buildings[0].stock[FOOD]))


def case_26():
    buildings = [Building(1, CITY_CENTER, stock={FOOD: 15})]
    for number, amount in enumerate([-SMALLEST_UNIT, Fraction(0), SMALLEST_UNIT], start=1):
        show(26, f"covered_{number}", payment(buildings, 0, {FOOD: amount}))
    show(26, "stock_food_1_raw", raw(buildings[0].stock[FOOD]))


def case_27():
    buildings = [
        Building(1, GRANARY, stock={FOOD: 30}),
        Building(2, CITY_CENTER, stock={FOOD: 20}),
        Building(3, GRANARY, stock={FOOD: 50}),
    ]
    show(27, "covered_1", payment(buildings, 0, {FOOD: 40}))
    for identifier in range(1, 4):
        show(27, f"stock_food_{identifier}", buildings[identifier - 1].stock[FOOD])


def case_28():
    first = param("match.speed.first_factor")
    second = param("match.speed.second_factor")
    food_time = param("wild_source.foraging.load_time")
    timber_time = param("wild_source.wild_forest.load_time")
    below_load = load() - SMALLEST_UNIT
    assert raw(below_load) == 42949672959
    show(28, "ticks_food_part_first", ticks_of_partial_gathering(food_time, 5, first))
    show(28, "ticks_timber_part_first", ticks_of_partial_gathering(timber_time, 5, first))
    show(28, "ticks_food_none_first", ticks_of_partial_gathering(food_time, 0, first))
    show(28, "ticks_food_below_load_first", ticks_of_partial_gathering(food_time, below_load, first))
    show(28, "ticks_food_part_second", ticks_of_partial_gathering(food_time, 5, second))


case_1_and_2()
case_3()
case_4()
case_5()
case_6()
case_7()
case_8()
case_9()
case_10()
case_11()
case_12()
case_13()
case_14()
case_15()
case_16()
case_17()
case_18()
case_19()
case_20()
case_21()
case_22()
case_23()
case_24()
case_25()
case_26()
case_27()
case_28()
