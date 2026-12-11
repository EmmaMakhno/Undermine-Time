"""Expected numbers of the tests of U1-units.md."""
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


def limited(number):
    """F-FIX.018"""
    return max(SMALLEST, min(LARGEST, number))


def raw_of(value):
    """F-FIX.019: the raw value of the fixed-point number nearest to an exact value."""
    return limited(default_rounding(Fraction(value) / UNIT))


def raw_of_whole(number):
    """F-FIX.020"""
    return limited(number * 2**FRACTION_BITS)


def whole_quotient(dividend, divisor):
    """F-FIX.008: the whole quotient and the remainder."""
    if divisor == 0:
        if dividend > 0:
            return LARGEST, 0
        if dividend < 0:
            return SMALLEST, 0
        return 0, 0
    quotient = dividend // divisor
    return quotient, dividend - divisor * quotient


def is_whole_text(identifier, values):
    """F-FIX.021: a parameter whose decimal text holds no decimal point is read as a whole number."""
    return "." not in values[identifier]


def rounded(value, places):
    """The value rounded by the default rounding to a count of decimal places, as the GDD writes it."""
    scale = Fraction(10) ** places
    return Fraction(default_rounding(Fraction(value) * scale)) / scale


# ----------------------------------------------------------------------
# Parameter files: the values of params.toml as decimal texts, and the
# test parameter files that the cases name
# ----------------------------------------------------------------------

NAMES = [
    "soldier.base.hit_points",
    "soldier.base.damage_rate",
    "unit.resistance.soldier_fraction",
    "unit.range.base",
    "unit.range.per_soldier",
    "unit.size.soldiers_max",
    "unit.height.base",
    "unit.height.soldiers_per_level",
]


def text_of(identifier):
    entry = PARAMS
    for part in identifier.split("."):
        entry = entry[part]
    return entry["value"]


BASE = {name: text_of(name) for name in NAMES}


def file_with(**changes):
    """A test parameter file: params.toml with the entries that a case names."""
    values = dict(BASE)
    for key, text in changes.items():
        values[key.replace("__", ".")] = text
    return values


def value(values, identifier):
    return Fraction(values[identifier])


# ----------------------------------------------------------------------
# One function per rule of U1-units.md
# ----------------------------------------------------------------------

SOLDIER_UNIT = "soldier unit"
WORKER = "worker"
SPY = "spy"

# The start of a case (section 9 of F2-state-snapshots.md): 2 players, and
# state.next_identifier is 1.
PLAYER_COUNT = 2
FIRST_IDENTIFIER = 1
# The probe (f) of section 9 of U1-units.md: the maximum hit points of a worker
# and of a spy, in hit points, in place of the rules of U3 and Y1.
PROBE_MAXIMUM_OF_WORKER_AND_SPY = 100


class Unit:
    def __init__(self, kind, owner, melee, ranged, magic, hit_points_raw):
        self.kind = kind  # U-UNIT.001
        self.owner = owner  # U-UNIT.002
        self.melee = melee  # U-UNIT.003
        self.ranged = ranged
        self.magic = magic
        self.hit_points_raw = hit_points_raw
        self.identifier = None  # F-STATE.010


class Match:
    """The units of one case and state.next_identifier (F-STATE.010)."""

    def __init__(self):
        self.units = []
        self.next_identifier = FIRST_IDENTIFIER


def size(unit):
    """U-UNIT.004"""
    return unit.melee + unit.ranged + unit.magic


def counts_allowed(unit, values):
    """U-UNIT.005 (a) to (c) and U-UNIT.019 (a) to (c)."""
    if min(unit.melee, unit.ranged, unit.magic) < 0:
        return False
    n = size(unit)
    if unit.kind == SOLDIER_UNIT:
        return 0 < n <= value(values, "unit.size.soldiers_max")
    return n == 0


def creation_allowed(unit, values):
    """U-UNIT.005: whether a creating rule creates the unit."""
    if not counts_allowed(unit, values):
        return False
    if unit.owner < 0 or unit.owner >= PLAYER_COUNT:
        return False
    return 0 <= unit.hit_points_raw <= maximum_hit_points_raw(unit, values)


def create(match, unit, values):
    """U-UNIT.005 for a creating rule, and F-STATE.010: a unit that is not created takes no identifier."""
    if creation_allowed(unit, values):
        unit.identifier = match.next_identifier
        match.next_identifier += 1
        match.units.append(unit)
        return 1
    return 0


def change(unit, melee, ranged, magic, values):
    """U-UNIT.019 for a rule that changes soldier counts, then U-UNIT.020."""
    changed = Unit(unit.kind, unit.owner, melee, ranged, magic, unit.hit_points_raw)
    if not counts_allowed(changed, values):
        return 0
    unit.melee, unit.ranged, unit.magic = melee, ranged, magic
    if unit.kind == SOLDIER_UNIT:
        unit.hit_points_raw = min(unit.hit_points_raw, maximum_hit_points_raw(unit, values))
    return 1


def maximum_hit_points_raw(unit, values):
    """U-UNIT.007; for a worker and a spy the probe (f) of section 9."""
    if unit.kind != SOLDIER_UNIT:
        return raw_of_whole(PROBE_MAXIMUM_OF_WORKER_AND_SPY)
    return raw_of(size(unit) * value(values, "soldier.base.hit_points"))


def raise_hit_points(unit, amount_raw, values):
    """U-UNIT.008, and U-UNIT.021 for a unit whose hit points are 0."""
    if unit.hit_points_raw == 0:
        return
    amount_raw = max(0, amount_raw)
    unit.hit_points_raw = min(limited(unit.hit_points_raw + amount_raw), maximum_hit_points_raw(unit, values))


def lower_hit_points(unit, amount_raw):
    """U-UNIT.009, and U-UNIT.006: no soldier count changes."""
    amount_raw = max(0, amount_raw)
    unit.hit_points_raw = max(0, limited(unit.hit_points_raw - amount_raw))


def attacks(unit, damage_type):
    """U-UNIT.010"""
    return {"melee": unit.melee, "ranged": unit.ranged, "magic": unit.magic}[damage_type]


def damage_per_second(values):
    """U-UNIT.011"""
    return value(values, "soldier.base.damage_rate")


def resisting_soldiers(unit, damage_type):
    """U-UNIT.012"""
    return {"melee": unit.ranged, "magic": unit.melee, "ranged": unit.magic}[damage_type]


NO_DAMAGE_TYPE = None


def damage_taken_raw(unit, damage_type, d_raw, values, factors=()):
    """U-UNIT.013: d, (1 - r)^k and every damage factor multiplied exactly, rounded once."""
    r = value(values, "unit.resistance.soldier_fraction")
    if unit.kind != SOLDIER_UNIT or damage_type is NO_DAMAGE_TYPE:
        k = 0
    else:
        k = resisting_soldiers(unit, damage_type)
    exact = max(0, d_raw) * UNIT * (1 - r) ** k
    for factor in factors:
        exact *= Fraction(factor)
    return raw_of(exact)


def deal(unit, damage_type, d_raw, values, factors=()):
    """U-UNIT.013 with U-UNIT.009."""
    taken = damage_taken_raw(unit, damage_type, d_raw, values, factors)
    lower_hit_points(unit, taken)
    return taken


def range_raw(unit, values):
    """U-UNIT.014: the range of a soldier unit."""
    if unit.kind != SOLDIER_UNIT:
        raise ValueError("U-UNIT.014 gives a range only to a soldier unit")
    n = size(unit)
    return raw_of(value(values, "unit.range.base") + n * value(values, "unit.range.per_soldier"))


def unit_height(unit, values):
    """U-UNIT.015, and U-UNIT.017 for a worker and a spy."""
    n = size(unit) if unit.kind == SOLDIER_UNIT else 1
    quotient, _ = whole_quotient(n, int(value(values, "unit.height.soldiers_per_level")))
    return limited(int(value(values, "unit.height.base")) + quotient)


def full_size(unit, values):
    """U-UNIT.016, and U-UNIT.017 for a worker and a spy."""
    if unit.kind != SOLDIER_UNIT:
        return 1
    n = size(unit)
    _, remainder = whole_quotient(n, int(value(values, "unit.height.soldiers_per_level")))
    return 1 if n == 1 or remainder == 0 else 0


def build_fails(values):
    """U-UNIT.018"""
    if value(values, "unit.size.soldiers_max") < 1:
        return 1
    if value(values, "unit.height.soldiers_per_level") < 1:
        return 1
    if not is_whole_text("unit.height.base", values):
        return 1
    if value(values, "unit.height.base") < 1:
        return 1
    r = value(values, "unit.resistance.soldier_fraction")
    if r < 0 or r > 1:
        return 1
    if value(values, "soldier.base.hit_points") <= 0:
        return 1
    if value(values, "soldier.base.damage_rate") < 0:
        return 1
    if value(values, "unit.range.base") < 0 or value(values, "unit.range.per_soldier") < 0:
        return 1
    return 0


def soldier_unit(melee, ranged, magic, owner=0, hit_points=None, values=BASE):
    unit = Unit(SOLDIER_UNIT, owner, melee, ranged, magic, 0)
    unit.hit_points_raw = maximum_hit_points_raw(unit, values) if hit_points is None else hit_points
    return unit


def hit_points(number):
    """A count of hit points that a case states, as a raw value (F-FIX.020)."""
    return raw_of_whole(number)


def kind_flag(unit, kind):
    return 1 if unit.kind == kind else 0


# ----------------------------------------------------------------------
# The cases, in the order of the rule file
# ----------------------------------------------------------------------

# Case 1: the kind, the player and the soldier counts of a new unit
match = Match()
created = create(match, Unit(SOLDIER_UNIT, 1, 1, 2, 0, hit_points(300)), BASE)
created += create(match, Unit(WORKER, 0, 0, 0, 0, hit_points(100)), BASE)
created += create(match, Unit(SPY, 1, 0, 0, 0, hit_points(100)), BASE)
a, b, c = match.units
show(1, "created", created)
show(1, "kind_is_soldier_unit_of_a", kind_flag(a, SOLDIER_UNIT))
show(1, "kind_is_worker_of_a", kind_flag(a, WORKER))
show(1, "kind_is_worker_of_b", kind_flag(b, WORKER))
show(1, "kind_is_spy_of_b", kind_flag(b, SPY))
show(1, "kind_is_spy_of_c", kind_flag(c, SPY))
show(1, "owner_of_a", a.owner)
show(1, "owner_of_b", b.owner)
show(1, "owner_of_c", c.owner)
show(1, "melee_soldiers_of_a", a.melee)
show(1, "ranged_soldiers_of_a", a.ranged)
show(1, "magic_soldiers_of_a", a.magic)
show(1, "melee_soldiers_of_b", b.melee)

# Case 2: the size of a unit
a = soldier_unit(1, 3, 2)
b = soldier_unit(0, 0, 4)
c = Unit(WORKER, 0, 0, 0, 0, hit_points(100))
show(2, "size_of_a", size(a))
show(2, "size_of_b", size(b))
show(2, "size_of_c", size(c))

# Case 3: a soldier unit at the upper limit of the size
match = Match()
created_a = create(match, Unit(SOLDIER_UNIT, 0, 3, 0, 2, hit_points(100)), BASE)
created_b = create(match, Unit(SOLDIER_UNIT, 0, 0, 6, 0, hit_points(100)), BASE)
created_c = create(match, Unit(SOLDIER_UNIT, 0, 4, 0, 3, hit_points(100)), BASE)
show(3, "created", created_a + created_b + created_c)
show(3, "created_a", created_a)
show(3, "created_b", created_b)
show(3, "created_c", created_c)

# Case 4: a unit at the lower limit of the size, and the soldier counts of a worker and a spy
match = Match()
tries = [
    Unit(SOLDIER_UNIT, 0, 0, 0, 0, hit_points(0)),
    Unit(SOLDIER_UNIT, 0, 0, 1, 0, hit_points(100)),
    Unit(SOLDIER_UNIT, 0, 1, 0, 1, hit_points(100)),
    Unit(WORKER, 0, 0, 0, 0, hit_points(100)),
    Unit(WORKER, 0, 1, 0, 0, hit_points(100)),
    Unit(SPY, 0, 0, 1, 0, hit_points(100)),
    Unit(SOLDIER_UNIT, 0, -1, 2, 0, hit_points(100)),
]
flags = [create(match, unit, BASE) for unit in tries]
show(4, "created", sum(flags))
for letter, flag in zip("abcdefg", flags):
    show(4, f"created_{letter}", flag)
show(4, "identifier_of_b", tries[1].identifier)
show(4, "identifier_of_c", tries[2].identifier)
show(4, "identifier_of_d", tries[3].identifier)
show(4, "state.next_identifier", match.next_identifier)

# Case 5: a rule changes the soldier counts of a unit
a = soldier_unit(2, 2, 1)
b = soldier_unit(0, 0, 6)
c = soldier_unit(0, 1, 0)
d = soldier_unit(1, 0, 1)
e = Unit(WORKER, 0, 0, 0, 0, hit_points(100))
f = soldier_unit(1, 1, 0)
show(5, "changed_a", change(a, 2, 2, 2, BASE))
show(5, "magic_soldiers_of_a", a.magic)
show(5, "changed_b", change(b, 0, 0, 7, BASE))
show(5, "magic_soldiers_of_b", b.magic)
show(5, "changed_c", change(c, 0, 0, 0, BASE))
show(5, "ranged_soldiers_of_c", c.ranged)
show(5, "changed_d", change(d, 1, 0, 0, BASE))
show(5, "magic_soldiers_of_d", d.magic)
show(5, "changed_e", change(e, 1, 0, 0, BASE))
show(5, "melee_soldiers_of_e", e.melee)
show(5, "changed_f", change(f, -1, 2, 0, BASE))
show(5, "ranged_soldiers_of_f", f.ranged)
show(5, "melee_soldiers_of_f", f.melee)

# Case 6: the mixes of soldiers that a soldier unit can have
match = Match()
for melee in range(8):
    for ranged in range(8):
        for magic in range(8):
            create(match, Unit(SOLDIER_UNIT, 0, melee, ranged, magic, hit_points(100)), BASE)
units = match.units
by_size = {n: [unit for unit in units if size(unit) == n] for n in range(1, 7)}


def types_in(unit):
    return sum(1 for count in (unit.melee, unit.ranged, unit.magic) if count > 0)


show(6, "created", len(units))
for n in range(1, 7):
    show(6, f"units_of_size_{n}", len(by_size[n]))
show(6, "same_type_duals", sum(1 for unit in by_size[2] if types_in(unit) == 1))
show(6, "triples_of_one_type", sum(1 for unit in by_size[3] if types_in(unit) == 1))
show(6, "triples_of_two_types", sum(1 for unit in by_size[3] if types_in(unit) == 2))
show(6, "triples_of_three_types", sum(1 for unit in by_size[3] if types_in(unit) == 3))
# Numbers that the GDD states, reproduced under the names of the rule file
show(6, "base_unit_types", len(by_size[1]))
show(6, "mixed_duals", sum(1 for unit in by_size[2] if types_in(unit) == 2))
show(6, "triples", len(by_size[3]))
show(6, "mixes_of_4_soldiers", len(by_size[4]))
show(6, "mixes_of_5_soldiers", len(by_size[5]))
show(6, "mixes_of_6_soldiers", len(by_size[6]))
show(6, "units_across_all_sizes", len(units))
show(6, "enemies_of_the_same_size_4", len(by_size[4]) - 1)
show(6, "enemies_of_the_same_size_5", len(by_size[5]) - 1)
show(6, "enemies_of_the_same_size_6", len(by_size[6]) - 1)

# Case 7: damage changes no soldier count
a = soldier_unit(1, 1, 0, hit_points=hit_points(200))
b = soldier_unit(0, 0, 3, hit_points=hit_points(300))
lower_hit_points(a, hit_points(150))
lower_hit_points(b, hit_points(300))
show(7, "hit_points_raw_of_a", a.hit_points_raw)
show(7, "melee_soldiers_of_a", a.melee)
show(7, "ranged_soldiers_of_a", a.ranged)
show(7, "hit_points_raw_of_b", b.hit_points_raw)
show(7, "magic_soldiers_of_b", b.magic)

# Case 8: the maximum hit points
a = soldier_unit(0, 0, 1)
b = soldier_unit(1, 1, 0)
c = soldier_unit(0, 2, 0)
d = soldier_unit(1, 1, 1)
e = soldier_unit(2, 2, 2)
for letter, unit in zip("abcde", (a, b, c, d, e)):
    show(8, f"maximum_hit_points_raw_of_{letter}", maximum_hit_points_raw(unit, BASE))
show(8, "maximum_hit_points_of_single", maximum_hit_points_raw(a, BASE) * UNIT)
show(8, "hit_points_of_dual_per_single", Fraction(maximum_hit_points_raw(b, BASE), maximum_hit_points_raw(a, BASE)))
show(8, "hit_points_of_triple_per_single", Fraction(maximum_hit_points_raw(d, BASE), maximum_hit_points_raw(a, BASE)))

# Case 9: the maximum hit points are formed exactly and rounded once
file_9 = file_with(soldier__base__hit_points="33.3")
a = soldier_unit(0, 0, 1, values=file_9)
b = soldier_unit(1, 1, 1, values=file_9)
c = soldier_unit(2, 2, 2, values=file_9)
show(9, "maximum_hit_points_raw_of_a", maximum_hit_points_raw(a, file_9))
show(9, "maximum_hit_points_raw_of_b", maximum_hit_points_raw(b, file_9))
show(9, "maximum_hit_points_raw_of_c", maximum_hit_points_raw(c, file_9))

# Case 10: the hit points of a soldier unit at the upper limit
start = hit_points(195)
a = soldier_unit(1, 0, 1, hit_points=start - 1)
b = soldier_unit(1, 0, 1, hit_points=start)
c = soldier_unit(1, 0, 1, hit_points=start + 1)
for unit in (a, b, c):
    raise_hit_points(unit, hit_points(5), BASE)
show(10, "maximum_hit_points_raw_of_a", maximum_hit_points_raw(a, BASE))
show(10, "hit_points_raw_of_a", a.hit_points_raw)
show(10, "hit_points_raw_of_b", b.hit_points_raw)
show(10, "hit_points_raw_of_c", c.hit_points_raw)

# Case 11: the hit points of a unit at the lower limit
start = hit_points(10)
a = soldier_unit(0, 1, 0, hit_points=start - 1)
b = soldier_unit(0, 1, 0, hit_points=start)
c = soldier_unit(0, 1, 0, hit_points=start + 1)
d = Unit(WORKER, 0, 0, 0, 0, hit_points(3))
for unit in (a, b, c):
    lower_hit_points(unit, hit_points(10))
lower_hit_points(d, hit_points(5))
show(11, "hit_points_raw_of_a", a.hit_points_raw)
show(11, "hit_points_raw_of_b", b.hit_points_raw)
show(11, "hit_points_raw_of_c", c.hit_points_raw)
show(11, "hit_points_raw_of_d", d.hit_points_raw)

# Case 12: the attacks of a soldier unit and their damage per second
a = soldier_unit(1, 3, 2)
b = soldier_unit(0, 0, 1)
c = soldier_unit(1, 1, 0)
for letter, unit in zip("abc", (a, b, c)):
    for damage_type in ("melee", "ranged", "magic"):
        show(12, f"{damage_type}_attacks_of_{letter}", attacks(unit, damage_type))
show(12, "attacks_of_a", sum(attacks(a, damage_type) for damage_type in ("melee", "ranged", "magic")))
for damage_type in ("melee", "ranged", "magic"):
    show(12, f"damage_per_second_of_{damage_type}_attacks_of_a", damage_per_second(BASE))

# Case 13: the damage per second follows the parameter
file_13 = file_with(soldier__base__damage_rate="7.5")
show(13, "damage_per_second_of_ranged_attacks_of_a", damage_per_second(file_13))
show(13, "damage_per_second_of_magic_attacks_of_a", damage_per_second(file_13))

# Case 14: the resisting soldiers of a unit
a = soldier_unit(1, 3, 2)
b = soldier_unit(1, 1, 0)
c = soldier_unit(1, 0, 1)
d = soldier_unit(0, 1, 1)
for letter, unit in zip("abcd", (a, b, c, d)):
    for damage_type in ("melee", "magic", "ranged"):
        show(14, f"resisting_for_{damage_type}_damage_of_{letter}", resisting_soldiers(unit, damage_type))

# Case 15: the resistances of the ten triples
TRIPLES = [
    ("magic_magic_magic", (0, 0, 3), ["ranged"]),
    ("melee_melee_melee", (3, 0, 0), ["magic"]),
    ("ranged_ranged_ranged", (0, 3, 0), ["melee"]),
    ("magic_magic_ranged", (0, 1, 2), ["melee", "ranged"]),
    ("magic_ranged_ranged", (0, 2, 1), ["melee", "ranged"]),
    ("melee_magic_magic", (1, 0, 2), ["magic", "ranged"]),
    ("melee_melee_magic", (2, 0, 1), ["magic", "ranged"]),
    ("melee_melee_ranged", (2, 1, 0), ["magic", "melee"]),
    ("melee_ranged_ranged", (1, 2, 0), ["magic", "melee"]),
    ("melee_magic_ranged", (1, 1, 1), ["magic", "melee", "ranged"]),
]
for name, (melee, ranged, magic), listed in TRIPLES:
    unit = soldier_unit(melee, ranged, magic)
    for damage_type in listed:
        show(15, f"resisting_for_{damage_type}_damage_of_{name}", resisting_soldiers(unit, damage_type))

# Case 16: the damage taken for each damage type
TEN = hit_points(10)
a = soldier_unit(1, 3, 2)
b = soldier_unit(1, 3, 2)
c = soldier_unit(1, 3, 2)
d = Unit(WORKER, 0, 0, 0, 0, hit_points(100))
taken = {}
taken["a"] = deal(a, "melee", TEN, BASE)
taken["b"] = deal(b, "magic", TEN, BASE)
taken["c"] = deal(c, "ranged", TEN, BASE)
taken["d"] = deal(d, "ranged", TEN, BASE)
for letter, unit in zip("abcd", (a, b, c, d)):
    show(16, f"damage_taken_raw_of_{letter}", taken[letter])
    show(16, f"hit_points_raw_of_{letter}", unit.hit_points_raw)

# Case 17: the damage that one, two and three Melee soldiers take from magic damage
case_17 = {}
for letter, melee in zip("abc", (1, 2, 3)):
    unit = soldier_unit(melee, 0, 0)
    case_17[letter] = deal(unit, "magic", TEN, BASE)
    show(17, f"damage_taken_raw_of_{letter}", case_17[letter])
for letter in "abc":
    show(17, f"percent_taken_by_{letter}", rounded(Fraction(case_17[letter], TEN) * 100, 0))

# Case 18: the damage of one attack round of two units of equal size
a = soldier_unit(1, 1, 0)
b = soldier_unit(0, 0, 2)
c = soldier_unit(0, 1, 0)
taken_a = deal(a, "magic", TEN, BASE) + deal(a, "magic", TEN, BASE)
taken_b = deal(b, "melee", TEN, BASE) + deal(b, "ranged", TEN, BASE)
taken_c = deal(c, "melee", TEN, BASE) + deal(c, "melee", TEN, BASE)
show(18, "damage_taken_raw_of_a", taken_a)
show(18, "damage_taken_raw_of_b", taken_b)
show(18, "damage_taken_raw_of_c", taken_c)
show(18, "taken_by_a_per_damage", rounded(Fraction(taken_a, TEN), 2))
show(18, "taken_by_b_per_damage", rounded(Fraction(taken_b, TEN), 2))

# Case 19: the magic damage that Melee units of 3 to 6 soldiers let through
case_19 = {}
for letter, melee in zip("abcd", (3, 4, 5, 6)):
    unit = soldier_unit(melee, 0, 0)
    case_19[letter] = deal(unit, "magic", TEN, BASE)
    show(19, f"damage_taken_raw_of_{letter}", case_19[letter])
show(19, "let_through_percent_of_a", rounded(Fraction(case_19["a"], TEN) * 100, 0))
show(19, "let_through_percent_of_b", rounded(Fraction(case_19["b"], TEN) * 100, 0))
show(19, "let_through_percent_of_c", rounded(Fraction(case_19["c"], TEN) * 100, 1))
show(19, "let_through_percent_of_d", rounded(Fraction(case_19["d"], TEN) * 100, 0))
show(19, "let_through_factor_of_one_more_soldier", rounded(Fraction(case_19["b"], case_19["a"]), 2))

# Case 20: the rounding of the damage taken
a = soldier_unit(0, 1, 0)
b = soldier_unit(0, 1, 0)
c = soldier_unit(0, 2, 0)
d = soldier_unit(0, 1, 0)
show(20, "damage_taken_raw_of_a", deal(a, "melee", 150, BASE))
show(20, "damage_taken_raw_of_b", deal(b, "melee", 1, BASE))
show(20, "damage_taken_raw_of_c", deal(c, "melee", 1, BASE))
show(20, "damage_taken_raw_of_d", deal(d, "melee", 50, BASE))

# Case 21: the range of soldier units of 1 to 6 soldiers
RANGE_UNITS = [
    ("a", soldier_unit(1, 0, 0)),
    ("b", soldier_unit(0, 1, 1)),
    ("c", soldier_unit(1, 1, 1)),
    ("d", soldier_unit(0, 4, 0)),
    ("e", soldier_unit(3, 0, 2)),
    ("f", soldier_unit(0, 0, 6)),
    ("g", soldier_unit(0, 1, 0)),
    ("h", soldier_unit(0, 0, 1)),
]
ranges = {letter: range_raw(unit, BASE) for letter, unit in RANGE_UNITS}
for letter, _ in RANGE_UNITS:
    show(21, f"range_raw_of_{letter}", ranges[letter])
show(21, "range_of_one_soldier", rounded(ranges["a"] * UNIT, 0))
show(21, "range_of_three_soldiers", rounded(ranges["c"] * UNIT, 1))
show(21, "range_of_six_soldiers", rounded(ranges["f"] * UNIT, 0))
show(21, "range_step_per_soldier", rounded((ranges["b"] - ranges["a"]) * UNIT, 1))

# Case 22: the unit height and the size class of soldier units of 1 to 6 soldiers
HEIGHT_UNITS = [
    ("a", soldier_unit(1, 0, 0)),
    ("b", soldier_unit(0, 1, 1)),
    ("c", soldier_unit(1, 1, 1)),
    ("d", soldier_unit(0, 4, 0)),
    ("e", soldier_unit(3, 0, 2)),
    ("f", soldier_unit(2, 2, 2)),
]
for letter, unit in HEIGHT_UNITS:
    show(22, f"height_of_{letter}", unit_height(unit, BASE))
    show(22, f"full_size_of_{letter}", full_size(unit, BASE))
show(22, "height_of_melee_magic_ranged", unit_height(HEIGHT_UNITS[2][1], BASE))
show(22, "height_of_a_triple", unit_height(HEIGHT_UNITS[2][1], BASE))
show(22, "height_of_4_soldiers", unit_height(HEIGHT_UNITS[3][1], BASE))
show(22, "height_of_5_soldiers", unit_height(HEIGHT_UNITS[4][1], BASE))
show(22, "height_of_6_soldiers", unit_height(HEIGHT_UNITS[5][1], BASE))

# Case 23: the unit height above 6 soldiers
file_23 = file_with(unit__size__soldiers_max="9")
match = Match()
created = create(match, soldier_unit(3, 2, 2, values=file_23), file_23)
created += create(match, soldier_unit(0, 8, 0, values=file_23), file_23)
created += create(match, soldier_unit(3, 3, 3, values=file_23), file_23)
show(23, "created", created)
for letter, unit in zip("abc", match.units):
    show(23, f"height_of_{letter}", unit_height(unit, file_23))
    show(23, f"full_size_of_{letter}", full_size(unit, file_23))

# Case 24: the unit height with other parameters
file_24 = file_with(unit__height__base="2", unit__height__soldiers_per_level="4")
case_24 = [
    ("a", soldier_unit(0, 1, 0, values=file_24)),
    ("b", soldier_unit(1, 1, 1, values=file_24)),
    ("c", soldier_unit(2, 0, 2, values=file_24)),
    ("d", soldier_unit(2, 3, 0, values=file_24)),
    ("e", Unit(WORKER, 0, 0, 0, 0, hit_points(100))),
]
for letter, unit in case_24:
    show(24, f"height_of_{letter}", unit_height(unit, file_24))
    show(24, f"full_size_of_{letter}", full_size(unit, file_24))

# Case 25: the unit height and the size class of a worker and of a spy
a = Unit(WORKER, 0, 0, 0, 0, hit_points(100))
b = Unit(SPY, 1, 0, 0, 0, hit_points(100))
show(25, "height_of_a", unit_height(a, BASE))
show(25, "full_size_of_a", full_size(a, BASE))
show(25, "height_of_b", unit_height(b, BASE))
show(25, "full_size_of_b", full_size(b, BASE))

# Case 26: the build checks the parameters of the file
SMALLEST_TEXT = decimal_text(UNIT)
BUILDS = [
    ("build_failures", file_with()),
    ("build_failures_with_soldiers_max_0", file_with(unit__size__soldiers_max="0")),
    ("build_failures_with_soldiers_max_1", file_with(unit__size__soldiers_max="1")),
    ("build_failures_with_soldiers_max_2", file_with(unit__size__soldiers_max="2")),
    ("build_failures_with_soldiers_per_level_0", file_with(unit__height__soldiers_per_level="0")),
    ("build_failures_with_soldiers_per_level_1", file_with(unit__height__soldiers_per_level="1")),
    ("build_failures_with_soldiers_per_level_2", file_with(unit__height__soldiers_per_level="2")),
    ("build_failures_with_height_base_0", file_with(unit__height__base="0")),
    ("build_failures_with_height_base_1_point_5", file_with(unit__height__base="1.5")),
    ("build_failures_with_height_base_1_point_0", file_with(unit__height__base="1.0")),
    ("build_failures_with_height_base_2", file_with(unit__height__base="2")),
    ("build_failures_with_resistance_below_0", file_with(unit__resistance__soldier_fraction="-" + SMALLEST_TEXT)),
    ("build_failures_with_resistance_0", file_with(unit__resistance__soldier_fraction="0")),
    ("build_failures_with_resistance_above_0", file_with(unit__resistance__soldier_fraction=SMALLEST_TEXT)),
    ("build_failures_with_resistance_below_1", file_with(unit__resistance__soldier_fraction=decimal_text(1 - UNIT))),
    ("build_failures_with_resistance_1", file_with(unit__resistance__soldier_fraction="1")),
    ("build_failures_with_resistance_above_1", file_with(unit__resistance__soldier_fraction=decimal_text(1 + UNIT))),
    ("build_failures_with_hit_points_below_0", file_with(soldier__base__hit_points="-" + SMALLEST_TEXT)),
    ("build_failures_with_hit_points_0", file_with(soldier__base__hit_points="0")),
    ("build_failures_with_hit_points_above_0", file_with(soldier__base__hit_points=SMALLEST_TEXT)),
    ("build_failures_with_damage_per_second_below_0", file_with(soldier__base__damage_rate="-" + SMALLEST_TEXT)),
    ("build_failures_with_damage_per_second_0", file_with(soldier__base__damage_rate="0")),
    ("build_failures_with_damage_per_second_above_0", file_with(soldier__base__damage_rate=SMALLEST_TEXT)),
    ("build_failures_with_range_base_below_0", file_with(unit__range__base="-" + SMALLEST_TEXT)),
    ("build_failures_with_range_base_0", file_with(unit__range__base="0")),
    ("build_failures_with_range_base_above_0", file_with(unit__range__base=SMALLEST_TEXT)),
    ("build_failures_with_range_per_soldier_below_0", file_with(unit__range__per_soldier="-" + SMALLEST_TEXT)),
    ("build_failures_with_range_per_soldier_0", file_with(unit__range__per_soldier="0")),
    ("build_failures_with_range_per_soldier_above_0", file_with(unit__range__per_soldier=SMALLEST_TEXT)),
]
for name, values in BUILDS:
    show(26, name, build_fails(values))

# Case 27: the owner and the hit points of a new unit at their limits
SINGLE_MAXIMUM = maximum_hit_points_raw(soldier_unit(0, 0, 1), BASE)
WORKER_MAXIMUM = maximum_hit_points_raw(Unit(WORKER, 0, 0, 0, 0, 0), BASE)
SPY_MAXIMUM = maximum_hit_points_raw(Unit(SPY, 0, 0, 0, 0, 0), BASE)
match = Match()
tries_27 = [
    Unit(SOLDIER_UNIT, -1, 0, 0, 1, SINGLE_MAXIMUM),
    Unit(SOLDIER_UNIT, 0, 0, 0, 1, SINGLE_MAXIMUM),
    Unit(SOLDIER_UNIT, 1, 0, 0, 1, SINGLE_MAXIMUM),
    Unit(SOLDIER_UNIT, 2, 0, 0, 1, SINGLE_MAXIMUM),
    Unit(SOLDIER_UNIT, 0, 0, 0, 1, -1),
    Unit(SOLDIER_UNIT, 0, 0, 0, 1, 0),
    Unit(SOLDIER_UNIT, 0, 0, 0, 1, 1),
    Unit(SOLDIER_UNIT, 0, 0, 0, 1, SINGLE_MAXIMUM - 1),
    Unit(SOLDIER_UNIT, 0, 0, 0, 1, SINGLE_MAXIMUM),
    Unit(SOLDIER_UNIT, 0, 0, 0, 1, SINGLE_MAXIMUM + 1),
    Unit(WORKER, 0, 0, 0, 0, WORKER_MAXIMUM),
    Unit(WORKER, 0, 0, 0, 0, WORKER_MAXIMUM + 1),
    Unit(SPY, 0, 0, 0, 0, SPY_MAXIMUM + 1),
]
flags_27 = [create(match, unit, BASE) for unit in tries_27]
show(27, "created", sum(flags_27))
for letter, flag in zip("abcdefghijklm", flags_27):
    show(27, f"created_{letter}", flag)

# Case 28: the hit points after a change of the soldier counts
a = soldier_unit(1, 0, 1, hit_points=SINGLE_MAXIMUM - 1)
b = soldier_unit(1, 0, 1, hit_points=SINGLE_MAXIMUM)
c = soldier_unit(1, 0, 1, hit_points=SINGLE_MAXIMUM + 1)
d = soldier_unit(1, 0, 1)
e = soldier_unit(1, 0, 0)
for unit in (a, b, c, d):
    change(unit, 1, 0, 0, BASE)
change(e, 1, 0, 1, BASE)
for letter, unit in zip("abcde", (a, b, c, d, e)):
    show(28, f"hit_points_raw_of_{letter}", unit.hit_points_raw)
show(28, "maximum_hit_points_raw_of_e", maximum_hit_points_raw(e, BASE))

# Case 29: a raise of the hit points of a unit whose hit points are 0
a = soldier_unit(1, 1, 0, hit_points=hit_points(10))
b = soldier_unit(1, 1, 0, hit_points=hit_points(10))
c = soldier_unit(1, 1, 0, hit_points=1)
lower_hit_points(a, hit_points(10))
for unit in (a, b, c):
    raise_hit_points(unit, hit_points(5), BASE)
for letter, unit in zip("abc", (a, b, c)):
    show(29, f"hit_points_raw_of_{letter}", unit.hit_points_raw)

# Case 30: an amount below 0
raised = [soldier_unit(1, 1, 0, hit_points=hit_points(100)) for _ in range(3)]
lowered = [soldier_unit(1, 1, 0, hit_points=hit_points(100)) for _ in range(3)]
damaged = [soldier_unit(1, 0, 0) for _ in range(3)]
for unit, amount in zip(raised, (-1, 0, 1)):
    raise_hit_points(unit, amount, BASE)
for unit, amount in zip(lowered, (-1, 0, 1)):
    lower_hit_points(unit, amount)
taken_30 = [deal(unit, "ranged", amount, BASE) for unit, amount in zip(damaged, (-1, 0, 1))]
for letter, unit in zip("abcdef", raised + lowered):
    show(30, f"hit_points_raw_of_{letter}", unit.hit_points_raw)
for letter, taken in zip("ghi", taken_30):
    show(30, f"damage_taken_raw_of_{letter}", taken)

# Case 31: a raise of the hit points of a worker and of a spy
a = Unit(WORKER, 0, 0, 0, 0, hit_points(98))
b = Unit(SPY, 0, 0, 0, 0, hit_points(98))
c = Unit(WORKER, 0, 0, 0, 0, hit_points(90))
for unit in (a, b, c):
    raise_hit_points(unit, hit_points(5), BASE)
for letter, unit in zip("abc", (a, b, c)):
    show(31, f"hit_points_raw_of_{letter}", unit.hit_points_raw)

# Case 32: damage factors and damage without a damage type
a = soldier_unit(1, 0, 0)
b = Unit(SPY, 0, 0, 0, 0, hit_points(100))
c = soldier_unit(1, 3, 2)
d = soldier_unit(1, 1, 1)
show(32, "damage_taken_raw_of_a", deal(a, "magic", 7, BASE, ("0.1",)))
show(32, "damage_taken_raw_of_b", deal(b, "ranged", TEN, BASE, ("0.5",)))
show(32, "damage_taken_raw_of_c", deal(c, NO_DAMAGE_TYPE, TEN, BASE))
show(32, "damage_taken_raw_of_d", deal(d, "ranged", TEN, BASE, ("0.1", "0.5")))

# Case 33: the unit height of a single, a worker and a spy with one soldier per level
file_33 = file_with(unit__height__soldiers_per_level="1")
case_33 = [
    ("a", soldier_unit(0, 1, 0, values=file_33)),
    ("b", Unit(WORKER, 0, 0, 0, 0, hit_points(100))),
    ("c", Unit(SPY, 1, 0, 0, 0, hit_points(100))),
]
for letter, unit in case_33:
    show(33, f"height_of_{letter}", unit_height(unit, file_33))
    show(33, f"full_size_of_{letter}", full_size(unit, file_33))
