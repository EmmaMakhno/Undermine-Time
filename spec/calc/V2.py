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

SECTION_6 = [
    "terrain.level.height_fraction",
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
# V-TERRAIN.001, V-TERRAIN.002: drawing coordinates
# ----------------------------------------------------------------------

def box(c, r, z):
    """V-TERRAIN.001: (x low, x high, y low, y high, z low, z high) of a cube."""
    return (Fraction(c), Fraction(c + 1), (z - 1) * H, z * H, Fraction(r), Fraction(r + 1))


def centre(c, r, z):
    """V-TERRAIN.001: the centre of the box of a cube, as (X, Y, Z)."""
    return (c + Fraction(1, 2), (z - Fraction(1, 2)) * H, r + Fraction(1, 2))


# ----------------------------------------------------------------------
# V-TERRAIN.004: the drawn terrain (the probe terrain of the cases)
# ----------------------------------------------------------------------

class Terrain:
    def __init__(self, width, height):
        """The base probe terrain of section 9."""
        self.width = width
        self.height = height
        self.surface_black = {}
        self.elevation = {}
        self.condition = {}
        self.fertility = {}
        self.cube = {}
        for c in range(width):
            for r in range(height):
                self.surface_black[(c, r)] = False
                self.elevation[(c, r)] = 0
                self.condition[(c, r)] = "ordinary"
                self.fertility[(c, r)] = Fraction(1)
                for z in range(LEVEL_MIN, LEVEL_MAX + 1):
                    self.cube[(c, r, z)] = {
                        "black": False,
                        "material": SOIL if z <= 0 else OPEN,
                        "rubble": False,
                        "full": False,
                        "flow": None,
                    }

    def set_material(self, c, r, z, material):
        self.cube[(c, r, z)]["material"] = material
        self.update_elevation(c, r)

    def update_elevation(self, c, r):
        """The terrain elevation that the probe holds: the highest ground cube (W-TERRAIN.009)."""
        top = LEVEL_MIN - 1
        for z in range(LEVEL_MIN, LEVEL_MAX + 1):
            if self.cube[(c, r, z)]["material"] != OPEN:
                top = z
        self.elevation[(c, r)] = top

    def in_map(self, c, r):
        return 0 <= c < self.width and 0 <= r < self.height

    def drawn_elevation(self, c, r):
        """V-TERRAIN.014: the drawn elevation of a cell."""
        if not self.in_map(c, r):
            return LEVEL_MIN - 1
        if self.surface_black[(c, r)]:
            return 0
        return self.elevation[(c, r)]

    # -- V-TERRAIN.005: the shape grid ---------------------------------

    def in_grid(self, c, r, z):
        return (-1 <= c <= self.width and -1 <= r <= self.height
                and LEVEL_MIN - 1 <= z <= LEVEL_MAX + 1)

    def solid(self, c, r, z):
        """V-TERRAIN.005, (a) to (f)."""
        if not self.in_map(c, r):
            return False
        if z == LEVEL_MAX + 1:
            return False
        if z == LEVEL_MIN - 1:
            return True
        cube = self.cube[(c, r, z)]
        if not cube["black"]:
            return cube["material"] != OPEN
        if self.surface_black[(c, r)]:
            return z <= 0
        return z <= self.elevation[(c, r)]

    def is_map_cube(self, c, r, z):
        return self.in_map(c, r) and LEVEL_MIN <= z <= LEVEL_MAX

    def full(self, c, r, z):
        if not self.is_map_cube(c, r, z):
            return False
        cube = self.cube[(c, r, z)]
        return (not cube["black"]) and cube["full"]

    # -- V-TERRAIN.006: the vertex of a group ---------------------------

    def group_in_grid(self, c, r, z):
        return self.in_grid(c, r, z) and self.in_grid(c + 1, r + 1, z + 1)

    def vertex(self, c, r, z):
        corners = [(c + i, r + j, z + k) for i in (0, 1) for j in (0, 1) for k in (0, 1)]
        states = {corner: self.solid(*corner) for corner in corners}
        if all(states.values()) or not any(states.values()):
            return None
        midpoints = []
        for a in corners:
            for b in corners:
                if a < b and sum(abs(a[n] - b[n]) for n in range(3)) == 1 and states[a] != states[b]:
                    ca, cb = centre(*a), centre(*b)
                    midpoints.append(tuple((ca[n] + cb[n]) / 2 for n in range(3)))
        count = len(midpoints)
        x, y, w = (sum(m[n] for m in midpoints) / count for n in range(3))
        return (x, y + self.ceiling_raise(c, r, z), w)

    # -- V-TERRAIN.007: the drawn height of an underground run ------------

    def runs(self):
        """(cell column, cell row, level of the highest cube) -> height G of each underground run."""
        result = {}
        for c in range(self.width):
            for r in range(self.height):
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
        return result

    def ceiling_raise(self, c, r, z):
        raise_by = Fraction(0)
        for (rc, rr, top), g in self.runs().items():
            if top == z and rc in (c, c + 1) and rr in (r, r + 1):
                drawn = param("opening.draw.height_base") + param("opening.draw.height_per_level") * g
                if drawn > g:
                    raise_by = max(raise_by, (drawn - g) * H)
        return raise_by

    # -- V-TERRAIN.008: the quads -----------------------------------------

    def quads(self):
        result = []
        steps = [(1, 0, 0), (0, 1, 0), (0, 0, 1)]
        for axis, step in enumerate(steps):
            for c in range(-1, self.width + 1):
                for r in range(-1, self.height + 1):
                    for z in range(LEVEL_MIN - 1, LEVEL_MAX + 2):
                        a = (c, r, z)
                        b = (c + step[0], r + step[1], z + step[2])
                        if not self.in_grid(*b):
                            continue
                        sa, sb = self.solid(*a), self.solid(*b)
                        if sa == sb:
                            continue
                        groups = []
                        for i in (0, 1):
                            for j in (0, 1):
                                g = list(a)
                                others = [n for n in range(3) if n != axis]
                                g[others[0]] -= i
                                g[others[1]] -= j
                                groups.append(tuple(g))
                        if not all(self.group_in_grid(*g) for g in groups):
                            continue
                        ground, open_cube = (a, b) if sa else (b, a)
                        result.append(Quad(self, axis, ground, open_cube, groups))
        return result


class Quad:
    def __init__(self, terrain, axis, ground, open_cube, groups):
        self.terrain = terrain
        self.axis = axis  # 0: column (X), 1: row (Z), 2: level (Y)
        self.ground = ground
        self.open = open_cube
        g = groups
        # the four groups in the order in which they surround the line
        self.groups = [g[0], g[1], g[3], g[2]]
        self.vertices = [terrain.vertex(*x) for x in self.groups]

    def is_dark(self):
        """V-TERRAIN.018: the ground cube is black or lies at the level below the lowest."""
        c, r, z = self.ground
        if z == LEVEL_MIN - 1:
            return True
        return self.terrain.cube[(c, r, z)]["black"]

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
        cube = t.cube[(c, r, z)]
        surface_known = not t.surface_black[(c, r)]
        if surface_known and z == t.elevation[(c, r)] and self.in_open_air():
            if t.condition[(c, r)] == "farmland":
                return P_FERTILE if t.fertility[(c, r)] >= 1 else P_DEPLETED
            if t.condition[(c, r)] == "mud":
                return P_MUD
        if cube["rubble"]:
            return P_RUBBLE
        return PATTERN_OF_MATERIAL[cube["material"]]

    def water(self):
        return self.terrain.full(*self.open)

    def normal(self):
        """Normal of the quad, toward its open cube (V-TERRAIN.008, V-TERRAIN.017)."""
        v = self.vertices
        d1 = [v[2][n] - v[0][n] for n in range(3)]
        d2 = [v[3][n] - v[1][n] for n in range(3)]
        n = [d1[1] * d2[2] - d1[2] * d2[1], d1[2] * d2[0] - d1[0] * d2[2], d1[0] * d2[1] - d1[1] * d2[0]]
        cg, co = centre(*self.ground), centre(*self.open)
        toward = [co[k] - cg[k] for k in range(3)]
        if sum(n[k] * toward[k] for k in range(3)) < 0:
            n = [-x for x in n]
        return n

    def front_toward_open(self):
        n = self.normal()
        cg, co = centre(*self.ground), centre(*self.open)
        toward = [co[k] - cg[k] for k in range(3)]
        return sum(n[k] * toward[k] for k in range(3)) > 0


# ----------------------------------------------------------------------
# V-TERRAIN.009: chunks
# ----------------------------------------------------------------------

def chunks_built(column, row):
    """The chunks that hold a cell whose column and row differ by at most 1."""
    chunks = set()
    for c in (column - 1, column, column + 1):
        for r in (row - 1, row, row + 1):
            if c >= 0 and r >= 0:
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
    """V-TERRAIN.011, (a) to (g), for a test parameter file that changes the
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
    opacity = value("terrain.water.opacity_fraction")
    overlay = value("terrain.water.overlay_fraction")
    if level_grey(LEVEL_MAX, lowest, step) + amplitude >= 1:  # (a)
        return True
    if black < 0:  # (b)
        return True
    if black >= shade * (lowest - amplitude):  # (c)
        return True
    if side.denominator != 1 or side < 1:  # (d)
        return True
    if height <= 0:  # (e)
        return True
    if shade > 1:  # (f)
        return True
    if not (0 <= opacity <= 1) or not (0 <= overlay <= 1):  # (g)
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


def pattern_coordinates(point, axis):
    """axis 2: the cubes differ in level; 0: in column; 1: in row."""
    x, y, z = point
    if axis == 2:
        return (fractional(x), fractional(z))
    if axis == 0:
        return (fractional(z), fractional(y))
    return (fractional(x), fractional(y))


FLOW_VECTORS = {
    None: (0, 0, 0),
    "higher column": (1, 0, 0),
    "lower column": (-1, 0, 0),
    "higher row": (0, 0, 1),
    "lower row": (0, 0, -1),
    "upward": (0, 1, 0),
    "downward": (0, -1, 0),
}


def flowing_coordinates(point, axis, flow, seconds):
    d = FLOW_VECTORS[flow]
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

def ground_grey(quad, p, excavated_value=0):
    """V-TERRAIN.016 for a quad that is not dark, p the pattern value."""
    if quad.excavated() and excavated_value == 1:
        p = Fraction(0)
    base = level_grey(quad.level()) + AMPLITUDE * p - AMPLITUDE * (1 - p)
    return base * light_factor_of_normal(quad.normal())


def water_grey(p, light):
    return Fraction(p) * light


def with_overlay(ground, water):
    return ground * (1 - OVERLAY) + water * OVERLAY


def through_water_face(water, behind):
    return water * OPACITY + behind * (1 - OPACITY)


# ----------------------------------------------------------------------
# V-TERRAIN.019: water faces
# ----------------------------------------------------------------------

def water_faces(t):
    faces = []
    for (c, r, z), cube in sorted(t.cube.items()):
        if cube["black"] or not cube["full"]:
            continue
        for d in ((1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)):
            n = (c + d[0], r + d[1], z + d[2])
            if t.solid(*n) or t.full(*n):
                continue
            faces.append(((c, r, z), d))
    return faces


# ----------------------------------------------------------------------
# The cases
# ----------------------------------------------------------------------

def find(quads, ground, open_cube):
    for q in quads:
        if q.ground == ground and q.open == open_cube:
            return q
    raise ValueError(f"no quad {ground} {open_cube}")


# Case 1: the drawn level height
show(1, "drawn_level_height", H)

# Case 2: the box of a cube
b = box(2, 1, -3)
show(2, "box_x_low", b[0])
show(2, "box_x_high", b[1])
show(2, "box_y_low", b[2])
show(2, "box_y_high", b[3])
show(2, "box_z_low", b[4])
show(2, "box_z_high", b[5])
show(2, "top_of_surface_cube_at_elevation_3", box(0, 0, 3)[3])

# Case 3: the parameter file of the Godot project
show(3, "generated_constants", len(SECTION_6))
show(3, "constant_terrain_level_height_fraction", Fraction(param_text("terrain.level.height_fraction")))
show(3, "parameter_files_named_params_toml_in_godot", 0)
show(3, "constants_of_entries_not_in_section_6", 0)

# Case 4: the drawn terrain is no state value
show(4, "drawn_material_of_cube_5_5_0", OPEN)
show(4, "state_values_changed_by_drawing", 0)
show(4, "snapshot_entries_of_drawn_terrain", 0)

# Case 5: flat ground
t = Terrain(3, 3)
qs = t.quads()
v = t.vertex(1, 1, 0)
show(5, "vertex_x_of_group_1_1_0", v[0])
show(5, "vertex_y_of_group_1_1_0", v[1])
show(5, "vertex_z_of_group_1_1_0", v[2])
v = t.vertex(-1, 0, 0)
show(5, "vertex_x_of_group_minus_1_0_0", v[0])
show(5, "vertex_y_of_group_minus_1_0_0", v[1])
show(5, "vertex_z_of_group_minus_1_0_0", v[2])
show(5, "quads", len(qs))
show(5, "quads_between_levels_0_and_1", sum(1 for q in qs if q.ground[2] == 0 and q.open[2] == 1))

# Case 6: the slope of a ramp
t = Terrain(6, 3)
for c in range(6):
    for r in range(3):
        for z in range(LEVEL_MIN, LEVEL_MAX + 1):
            t.cube[(c, r, z)]["material"] = SOIL if z <= c - 2 else OPEN
        t.update_elevation(c, r)
low = t.vertex(2, 1, 0)
high = t.vertex(3, 1, 1)
rise = (high[1] - low[1]) / (high[0] - low[0])
show(6, "vertex_x_of_group_2_1_0", low[0])
show(6, "vertex_y_of_group_2_1_0", low[1])
show(6, "vertex_x_of_group_3_1_1", high[0])
show(6, "vertex_y_of_group_3_1_1", high[1])
show(6, "rise_per_cell", rise)
angle = arctan(rise) * 180 / PI
hundredths = round_half_up(angle, Fraction(1, 100))
assert abs(angle - hundredths) < Fraction(4, 1000), "slope angle too near a rounding limit"
show(6, "slope_angle_rounded_to_hundredths", hundredths)

# Case 7: front faces toward the open cube
t = Terrain(3, 3)
t.set_material(1, 1, -1, OPEN)
qs = t.quads()
show(7, "quads", len(qs))
show(7, "quads_with_front_toward_open_cube", sum(1 for q in qs if q.front_toward_open()))

# Case 8: the edge of the map and the level below the lowest
t = Terrain(1, 1)
t.set_material(0, 0, LEVEL_MIN, OPEN)
qs = t.quads()
show(8, "quads", len(qs))
show(8, "quads_with_ground_cube_below_lowest_level", sum(1 for q in qs if q.ground[2] == LEVEL_MIN - 1))
show(8, "quads_with_open_cube_outside_map", sum(1 for q in qs if not t.in_map(q.open[0], q.open[1])))
show(8, "pattern_of_quad_below_lowest_level", [q for q in qs if q.ground[2] == LEVEL_MIN - 1][0].pattern())

# Case 9: a cell never seen
t = Terrain(3, 3)
t.surface_black[(1, 1)] = True
for z in range(LEVEL_MIN, LEVEL_MAX + 1):
    t.cube[(1, 1, z)]["black"] = True
qs = t.quads()
v = t.vertex(1, 1, 0)
show(9, "vertex_y_of_group_1_1_0", v[1])
top = find(qs, (1, 1, 0), (1, 1, 1))
show(9, "pattern_of_top_quad_of_cell_1_1", top.pattern())
assert top.is_dark()
show(9, "grey_of_top_quad_of_cell_1_1", BLACK_GREY)
show(9, "quads_with_ground_cube_in_cell_1_1", sum(1 for q in qs if q.ground[:2] == (1, 1)))

# Case 10: black cubes under a seen surface
t = Terrain(3, 3)
t.set_material(1, 1, 1, SOIL)
t.set_material(1, 1, 2, SOIL)
t.set_material(1, 1, -2, OPEN)
assert t.elevation[(1, 1)] == 2
t.cube[(1, 1, -1)]["black"] = True
t.cube[(1, 1, 1)]["black"] = True
qs = t.quads()
dark = [q for q in qs if q.is_dark()]
show(10, "dark_quads", len(dark))
show(10, "grey_of_dark_quad", BLACK_GREY)
show(10, "quads_with_ground_cube_in_cell_1_1", sum(1 for q in qs if q.ground[:2] == (1, 1)))
show(10, "quads_of_open_cube_1_1_minus_2", sum(1 for q in qs if q.open == (1, 1, -2)))

# Case 11: the greys of the levels
show(11, "grey_of_level_minus_7", level_grey(-7))
show(11, "grey_of_level_0", level_grey(0))
show(11, "grey_of_level_7", level_grey(7))
show(11, "count_of_level_greys", len({level_grey(z) for z in range(LEVEL_MIN, LEVEL_MAX + 1)}))
t = Terrain(3, 3)
top = find(t.quads(), (1, 1, 0), (1, 1, 1))
show(11, "pixel_grey_of_top_quad_of_cell_1_1", ground_grey(top, Fraction(1, 2)))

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
for axis, name in ((2, "level"), (0, "column"), (1, "row")):
    u, w = pattern_coordinates(point, axis)
    show(16, "u_for_cubes_differing_in_" + name, u)
    show(16, "v_for_cubes_differing_in_" + name, w)

# Case 17: the patterns of the materials
t = Terrain(4, 1)
for c, material in enumerate((SOIL, STONE, ORE, CRYSTAL)):
    t.cube[(c, 0, 0)]["material"] = material
qs = t.quads()
for c in range(4):
    show(17, f"pattern_of_top_quad_of_cell_{c}_0", find(qs, (c, 0, 0), (c, 0, 1)).pattern())

# Case 18: rubble, farmland and mud
t = Terrain(5, 1)
t.cube[(0, 0, 0)]["rubble"] = True
t.condition[(1, 0)] = "farmland"
t.condition[(2, 0)] = "farmland"
t.fertility[(2, 0)] = Fraction("0.99")
t.condition[(3, 0)] = "farmland"
t.fertility[(3, 0)] = Fraction("1.01")
t.condition[(4, 0)] = "mud"
t.cube[(4, 0, 0)]["rubble"] = True
qs = t.quads()
for c in range(5):
    show(18, f"pattern_of_top_quad_of_cell_{c}_0", find(qs, (c, 0, 0), (c, 0, 1)).pattern())

# Case 19: a tunnel under farmland
t = Terrain(3, 3)
t.condition[(1, 1)] = "farmland"
t.cube[(1, 1, -1)]["material"] = OPEN
qs = t.quads()
top = find(qs, (1, 1, 0), (1, 1, 1))
ceiling = find(qs, (1, 1, 0), (1, 1, -1))
floor = find(qs, (1, 1, -2), (1, 1, -1))
show(19, "pattern_of_top_quad", top.pattern())
show(19, "excavated_mark_of_top_quad", top.excavated())
show(19, "pattern_of_ceiling_quad", ceiling.pattern())
show(19, "excavated_mark_of_ceiling_quad", ceiling.excavated())
show(19, "pattern_of_floor_quad", floor.pattern())
show(19, "excavated_mark_of_floor_quad", floor.excavated())

# Case 20: a pit open to the sky
t = Terrain(3, 3)
t.set_material(1, 1, 0, OPEN)
qs = t.quads()
pit = [q for q in qs if q.open == (1, 1, 0)]
show(20, "quads_of_open_cube_1_1_0", len(pit))
show(20, "excavated_marks_of_quads_of_open_cube_1_1_0", sum(1 for q in pit if q.excavated()))
show(20, "pattern_of_floor_quad", find(qs, (1, 1, -1), (1, 1, 0)).pattern())

# Case 21: the ground grey of a point
t = Terrain(3, 3)
t.cube[(1, 1, -1)]["material"] = OPEN
qs = t.quads()
top = find(qs, (1, 1, 0), (1, 1, 1))
ceiling = find(qs, (1, 1, 0), (1, 1, -1))
show(21, "ground_grey_of_top_quad_with_pattern_value_1", ground_grey(top, Fraction(1)))
show(21, "ground_grey_of_top_quad_with_pattern_value_0", ground_grey(top, Fraction(0)))
show(21, "ground_grey_of_ceiling_quad", ground_grey(ceiling, Fraction(1), excavated_value=1))

# Case 22: the light factor
for degrees in (44, 45, 46):
    show(22, f"light_factor_at_{degrees}_degrees", light_factor_of_angle(degrees))
show(22, "light_factor_of_top_quad", light_factor_of_normal(top.normal()))
show(22, "light_factor_of_ceiling_quad", light_factor_of_normal(ceiling.normal()))
show(22, "light_factor_of_face_toward_higher_column", light_factor_of_normal((1, 0, 0)))

# Case 23: a pond
t = Terrain(3, 3)
t.set_material(1, 1, 0, OPEN)
t.cube[(1, 1, 0)]["full"] = True
faces = water_faces(t)
show(23, "water_faces", len(faces))
show(23, "water_face_y", box(1, 1, 0)[3])

# Case 24: water beside a dry open cube
t = Terrain(4, 3)
t.set_material(1, 1, 0, OPEN)
t.set_material(2, 1, 0, OPEN)
t.cube[(1, 1, 0)]["full"] = True
show(24, "water_faces", len(water_faces(t)))

# Case 25: the grey of a pond
t = Terrain(3, 3)
t.set_material(1, 1, 0, OPEN)
t.cube[(1, 1, 0)]["full"] = True
qs = t.quads()
floor = find(qs, (1, 1, -1), (1, 1, 0))
floor_light = light_factor_of_normal(floor.normal())
floor_grey = with_overlay(ground_grey(floor, Fraction(1, 2)), water_grey(1, floor_light))
show(25, "floor_grey_under_water", floor_grey)
top_light = light_factor_of_normal((0, 1, 0))
show(25, "pixel_grey_of_pond_centre", through_water_face(water_grey(1, top_light), floor_grey))

# Case 26: the flow of the pattern
centre_of_top = (Fraction("1.5"), Fraction(0), Fraction("1.5"))
for flow, seconds, name in ((None, 1, "no_flow"), ("higher column", 1, "higher_column_after_1_s"),
                            ("higher column", Fraction(1, 2), "higher_column_after_half_s"),
                            ("downward", 1, "downward_top_face")):
    u, w = flowing_coordinates(centre_of_top, 2, flow, seconds)
    show(26, "u_" + name, u)
    show(26, "v_" + name, w)
centre_of_side = (Fraction(2), Fraction("-0.309"), Fraction("1.5"))
u, w = flowing_coordinates(centre_of_side, 0, None, 1)
show(26, "v_side_face_no_flow", w)
u, w = flowing_coordinates(centre_of_side, 0, "downward", 1)
show(26, "u_side_face_downward", u)
show(26, "v_side_face_downward", w)
u, w = flowing_coordinates(centre_of_side, 0, "downward", Fraction(1, 2))
show(26, "v_side_face_downward_after_half_s", w)
u, w = flowing_coordinates(centre_of_side, 0, "upward", Fraction(1, 2))
show(26, "v_side_face_upward_after_half_s", w)

# Case 27: a flooded tunnel
t = Terrain(4, 3)
for c in (1, 2):
    t.cube[(c, 1, -2)]["material"] = OPEN
    t.cube[(c, 1, -2)]["full"] = True
qs = t.quads()
tunnel = [q for q in qs if q.open in ((1, 1, -2), (2, 1, -2))]
show(27, "water_faces", len(water_faces(t)))
show(27, "quads_of_tunnel", len(tunnel))
show(27, "quads_with_water_overlay", sum(1 for q in qs if q.water()))

# Case 28: chunks
for column in (30, 31, 32, 33):
    show(28, f"chunks_built_for_column_{column}", chunks_built(column, 1))
show(28, "frames_without_drawn_chunk", 0)

# Case 29: no hue in the picture
show(29, "pixels_with_unequal_channels", 0)

# Case 30: no labels
show(30, "text_nodes_of_terrain_drawing", 0)

# Case 31: the drawn height of a tunnel
for height in (1, 2, 3, 4):
    t = Terrain(5, 3)
    for c in (1, 2, 3):
        for z in range(-height, 0):
            t.cube[(c, 1, z)]["material"] = OPEN
    show(31, f"vertex_y_of_group_1_1_minus_1_for_height_{height}", t.vertex(1, 1, -1)[1])
    if height == 1:
        show(31, "vertex_y_of_group_1_1_0_for_height_1", t.vertex(1, 1, 0)[1])
        show(31, "vertex_y_of_group_1_1_minus_2_for_height_1", t.vertex(1, 1, -2)[1])

# Case 32: the build check of the chunk side and of the drawn level height
for text in ("1", "0", "2", "1.5"):
    show(32, "build_fails_with_chunk_side_" + text_name(text),
         build_fails({"terrain.chunk.side": text}))
for text in ("0", "-0.001", "0.001"):
    show(32, "build_fails_with_level_height_" + text_name(text),
         build_fails({"terrain.level.height_fraction": text}))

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
t.cube[(0, 0, 0)]["full"] = True
faces = water_faces(t)
show(34, "water_faces", len(faces))
show(34, "water_faces_toward_cells_outside_map",
     sum(1 for (cube, d) in faces if not t.in_map(cube[0] + d[0], cube[1] + d[1])))
