"""Expected numbers of the tests of W1-terrain.md."""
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
LARGEST = 2 ** (BITS - 1) - 1
# F-FIX.002: the smallest unit of a fixed-point number.
SMALLEST_UNIT = Fraction(1, 2 ** int(param("sim.fixed.fraction_bit_count")))


def limit(value):
    """F-FIX.018: a whole number above the largest whole number is replaced by it."""
    return min(value, LARGEST)


def has_decimal_point(text):
    """F-FIX.021: a decimal text with a decimal point is not read as a whole number."""
    return "." in text


# ----------------------------------------------------------------------
# Materials and surface conditions, written as numbers (section 9)
# ----------------------------------------------------------------------

SOIL, STONE, METAL_ORE, TIME_CRYSTAL, OPEN = 0, 1, 2, 3, 4
ORDINARY, FARMLAND, MUD = 0, 1, 2


# ----------------------------------------------------------------------
# Rules of W1-terrain.md
# ----------------------------------------------------------------------


def level_limits(lowest=None, highest=None):
    """W-TERRAIN.001: the lowest and the highest level, from the parameter file of the build."""
    low = param("terrain.level.min") if lowest is None else Fraction(lowest)
    high = param("terrain.level.max") if highest is None else Fraction(highest)
    return int(low), int(high)


def level_count(lowest, highest):
    """W-TERRAIN.001: the count of levels."""
    return highest - lowest + 1


def build_fails_for_levels(lowest_text, highest_text):
    """W-TERRAIN.002"""
    if has_decimal_point(lowest_text) or has_decimal_point(highest_text):
        return 1
    if Fraction(lowest_text) > 0:
        return 1
    if Fraction(highest_text) < 0:
        return 1
    return 0


def depth(z):
    """W-TERRAIN.003"""
    return -z if z < 0 else 0


def short_odd_rows(map_kind, player_count):
    """W-TERRAIN.024: shorter odd rows on a symmetric map whose player count is not two.

    Match setup accepts a symmetric map for two and for four players only (Q-W1-007),
    so in a match this is a symmetric map for four players."""
    return map_kind == "symmetric" and player_count != 2


def cell_coordinates(width, height, short=False):
    """W-TERRAIN.005: the cells row by row; an odd row holds one cell fewer if short is true."""
    return [
        (x, y)
        for y in range(height)
        for x in range(width)
        if not (short and y % 2 == 1 and x == width - 1)
    ]


# Starting value of the cases: map.size.side_max of the setup test parameter file
# (section 9 of F3-parameters-match-setup.md), which the terrain test parameter file keeps.
SIDE_MAX_OF_TEST_FILE = 256


def in_coordinate_range(x, y, side_max=SIDE_MAX_OF_TEST_FILE):
    """W-TERRAIN.020: the coordinate range, from 0 minus side_max to side_max."""
    return -side_max <= x <= side_max and -side_max <= y <= side_max


def axial(x, y):
    """W-TERRAIN.020: q is x minus the whole quotient of y and two (rounded down); r is y; exact."""
    assert in_coordinate_range(x, y), (x, y)
    return x - (y // 2), y


# W-TERRAIN.021: east, west, upper right, upper left, lower right, lower left, in (q, r).
NEIGHBOUR_STEPS = ((1, 0), (-1, 0), (1, -1), (0, -1), (0, 1), (-1, 1))


def neighbouring_positions(x, y):
    """W-TERRAIN.021: the six neighbouring positions, in column and row numbers."""
    if y % 2 == 0:
        offsets = ((1, 0), (-1, 0), (0, -1), (-1, -1), (0, 1), (-1, 1))
    else:
        offsets = ((1, 0), (-1, 0), (1, -1), (0, -1), (1, 1), (0, 1))
    positions = [(x + dx, y + dy) for dx, dy in offsets]
    # The same positions follow from the axial differences.
    q, r = axial(x, y)
    for (px, py), (dq, dr) in zip(positions, NEIGHBOUR_STEPS):
        assert axial(px, py) == (q + dq, r + dr)
    return positions


def squared_centre_distance(a, b):
    """W-TERRAIN.022: dq*dq + dq*dr + dr*dr, exact."""
    qa, ra = axial(*a)
    qb, rb = axial(*b)
    dq, dr = qb - qa, rb - ra
    return dq * dq + dq * dr + dr * dr


def within_radius(a, b, radius):
    """W-TERRAIN.023: at most the exact square of the radius; no cell for a radius below 0."""
    radius = Fraction(radius)
    if radius < 0:
        return 0
    return 1 if squared_centre_distance(a, b) <= radius * radius else 0


class Cell:
    """The state entries of one cell, with the starting values of W-TERRAIN.006."""

    def __init__(self, lowest, highest):
        self.lowest = lowest
        self.highest = highest
        # W-TERRAIN.007: the entry at position z minus the lowest level.
        self.material = [SOIL if lowest + i <= 0 else OPEN for i in range(highest - lowest + 1)]
        self.rubble = {}
        self.fertility = Fraction(1)
        self.timber = Fraction(0)
        self.condition = ORDINARY

    def get(self, z):
        """W-TERRAIN.007"""
        return self.material[z - self.lowest]

    def set(self, z, material):
        """W-TERRAIN.007"""
        self.material[z - self.lowest] = material

    def column(self, materials_by_level):
        """The column probe: the case states the material of every level."""
        for z in range(self.lowest, self.highest + 1):
            self.set(z, materials_by_level(z))

    def count(self, material):
        return sum(1 for m in self.material if m == material)

    def ground_count(self):
        """W-TERRAIN.008: every prism that is not open space is a ground prism."""
        return sum(1 for m in self.material if m != OPEN)

    def elevation(self):
        """W-TERRAIN.009: the level of the highest ground prism, or the lowest level minus 1."""
        for z in range(self.highest, self.lowest - 1, -1):
            if self.get(z) != OPEN:
                return z
        return self.lowest - 1


class Terrain:
    """The cells of a map, created by W-TERRAIN.005."""

    def __init__(self, width=3, height=2, lowest=None, highest=None, map_kind="symmetric", player_count=2):
        self.lowest, self.highest = level_limits(lowest, highest)
        self.width = width
        self.height = height
        self.short = short_odd_rows(map_kind, player_count)
        self.cells = {xy: Cell(self.lowest, self.highest) for xy in cell_coordinates(width, height, self.short)}

    def neighbouring_cells(self, x, y):
        """W-TERRAIN.021: the neighbouring positions that are cells of the map, in order."""
        return [xy for xy in neighbouring_positions(x, y) if xy in self.cells]

    def cell(self, x, y):
        return self.cells[(x, y)]

    def holds(self, x, y, z):
        """W-TERRAIN.019: the prism of a cell of the map at one of the levels."""
        return (x, y) in self.cells and self.lowest <= z <= self.highest

    def total(self, material):
        return sum(cell.count(material) for cell in self.cells.values())

    def give_record(self, x, y, z, stone, metal):
        """W-TERRAIN.011; W-TERRAIN.019 for a prism that the terrain does not hold."""
        if not self.holds(x, y, z):
            return
        cell = self.cell(x, y)
        if cell.get(z) == OPEN:
            return
        stone = max(Fraction(stone), Fraction(0))
        metal = max(Fraction(metal), Fraction(0))
        if z in cell.rubble:
            old_stone, old_metal = cell.rubble[z]
            cell.rubble[z] = (old_stone + stone, old_metal + metal)
        else:
            cell.rubble[z] = (stone, metal)

    def surface_change(self, cells_before):
        """W-TERRAIN.016: for each cell whose terrain elevation changed."""
        for (x, y), before in cells_before.items():
            cell = self.cell(x, y)
            if cell.elevation() != before:
                cell.timber = Fraction(0)
                cell.condition = ORDINARY

    def remove(self, x, y, z):
        """W-TERRAIN.012; W-TERRAIN.019 for a prism that the terrain does not hold."""
        if not self.holds(x, y, z):
            return
        cell = self.cell(x, y)
        if cell.get(z) == OPEN:
            return
        before = {(x, y): cell.elevation()}
        # The entry of a rubble prism is removed before the material changes.
        cell.rubble.pop(z, None)
        cell.set(z, OPEN)
        self.surface_change(before)

    def add_soil(self, x, y, z):
        """W-TERRAIN.013; W-TERRAIN.019 for a prism that the terrain does not hold."""
        if not self.holds(x, y, z):
            return
        cell = self.cell(x, y)
        if cell.get(z) != OPEN:
            return
        before = {(x, y): cell.elevation()}
        # An entry at the level of the open prism is removed first.
        cell.rubble.pop(z, None)
        cell.set(z, SOIL)
        self.surface_change(before)

    def move(self, a, b):
        """W-TERRAIN.014: a and b are (x, y, z); W-TERRAIN.019 for a prism that the terrain does not hold."""
        if not self.holds(*a) or not self.holds(*b):
            return
        source = self.cell(a[0], a[1])
        target = self.cell(b[0], b[1])
        if source.get(a[2]) == OPEN or target.get(b[2]) != OPEN:
            return
        before = {(a[0], a[1]): source.elevation(), (b[0], b[1]): target.elevation()}
        # (a) An entry at the level of the open prism B is removed.
        target.rubble.pop(b[2], None)
        # (b) The record of a rubble prism A goes to B.
        if a[2] in source.rubble:
            target.rubble[b[2]] = source.rubble.pop(a[2])
        # (c) The material of A goes to B, and A becomes open space.
        target.set(b[2], source.get(a[2]))
        source.set(a[2], OPEN)
        self.surface_change(before)


def deposit_size(z, surface_amount=None, depth_factor=None):
    """W-TERRAIN.017: exact power and product, rounded down, then limited."""
    amount = param("deposit.size.surface_amount") if surface_amount is None else Fraction(surface_amount)
    factor = param("deposit.size.depth_factor") if depth_factor is None else Fraction(depth_factor)
    exact = amount * factor ** depth(z)
    return limit(exact.numerator // exact.denominator)


def build_fails_for_deposits(surface_amount, depth_factor):
    """W-TERRAIN.018"""
    return 1 if Fraction(surface_amount) < 0 or Fraction(depth_factor) < 0 else 0


def level_name(z):
    return f"minus_{-z}" if z < 0 else f"{z}"


# ----------------------------------------------------------------------
# Cases
# ----------------------------------------------------------------------

# Case 1: the levels of a cell
terrain = Terrain()
low, high = terrain.lowest, terrain.highest
show(1, "material_entries", len(terrain.cell(2, 1).material))
show(1, "lowest_prism_level", low)
show(1, "highest_prism_level", high)

# Case 2: other limits of the levels
terrain = Terrain(lowest="-3", highest="5")
show(2, "level_count", level_count(terrain.lowest, terrain.highest))
show(2, "material_entries", len(terrain.cell(2, 1).material))
show(2, "lowest_prism_level", terrain.lowest)
show(2, "highest_prism_level", terrain.highest)
show(2, "soil_prisms_2_1", terrain.cell(2, 1).count(SOIL))
show(2, "open_prisms_2_1", terrain.cell(2, 1).count(OPEN))

# Case 3: the lowest level at its limit
show(3, "build_failures_with_lowest_0", build_fails_for_levels("0", "7"))
show(3, "build_failures_with_lowest_1", build_fails_for_levels("1", "7"))
show(3, "build_failures_with_lowest_minus_1", build_fails_for_levels("-1", "7"))
terrain = Terrain(lowest="0", highest="7")
show(3, "level_count_with_lowest_0", level_count(terrain.lowest, terrain.highest))
show(3, "soil_prisms_2_1_with_lowest_0", terrain.cell(2, 1).count(SOIL))
show(3, "elevation_2_1_with_lowest_0", terrain.cell(2, 1).elevation())

# Case 4: the highest level at its limit
show(4, "build_failures_with_highest_0", build_fails_for_levels("-7", "0"))
show(4, "build_failures_with_highest_minus_1", build_fails_for_levels("-7", "-1"))
show(4, "build_failures_with_highest_1", build_fails_for_levels("-7", "1"))
terrain = Terrain(lowest="-7", highest="0")
show(4, "open_prisms_2_1_with_highest_0", terrain.cell(2, 1).count(OPEN))
show(4, "elevation_2_1_with_highest_0", terrain.cell(2, 1).elevation())

# Case 5: levels with a decimal point
show(5, "build_failures_with_lowest_with_point", build_fails_for_levels("-7.0", "7"))
show(5, "build_failures_with_highest_with_point", build_fails_for_levels("-7", "7.5"))

# Case 6: the depth of a level
for z in (low, -1, 0, 1, high):
    show(6, f"depth_of_level_{level_name(z)}", depth(z))

# Case 7: the width and the height of the map
for suffix, (width, height) in (("", (130, 250)), ("_of_second_match", (250, 130)), ("_of_third_match", (1, 1))):
    cells = cell_coordinates(width, height)
    if suffix == "":
        show(7, "terrain.map_width", width)
        show(7, "terrain.map_height", height)
    else:
        show(7, f"map_width{suffix}", width)
        show(7, f"map_height{suffix}", height)
    show(7, f"cells{suffix}", len(cells))
    show(7, f"highest_column{suffix}", max(x for x, _ in cells))
    show(7, f"highest_row{suffix}", max(y for _, y in cells))

# Case 8: the starting values of a cell
terrain = Terrain()
cell = terrain.cell(2, 1)
show(8, "cells", len(terrain.cells))
show(8, "soil_prisms_2_1", cell.count(SOIL))
show(8, "open_prisms_2_1", cell.count(OPEN))
show(8, "material_2_1_at_minus_1", cell.get(-1))
show(8, "material_2_1_at_0", cell.get(0))
show(8, "material_2_1_at_1", cell.get(1))
show(8, "rubble_entries_2_1", len(cell.rubble))
show(8, "fertility_2_1", cell.fertility)
show(8, "timber_2_1", cell.timber)
show(8, "condition_2_1", cell.condition)
show(8, "elevation_2_1", cell.elevation())
show(8, "soil_prisms", terrain.total(SOIL))
show(8, "stone_prisms", terrain.total(STONE))

# Case 9: materials of the prisms
terrain = Terrain()
cell = terrain.cell(0, 0)
cell.column(lambda z: {-7: STONE, -6: METAL_ORE, -5: TIME_CRYSTAL}.get(z, SOIL if z <= 0 else OPEN))
cell.condition = FARMLAND
cell.rubble[0] = (Fraction(8), Fraction(2))
show(9, "first_material_entry_0_0", cell.material[0])
show(9, "last_material_entry_0_0", cell.material[len(cell.material) - 1])
for z in (-7, -6, -5, -4, 0, 1):
    show(9, f"material_0_0_at_{level_name(z)}", cell.get(z))
show(9, "ground_prisms_0_0", cell.ground_count())
show(9, "open_prisms_0_0", cell.count(OPEN))
show(9, "soil_prisms_0_0", cell.count(SOIL))

# Case 10: the terrain elevation of a cell
terrain = Terrain()
terrain.cell(0, 0).column(lambda z: OPEN if z == -3 or z > 1 else SOIL)
terrain.cell(0, 0).rubble[1] = (Fraction(4), Fraction(0))
terrain.cell(0, 0).condition = MUD
terrain.cell(0, 0).timber = Fraction(3)
terrain.cell(1, 0).column(lambda z: SOIL if z == low else OPEN)
terrain.cell(2, 0).column(lambda z: OPEN)
terrain.cell(0, 1).column(lambda z: SOIL)
terrain.cell(1, 1).column(lambda z: OPEN if z == high else SOIL)
terrain.cell(2, 1).column(lambda z: SOIL if z <= -6 else (STONE if z == 4 else OPEN))
for x, y in ((0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (2, 1)):
    show(10, f"elevation_{x}_{y}", terrain.cell(x, y).elevation())

# Case 11: the record of a rubble prism
terrain = Terrain()
terrain.give_record(0, 0, 0, Fraction(30), Fraction("4.5"))
terrain.give_record(0, 0, 0, Fraction("12.25"), Fraction(0))
terrain.give_record(1, 0, 0, Fraction(7), Fraction(2))
terrain.give_record(2, 0, 3, Fraction(5), Fraction(5))
terrain.give_record(0, 1, -2, Fraction(-6), Fraction(3))
terrain.give_record(1, 0, 0, Fraction(-3), Fraction(1))
terrain.give_record(1, 1, 0, 0 - SMALLEST_UNIT, SMALLEST_UNIT)
terrain.give_record(2, 1, 0, SMALLEST_UNIT, 0 - SMALLEST_UNIT)
show(11, "rubble_entries_0_0", len(terrain.cell(0, 0).rubble))
show(11, "rubble_stone_0_0_at_0", terrain.cell(0, 0).rubble[0][0])
show(11, "rubble_metal_0_0_at_0", terrain.cell(0, 0).rubble[0][1])
show(11, "rubble_stone_1_0_at_0", terrain.cell(1, 0).rubble[0][0])
show(11, "rubble_metal_1_0_at_0", terrain.cell(1, 0).rubble[0][1])
show(11, "rubble_entries_2_0", len(terrain.cell(2, 0).rubble))
show(11, "rubble_stone_0_1_at_minus_2", terrain.cell(0, 1).rubble[-2][0])
show(11, "rubble_metal_0_1_at_minus_2", terrain.cell(0, 1).rubble[-2][1])
show(11, "rubble_stone_1_1_at_0", terrain.cell(1, 1).rubble[0][0])
show(11, "rubble_metal_1_1_at_0", terrain.cell(1, 1).rubble[0][1])
show(11, "rubble_stone_2_1_at_0", terrain.cell(2, 1).rubble[0][0])
show(11, "rubble_metal_2_1_at_0", terrain.cell(2, 1).rubble[0][1])
show(11, "material_0_0_at_0", terrain.cell(0, 0).get(0))
show(11, "elevation_0_0", terrain.cell(0, 0).elevation())

# Case 12: a removal
terrain = Terrain()
first = terrain.cell(0, 0)
first.rubble[0] = (Fraction(9), Fraction(1))
first.condition = FARMLAND
first.timber = Fraction("2.5")
first.fertility = Fraction("0.5")
second = terrain.cell(1, 0)
second.condition = MUD
second.timber = Fraction(1)
second.fertility = Fraction("0.75")
terrain.remove(0, 0, 0)
terrain.remove(1, 0, -3)
terrain.remove(2, 0, 2)
show(12, "material_0_0_at_0", first.get(0))
show(12, "rubble_entries_0_0", len(first.rubble))
show(12, "elevation_0_0", first.elevation())
show(12, "timber_0_0", first.timber)
show(12, "condition_0_0", first.condition)
show(12, "fertility_0_0", first.fertility)
show(12, "material_1_0_at_minus_3", second.get(-3))
show(12, "elevation_1_0", second.elevation())
show(12, "condition_1_0", second.condition)
show(12, "timber_1_0", second.timber)
show(12, "fertility_1_0", second.fertility)
show(12, "open_prisms_2_0", terrain.cell(2, 0).count(OPEN))
show(12, "elevation_2_0", terrain.cell(2, 0).elevation())

# Case 13: removing the last ground prism
terrain = Terrain()
terrain.cell(0, 0).column(lambda z: SOIL if z == low else OPEN)
terrain.cell(1, 0).column(lambda z: STONE if z == low else OPEN)
terrain.remove(0, 0, low)
terrain.remove(1, 0, low)
terrain.remove(2, 0, low)
show(13, "ground_prisms_0_0", terrain.cell(0, 0).ground_count())
show(13, "elevation_0_0", terrain.cell(0, 0).elevation())
show(13, "material_1_0_at_minus_7", terrain.cell(1, 0).get(low))
show(13, "elevation_1_0", terrain.cell(1, 0).elevation())
show(13, "material_2_0_at_minus_7", terrain.cell(2, 0).get(low))
show(13, "ground_prisms_2_0", terrain.cell(2, 0).ground_count())
show(13, "elevation_2_0", terrain.cell(2, 0).elevation())

# Case 14: an addition of soil
terrain = Terrain()
first = terrain.cell(0, 0)
first.condition = MUD
first.timber = Fraction(4)
first.fertility = Fraction("2.5")
second = terrain.cell(1, 0)
second.set(-2, OPEN)
second.condition = FARMLAND
second.timber = Fraction("0.5")
terrain.add_soil(0, 0, 1)
terrain.add_soil(1, 0, -2)
terrain.add_soil(2, 0, 0)
show(14, "material_0_0_at_1", first.get(1))
show(14, "elevation_0_0", first.elevation())
show(14, "condition_0_0", first.condition)
show(14, "timber_0_0", first.timber)
show(14, "fertility_0_0", first.fertility)
show(14, "rubble_entries_0_0", len(first.rubble))
show(14, "material_1_0_at_minus_2", second.get(-2))
show(14, "elevation_1_0", second.elevation())
show(14, "condition_1_0", second.condition)
show(14, "timber_1_0", second.timber)
show(14, "soil_prisms_2_0", terrain.cell(2, 0).count(SOIL))
show(14, "elevation_2_0", terrain.cell(2, 0).elevation())

# Case 15: a move of a prism
terrain = Terrain()
first = terrain.cell(0, 0)
first.column(lambda z: SOIL if z <= 2 else OPEN)
first.rubble[2] = (Fraction(6), Fraction(3))
first.condition = FARMLAND
first.timber = Fraction("1.5")
second = terrain.cell(1, 0)
second.condition = MUD
third = terrain.cell(2, 0)
third.column(lambda z: SOIL if z <= -2 else (STONE if z == 0 else OPEN))
terrain.move((0, 0, 2), (1, 0, 1))
terrain.move((2, 0, 0), (2, 0, -1))
terrain.move((2, 1, 3), (1, 1, 1))
terrain.move((0, 1, 0), (1, 1, 0))
show(15, "material_0_0_at_2", first.get(2))
show(15, "material_1_0_at_1", second.get(1))
show(15, "rubble_entries_0_0", len(first.rubble))
show(15, "rubble_stone_1_0_at_1", second.rubble[1][0])
show(15, "rubble_metal_1_0_at_1", second.rubble[1][1])
show(15, "elevation_0_0", first.elevation())
show(15, "elevation_1_0", second.elevation())
show(15, "condition_0_0", first.condition)
show(15, "timber_0_0", first.timber)
show(15, "condition_1_0", second.condition)
show(15, "material_2_0_at_minus_1", third.get(-1))
show(15, "material_2_0_at_0", third.get(0))
show(15, "elevation_2_0", third.elevation())
show(15, "stone_prisms", terrain.total(STONE))
show(15, "material_1_1_at_1", terrain.cell(1, 1).get(1))
show(15, "material_0_1_at_0", terrain.cell(0, 1).get(0))
show(15, "elevation_0_1", terrain.cell(0, 1).elevation())
show(15, "elevation_1_1", terrain.cell(1, 1).elevation())

# Case 16: the counts of resource prisms
terrain = Terrain()
terrain.cell(0, 0).column(
    lambda z: {-7: STONE, -6: STONE, -5: STONE, -4: METAL_ORE, -3: TIME_CRYSTAL}.get(z, SOIL if z <= 0 else OPEN)
)
terrain.remove(0, 0, -5)
terrain.add_soil(0, 0, -5)
terrain.move((0, 0, 0), (1, 0, 1))
terrain.move((0, 0, -3), (2, 0, 1))
show(16, "stone_prisms", terrain.total(STONE))
show(16, "metal_ore_prisms", terrain.total(METAL_ORE))
show(16, "time_crystal_prisms", terrain.total(TIME_CRYSTAL))
show(16, "soil_prisms", terrain.total(SOIL))
show(16, "open_prisms", terrain.total(OPEN))
show(16, "material_0_0_at_minus_5", terrain.cell(0, 0).get(-5))
show(16, "material_2_0_at_1", terrain.cell(2, 0).get(1))

# Case 17: the deposit sizes of §8.5
for z in (low, -6, -1, 0, 1, high):
    show(17, f"deposit_size_{level_name(z)}", deposit_size(z))
show(17, "size_ratio_minus_7_to_0", Fraction(deposit_size(low), deposit_size(0)))

# Case 18: a deposit size with a factor that is no whole number
for z in (-1, -2, low, 0, 1):
    show(18, f"deposit_size_{level_name(z)}", deposit_size(z, 3, Fraction("1.5")))

# Case 19: exact decimal texts and the power with the exponent 0
show(19, "deposit_size_minus_1", deposit_size(-1, 10, Fraction("1.7")))
show(19, "deposit_size_minus_2", deposit_size(-2, 10, Fraction("1.7")))
show(19, "deposit_size_0_with_factor_0", deposit_size(0, 10, 0))
show(19, "deposit_size_minus_1_with_factor_0", deposit_size(-1, 10, 0))
show(19, "deposit_size_minus_1_with_amount_with_point", deposit_size(-1, Fraction("1.7"), 10))

# Case 20: the largest deposit size
show(20, "deposit_size_at_largest", deposit_size(-1, LARGEST, 1))
show(20, "deposit_size_above_largest", deposit_size(-1, (LARGEST + 1) // 2, 2))
show(20, "deposit_size_below_largest", deposit_size(-1, (LARGEST + 1) // 2 - 1, 2))
show(20, "deposit_size_with_power_above_largest", deposit_size(-2, Fraction("0.25"), 4294967296))

# Case 21: the deposit parameters below 0
show(21, "build_failures_with_surface_amount_0", build_fails_for_deposits(0, 2))
show(21, "build_failures_with_surface_amount_minus_1", build_fails_for_deposits(-1, 2))
show(21, "build_failures_with_surface_amount_1", build_fails_for_deposits(1, 2))
show(21, "build_failures_with_depth_factor_0", build_fails_for_deposits(10, 0))
show(21, "build_failures_with_depth_factor_minus_1", build_fails_for_deposits(10, -1))
show(21, "build_failures_with_depth_factor_1", build_fails_for_deposits(10, 1))
show(21, "started_with_surface_amount_minus_1", 1 - build_fails_for_deposits(-1, param("deposit.size.depth_factor")))
show(21, "started_with_depth_factor_0", 1 - build_fails_for_deposits(param("deposit.size.surface_amount"), 0))

# Case 22: the terrain elevation of a cell without a ground prism, with other limits of the levels
terrain = Terrain(lowest="-3", highest="5")
terrain.cell(0, 0).column(lambda z: OPEN)
show(22, "elevation_0_0", terrain.cell(0, 0).elevation())
show(22, "elevation_1_0", terrain.cell(1, 0).elevation())

# Case 23: prisms that the terrain does not hold
terrain = Terrain()
terrain.remove(3, 0, 0)
terrain.remove(0, 0, low - 1)
terrain.add_soil(0, 0, high + 1)
terrain.add_soil(0, 2, 1)
terrain.give_record(0, 2, 0, Fraction(5), Fraction(5))
terrain.give_record(1, 0, low - 1, Fraction(5), Fraction(5))
terrain.move((1, 0, 0), (-1, 0, 1))
terrain.move((2, 0, low - 1), (2, 0, 1))
show(23, "soil_prisms", terrain.total(SOIL))
show(23, "open_prisms", terrain.total(OPEN))
show(23, "material_0_0_at_0", terrain.cell(0, 0).get(0))
show(23, "material_0_0_at_1", terrain.cell(0, 0).get(1))
show(23, f"material_0_0_at_{level_name(low)}", terrain.cell(0, 0).get(low))
show(23, f"material_0_0_at_{level_name(high)}", terrain.cell(0, 0).get(high))
show(23, "material_0_1_at_1", terrain.cell(0, 1).get(1))
show(23, "material_1_0_at_0", terrain.cell(1, 0).get(0))
show(23, "material_2_0_at_0", terrain.cell(2, 0).get(0))
show(23, "material_2_0_at_1", terrain.cell(2, 0).get(1))
show(23, f"material_2_0_at_{level_name(low)}", terrain.cell(2, 0).get(low))
show(23, "rubble_entries_0_0", len(terrain.cell(0, 0).rubble))
show(23, "rubble_entries_0_1", len(terrain.cell(0, 1).rubble))
show(23, "rubble_entries_1_0", len(terrain.cell(1, 0).rubble))

# Case 24: entries of terrain.rubble at the level of an open prism, and covered rubble prisms
terrain = Terrain()
terrain.cell(0, 0).rubble[0] = (Fraction(2), Fraction(7))
terrain.cell(1, 0).rubble[0] = (Fraction(8), Fraction(2))
terrain.cell(1, 1).rubble[0] = (Fraction(4), Fraction(4))
terrain.cell(0, 0).rubble[1] = (Fraction(5), Fraction(1))
terrain.cell(2, 0).rubble[1] = (Fraction(6), Fraction(0))
terrain.cell(2, 1).rubble[1] = (Fraction(3), Fraction(3))
terrain.add_soil(0, 0, 1)
terrain.move((1, 0, 0), (2, 0, 1))
terrain.move((0, 1, 0), (2, 1, 1))
terrain.move((0, 1, -1), (1, 1, 1))
show(24, "rubble_entries_0_0", len(terrain.cell(0, 0).rubble))
show(24, "rubble_stone_0_0_at_0", terrain.cell(0, 0).rubble[0][0])
show(24, "rubble_metal_0_0_at_0", terrain.cell(0, 0).rubble[0][1])
show(24, "material_0_0_at_1", terrain.cell(0, 0).get(1))
show(24, "rubble_entries_1_0", len(terrain.cell(1, 0).rubble))
show(24, "rubble_entries_2_0", len(terrain.cell(2, 0).rubble))
show(24, "rubble_stone_2_0_at_1", terrain.cell(2, 0).rubble[1][0])
show(24, "rubble_metal_2_0_at_1", terrain.cell(2, 0).rubble[1][1])
show(24, "rubble_entries_2_1", len(terrain.cell(2, 1).rubble))
show(24, "material_2_1_at_1", terrain.cell(2, 1).get(1))
show(24, "rubble_entries_1_1", len(terrain.cell(1, 1).rubble))
show(24, "rubble_stone_1_1_at_0", terrain.cell(1, 1).rubble[0][0])
show(24, "rubble_metal_1_1_at_0", terrain.cell(1, 1).rubble[0][1])
show(24, "material_1_1_at_1", terrain.cell(1, 1).get(1))

# Case 25: a move that changes the terrain elevation of one of its two cells
terrain = Terrain()
first = terrain.cell(0, 0)
first.condition = MUD
first.timber = Fraction(2)
second = terrain.cell(1, 0)
second.set(-3, OPEN)
second.condition = FARMLAND
second.timber = Fraction("1.5")
third = terrain.cell(2, 0)
third.condition = FARMLAND
third.timber = Fraction(3)
fourth = terrain.cell(2, 1)
fourth.condition = MUD
fourth.timber = Fraction(4)
terrain.move((0, 0, 0), (1, 0, -3))
terrain.move((2, 0, -5), (2, 1, 1))
show(25, "elevation_0_0", first.elevation())
show(25, "condition_0_0", first.condition)
show(25, "timber_0_0", first.timber)
show(25, "elevation_1_0", second.elevation())
show(25, "condition_1_0", second.condition)
show(25, "timber_1_0", second.timber)
show(25, "material_1_0_at_minus_3", second.get(-3))
show(25, "elevation_2_0", third.elevation())
show(25, "condition_2_0", third.condition)
show(25, "timber_2_0", third.timber)
show(25, "material_2_0_at_minus_5", third.get(-5))
show(25, "elevation_2_1", fourth.elevation())
show(25, "condition_2_1", fourth.condition)
show(25, "timber_2_1", fourth.timber)


def cell_name(x, y):
    """A cell in a name: x_y, with minus_ for a number below 0."""
    return f"{level_name(x)}_{level_name(y)}"


# Case 26: the axial coordinates of a cell
for x, y in ((0, 0), (3, 1), (3, 2), (0, 3), (4, 4), (-1, -1), (0, 255),
             (-SIDE_MAX_OF_TEST_FILE, -SIDE_MAX_OF_TEST_FILE), (SIDE_MAX_OF_TEST_FILE, SIDE_MAX_OF_TEST_FILE)):
    q, r = axial(x, y)
    show(26, f"axial_q_{cell_name(x, y)}", q)
    show(26, f"axial_r_{cell_name(x, y)}", r)

# Case 27: the neighbouring positions of a cell in an even row and of a cell in an odd row
for x, y in ((2, 2), (2, 1)):
    for k, (px, py) in enumerate(neighbouring_positions(x, y), start=1):
        show(27, f"position_{k}_column_{x}_{y}", px)
        show(27, f"position_{k}_row_{x}_{y}", py)

# Case 28: the neighbouring cells at the edge of the map
terrain = Terrain(5, 5, map_kind="balanced")
for x, y in ((0, 0), (4, 1), (0, 1), (4, 4), (2, 2), (0, 2)):
    show(28, f"neighbouring_cells_{x}_{y}", len(terrain.neighbouring_cells(x, y)))
show(28, "neighbouring_cells_of_inner_cell", len(terrain.neighbouring_cells(2, 2)))
for x, y in ((0, 0), (4, 1)):
    for k, (px, py) in enumerate(terrain.neighbouring_cells(x, y), start=1):
        show(28, f"neighbouring_cell_{k}_column_{x}_{y}", px)
        show(28, f"neighbouring_cell_{k}_row_{x}_{y}", py)

# Case 29: the squared centre distance and the radius
for b in neighbouring_positions(2, 1):
    show(29, f"squared_distance_2_1_to_{cell_name(*b)}", squared_centre_distance((2, 1), b))
LOWER_END = (-SIDE_MAX_OF_TEST_FILE, -SIDE_MAX_OF_TEST_FILE)
UPPER_END = (SIDE_MAX_OF_TEST_FILE, SIDE_MAX_OF_TEST_FILE)
for a, b in (((0, 0), (0, 2)), ((0, 0), (2, 0)), ((0, 0), (1, 1)), ((0, 0), (4, 4)), ((4, 0), (0, 4)), ((0, 0), (0, 255)),
             (LOWER_END, UPPER_END)):
    show(29, f"squared_distance_{cell_name(*a)}_to_{cell_name(*b)}", squared_centre_distance(a, b))
show(29, "within_0_0_to_2_0_radius_2", within_radius((0, 0), (2, 0), 2))
show(29, "within_0_0_to_2_0_radius_2_minus_unit", within_radius((0, 0), (2, 0), 2 - SMALLEST_UNIT))
show(29, "within_0_0_to_2_0_radius_2_plus_unit", within_radius((0, 0), (2, 0), 2 + SMALLEST_UNIT))
show(29, "within_0_0_to_1_1_radius_1_75", within_radius((0, 0), (1, 1), Fraction("1.75")))
show(29, "within_0_0_to_0_2_radius_1_75", within_radius((0, 0), (0, 2), Fraction("1.75")))
show(29, "within_0_0_to_2_0_radius_1_75", within_radius((0, 0), (2, 0), Fraction("1.75")))
show(29, "within_2_2_to_2_2_radius_0", within_radius((2, 2), (2, 2), 0))
show(29, "within_2_2_to_2_2_radius_minus_unit", within_radius((2, 2), (2, 2), 0 - SMALLEST_UNIT))
show(29, "within_2_2_to_2_2_radius_plus_unit", within_radius((2, 2), (2, 2), SMALLEST_UNIT))
show(29, "within_2_2_to_3_2_radius_0", within_radius((2, 2), (3, 2), 0))

# Case 30: shorter odd rows
matches = (
    ("", Terrain(5, 5, map_kind="symmetric", player_count=4)),
    ("_of_second_match", Terrain(5, 5, map_kind="balanced", player_count=4)),
    ("_of_third_match", Terrain(5, 4, map_kind="symmetric", player_count=2)),
    ("_of_fourth_match", Terrain(5, 5, map_kind="balanced", player_count=3)),
)
for suffix, terrain in matches:
    show(30, f"short_odd_rows{suffix}", 1 if terrain.short else 0)
    show(30, f"cells{suffix}", len(terrain.cells))
    show(30, f"highest_column_in_row_1{suffix}", max(x for x, y in terrain.cells if y == 1))
    show(30, f"neighbouring_cells_4_0{suffix}", len(terrain.neighbouring_cells(4, 0)))
    show(30, f"neighbouring_cells_3_1{suffix}", len(terrain.neighbouring_cells(3, 1)))
terrain = matches[0][1]
terrain.remove(4, 1, 0)
terrain.remove(3, 1, 0)
show(30, "soil_prisms", terrain.total(SOIL))
show(30, "elevation_3_1", terrain.cell(3, 1).elevation())
