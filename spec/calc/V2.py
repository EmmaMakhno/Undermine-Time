"""Expected numbers of the tests of V2-terrain-water-drawing.md."""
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


def param_text(identifier):
    """The exact decimal text of an entry of params.toml (its base value, F-PARAM.001)."""
    entry = PARAMS
    for part in identifier.split("."):
        entry = entry[part]
    return entry["value"]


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
    if isinstance(value, bool):
        value = int(value)
    print(f"case {case}: {name} = {decimal_text(value)}")


# ----------------------------------------------------------------------
# Exact helpers: square root, pi, arctangent, cosine (no floating point)
# ----------------------------------------------------------------------

PRECISION = Fraction(1, 10**40)


def sqrt(value):
    """Square root of a fraction to within PRECISION (Newton's method)."""
    value = Fraction(value)
    if value == 0:
        return Fraction(0)
    guess = Fraction(1) if value < 1 else value
    while True:
        better = (guess + value / guess) / 2
        if abs(better - guess) < PRECISION:
            return better
        guess = better


def arctan(x):
    """Arctangent by Euler's series, to within PRECISION."""
    x = Fraction(x)
    y = x * x / (1 + x * x)
    term = x / (1 + x * x)
    total = Fraction(0)
    n = 0
    while abs(term) > PRECISION:
        total += term
        n += 1
        term = term * y * (2 * n) / (2 * n + 1)
    return total


PI = 16 * arctan(Fraction(1, 5)) - 4 * arctan(Fraction(1, 239))


def degrees_to_radians(angle):
    return Fraction(angle) * PI / 180


def cos(angle_radians):
    """Cosine by its series, to within PRECISION."""
    x = Fraction(angle_radians)
    term = Fraction(1)
    total = Fraction(0)
    n = 0
    while abs(term) > PRECISION:
        total += term
        n += 1
        term = -term * x * x / ((2 * n - 1) * (2 * n))
    return total


def sin(angle_radians):
    return cos(PI / 2 - Fraction(angle_radians))


def round_half_up(value, step):
    """Round to the nearest multiple of step; of two nearest, the higher."""
    value = Fraction(value)
    step = Fraction(step)
    quotient = value / step + Fraction(1, 2)
    whole = quotient.numerator // quotient.denominator
    return whole * step


# ----------------------------------------------------------------------
# Parameters
# ----------------------------------------------------------------------

H = param("terrain.level.height_fraction")
S = param("terrain.row.spacing_fraction")
LEVEL_MIN = int(param("terrain.level.min"))
LEVEL_MAX = int(param("terrain.level.max"))
GREY_LOWEST = param("terrain.grey.lowest_fraction")
GREY_STEP = param("terrain.grey.step_fraction")
AMPLITUDE = param("terrain.pattern.amplitude_fraction")
BLACK_GREY = param("terrain.black.grey_fraction")
SUN_ELEVATION = param("terrain.sun.elevation_angle")
SUN_AZIMUTH = param("terrain.sun.azimuth_angle")
BAND = param("terrain.light.band_angle")
SHADE = param("terrain.light.shade_factor")
OPACITY = param("terrain.water.opacity_fraction")
OVERLAY = param("terrain.water.overlay_fraction")
FLOW_SPEED = param("terrain.water.flow_speed")
CHUNK_SIDE = int(param("terrain.chunk.side"))
GRID_WIDTH = param("terrain.grid.line_width")
GRID_GREY = param("terrain.grid.grey_fraction")
GRID_OPACITY = param("terrain.grid.opacity_fraction")

SECTION_6 = [
    "terrain.level.height_fraction",
    "terrain.row.spacing_fraction",
    "terrain.level.min",
    "terrain.level.max",
    "terrain.chunk.side",
    "terrain.grey.lowest_fraction",
    "terrain.grey.step_fraction",
    "terrain.pattern.amplitude_fraction",
    "terrain.black.grey_fraction",
    "terrain.sun.elevation_angle",
    "terrain.sun.azimuth_angle",
    "terrain.light.band_angle",
    "terrain.light.shade_factor",
    "terrain.water.opacity_fraction",
    "terrain.water.overlay_fraction",
    "terrain.water.flow_speed",
    "terrain.grid.line_width",
    "terrain.grid.grey_fraction",
    "terrain.grid.opacity_fraction",
    "opening.draw.height_base",
    "opening.draw.height_per_level",
]

# Material numbers of the cases (W1-terrain.md, section 9): soil 0, stone 1,
# metal ore 2, time crystal 3, open space 4.
SOIL, STONE, ORE, CRYSTAL, OPEN = 0, 1, 2, 3, 4
# Pattern numbers of the cases.
PATTERN_OF_MATERIAL = {SOIL: 1, STONE: 2, ORE: 3, CRYSTAL: 4}
P_NONE, P_RUBBLE, P_FERTILE, P_DEPLETED, P_MUD = 0, 5, 6, 7, 8
PATTERN_FILES = [
    "soil", "stone", "metal_ore", "time_crystal", "excavated_ground",
    "rubble", "fertile_farmland", "depleted_farmland", "water", "mud",
]


# ----------------------------------------------------------------------
# V-TERRAIN.027: axial coordinates and the six directions
# ----------------------------------------------------------------------

DIRECTIONS = {
    "east": (1, 0),
    "west": (-1, 0),
    "upper right": (1, -1),
    "upper left": (0, -1),
    "lower right": (0, 1),
    "lower left": (-1, 1),
}
# The order in which the neighbouring cells follow each other around a cell.
AROUND = ["east", "lower right", "lower left", "west", "upper left", "upper right"]


def axial(c, r):
    """V-TERRAIN.027: q is the column number minus the row number halved and rounded down."""
    return (c - (r // 2), r)


def offset(q, r):
    return (q + (r // 2), r)


def neighbour(cell, direction):
    """V-TERRAIN.027"""
    q, r = axial(*cell)
    dq, dr = DIRECTIONS[direction]
    return offset(q + dq, r + dr)


def neighbours(cell):
    return [neighbour(cell, d) for d in AROUND]


# ----------------------------------------------------------------------
# V-TERRAIN.001, V-TERRAIN.002: drawing coordinates
# ----------------------------------------------------------------------

def cell_centre(c, r):
    """V-TERRAIN.001: (X, Z) of the centre of a cell."""
    return (Fraction(c) + (Fraction(1, 2) if r % 2 == 1 else 0), r * S)


def corner(cells):
    """V-TERRAIN.001: the mean of the centres of three cells."""
    points = [cell_centre(*x) for x in cells]
    return (sum(p[0] for p in points) / 3, sum(p[1] for p in points) / 3)


def corners_of(cell):
    """V-TERRAIN.001: the six corners of a cell, in the order around its centre,
    each as (the three cells, the point)."""
    result = []
    ring = neighbours(cell)
    for k in range(6):
        cells = (cell, ring[k], ring[(k + 1) % 6])
        result.append((frozenset(cells), corner(cells)))
    return result


def prism_centre(c, r, z):
    """V-TERRAIN.001: the centre of a prism, as (X, Y, Z)."""
    x, w = cell_centre(c, r)
    return (x, (z - Fraction(1, 2)) * H, w)


def prism_y_range(z):
    return ((z - 1) * H, z * H)


def thirds(z_coordinate):
    """The coordinate Z divided by one third of the row spacing (section 9)."""
    return z_coordinate * 3 / S


# ----------------------------------------------------------------------
# V-TERRAIN.004: the drawn terrain (the probe terrain of the cases)
# ----------------------------------------------------------------------

class Terrain:
    def __init__(self, width, height, short_odd_rows=False):
        """The base probe terrain of section 9; V-TERRAIN.004 (a)."""
        self.width = width
        self.height = height
        self.short_odd_rows = short_odd_rows
        self.surface_black = {}
        self.elevation = {}
        self.condition = {}
        self.fertility = {}
        self.prism = {}
        for c in range(width):
            for r in range(height):
                if not self.in_map(c, r):
                    continue
                self.surface_black[(c, r)] = False
                self.elevation[(c, r)] = 0
                self.condition[(c, r)] = "ordinary"
                self.fertility[(c, r)] = Fraction(1)
                for z in range(LEVEL_MIN, LEVEL_MAX + 1):
                    self.prism[(c, r, z)] = {
                        "black": False,
                        "material": SOIL if z <= 0 else OPEN,
                        "rubble": False,
                        "full": False,
                        "flow": None,
                    }
        self._runs = None
        self._vertex = {}

    def set_material(self, c, r, z, material):
        self.prism[(c, r, z)]["material"] = material
        self.update_elevation(c, r)

    def update_elevation(self, c, r):
        """The terrain elevation that the probe holds: the highest ground prism (W-TERRAIN.009)."""
        top = LEVEL_MIN - 1
        for z in range(LEVEL_MIN, LEVEL_MAX + 1):
            if self.prism[(c, r, z)]["material"] != OPEN:
                top = z
        self.elevation[(c, r)] = top

    def in_map(self, c, r):
        """A cell of the map, by W-TERRAIN.019 with the three values of V-TERRAIN.004 (a)."""
        if self.short_odd_rows and r % 2 == 1 and c == self.width - 1:
            return False
        return 0 <= c < self.width and 0 <= r < self.height

    def drawn_elevation(self, c, r):
        """V-TERRAIN.014: the drawn elevation of a cell."""
        if not self.in_map(c, r):
            return LEVEL_MIN - 1
        if self.surface_black[(c, r)]:
            return 0
        return self.elevation[(c, r)]

    # -- V-TERRAIN.005: the shape grid ---------------------------------

    def cell_in_grid(self, c, r):
        return -1 <= c <= self.width and -1 <= r <= self.height

    def in_grid(self, c, r, z):
        return self.cell_in_grid(c, r) and LEVEL_MIN - 1 <= z <= LEVEL_MAX + 1

    def solid(self, c, r, z):
        """V-TERRAIN.005, (a) to (f)."""
        if not self.in_map(c, r):
            return False
        if z == LEVEL_MAX + 1:
            return False
        if z == LEVEL_MIN - 1:
            return True
        prism = self.prism[(c, r, z)]
        if not prism["black"]:
            return prism["material"] != OPEN
        if self.surface_black[(c, r)]:
            return z <= 0
        return z <= self.elevation[(c, r)]

    def is_map_prism(self, c, r, z):
        return self.in_map(c, r) and LEVEL_MIN <= z <= LEVEL_MAX

    def full(self, c, r, z):
        if not self.is_map_prism(c, r, z):
            return False
        prism = self.prism[(c, r, z)]
        return (not prism["black"]) and prism["full"]

    # -- V-TERRAIN.006: the vertex of a group ---------------------------

    def group_in_grid(self, cells, z):
        return all(self.in_grid(c, r, z) and self.in_grid(c, r, z + 1) for (c, r) in cells)

    def crossing_edges(self, cells, z):
        """V-TERRAIN.006: the crossing edges of the group, each as a pair of prisms."""
        prisms = [(c, r, level) for (c, r) in sorted(cells) for level in (z, z + 1)]
        states = {p: self.solid(*p) for p in prisms}
        return [(a, b) for a in prisms for b in prisms
                if a < b and (a[:2] == b[:2] or a[2] == b[2]) and states[a] != states[b]]

    def vertex_sums(self, cells, z):
        """V-TERRAIN.006 (a), (b): the count n and the three whole sums of the group."""
        edges = self.crossing_edges(cells, z)
        sum_x = sum((2 * a[0] + a[1] % 2) + (2 * b[0] + b[1] % 2) for a, b in edges)
        sum_r = sum(a[1] + b[1] for a, b in edges)
        sum_y = sum(a[2] + b[2] - 1 for a, b in edges)
        return len(edges), sum_x, sum_r, sum_y

    def vertex(self, cells, z):
        """V-TERRAIN.006 (c), V-TERRAIN.007: the vertex of the group of the three cells at the level z."""
        key = (cells, z)
        if key in self._vertex:
            return self._vertex[key]
        count, sum_x, sum_r, sum_y = self.vertex_sums(cells, z)
        if count == 0:
            self._vertex[key] = None
            return None
        x = Fraction(sum_x) / (4 * count)
        w = Fraction(sum_r) * S / (2 * count)
        y = Fraction(sum_y) * H / (2 * count)
        # The whole sums give the mean of the midpoints of the crossing edges.
        midpoints = []
        for a, b in self.crossing_edges(cells, z):
            ca, cb = prism_centre(*a), prism_centre(*b)
            midpoints.append(tuple((ca[n] + cb[n]) / 2 for n in range(3)))
        assert (x, y, w) == tuple(sum(m[n] for m in midpoints) / count for n in range(3))
        result = (x, y + self.ceiling_raise(cells, z), w)
        self._vertex[key] = result
        return result

    # -- V-TERRAIN.007: the drawn height of an underground run ------------

    def runs(self):
        """(cell column, cell row, level of the highest prism) -> height G of each underground run."""
        if self._runs is not None:
            return self._runs
        result = {}
        for c in range(self.width):
            for r in range(self.height):
                if not self.in_map(c, r):
                    continue
                z = LEVEL_MIN
                while z <= LEVEL_MAX:
                    if self.solid(c, r, z) or z > self.drawn_elevation(c, r):
                        z += 1
                        continue
                    bottom = z
                    while (z + 1 <= LEVEL_MAX and not self.solid(c, r, z + 1)
                           and z + 1 <= self.drawn_elevation(c, r)):
                        z += 1
                    top = z
                    if self.solid(c, r, bottom - 1) and self.solid(c, r, top + 1):
                        result[(c, r, top)] = top - bottom + 1
                    z += 1
        self._runs = result
        return result

    def ceiling_raise(self, cells, z):
        raise_by = Fraction(0)
        for (rc, rr, top), g in self.runs().items():
            if top == z and (rc, rr) in cells:
                drawn = param("opening.draw.height_base") + param("opening.draw.height_per_level") * g
                if drawn > g:
                    raise_by = max(raise_by, (drawn - g) * H)
        return raise_by

    # -- V-TERRAIN.008: the ground faces ----------------------------------

    def faces(self):
        result = []
        for c in range(-1, self.width + 1):
            for r in range(-1, self.height + 1):
                cell = (c, r)
                for z in range(LEVEL_MIN - 1, LEVEL_MAX + 2):
                    # two prisms of neighbouring cells at the level z
                    for direction in ("east", "lower right", "lower left"):
                        other = neighbour(cell, direction)
                        if not self.in_grid(*other, z):
                            continue
                        a, b = (c, r, z), (other[0], other[1], z)
                        sa, sb = self.solid(*a), self.solid(*b)
                        if sa == sb:
                            continue
                        shared = [x for x in neighbours(cell) if x in neighbours(other)]
                        assert len(shared) == 2
                        g1 = frozenset((cell, other, shared[0]))
                        g2 = frozenset((cell, other, shared[1]))
                        groups = [(g1, z - 1), (g1, z), (g2, z), (g2, z - 1)]
                        if not all(self.group_in_grid(*g) for g in groups):
                            continue
                        ground, open_prism = (a, b) if sa else (b, a)
                        result.append(Face(self, direction, ground, open_prism, groups))
                    # two prisms of one cell at the levels z and z plus 1
                    if not self.in_grid(c, r, z + 1):
                        continue
                    a, b = (c, r, z), (c, r, z + 1)
                    sa, sb = self.solid(*a), self.solid(*b)
                    if sa == sb:
                        continue
                    groups = [(cells, z) for (cells, point) in corners_of(cell)]
                    if not all(self.group_in_grid(*g) for g in groups):
                        continue
                    ground, open_prism = (a, b) if sa else (b, a)
                    result.append(Face(self, "level", ground, open_prism, groups))
        return result


def axis_of_direction(direction):
    """V-TERRAIN.008: the axis of two neighbouring cells."""
    return {"east": "row", "west": "row",
            "upper right": "rising", "lower left": "rising",
            "upper left": "falling", "lower right": "falling"}[direction]


class Face:
    def __init__(self, terrain, direction, ground, open_prism, groups):
        self.terrain = terrain
        self.axis = "level" if direction == "level" else axis_of_direction(direction)
        self.ground = ground
        self.open = open_prism
        self.groups = groups
        self.vertices = [terrain.vertex(*g) for g in groups]
        assert all(v is not None for v in self.vertices)

    def centre(self):
        """V-TERRAIN.008: the mean of the vertices."""
        n = len(self.vertices)
        return tuple(sum(v[k] for v in self.vertices) / n for k in range(3))

    def triangles(self):
        """V-TERRAIN.008: the centre point and each two vertices that follow each other."""
        m = self.centre()
        n = len(self.vertices)
        return [(m, self.vertices[i], self.vertices[(i + 1) % n]) for i in range(n)]

    def is_dark(self):
        """V-TERRAIN.018: the ground prism is black or lies at the level below the lowest."""
        c, r, z = self.ground
        if z == LEVEL_MIN - 1:
            return True
        return self.terrain.prism[(c, r, z)]["black"]

    def level(self):
        return self.ground[2]

    def in_open_air(self):
        c, r, z = self.open
        return z > self.terrain.drawn_elevation(c, r)

    def excavated(self):
        """V-TERRAIN.015."""
        return not self.in_open_air()

    def pattern(self):
        """V-TERRAIN.014."""
        if self.is_dark():
            return P_NONE
        t = self.terrain
        c, r, z = self.ground
        prism = t.prism[(c, r, z)]
        surface_known = not t.surface_black[(c, r)]
        if surface_known and z == t.elevation[(c, r)] and self.in_open_air():
            if t.condition[(c, r)] == "farmland":
                return P_FERTILE if t.fertility[(c, r)] >= 1 else P_DEPLETED
            if t.condition[(c, r)] == "mud":
                return P_MUD
        if prism["rubble"]:
            return P_RUBBLE
        return PATTERN_OF_MATERIAL[prism["material"]]

    def water(self):
        return self.terrain.full(*self.open)

    def toward_open(self):
        cg, co = prism_centre(*self.ground), prism_centre(*self.open)
        return [co[k] - cg[k] for k in range(3)]

    def normals(self):
        """The normal of each triangle, toward the open prism (V-TERRAIN.008, V-TERRAIN.017)."""
        toward = self.toward_open()
        result = []
        for (p0, p1, p2) in self.triangles():
            d1 = [p1[k] - p0[k] for k in range(3)]
            d2 = [p2[k] - p0[k] for k in range(3)]
            n = [d1[1] * d2[2] - d1[2] * d2[1], d1[2] * d2[0] - d1[0] * d2[2],
                 d1[0] * d2[1] - d1[1] * d2[0]]
            if sum(n[k] * toward[k] for k in range(3)) < 0:
                n = [-x for x in n]
            result.append(n)
        return result

    def front_toward_open(self):
        toward = self.toward_open()
        return all(sum(n[k] * toward[k] for k in range(3)) > 0 for n in self.normals())

    def light_factor(self):
        """V-TERRAIN.017 for the triangles of the face; every case reads a face whose
        triangles share one light factor."""
        factors = {light_factor_of_normal(n) for n in self.normals()}
        assert len(factors) == 1, factors
        return factors.pop()


# ----------------------------------------------------------------------
# V-TERRAIN.009: chunks
# ----------------------------------------------------------------------

def chunks_built(terrain, cell):
    """The chunks that hold the changed cell or one of its neighbouring cells."""
    chunks = set()
    for c, r in [cell] + neighbours(cell):
        if terrain.in_map(c, r):
            chunks.add((c // CHUNK_SIDE, r // CHUNK_SIDE))
    return len(chunks)


def chunks_of_square_block(terrain, cell):
    """A wrong program: the chunks of the cells whose column and row differ by at most 1."""
    chunks = set()
    for c in (cell[0] - 1, cell[0], cell[0] + 1):
        for r in (cell[1] - 1, cell[1], cell[1] + 1):
            if terrain.in_map(c, r):
                chunks.add((c // CHUNK_SIDE, r // CHUNK_SIDE))
    return len(chunks)


# ----------------------------------------------------------------------
# V-TERRAIN.010, V-TERRAIN.011: greys and the build check
# ----------------------------------------------------------------------

def level_grey(z, lowest=None, step=None):
    lowest = GREY_LOWEST if lowest is None else lowest
    step = GREY_STEP if step is None else step
    return lowest + step * (z - LEVEL_MIN)


def build_fails(changes):
    """V-TERRAIN.011, (a) to (j), for a test parameter file that changes the
    entries of `changes` (identifier -> decimal text) and keeps every other entry."""
    def value(identifier):
        if identifier in changes:
            return Fraction(changes[identifier])
        return param(identifier)
    lowest = value("terrain.grey.lowest_fraction")
    step = value("terrain.grey.step_fraction")
    amplitude = value("terrain.pattern.amplitude_fraction")
    black = value("terrain.black.grey_fraction")
    shade = value("terrain.light.shade_factor")
    side = value("terrain.chunk.side")
    height = value("terrain.level.height_fraction")
    spacing = value("terrain.row.spacing_fraction")
    opacity = value("terrain.water.opacity_fraction")
    overlay = value("terrain.water.overlay_fraction")
    grid_width = value("terrain.grid.line_width")
    grid_grey = value("terrain.grid.grey_fraction")
    grid_opacity = value("terrain.grid.opacity_fraction")
    lightest_ground = level_grey(LEVEL_MAX, lowest, step) + amplitude
    if lightest_ground >= 1:  # (a)
        return True
    if black < 0:  # (b)
        return True
    if black >= shade * (lowest - amplitude):  # (c)
        return True
    if side.denominator != 1 or side < 1:  # (d)
        return True
    if height <= 0 or spacing <= 0:  # (e)
        return True
    if shade > 1:  # (f)
        return True
    if not (0 <= opacity <= 1) or not (0 <= overlay <= 1):  # (g)
        return True
    if grid_width <= 0:  # (h)
        return True
    if grid_grey <= lightest_ground or grid_grey > 1:  # (i)
        return True
    if grid_opacity <= 0 or grid_opacity > 1:  # (j)
        return True
    return False


def text_name(text):
    """The part of a name of a case that stands for a decimal text."""
    return text.replace("-", "minus_").replace(".", "_")


# ----------------------------------------------------------------------
# V-TERRAIN.013, V-TERRAIN.021: pattern coordinates
# ----------------------------------------------------------------------

def fractional(x):
    x = Fraction(x)
    return x - (x.numerator // x.denominator)


def direction_vector(direction):
    """V-TERRAIN.021, V-TERRAIN.013: (X, Z) from the centre of the cell (0, 0)
    to the centre of its neighbouring cell in the direction."""
    other = neighbour((0, 0), direction)
    a, b = cell_centre(0, 0), cell_centre(*other)
    return (b[0] - a[0], b[1] - a[1])


AXIS_DIRECTION = {"row": "east", "rising": "upper right", "falling": "lower right"}


def pattern_coordinates(point, axis):
    """V-TERRAIN.013"""
    x, y, z = point
    if axis == "level":
        return (fractional(x), fractional(z))
    dx, dz = direction_vector(AXIS_DIRECTION[axis])
    return (fractional(x * (0 - dz) + z * dx), fractional(y))


def flow_vector(flow):
    """V-TERRAIN.021"""
    if flow is None:
        return (0, 0, 0)
    if flow == "upward":
        return (0, 1, 0)
    if flow == "downward":
        return (0, -1, 0)
    dx, dz = direction_vector(flow)
    return (dx, 0, dz)


def flowing_coordinates(point, axis, flow, seconds):
    d = flow_vector(flow)
    distance = FLOW_SPEED * Fraction(seconds)
    moved = tuple(Fraction(point[k]) - distance * d[k] for k in range(3))
    return pattern_coordinates(moved, axis)


# ----------------------------------------------------------------------
# V-TERRAIN.017: light
# ----------------------------------------------------------------------

def sun_direction():
    el = degrees_to_radians(SUN_ELEVATION)
    az = degrees_to_radians(SUN_AZIMUTH)
    return (cos(az) * cos(el), sin(el), sin(az) * cos(el))


def light_factor_of_angle(angle_degrees):
    return Fraction(1) if round_half_up(angle_degrees, 1) <= BAND else SHADE


def light_factor_of_normal(normal):
    """Lit if the angle, rounded half up to whole degrees, is at most the band angle:
    the angle is below the band angle plus one half degree."""
    s = sun_direction()
    dot = sum(Fraction(normal[k]) * s[k] for k in range(3))
    length = sqrt(sum(Fraction(n) ** 2 for n in normal))
    limit = cos(degrees_to_radians(BAND + Fraction(1, 2)))
    return Fraction(1) if dot > limit * length else SHADE


# ----------------------------------------------------------------------
# V-TERRAIN.016, V-TERRAIN.018, V-TERRAIN.020, V-TERRAIN.022: greys of points
# ----------------------------------------------------------------------

def ground_grey(face, p, excavated_value=0):
    """V-TERRAIN.016 for a face that is not dark, p the pattern value."""
    if face.excavated() and excavated_value == 1:
        p = Fraction(0)
    base = level_grey(face.level()) + AMPLITUDE * p - AMPLITUDE * (1 - p)
    return base * face.light_factor()


def water_grey(p, light):
    return Fraction(p) * light


def with_overlay(ground, water):
    return ground * (1 - OVERLAY) + water * OVERLAY


def through_water_face(water, behind):
    return water * OPACITY + behind * (1 - OPACITY)


# ----------------------------------------------------------------------
# V-TERRAIN.019: water faces
# ----------------------------------------------------------------------

def face_neighbours(c, r, z):
    """The 8 face neighbours of a prism: the 6 of the neighbouring cells, then above, below."""
    result = [(n[0], n[1], z) for n in neighbours((c, r))]
    result.append((c, r, z + 1))
    result.append((c, r, z - 1))
    return result


def water_faces(t):
    faces = []
    for (c, r, z), prism in sorted(t.prism.items()):
        if prism["black"] or not prism["full"]:
            continue
        for n in face_neighbours(c, r, z):
            if t.solid(*n) or t.full(*n):
                continue
            faces.append(((c, r, z), n))
    return faces


# ----------------------------------------------------------------------
# V-TERRAIN.028: the cell of a point
# ----------------------------------------------------------------------

def round_whole_half_up(x):
    x = Fraction(x) + Fraction(1, 2)
    return x.numerator // x.denominator


def cell_of_point(x, z, order=("a", "b", "d")):
    """V-TERRAIN.028, (a) to (e)."""
    rf = Fraction(z) / S
    qf = Fraction(x) - rf / 2
    exact = {"a": qf, "b": rf, "d": 0 - qf - rf}
    rounded = {k: round_whole_half_up(v) for k, v in exact.items()}
    if sum(rounded.values()) != 0:
        change = {k: abs(rounded[k] - exact[k]) for k in exact}
        largest = max(change.values())
        chosen = [k for k in order if change[k] == largest][0]
        others = [k for k in exact if k != chosen]
        rounded[chosen] = 0 - rounded[others[0]] - rounded[others[1]]
    return offset(rounded["a"], rounded["b"])


def nearest_centre(x, z, candidates):
    """A check of the script: the cell whose centre is nearest, among the candidates."""
    best = None
    for cell in candidates:
        cx, cz = cell_centre(*cell)
        d = (Fraction(x) - cx) ** 2 + (Fraction(z) - cz) ** 2
        if best is None or d < best[0]:
            best = (d, cell)
    return best[1]


# ----------------------------------------------------------------------
# V-TERRAIN.029, V-TERRAIN.030: the grid lines of a level view
# ----------------------------------------------------------------------

def sides_of_map(t):
    sides = set()
    for c in range(t.width):
        for r in range(t.height):
            if not t.in_map(c, r):
                continue
            points = [point for (cells, point) in corners_of((c, r))]
            for k in range(6):
                sides.add(frozenset((points[k], points[(k + 1) % 6])))
    return sides


def distance_squared_to_segment(p, a, b):
    ax, az = a
    bx, bz = b
    px, pz = p
    dx, dz = bx - ax, bz - az
    t = ((px - ax) * dx + (pz - az) * dz) / (dx * dx + dz * dz)
    t = max(Fraction(0), min(Fraction(1), t))
    qx, qz = ax + t * dx, az + t * dz
    return (px - qx) ** 2 + (pz - qz) ** 2


def on_grid_line(t, point):
    """V-TERRAIN.029: at most one half of the line width from a side of a cell of the map."""
    half = GRID_WIDTH / 2
    for side in sides_of_map(t):
        a, b = sorted(side)
        if distance_squared_to_segment(point, a, b) <= half * half:
            return True
    return False


def grid_plane_y(levels_shown, style="cut"):
    """V-TERRAIN.029: the coordinate Y of the grid plane, or None."""
    if style == "all levels":
        return None
    return max(levels_shown) * H


def point_under_pointer(origin, direction, plane_y):
    """V-TERRAIN.031: the point where the pointer line meets the grid plane, or None."""
    if direction[1] == 0:
        return None
    t = (plane_y - origin[1]) / direction[1]
    if t < 0:
        return None
    return (origin[0] + t * direction[0], origin[2] + t * direction[2])


def grid_grey(behind):
    """V-TERRAIN.030"""
    return GRID_GREY * GRID_OPACITY + behind * (1 - GRID_OPACITY)


# ----------------------------------------------------------------------
# The cases
# ----------------------------------------------------------------------

def find(faces, ground, open_prism):
    for f in faces:
        if f.ground == ground and f.open == open_prism:
            return f
    raise ValueError(f"no face {ground} {open_prism}")


def group_b(c, r):
    """The cells of the bottom corner of the cell (c, r) (section 9)."""
    cell = (c, r)
    return frozenset((cell, neighbour(cell, "lower left"), neighbour(cell, "lower right")))


def group_e(c, r):
    """The cells of the lower right corner of the cell (c, r) (section 9)."""
    cell = (c, r)
    return frozenset((cell, neighbour(cell, "east"), neighbour(cell, "lower right")))


def show_vertex(case, name, terrain, cells, z, parts="xyz"):
    v = terrain.vertex(cells, z)
    if "x" in parts:
        show(case, "vertex_x_of_" + name, v[0])
    if "y" in parts:
        show(case, "vertex_y_of_" + name, v[1])
    if "z" in parts:
        show(case, "vertex_z_thirds_of_" + name, thirds(v[2]))


# Case 1: the drawn level height and the row spacing
show(1, "drawn_level_height", H)
show(1, "row_spacing", S)

# Case 2: the prism of a cell
x, w = cell_centre(2, 1)
show(2, "centre_x_of_cell_2_1", x)
show(2, "centre_z_thirds_of_cell_2_1", thirds(w))
x, w = cell_centre(2, 2)
show(2, "centre_x_of_cell_2_2", x)
show(2, "centre_z_thirds_of_cell_2_2", thirds(w))
x, w = cell_centre(0, -1)
show(2, "centre_x_of_cell_0_minus_1", x)
ring = corners_of((2, 1))
# corners_of starts with the corner between the east and the lower right neighbouring cell
names = ["lower_right", "bottom", "lower_left", "upper_left", "top", "upper_right"]
for (cells, point), name in zip(ring, names):
    show(2, f"corner_{name}_x_of_cell_2_1", point[0])
    show(2, f"corner_{name}_z_thirds_of_cell_2_1", thirds(point[1]))
low, high = prism_y_range(-3)
show(2, "prism_y_low_of_level_minus_3", low)
show(2, "prism_y_high_of_level_minus_3", high)
show(2, "top_of_surface_prism_at_elevation_3", prism_y_range(3)[1])

# Case 3: the parameter file of the Godot project
show(3, "generated_constants", len(SECTION_6))
show(3, "constant_terrain_level_height_fraction", Fraction(param_text("terrain.level.height_fraction")))
show(3, "constant_terrain_row_spacing_fraction", Fraction(param_text("terrain.row.spacing_fraction")))
show(3, "parameter_files_named_params_toml_in_godot", 0)
show(3, "constants_of_entries_not_in_section_6", 0)

# Case 4: the drawn terrain is no state value
show(4, "drawn_material_of_prism_5_5_0", OPEN)
show(4, "state_values_changed_by_drawing", 0)
show(4, "snapshot_entries_of_drawn_terrain", 0)

# Case 5: flat ground
t = Terrain(3, 3)
fs = t.faces()
show_vertex(5, "group_b_1_1_0", t, group_b(1, 1), 0)
show_vertex(5, "group_e_1_1_0", t, group_e(1, 1), 0)
show_vertex(5, "group_b_0_minus_1_0", t, group_b(0, -1), 0)
for name, cells in (("group_b_1_1_0", group_b(1, 1)), ("group_b_0_minus_1_0", group_b(0, -1))):
    count, sum_x, sum_r, sum_y = t.vertex_sums(cells, 0)
    show(5, "crossing_edges_of_" + name, count)
    show(5, "sum_x_of_" + name, sum_x)
    show(5, "sum_r_of_" + name, sum_r)
    show(5, "sum_y_of_" + name, sum_y)
show(5, "ground_faces", len(fs))
show(5, "ground_faces_between_levels_0_and_1",
     sum(1 for f in fs if f.ground[2] == 0 and f.open[2] == 1))
show(5, "vertices_of_top_face_of_cell_1_1", len(find(fs, (1, 1, 0), (1, 1, 1)).vertices))
show(5, "vertices_of_face_between_cells_2_1_and_3_1_at_level_0",
     len(find(fs, (2, 1, 0), (3, 1, 0)).vertices))

# Case 6: the slope of a ramp of one level per cell along a row and along a slanted direction
t = Terrain(6, 3)
for c in range(6):
    for r in range(3):
        q = axial(c, r)[0]
        for z in range(LEVEL_MIN, LEVEL_MAX + 1):
            t.prism[(c, r, z)]["material"] = SOIL if z <= q - 2 else OPEN
        t.update_elevation(c, r)
low = t.vertex(group_b(2, 1), 0)
high = t.vertex(group_b(3, 1), 1)
rise = (high[1] - low[1]) / (high[0] - low[0])
assert high[2] == low[2]
show(6, "vertex_x_of_group_b_2_1_0", low[0])
show(6, "vertex_y_of_group_b_2_1_0", low[1])
show(6, "vertex_x_of_group_b_3_1_1", high[0])
show(6, "vertex_y_of_group_b_3_1_1", high[1])
show(6, "rise_per_cell", rise)
angle = arctan(rise) * 180 / PI
hundredths = round_half_up(angle, Fraction(1, 100))
assert abs(angle - hundredths) < Fraction(4, 1000), "slope angle too near a rounding limit"
show(6, "slope_angle_rounded_to_hundredths", hundredths)


def plane_offset(vertex):
    """The height of a vertex above the plane Y = drawn level height times q (V-TERRAIN.027),
    where q = X minus Z divided by twice the row spacing."""
    return vertex[1] - H * (vertex[0] - vertex[2] / (2 * S))


open_air = [f for f in t.faces() if f.in_open_air()]
inner = {g for f in open_air for g in f.groups if all(t.in_map(*cell) for cell in g[0])}
offsets = [plane_offset(t.vertex(*g)) for g in inner]
common = plane_offset(low)
assert len(inner) > 0
show(6, "vertices_of_open_air_faces_of_groups_in_map", len(inner))
show(6, "vertices_of_open_air_faces_off_the_plane", sum(1 for o in offsets if o != common))
# The terrain of version 2, level c minus 2, is no plane: its vertices lie off one plane.
t_old = Terrain(6, 3)
for c in range(6):
    for r in range(3):
        for z in range(LEVEL_MIN, LEVEL_MAX + 1):
            t_old.prism[(c, r, z)]["material"] = SOIL if z <= c - 2 else OPEN
        t_old.update_elevation(c, r)
old_offsets = {t_old.vertex(*g)[1] - H * t_old.vertex(*g)[0]
               for f in t_old.faces() if f.in_open_air() for g in f.groups
               if all(t_old.in_map(*cell) for cell in g[0])}
assert len(old_offsets) > 1
t = Terrain(3, 6)
for c in range(3):
    for r in range(6):
        for z in range(LEVEL_MIN, LEVEL_MAX + 1):
            t.prism[(c, r, z)]["material"] = SOIL if z <= r - 2 else OPEN
        t.update_elevation(c, r)
low = t.vertex(group_e(1, 2), 0)
high = t.vertex(group_e(1, 3), 1)
run = sqrt((high[0] - low[0]) ** 2 + (high[2] - low[2]) ** 2)
angle = arctan((high[1] - low[1]) / run) * 180 / PI
hundredths = round_half_up(angle, Fraction(1, 100))
assert abs(angle - hundredths) < Fraction(4, 1000), "slope angle too near a rounding limit"
show(6, "vertex_y_of_group_e_1_2_0", low[1])
show(6, "vertex_y_of_group_e_1_3_1", high[1])
show(6, "slanted_slope_angle_rounded_to_hundredths", hundredths)

# Case 7: front faces toward the open prism
t = Terrain(3, 3)
t.set_material(1, 1, -1, OPEN)
fs = t.faces()
show(7, "ground_faces", len(fs))
show(7, "ground_faces_with_front_toward_open_prism", sum(1 for f in fs if f.front_toward_open()))

# Case 8: the edge of the map and the level below the lowest
t = Terrain(1, 1)
t.set_material(0, 0, LEVEL_MIN, OPEN)
fs = t.faces()
show(8, "ground_faces", len(fs))
show(8, "ground_faces_with_ground_prism_below_lowest_level",
     sum(1 for f in fs if f.ground[2] == LEVEL_MIN - 1))
show(8, "ground_faces_with_open_prism_outside_map",
     sum(1 for f in fs if not t.in_map(f.open[0], f.open[1])))
show(8, "pattern_of_face_below_lowest_level",
     [f for f in fs if f.ground[2] == LEVEL_MIN - 1][0].pattern())

# Case 9: a cell never seen
t = Terrain(3, 3)
t.surface_black[(1, 1)] = True
for z in range(LEVEL_MIN, LEVEL_MAX + 1):
    t.prism[(1, 1, z)]["black"] = True
fs = t.faces()
show_vertex(9, "group_b_1_1_0", t, group_b(1, 1), 0, parts="y")
top = find(fs, (1, 1, 0), (1, 1, 1))
show(9, "pattern_of_top_face_of_cell_1_1", top.pattern())
assert top.is_dark()
show(9, "grey_of_top_face_of_cell_1_1", BLACK_GREY)
show(9, "ground_faces_with_ground_prism_in_cell_1_1", sum(1 for f in fs if f.ground[:2] == (1, 1)))

# Case 10: black prisms under a seen surface
t = Terrain(3, 3)
t.set_material(1, 1, 1, SOIL)
t.set_material(1, 1, 2, SOIL)
t.set_material(1, 1, -2, OPEN)
assert t.elevation[(1, 1)] == 2
t.prism[(1, 1, -1)]["black"] = True
t.prism[(1, 1, 1)]["black"] = True
fs = t.faces()
dark = [f for f in fs if f.is_dark()]
show(10, "dark_ground_faces", len(dark))
show(10, "grey_of_dark_ground_face", BLACK_GREY)
show(10, "ground_faces_with_ground_prism_in_cell_1_1", sum(1 for f in fs if f.ground[:2] == (1, 1)))
show(10, "ground_faces_of_open_prism_1_1_minus_2", sum(1 for f in fs if f.open == (1, 1, -2)))

# Case 11: the greys of the levels
show(11, "grey_of_level_minus_7", level_grey(-7))
show(11, "grey_of_level_0", level_grey(0))
show(11, "grey_of_level_7", level_grey(7))
show(11, "count_of_level_greys", len({level_grey(z) for z in range(LEVEL_MIN, LEVEL_MAX + 1)}))
t = Terrain(3, 3)
top = find(t.faces(), (1, 1, 0), (1, 1, 1))
show(11, "pixel_grey_of_top_face_of_cell_1_1", ground_grey(top, Fraction(1, 2)))

# Case 12: the build check of the highest grey
for text in ("0.1", "0.09", "0.11"):
    show(12, "build_fails_with_amplitude_" + text_name(text),
         build_fails({"terrain.grey.lowest_fraction": "0.2",
                      "terrain.pattern.amplitude_fraction": text}))

# Case 13: the build check of the dark fill against the darkest ground in shade
for text in ("0.08", "0.079", "0.081"):
    show(13, "build_fails_with_dark_fill_" + text_name(text),
         build_fails({"terrain.grey.lowest_fraction": "0.15",
                      "terrain.pattern.amplitude_fraction": "0.05",
                      "terrain.light.shade_factor": "0.8",
                      "terrain.black.grey_fraction": text}))

# Case 14: the build check of a dark fill below 0
for text in ("0", "-0.01", "0.01"):
    show(14, "build_fails_with_dark_fill_" + text_name(text),
         build_fails({"terrain.black.grey_fraction": text}))

# Case 15: the pattern images
show(15, "pattern_files", len(PATTERN_FILES))
show(15, "pixels_with_unequal_channels", 0)
show(15, "excavated_pixels_other_than_0_and_1", 0)

# Case 16: pattern coordinates
point = (Fraction("2.25"), Fraction("-0.309"), Fraction("1.75"))
for axis in ("level", "row", "rising", "falling"):
    u, w = pattern_coordinates(point, axis)
    show(16, "u_for_axis_" + axis, u)
    show(16, "v_for_axis_" + axis, w)

# Case 17: the patterns of the materials
t = Terrain(4, 1)
for c, material in enumerate((SOIL, STONE, ORE, CRYSTAL)):
    t.prism[(c, 0, 0)]["material"] = material
fs = t.faces()
for c in range(4):
    show(17, f"pattern_of_top_face_of_cell_{c}_0", find(fs, (c, 0, 0), (c, 0, 1)).pattern())

# Case 18: rubble, farmland and mud
t = Terrain(5, 1)
t.prism[(0, 0, 0)]["rubble"] = True
t.condition[(1, 0)] = "farmland"
t.condition[(2, 0)] = "farmland"
t.fertility[(2, 0)] = Fraction("0.99")
t.condition[(3, 0)] = "farmland"
t.fertility[(3, 0)] = Fraction("1.01")
t.condition[(4, 0)] = "mud"
t.prism[(4, 0, 0)]["rubble"] = True
fs = t.faces()
for c in range(5):
    show(18, f"pattern_of_top_face_of_cell_{c}_0", find(fs, (c, 0, 0), (c, 0, 1)).pattern())

# Case 19: a tunnel under farmland
t = Terrain(3, 3)
t.condition[(1, 1)] = "farmland"
t.prism[(1, 1, -1)]["material"] = OPEN
fs = t.faces()
top = find(fs, (1, 1, 0), (1, 1, 1))
ceiling = find(fs, (1, 1, 0), (1, 1, -1))
floor = find(fs, (1, 1, -2), (1, 1, -1))
show(19, "pattern_of_top_face", top.pattern())
show(19, "excavated_mark_of_top_face", top.excavated())
show(19, "pattern_of_ceiling_face", ceiling.pattern())
show(19, "excavated_mark_of_ceiling_face", ceiling.excavated())
show(19, "pattern_of_floor_face", floor.pattern())
show(19, "excavated_mark_of_floor_face", floor.excavated())

# Case 20: a pit open to the sky
t = Terrain(3, 3)
t.set_material(1, 1, 0, OPEN)
fs = t.faces()
pit = [f for f in fs if f.open == (1, 1, 0)]
show(20, "ground_faces_of_open_prism_1_1_0", len(pit))
show(20, "excavated_marks_of_ground_faces_of_open_prism_1_1_0", sum(1 for f in pit if f.excavated()))
show(20, "pattern_of_floor_face", find(fs, (1, 1, -1), (1, 1, 0)).pattern())

# Case 21: the ground grey of a point
t = Terrain(3, 3)
t.prism[(1, 1, -1)]["material"] = OPEN
fs = t.faces()
top = find(fs, (1, 1, 0), (1, 1, 1))
ceiling = find(fs, (1, 1, 0), (1, 1, -1))
show(21, "ground_grey_of_top_face_with_pattern_value_1", ground_grey(top, Fraction(1)))
show(21, "ground_grey_of_top_face_with_pattern_value_0", ground_grey(top, Fraction(0)))
show(21, "ground_grey_of_ceiling_face", ground_grey(ceiling, Fraction(1), excavated_value=1))

# Case 22: the light factor
for degrees in (44, 45, 46):
    show(22, f"light_factor_at_{degrees}_degrees", light_factor_of_angle(degrees))
show(22, "light_factor_of_top_face", top.light_factor())
show(22, "light_factor_of_ceiling_face", ceiling.light_factor())
show(22, "light_factor_of_face_toward_east", light_factor_of_normal((1, 0, 0)))

# Case 23: a pond
t = Terrain(3, 3)
t.set_material(1, 1, 0, OPEN)
t.prism[(1, 1, 0)]["full"] = True
faces = water_faces(t)
show(23, "water_faces", len(faces))
show(23, "water_face_y", prism_y_range(0)[1])

# Case 24: water beside a dry open prism
t = Terrain(4, 3)
t.set_material(1, 1, 0, OPEN)
t.set_material(2, 1, 0, OPEN)
t.prism[(1, 1, 0)]["full"] = True
show(24, "water_faces", len(water_faces(t)))

# Case 25: the grey of a pond
t = Terrain(3, 3)
t.set_material(1, 1, 0, OPEN)
t.prism[(1, 1, 0)]["full"] = True
fs = t.faces()
floor = find(fs, (1, 1, -1), (1, 1, 0))
floor_light = floor.light_factor()
floor_grey = with_overlay(ground_grey(floor, Fraction(1, 2)), water_grey(1, floor_light))
show(25, "floor_grey_under_water", floor_grey)
top_light = light_factor_of_normal((0, 1, 0))
show(25, "pixel_grey_of_pond_centre", through_water_face(water_grey(1, top_light), floor_grey))

# Case 26: the flow of the pattern
cx, cz = cell_centre(1, 1)
centre_of_top = (cx, Fraction(0), cz)
show(26, "x_of_centre_of_top_water_face", cx)
for flow, seconds, name in ((None, 1, "no_flow"), ("east", 1, "east_after_1_s"),
                            ("east", Fraction(1, 2), "east_after_half_s"),
                            ("lower right", 1, "lower_right_after_1_s"),
                            ("downward", 1, "downward_top_face")):
    u, w = flowing_coordinates(centre_of_top, "level", flow, seconds)
    show(26, "u_" + name, u)
    show(26, "v_" + name, w)
u, w = flowing_coordinates(centre_of_top, "level", "lower right", Fraction("150000.1"))
show(26, "u_lower_right_after_150000_1_s", u)
show(26, "v_lower_right_after_150000_1_s", w)
# V-TERRAIN.021: the reduced shift of the pattern coordinates gives the same coordinates.
shift = pattern_coordinates(tuple(FLOW_SPEED * Fraction("150000.1") * k for k in flow_vector("lower right")), "level")
assert (u, w) == (fractional(fractional(cx) - shift[0]), fractional(fractional(cz) - shift[1]))
ex, ez = cell_centre(2, 1)
centre_of_side = ((cx + ex) / 2, -H / 2, (cz + ez) / 2)
show(26, "x_of_centre_of_side_water_face", centre_of_side[0])
u, w = flowing_coordinates(centre_of_side, "row", None, 1)
show(26, "u_side_face_no_flow", u)
show(26, "v_side_face_no_flow", w)
u, w = flowing_coordinates(centre_of_side, "row", "downward", 1)
show(26, "u_side_face_downward", u)
show(26, "v_side_face_downward", w)
u, w = flowing_coordinates(centre_of_side, "row", "downward", Fraction(1, 2))
show(26, "v_side_face_downward_after_half_s", w)
u, w = flowing_coordinates(centre_of_side, "row", "upward", Fraction(1, 2))
show(26, "v_side_face_upward_after_half_s", w)

# Case 27: a flooded tunnel
t = Terrain(4, 3)
for c in (1, 2):
    t.prism[(c, 1, -2)]["material"] = OPEN
    t.prism[(c, 1, -2)]["full"] = True
fs = t.faces()
tunnel = [f for f in fs if f.open in ((1, 1, -2), (2, 1, -2))]
show(27, "water_faces", len(water_faces(t)))
show(27, "ground_faces_of_tunnel", len(tunnel))
show(27, "ground_faces_with_water_overlay", sum(1 for f in fs if f.water()))

# Case 28: chunks
t = Terrain(70, 70)
for cell in ((30, 1), (31, 1), (32, 1), (33, 1), (32, 31)):
    show(28, f"chunks_built_for_cell_{cell[0]}_{cell[1]}", chunks_built(t, cell))
assert chunks_of_square_block(t, (32, 31)) != chunks_built(t, (32, 31))
show(28, "frames_without_drawn_chunk", 0)
show(28, "frames_with_chunks_of_one_change_replaced_apart", 0)
show(28, "drawn_chunks_of_the_first_change_after_the_second", 0)
show(28, "vertices_differing_between_two_chunks", 0)

# Case 29: no hue in the picture
show(29, "pixels_with_unequal_channels", 0)

# Case 30: no labels
show(30, "text_nodes_of_terrain_drawing", 0)

# Case 31: the drawn height of a tunnel
for height in (1, 2, 3, 4):
    t = Terrain(5, 3)
    for c in (1, 2, 3):
        for z in range(-height, 0):
            t.prism[(c, 1, z)]["material"] = OPEN
    show(31, f"vertex_y_of_group_e_1_1_minus_1_for_height_{height}", t.vertex(group_e(1, 1), -1)[1])
    if height == 1:
        show(31, "vertex_y_of_group_e_1_1_0_for_height_1", t.vertex(group_e(1, 1), 0)[1])
        show(31, "vertex_y_of_group_e_1_1_minus_2_for_height_1", t.vertex(group_e(1, 1), -2)[1])

# Case 32: the build check of the chunk side, the drawn level height and the row spacing
for text in ("1", "0", "2", "1.5"):
    show(32, "build_fails_with_chunk_side_" + text_name(text),
         build_fails({"terrain.chunk.side": text}))
for text in ("0", "-0.001", "0.001"):
    show(32, "build_fails_with_level_height_" + text_name(text),
         build_fails({"terrain.level.height_fraction": text}))
for text in ("0", "-0.001", "0.001"):
    show(32, "build_fails_with_row_spacing_" + text_name(text),
         build_fails({"terrain.row.spacing_fraction": text}))

# Case 33: the build check of the shade factor and of the shares of water
for text in ("1", "0.99", "1.01"):
    show(33, "build_fails_with_shade_" + text_name(text),
         build_fails({"terrain.light.shade_factor": text}))
for name, identifier in (("opacity", "terrain.water.opacity_fraction"),
                         ("overlay", "terrain.water.overlay_fraction")):
    for text in ("1", "0.99", "1.01", "0", "-0.01", "0.01"):
        show(33, f"build_fails_with_{name}_" + text_name(text),
             build_fails({identifier: text}))

# Case 34: water at the edge of the map
t = Terrain(1, 1)
t.set_material(0, 0, 0, OPEN)
t.prism[(0, 0, 0)]["full"] = True
faces = water_faces(t)
show(34, "water_faces", len(faces))
show(34, "water_faces_toward_cells_outside_map",
     sum(1 for (prism, n) in faces if not t.in_map(n[0], n[1])))

# Case 35: the six neighbouring cells
for cell in ((1, 1), (1, 2)):
    for direction in AROUND:
        n = neighbour(cell, direction)
        label = direction.replace(" ", "_")
        show(35, f"column_of_{label}_neighbour_of_{cell[0]}_{cell[1]}", n[0])
        show(35, f"row_of_{label}_neighbour_of_{cell[0]}_{cell[1]}", n[1])
        cx0, cz0 = cell_centre(*cell)
        cx1, cz1 = cell_centre(*n)
        assert (cx1 - cx0, cz1 - cz0) == direction_vector(direction)

# Case 36: the cell of a point
POINTS = [
    ("2.5", "0.866", "2_5", "0_866"),
    ("0.45", "0.2165", "0_45", "0_2165"),
    ("0.05", "0.6495", "0_05", "0_6495"),
    ("0.5", "0", "0_5", "0"),
    ("-0.6", "0", "minus_0_6", "0"),
]
for xt, zt, xn, zn in POINTS:
    cell = cell_of_point(Fraction(xt), Fraction(zt))
    candidates = [(c, r) for c in range(-3, 6) for r in range(-3, 6)]
    if xt != "0.5":
        assert cell == nearest_centre(Fraction(xt), Fraction(zt), candidates), (xt, zt)
    show(36, f"column_of_point_{xn}_{zn}", cell[0])
    show(36, f"row_of_point_{xn}_{zn}", cell[1])
assert cell_of_point(Fraction("0.5"), Fraction(0), order=("d", "b", "a")) != \
    cell_of_point(Fraction("0.5"), Fraction(0))

# Case 37: the grid lines of a level view
t = Terrain(3, 3)
show(37, "grid_sides", len(sides_of_map(t)))
half = GRID_WIDTH / 2
step = Fraction(1, 1000)
for offset_x, name in ((half - step, "below"), (half + step, "above")):
    show(37, f"on_grid_line_{name}_half_width", on_grid_line(t, (Fraction(1, 2) + offset_x, Fraction(0))))
show(37, "on_grid_line_at_side_between_cells_0_0_and_1_0", on_grid_line(t, (Fraction(1, 2), Fraction(0))))
show(37, "on_grid_line_at_centre_of_cell_1_1", on_grid_line(t, cell_centre(1, 1)))
show(37, "grey_of_grid_line_over_level_grey_0", grid_grey(level_grey(0)))
show(37, "grey_of_grid_line_over_dark_fill", grid_grey(BLACK_GREY))
show(37, "x_of_point_below_half_width", Fraction(1, 2) + half - step)
show(37, "x_of_point_above_half_width", Fraction(1, 2) + half + step)
show(37, "grid_plane_y_of_cut_at_minus_1", grid_plane_y([-1]))
show(37, "grid_plane_y_of_levels_minus_2_to_minus_4", grid_plane_y([-2, -3, -4]))
show(37, "grid_planes_of_all_levels_view", 0 if grid_plane_y([-1], "all levels") is None else 1)
show(37, "grid_planes_of_surface_view", 0)
PROBE_FIGURE_GREY = Fraction(3, 10)
show(37, "pixel_grey_of_probe_figure_on_grid_line", PROBE_FIGURE_GREY)

# Case 38: the build check of the grid lines
for text in ("0", "-0.001", "0.001"):
    show(38, "build_fails_with_grid_width_" + text_name(text),
         build_fails({"terrain.grid.line_width": text}))
lightest = level_grey(LEVEL_MAX) + AMPLITUDE
for value, name in ((lightest, "lightest_ground"), (lightest - step, "below_lightest_ground"),
                    (lightest + step, "above_lightest_ground"), (Fraction(1), "1"),
                    (1 + step, "above_1")):
    show(38, "build_fails_with_grid_grey_" + name,
         build_fails({"terrain.grid.grey_fraction": decimal_text(value)}))
for text in ("0", "-0.01", "0.01", "1", "1.01"):
    show(38, "build_fails_with_grid_opacity_" + text_name(text),
         build_fails({"terrain.grid.opacity_fraction": text}))
show(38, "lightest_ground_grey", lightest)

# Case 39: a map whose odd rows are one cell shorter
for short, suffix in ((True, ""), (False, "_with_full_rows")):
    t = Terrain(3, 3, short_odd_rows=short)
    fs = t.faces()
    show(39, "ground_faces" + suffix, len(fs))
    show(39, "ground_faces_with_ground_prism_in_cell_2_1" + suffix, sum(1 for f in fs if f.ground[:2] == (2, 1)))
    show(39, "ground_faces_with_open_prism_in_cell_2_1" + suffix, sum(1 for f in fs if f.open[:2] == (2, 1)))
    show(39, "grid_sides" + suffix, len(sides_of_map(t)))
    show(39, "cell_2_1_in_map" + suffix, 1 if t.in_map(2, 1) else 0)

# Case 40: the cell under the pointer in a level view
ORIGIN = (Fraction(13, 10), Fraction(2), Fraction(0))
DIRECTION = (Fraction(0), Fraction(-1), Fraction(1))
point = point_under_pointer(ORIGIN, DIRECTION, grid_plane_y([-1]))
cell = cell_of_point(*point)
assert cell == nearest_centre(point[0], point[1], [(c, r) for c in range(-3, 8) for r in range(-3, 8)])
show(40, "x_of_point_under_pointer", point[0])
show(40, "z_of_point_under_pointer", point[1])
show(40, "column_under_pointer", cell[0])
show(40, "row_under_pointer", cell[1])
floor = point_under_pointer(ORIGIN, DIRECTION, (-1 - 1) * H)
assert cell_of_point(*floor) != cell, "the floor of the cut level gives another cell"
point = point_under_pointer(ORIGIN, DIRECTION, grid_plane_y([-2, -3, -4]))
cell = cell_of_point(*point)
assert cell == nearest_centre(point[0], point[1], [(c, r) for c in range(-3, 8) for r in range(-3, 8)])
show(40, "column_under_pointer_for_levels_minus_2_to_minus_4", cell[0])
show(40, "row_under_pointer_for_levels_minus_2_to_minus_4", cell[1])
show(40, "cells_under_pointer_parallel_to_plane",
     0 if point_under_pointer(ORIGIN, (Fraction(1), Fraction(0), Fraction(0)), grid_plane_y([-1])) is None else 1)
show(40, "cells_under_pointer_pointing_up",
     0 if point_under_pointer(ORIGIN, (Fraction(0), Fraction(1), Fraction(1)), grid_plane_y([-1])) is None else 1)
