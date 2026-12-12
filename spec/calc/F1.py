"""Expected numbers of the tests of F1-numbers-time-jobs.md."""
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


def whole_param(identifier):
    """A parameter that is a whole number."""
    value = param(identifier)
    if value.denominator != 1:
        raise ValueError(f"{identifier} is not a whole number")
    return value.numerator


BITS = whole_param("sim.number.bit_count")
FRACTION_BITS = whole_param("sim.fixed.fraction_bit_count")
WORK_BITS = whole_param("sim.function.work_bit_count")
TERMS = whole_param("sim.function.term_count")
ERROR_BITS = whole_param("sim.function.error_bit_count")
TICK_RATE = param("sim.tick.rate")
LARGEST = 2 ** (BITS - 1) - 1
SMALLEST = -LARGEST
ONE = 2**FRACTION_BITS
WORK_ONE = 2**WORK_BITS
SECONDS_PER_MINUTE = 60


def limited(value):
    """F-FIX.018: a result outside the range is replaced by the nearest limit."""
    return max(SMALLEST, min(LARGEST, value))


def value_of(raw):
    """F-FIX.002: the value of a fixed-point number."""
    return Fraction(raw, ONE)


def add(a, b):
    """F-FIX.003: raw values."""
    return limited(a + b)


def subtract(a, b):
    """F-FIX.003"""
    return limited(a - b)


def round_down(value):
    value = Fraction(value)
    return value.numerator // value.denominator


def round_up(value):
    return -round_down(-Fraction(value))


def round_toward_zero(value):
    return round_down(value) if value >= 0 else round_up(value)


def round_nearest(value):
    """F-FIX.004: to the nearest whole number; a tie goes away from 0."""
    value = Fraction(value)
    if value >= 0:
        return round_down(value + Fraction(1, 2))
    return -round_down(-value + Fraction(1, 2))


def round_to_fixed(value):
    """F-FIX.019: an exact value becomes a raw value."""
    return limited(round_nearest(Fraction(value) * ONE))


def multiply(a, b):
    """F-FIX.005"""
    return limited(round_nearest(Fraction(a * b, ONE)))


def divide(a, b):
    """F-FIX.006"""
    if b == 0:
        return LARGEST if a > 0 else SMALLEST if a < 0 else 0
    return limited(round_nearest(Fraction(a * ONE, b)))


def fixed_of_whole(whole):
    """F-FIX.020"""
    return limited(whole * ONE)


def whole_of_fixed(raw, rounding=round_nearest):
    """F-FIX.007"""
    return rounding(value_of(raw))


def whole_divide(a, b):
    """F-FIX.008: quotient rounded down, and the remainder."""
    if b == 0:
        return (LARGEST if a > 0 else SMALLEST if a < 0 else 0), 0
    quotient = round_down(Fraction(a, b))
    return limited(quotient), a - b * quotient


def fixed_of_decimal(text):
    """F-FIX.009: None if the build fails."""
    raw = round_nearest(Fraction(text) * ONE)
    return raw if SMALLEST <= raw <= LARGEST else None


def build_failures(text):
    """F-FIX.009"""
    return 1 if fixed_of_decimal(text) is None else 0


def fixed_of_percent(text):
    """F-FIX.010"""
    return fixed_of_decimal(Fraction(text) / 100)


def whole_parameter_failures(text):
    """F-FIX.021: 1 if the build fails for a parameter that is read as a whole number."""
    if "." in text:
        return 1
    return 0 if SMALLEST <= int(text) <= LARGEST else 1


def missing_value_failures(has_value):
    """F-FIX.022: 1 if the build fails for a cited parameter."""
    return 0 if has_value else 1


REFERENCE_BITS = 256
REFERENCE_ONE = 2**REFERENCE_BITS


def reference_ln2():
    """ln 2 as a whole count of 2 to the power -REFERENCE_BITS: 2 * atanh(1/3). The error is below 2 to the power -240."""
    total = 0
    power = REFERENCE_ONE // 3
    j = 0
    while power > 0:
        total += power // (2 * j + 1)
        power //= 9
        j += 1
    return 2 * total


LN2_REFERENCE = reference_ln2()
LN2 = Fraction(LN2_REFERENCE, REFERENCE_ONE)


def ln2_work():
    """F-FIX.011"""
    return round_nearest(LN2 * WORK_ONE)


def exp(raw):
    """F-FIX.012"""
    scaled = raw * 2 ** (WORK_BITS - FRACTION_BITS)
    k = scaled // ln2_work()
    r = scaled - k * ln2_work()
    total = WORK_ONE
    term = WORK_ONE
    for i in range(1, TERMS + 1):
        term = (term * r) // WORK_ONE
        term = term // i
        total += term
    if k >= BITS:
        return LARGEST
    if k <= -2 * BITS:
        return 0
    return limited(round_nearest(Fraction(total) * Fraction(2) ** k / 2 ** (WORK_BITS - FRACTION_BITS)))


def ln(raw):
    """F-FIX.013"""
    if raw <= 0:
        return SMALLEST
    n = raw.bit_length() - 1
    m = raw * 2 ** (WORK_BITS - n)
    s = ((m - WORK_ONE) * WORK_ONE) // (m + WORK_ONE)
    square = (s * s) // WORK_ONE
    total = s
    term = s
    for j in range(1, TERMS + 1):
        term = (term * square) // WORK_ONE
        total += term // (2 * j + 1)
    work = (n - FRACTION_BITS) * ln2_work() + 2 * total
    return limited(round_nearest(Fraction(work, 2 ** (WORK_BITS - FRACTION_BITS))))


def integer_root(value):
    """The largest whole number whose square is at most value."""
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
    if raw <= 0:
        return 0
    return integer_root(raw * ONE)


def exact_exp(value):
    """e to the power value. The relative error is below 2 to the power -200."""
    scaled = round_down(Fraction(value) * REFERENCE_ONE)
    k = scaled // LN2_REFERENCE
    r = scaled - k * LN2_REFERENCE
    total = REFERENCE_ONE
    term = REFERENCE_ONE
    i = 0
    while term > 0:
        i += 1
        term = (term * r) // REFERENCE_ONE // i
        total += term
    if k <= -4 * BITS:
        return Fraction(0)
    return Fraction(total, REFERENCE_ONE) * Fraction(2) ** k


def exact_ln(value):
    """The natural logarithm of value. The error is below 2 to the power -200."""
    value = Fraction(value)
    n = 0
    while value >= 2:
        value /= 2
        n += 1
    while value < 1:
        value *= 2
        n -= 1
    s = round_down((value - 1) / (value + 1) * REFERENCE_ONE)
    square = (s * s) // REFERENCE_ONE
    total = 0
    power = s
    j = 0
    while power > 0:
        total += power // (2 * j + 1)
        power = (power * square) // REFERENCE_ONE
        j += 1
    return Fraction(n * LN2_REFERENCE + 2 * total, REFERENCE_ONE)


def exp_error_failures(arguments):
    """F-FIX.015: the count of arguments whose result breaks the bound."""
    failures = 0
    for raw in arguments:
        exact = exact_exp(value_of(raw))
        result = exp(raw)
        if result == LARGEST and exact >= value_of(LARGEST):
            continue
        if abs(value_of(result) - exact) > Fraction(1, ONE) + exact / 2**ERROR_BITS:
            failures += 1
    return failures


def ln_error_failures(arguments):
    """F-FIX.016: the count of arguments whose result breaks the bound."""
    failures = 0
    for raw in arguments:
        if abs(value_of(ln(raw)) - exact_ln(value_of(raw))) > Fraction(1, ONE):
            failures += 1
    return failures


def rounded(value, digits):
    """A value rounded to decimal places, for a comparison with a rounded number of the GDD."""
    return Fraction(round_nearest(Fraction(value) * 10**digits), 10**digits)


def game_time(ticks):
    """F-TICK.002: seconds of game time."""
    return Fraction(ticks) / TICK_RATE


def ticks_of_duration(seconds):
    """F-TICK.003, part (a): a duration that is formed from parameters alone."""
    seconds = Fraction(seconds)
    if seconds < 0:
        return 0
    return limited(round_up(seconds * TICK_RATE))


def ticks_of_computed_duration(raw):
    """F-TICK.003, part (b): a duration that a rule computed, as a raw value."""
    if raw < 0:
        return 0
    return limited(round_nearest(value_of(raw) * TICK_RATE))


def amount_per_tick_of_parameter(rate, seconds=1):
    """F-TICK.004, part (a): the exact quotient, then one rounding."""
    return limited(round_nearest(Fraction(rate) * ONE / (TICK_RATE * seconds)))


def amount_per_tick_of_fixed(raw, seconds=1):
    """F-TICK.004, part (b): a rate that a rule computed."""
    return limited(round_nearest(Fraction(raw) / (TICK_RATE * seconds)))


def command_accepted(stamp, tick, player=0, players=1):
    """F-TICK.007: a command of a match recording."""
    return 1 if stamp > tick and 0 <= player < players else 0


def stamp_of_client_command(tick):
    """F-TICK.033"""
    return limited(tick + 1)


def tick_of_receipt(tick_being_computed):
    """F-TICK.034: the value of sim.tick when a command that reached the server during a tick is received."""
    return tick_being_computed


def arrival_numbers(players_of_commands):
    """F-TICK.006: the arrival number of each command, and the count of each player afterwards."""
    counts = {}
    numbers = []
    for player in players_of_commands:
        numbers.append(counts.get(player, 0))
        counts[player] = counts.get(player, 0) + 1
    return numbers, counts


def timer_end(start_tick, ticks, started_before_owner=True):
    """F-TICK.032"""
    if ticks == 0 and not started_before_owner:
        return limited(start_tick + 1)
    return limited(start_tick + ticks)


def command_order(tick, players, commands):
    """F-TICK.008: commands are (player number, arrival number)."""
    first = tick % players
    return sorted(commands, key=lambda command: ((command[0] - first) % players, command[1]))


STEPS = [
    "step_commands",
    "step_behaviour",
    "step_movement",
    "step_work",
    "step_combat",
    "step_terrain",
    "step_water",
    "step_removal",
    "step_control",
    "step_sight",
    "step_count",
    "step_snapshot",
]


def rule_key(identifier):
    system, number = identifier.split(".")
    return (system, int(number))


def rule_order(identifiers, follows=None):
    """F-TICK.023: None if the build fails for a circle."""
    follows = follows or {}
    for start in follows:
        seen = set()
        current = start
        while current in follows:
            if current in seen:
                return None
            seen.add(current)
            current = follows[current]
    order = []

    def place(identifier):
        order.append(identifier)
        for follower in sorted((f for f in follows if follows[f] == identifier), key=rule_key):
            place(follower)

    for identifier in sorted((i for i in identifiers if i not in follows), key=rule_key):
        place(identifier)
    return order


MODULUS = 2**BITS


def draw(state):
    """F-TICK.024: the new state and the drawn number."""
    state = (state + whole_param("sim.random.state_offset")) % MODULUS
    z = state
    z = ((z ^ (z >> whole_param("sim.random.first_shift"))) * whole_param("sim.random.first_multiplier")) % MODULUS
    z = ((z ^ (z >> whole_param("sim.random.second_shift"))) * whole_param("sim.random.second_multiplier")) % MODULUS
    z = z ^ (z >> whole_param("sim.random.third_shift"))
    return state, z


def draw_below(state, n):
    """F-TICK.025"""
    state, z = draw(state)
    return state, ((z * n) // MODULUS if n >= 1 else 0)


def draw_fraction(state):
    """F-TICK.036: the new state and the raw value of the drawn fraction."""
    state, z = draw(state)
    return state, z // 2 ** (BITS - FRACTION_BITS)


def random_parameter_failures(text):
    """F-TICK.024: 1 if the build fails for an offset or a multiplier."""
    return 0 if 0 <= int(text) <= MODULUS - 1 else 1


def below_one_failures(text):
    """F-TICK.035: 1 if the build fails for a parameter that is below 1."""
    return 1 if Fraction(text) < 1 else 0


def is_update_tick(tick, interval):
    """F-TICK.027"""
    return 1 if tick % interval == 0 else 0


def amount_per_update(rate, interval):
    """F-TICK.028, part (a)"""
    return limited(round_nearest(Fraction(rate) * ONE * interval / TICK_RATE))


def slides(pending, limit, tick, interval):
    """F-TICK.029: processed and still pending; no slide outside an update tick."""
    processed = min(pending, limit) if is_update_tick(tick, interval) else 0
    return processed, pending - processed


def region_columns(width):
    """F-JOBS.001: the count of region columns, from terrain.map_width."""
    return round_up(Fraction(width) / param("sim.job.region_size"))


def region_rows(height):
    """F-JOBS.001: the count of region rows, from terrain.map_height."""
    return round_up(Fraction(height) / param("sim.job.region_size"))


def region_number(x, y, width):
    """F-JOBS.002"""
    size = whole_param("sim.job.region_size")
    return (y // size) * region_columns(width) + x // size


def map_cells(width, height, odd_rows_shorter=False):
    """W-TERRAIN.005: the cells (column number, row number) of a map with terrain.map_width = width and
    terrain.map_height = height. Rows with an even row number hold width cells; rows with an odd row number hold width
    cells, or width minus 1 cells when terrain.short_odd_rows is true (odd_rows_shorter; Q-GEN-081)."""
    return {
        (x, y)
        for y in range(height)
        for x in range(width - (1 if odd_rows_shorter and y % 2 == 1 else 0))
    }


def cells_of_region(number, width, height, odd_rows_shorter=False):
    """F-JOBS.001: the cells of the map that the region with this number holds."""
    return {
        cell
        for cell in map_cells(width, height, odd_rows_shorter)
        if region_number(cell[0], cell[1], width) == number
    }


def neighbouring_cells(x, y):
    """The 6 neighbouring cells of the cell (x, y) in offset coordinates, every odd row shifted half a cell to the
    right: east, west, upper right, upper left, lower right, lower left. They are the cells whose axial coordinates
    (q = x minus y divided by 2 and rounded down, r = y) differ by (+1, 0), (-1, 0), (+1, -1), (0, -1), (0, +1) and
    (-1, +1)."""
    if y % 2 == 0:
        return [(x + 1, y), (x - 1, y), (x, y - 1), (x - 1, y - 1), (x, y + 1), (x - 1, y + 1)]
    return [(x + 1, y), (x - 1, y), (x + 1, y - 1), (x, y - 1), (x + 1, y + 1), (x, y + 1)]


def axial(x, y):
    return (x - y // 2, y)


def check_neighbours():
    """The offsets of neighbouring_cells agree with the axial differences of the glossary entry "axial coordinates"."""
    differences = {(1, 0), (-1, 0), (0, 1), (0, -1), (1, -1), (-1, 1)}
    for y in (4, 5):
        q, r = axial(10, y)
        found = {(axial(*cell)[0] - q, axial(*cell)[1] - r) for cell in neighbouring_cells(10, y)}
        if found != differences:
            raise ValueError("neighbouring_cells does not match the axial coordinates")


check_neighbours()


def neighbour_probe(numbers, cells):
    """The neighbour probe of section 9 (F-JOBS.003): every cell becomes its own number plus the numbers of those of
    its neighbouring cells that the map has, every number read before the probe starts."""
    return {
        cell: numbers.get(cell, 0) + sum(numbers.get(other, 0) for other in neighbouring_cells(*cell) if other in cells)
        for cell in cells
    }


def multiply_by_whole(raw, whole):
    """F-FIX.005: the product of a fixed-point number and a whole number."""
    return limited(round_nearest(Fraction(raw * whole)))


def merged_reports(reports):
    """F-JOBS.004: reports are (row number, column number, name), in the order in which the jobs made them."""
    return sorted(reports, key=lambda report: (report[0], report[1]))


def identifier_name(identifier):
    return identifier.lower().replace("-", "_").replace(".", "_")


# Case 1
show(1, "whole_largest", LARGEST)
show(1, "whole_smallest", SMALLEST)
show(1, "fixed_smallest_unit", value_of(1))
show(1, "fixed_largest", value_of(LARGEST))
show(1, "fixed_smallest", value_of(SMALLEST))
show(1, "raw_of_one", ONE)

# Cases 2 to 4
show(2, "sum_upper", add(LARGEST - 2, 1))
show(2, "sum_lower", subtract(SMALLEST + 2, 1))
show(3, "sum_upper", add(LARGEST - 1, 1))
show(3, "sum_lower", subtract(SMALLEST + 1, 1))
show(4, "sum_upper", add(LARGEST, 1))
show(4, "sum_lower", subtract(SMALLEST, 1))
show(4, "product", limited(LARGEST * 2))
show(4, "sum_then_difference", subtract(add(LARGEST, 1), 1))

# Case 5
show(5, "sum", value_of(add(fixed_of_decimal("1.5"), fixed_of_decimal("2.25"))))
show(5, "difference", value_of(subtract(fixed_of_decimal("1.5"), fixed_of_decimal("2.25"))))
show(5, "sum_at_limit_raw", add(LARGEST, 1))
show(5, "sum_with_whole_number", value_of(add(fixed_of_whole(3000000000), fixed_of_whole(-2000000000))))
show(5, "whole_number_equals_largest", 1 if fixed_of_whole(3000000000) == LARGEST else 0)

# Case 6
show(6, "half_of_5", round_nearest(Fraction(5, 2)))
show(6, "half_of_minus_5", round_nearest(Fraction(-5, 2)))
show(6, "third_of_7", round_nearest(Fraction(7, 3)))
show(6, "third_of_minus_7", round_nearest(Fraction(-7, 3)))
show(6, "third_of_8", round_nearest(Fraction(8, 3)))
show(6, "half_of_1", round_nearest(Fraction(1, 2)))
show(6, "third_of_1", round_nearest(Fraction(1, 3)))

# Case 7
show(7, "product", value_of(multiply(fixed_of_decimal("1.5"), fixed_of_decimal("2.5"))))
show(7, "product_tie_raw", multiply(1, fixed_of_decimal("0.5")))
show(7, "product_negative_tie_raw", multiply(-1, fixed_of_decimal("0.5")))
show(7, "product_below_tie_raw", multiply(1, fixed_of_decimal("0.5") - 1))
show(7, "product_large_raw", multiply(fixed_of_whole(65536), fixed_of_whole(65536)))
show(7, "product_large_negative_raw", multiply(fixed_of_whole(-65536), fixed_of_whole(65536)))
show(7, "product_with_whole_number_raw", multiply_by_whole(fixed_of_decimal("0.1"), 3))

# Case 8
show(8, "third_raw", divide(fixed_of_whole(1), fixed_of_whole(3)))
show(8, "two_thirds_raw", divide(fixed_of_whole(2), fixed_of_whole(3)))
show(8, "seventh_raw", divide(fixed_of_whole(1), fixed_of_whole(7)))
show(8, "minus_two_thirds_raw", divide(fixed_of_whole(-2), fixed_of_whole(3)))
show(8, "quotient", value_of(divide(fixed_of_decimal("3.75"), fixed_of_decimal("2.5"))))
show(8, "positive_by_zero_raw", divide(1, 0))
show(8, "negative_by_zero_raw", divide(-1, 0))
show(8, "zero_by_zero_raw", divide(0, 0))
show(8, "large_quotient_raw", divide(LARGEST, 1))

# Case 9
for name, rounding in (("down", round_down), ("up", round_up), ("toward_zero", round_toward_zero), ("nearest", round_nearest)):
    show(9, f"positive_{name}", whole_of_fixed(fixed_of_decimal("2.5"), rounding))
    show(9, f"negative_{name}", whole_of_fixed(fixed_of_decimal("-2.5"), rounding))
show(9, "fixed_of_3_raw", fixed_of_whole(3))
show(9, "fixed_of_large_raw", fixed_of_whole(3000000000))

# Case 10
show(10, "quotient", whole_divide(7, 2)[0])
show(10, "remainder", whole_divide(7, 2)[1])
show(10, "negative_quotient", whole_divide(-7, 2)[0])
show(10, "negative_remainder", whole_divide(-7, 2)[1])
show(10, "quotient_by_zero", whole_divide(7, 0)[0])
show(10, "remainder_by_zero", whole_divide(7, 0)[1])
show(10, "negative_quotient_by_zero", whole_divide(-7, 0)[0])
show(10, "zero_quotient_by_zero", whole_divide(0, 0)[0])
show(10, "quotient_by_negative", whole_divide(7, -2)[0])
show(10, "remainder_by_negative", whole_divide(7, -2)[1])
show(10, "negative_quotient_by_negative", whole_divide(-7, -2)[0])
show(10, "negative_remainder_by_negative", whole_divide(-7, -2)[1])

# Case 11
show(11, "tenth_raw", fixed_of_decimal("0.1"))
show(11, "minus_half_raw", fixed_of_decimal("-0.5"))
show(11, "six_raw", fixed_of_decimal("6.0"))
show(11, "tenth_error", abs(value_of(fixed_of_decimal("0.1")) - Fraction(1, 10)))

# Cases 12 to 14
LARGEST_TEXT = decimal_text(value_of(LARGEST))
HALF_UNIT = Fraction(1, 2 * ONE)
show(12, "build_failures", build_failures(value_of(LARGEST) + HALF_UNIT - Fraction(1, 4 * ONE)))
show(13, "build_failures", build_failures(LARGEST_TEXT))
show(13, "raw", fixed_of_decimal(LARGEST_TEXT))
show(14, "build_failures", build_failures(value_of(LARGEST) + HALF_UNIT))
show(14, "build_failures_negative", build_failures(value_of(SMALLEST) - HALF_UNIT))

# Case 15
show(15, "uphill_raw", fixed_of_percent(param("unit.move.uphill_percent")))
show(15, "downhill_raw", fixed_of_percent(param("unit.move.downhill_percent")))
show(15, "percent_without_point_raw", fixed_of_percent(param("ladder.climb.up_percent")))

# Case 16
show(16, "ln2_work", ln2_work())

# Case 17
show(17, "exp_0_raw", exp(0))
show(17, "exp_1_raw", exp(fixed_of_whole(1)))
show(17, "exp_minus_1_raw", exp(fixed_of_whole(-1)))
show(17, "exp_2_raw", exp(fixed_of_whole(2)))
show(17, "exp_minus_2_raw", exp(fixed_of_whole(-2)))
show(17, "exp_tenth_raw", exp(fixed_of_decimal("0.1")))
show(17, "exp_minus_23_raw", exp(fixed_of_whole(-23)))
show(17, "exp_20_raw", exp(fixed_of_whole(20)))

# Case 18: the numbers that the GDD states as results of an exponential.
E_MINUS_1 = value_of(exp(fixed_of_whole(-1)))
E_MINUS_2 = value_of(exp(fixed_of_whole(-2)))
show(18, "exp_minus_1_percent", rounded(E_MINUS_1 * 100, 2))
show(18, "exp_minus_2_percent", rounded(E_MINUS_2 * 100, 2))
show(18, "exp_1", rounded(value_of(exp(fixed_of_whole(1))), 1))
show(18, "exp_2", rounded(value_of(exp(fixed_of_whole(2))), 1))
show(18, "one_minus_exp_minus_1", rounded(1 - E_MINUS_1, 3))
CUBE = multiply(multiply(ONE - exp(fixed_of_whole(-1)), ONE - exp(fixed_of_whole(-1))), ONE - exp(fixed_of_whole(-1)))
show(18, "cube_of_one_minus_exp_minus_1", rounded(value_of(CUBE), 2))
show(18, "exp_1_to_three_places", rounded(value_of(exp(fixed_of_whole(1))), 3))
show(18, "exp_minus_1_whole_percent", rounded(E_MINUS_1 * 100, 0))
show(18, "exp_minus_2_whole_percent", rounded(E_MINUS_2 * 100, 0))

# Cases 19 to 21: the argument at which the result reaches the largest value.
SATURATION = round_up(Fraction((BITS - FRACTION_BITS - 1) * ln2_work(), 2 ** (WORK_BITS - FRACTION_BITS)))
show(19, "argument_raw", SATURATION - 1)
show(19, "exp_raw", exp(SATURATION - 1))
show(20, "argument_raw", SATURATION)
show(20, "exp_raw", exp(SATURATION))
show(21, "argument_raw", SATURATION + 1)
show(21, "exp_raw", exp(SATURATION + 1))
show(21, "exp_largest_argument_raw", exp(LARGEST))
show(21, "exp_smallest_argument_raw", exp(SMALLEST))

# Case 22
SIXTEENTHS = [fixed_of_whole(i) // 16 for i in range(-24 * 16, 21 * 16 + 1)]
show(22, "error_failures", exp_error_failures(SIXTEENTHS))
show(22, "error_failures_near_limit", exp_error_failures([SATURATION - 1, SATURATION, 1, -1, SMALLEST]))

# Case 23
show(23, "ln_1_raw", ln(fixed_of_whole(1)))
show(23, "ln_2_raw", ln(fixed_of_whole(2)))
show(23, "ln_half_raw", ln(fixed_of_decimal("0.5")))
show(23, "ln_10_raw", ln(fixed_of_whole(10)))
show(23, "ln_of_exp_1_raw", ln(exp(fixed_of_whole(1))))
show(23, "ln_largest_raw", ln(LARGEST))
show(23, "ln_1_and_a_half_raw", ln(fixed_of_decimal("1.5")))

# Cases 24 to 26
show(24, "ln_raw", ln(-1))
show(25, "ln_raw", ln(0))
show(26, "ln_raw", ln(1))

# Case 27
LN_ARGUMENTS = (
    [2**i for i in range(BITS - 1)]
    + [2**i - 1 for i in range(1, BITS)]
    + [2**i + 1 for i in range(BITS - 2)]
    + [3**i for i in range(1, 40)]
    + [fixed_of_whole(i) // 16 for i in range(1, 64 * 16 + 1)]
)
show(27, "error_failures", ln_error_failures(LN_ARGUMENTS))

# Case 28
show(28, "sqrt_4_raw", sqrt(fixed_of_whole(4)))
show(28, "sqrt_2_raw", sqrt(fixed_of_whole(2)))
show(28, "sqrt_5_raw", sqrt(fixed_of_whole(5)))
show(28, "sqrt_quarter_raw", sqrt(fixed_of_decimal("0.25")))
show(28, "sqrt_largest_raw", sqrt(LARGEST))
SQRT_2 = sqrt(fixed_of_whole(2))
show(28, "square_below", 1 if SQRT_2 * SQRT_2 <= fixed_of_whole(2) * ONE else 0)
show(28, "square_above", 1 if (SQRT_2 + 1) * (SQRT_2 + 1) > fixed_of_whole(2) * ONE else 0)

# Cases 29 to 31
show(29, "sqrt_raw", sqrt(-1))
show(30, "sqrt_raw", sqrt(0))
show(31, "sqrt_raw", sqrt(1))

# Case 32: the numbers that the GDD states as results of a square root.
SQRT_5 = sqrt(fixed_of_whole(5))
show(32, "level_height", rounded(value_of(divide(fixed_of_whole(2), SQRT_5 + ONE)), 3))
show(32, "golden_ratio", rounded(value_of(divide(SQRT_5 + ONE, fixed_of_whole(2))), 3))
show(32, "average_hill_speed_percent", rounded(value_of(divide(fixed_of_whole(2), SQRT_5)) * 100, 1))

# Case 33
DEPOSIT = 1280
show(33, "deposit_prisms", DEPOSIT)
show(33, "deposit_raw", fixed_of_whole(DEPOSIT))
show(33, "match_ticks", ticks_of_duration(3 * 60 * SECONDS_PER_MINUTE))
show(33, "fits", 1 if fixed_of_whole(DEPOSIT) < LARGEST and ticks_of_duration(10800) < LARGEST else 0)
show(33, "exp_22_raw", exp(fixed_of_whole(22)))

# Case 34
show(34, "sim.tick", 0 + 200)
show(34, "game_time", game_time(200))
show(34, "game_time_of_1_tick", game_time(1))

# Case 35
show(35, "minute_ticks", ticks_of_duration(1 * SECONDS_PER_MINUTE))
show(35, "half_second_ticks", ticks_of_duration(Fraction("0.5")))
show(35, "product_of_parameters_ticks", ticks_of_duration(Fraction("0.1") * 3))
show(35, "computed_product_ticks", ticks_of_computed_duration(multiply_by_whole(fixed_of_decimal("0.1"), 3)))

# Cases 36 to 38: a duration of parameters around 5 ticks, and a computed duration around 12 and a half ticks.
HALF_TICKS = fixed_of_decimal("0.625")
show(36, "ticks", ticks_of_duration(Fraction("0.2499")))
show(36, "computed_ticks", ticks_of_computed_duration(HALF_TICKS - 1))
show(37, "ticks", ticks_of_duration(Fraction("0.25")))
show(37, "computed_ticks", ticks_of_computed_duration(HALF_TICKS))
show(37, "computed_ticks_of_nearest_to_one_tick", ticks_of_computed_duration(fixed_of_decimal("0.05")))
show(38, "ticks", ticks_of_duration(Fraction("0.2501")))
show(38, "computed_ticks", ticks_of_computed_duration(HALF_TICKS + 1))

# Cases 39 to 41
show(39, "ticks", ticks_of_computed_duration(-1))
show(39, "ticks_of_minus_one_second", ticks_of_computed_duration(fixed_of_whole(-1)))
show(39, "ticks_of_negative_parameter", ticks_of_duration(Fraction("-0.5")))
show(40, "ticks", ticks_of_computed_duration(0))
show(41, "ticks", ticks_of_computed_duration(1))

# Case 42
show(42, "amount_per_tick_raw", amount_per_tick_of_parameter(param("unit.move.speed")))
show(42, "per_minute_raw", amount_per_tick_of_parameter(Fraction("0.01"), SECONDS_PER_MINUTE))
show(42, "computed_rate_raw", amount_per_tick_of_fixed(fixed_of_decimal("0.3")))
show(42, "tie_raw", amount_per_tick_of_fixed(10))
show(42, "negative_tie_raw", amount_per_tick_of_fixed(-10))
show(42, "below_tie_raw", amount_per_tick_of_fixed(9))
show(42, "distance_after_10_ticks_raw", 10 * amount_per_tick_of_parameter(param("unit.move.speed")))
show(42, "percent_rate_raw", amount_per_tick_of_parameter(Fraction("10") / 100))
show(42, "percent_rate_in_two_roundings_raw", amount_per_tick_of_fixed(fixed_of_percent("10")))

# Cases 43 to 45
for case, stamp in ((43, 4), (44, 5), (45, 6)):
    accepted = command_accepted(stamp, 5)
    show(case, "commands_applied", accepted)
    show(case, "commands_stored", accepted)
    show(case, "command.arrival_count", 0)
show(45, "commands_stored_of_unknown_player", command_accepted(6, 5, player=2, players=2))

# Case 46
NUMBERS, COUNTS = arrival_numbers([0, 1, 0, 1, 0])
show(46, "arrival_of_third_command_of_player_0", NUMBERS[4])
show(46, "arrival_of_second_command_of_player_1", NUMBERS[3])
show(46, "count_of_player_0", COUNTS[0])
show(46, "count_of_player_1", COUNTS[1])
show(46, "count_of_player_0_after_restoring", COUNTS[0])
show(46, "arrival_of_next_command_of_player_0_after_restoring", arrival_numbers([0, 1, 0, 1, 0, 0])[0][5])
show(46, "commands_stored", 5 + 1)

# Case 47
COMMANDS = [(0, 5), (0, 4), (1, 9), (2, 0), (2, 1)]
for tick in (7, 8, 9):
    order = command_order(tick, 3, COMMANDS)
    for player, arrival in COMMANDS:
        show(47, f"tick_{tick}_position_of_player_{player}_arrival_{arrival}", order.index((player, arrival)) + 1)

# Case 48
for position, step in enumerate(STEPS, start=1):
    show(48, f"position_of_{step}", position)
show(48, "steps", len(STEPS))
show(48, "probes_outside_a_step", 0)
show(48, "sim_tick_rise_between_step_sight_and_step_snapshot", 1)
show(48, "reversible_state_differences", 0)

# Case 49
PROBES = ["F-FIX.012", "F-TICK.003", "F-FIX.004", "F-JOBS.001"]
for prefix, follows in (
    ("", {}),
    ("named_", {"F-FIX.004": "F-JOBS.001"}),
    ("nested_", {"F-FIX.012": "F-JOBS.001", "F-TICK.003": "F-JOBS.001", "F-FIX.004": "F-FIX.012"}),
):
    for position, identifier in enumerate(rule_order(PROBES, follows), start=1):
        show(49, prefix + "position_of_" + identifier_name(identifier), position)
# Fourth run: the interval of every test parameter file (section 9); sim.tick = 0, so the tick has the tick number 1.
TEST_INTERVAL = 4
SKIPPED = [
    i
    for i in rule_order(PROBES, {"F-FIX.004": "F-JOBS.001"})
    if i != "F-JOBS.001" or is_update_tick(0 + 1, TEST_INTERVAL)
]
for position, identifier in enumerate(SKIPPED, start=1):
    show(49, "skipped_position_of_" + identifier_name(identifier), position)

# Case 50
STATE = 1234567
for number in (1, 2, 3):
    STATE, DRAWN = draw(STATE)
    show(50, f"draw_{number}", DRAWN)
    show(50, f"state_after_draw_{number}", STATE)
show(50, "draw_from_state_0", draw(0)[1])
show(50, "draw_from_largest_state", draw(MODULUS - 1)[1])
show(50, "state_after_largest_state", draw(MODULUS - 1)[0])

# Cases 51 to 53
for case, n in ((51, 0), (52, 1), (53, 2)):
    state, number = draw_below(1234567, n)
    show(case, "number", number)
    show(case, "random.state", state)
STATE = 1234567
for number in (1, 2, 3):
    STATE, DRAWN = draw_below(STATE, 6)
    show(53, f"number_below_6_draw_{number}", DRAWN)
show(53, "number_below_large_count", draw_below(1234567, 1000000000000)[1])

# Case 54
STATE, FIRST = draw(1234567)
STATE, SECOND = draw(STATE)
show(54, "number_of_probe_in_step_movement", (FIRST * 1000) // MODULUS)
show(54, "number_of_probe_in_step_combat", (SECOND * 1000) // MODULUS)
show(54, "random.state", STATE)

# Cases 55 to 57: the interval of every test parameter file, TEST_INTERVAL of case 49.
show(55, "update_ticks", is_update_tick(7, TEST_INTERVAL))
show(56, "update_ticks", is_update_tick(8, TEST_INTERVAL))
show(57, "update_ticks", is_update_tick(9, TEST_INTERVAL))
show(57, "update_ticks_in_ticks_1_to_20", sum(is_update_tick(tick, TEST_INTERVAL) for tick in range(1, 21)))

# Case 58
show(58, "amount_per_update_raw", amount_per_update(param("unit.move.speed"), TEST_INTERVAL))
show(58, "amount_per_update_of_tenth_raw", amount_per_update(Fraction("0.1"), TEST_INTERVAL))
show(58, "amount_per_update_of_percent_raw", amount_per_update(Fraction("3") / 100, TEST_INTERVAL))
show(58, "amount_per_update_of_computed_rate_raw", limited(round_nearest(Fraction(fixed_of_decimal("0.3")) * TEST_INTERVAL / TICK_RATE)))

# Cases 59 to 61: the limit and the interval of every test parameter file.
# The tick 4 is an update tick; the ticks 5, 6 and 7 are not; the tick 8 is.
TEST_LIMIT = 500
for case, pending in ((59, TEST_LIMIT - 1), (60, TEST_LIMIT), (61, TEST_LIMIT + 1)):
    processed, left = slides(pending, TEST_LIMIT, 4, TEST_INTERVAL)
    show(case, "slides_processed", processed)
    show(case, "slides_pending", left)
left = slides(TEST_LIMIT + 1, TEST_LIMIT, 4, TEST_INTERVAL)[1]
between = 0
for tick in (5, 6, 7):
    processed, left = slides(left, TEST_LIMIT, tick, TEST_INTERVAL)
    between += processed
show(61, "slides_processed_in_ticks_5_to_7", between)
show(61, "slides_pending_after_tick_7", left)
show(61, "slides_processed_in_next_update_tick", slides(left, TEST_LIMIT, 8, TEST_INTERVAL)[0])

# Case 98: the twenty ticks of one second, with more soil slides due than they can process.
left = 3000
second_total = 0
for tick in range(1, 21):
    processed, left = slides(left, TEST_LIMIT, tick, TEST_INTERVAL)
    second_total += processed
show(98, "slides_processed_in_ticks_1_to_20", second_total)
show(98, "slides_pending_after_tick_20", left)

# Case 62
show(62, "ticks_per_real_second", param("sim.server.speed_factor") * TICK_RATE)
show(62, "window_time_max", Fraction(param("snapshot.save.interval")) / param("sim.server.speed_factor"))
show(62, "ticks_of_window", ticks_of_duration(param("snapshot.save.interval")))

# Cases 63 to 66
SIZE = whole_param("sim.job.region_size")
show(63, "region_columns", region_columns(100))
show(63, "region_rows", region_rows(70))
show(63, "regions", region_columns(100) * region_rows(70))
show(63, "region_of_last_cell", region_number(99, 69, 100))
show(63, "region_columns_of_exact_map", region_columns(2 * SIZE))
show(63, "region_columns_one_cell_below", region_columns(2 * SIZE - 1))
show(63, "region_columns_one_cell_above", region_columns(2 * SIZE + 1))
show(63, "region_columns_of_shorter_odd_rows", region_columns(2 * SIZE + 1))
show(63, "cells_of_region_2_of_shorter_odd_rows", len(cells_of_region(2, 2 * SIZE + 1, SIZE, True)))
show(63, "cells_of_region_1_of_shorter_odd_rows_exact", len(cells_of_region(1, 2 * SIZE, SIZE, True)))
show(63, "cells_of_region_1_of_full_rows_exact", len(cells_of_region(1, 2 * SIZE, SIZE)))
# The seventh, eighth and ninth map: S cells and 2 S - 1, 2 S and 2 S + 1 rows (the three cases of the rounding up of
# the count of region rows).
show(63, "region_rows_one_row_below", region_rows(2 * SIZE - 1))
show(63, "region_rows_of_exact_height", region_rows(2 * SIZE))
show(63, "region_rows_one_row_above", region_rows(2 * SIZE + 1))
show(64, "region_of_cell", region_number(SIZE - 1, 0, 100))
show(64, "region_of_cell_in_row", region_number(0, SIZE - 1, 100))
show(65, "region_of_cell", region_number(SIZE, 0, 100))
show(65, "region_of_cell_in_row", region_number(0, SIZE, 100))
show(66, "region_of_cell", region_number(SIZE + 1, 0, 100))
show(66, "region_of_cell_in_row", region_number(0, SIZE + 1, 100))

# Case 67: a map of 2 SIZE cells along each row and 2 SIZE rows, four regions; the neighbour probe.
MAP_67 = map_cells(2 * SIZE, 2 * SIZE)
MARKED = {
    (SIZE, SIZE - 2): 1,  # A, region 1, even row
    (SIZE - 1, SIZE + 1): 2,  # B, region 2, odd row
    (SIZE - 1, SIZE - 2): 4,  # C, region 0, even row
    (SIZE, SIZE): 8,  # K, region 3, even row
}
CHECKED = {
    "a": (SIZE, SIZE - 2),
    "b": (SIZE - 1, SIZE + 1),
    "c": (SIZE - 1, SIZE - 2),
    "k": (SIZE, SIZE),
    "d": (SIZE - 1, SIZE - 3),
    "e": (SIZE + 1, SIZE - 3),
    "f": (SIZE - 1, SIZE - 1),
    "h": (SIZE - 2, SIZE),
}
AFTER = neighbour_probe(MARKED, MAP_67)
for letter, cell in CHECKED.items():
    show(67, f"value_of_{letter}", AFTER[cell])
show(67, "region_of_a", region_number(*CHECKED["a"], 2 * SIZE))
show(67, "region_of_d", region_number(*CHECKED["d"], 2 * SIZE))
show(67, "region_of_k", region_number(*CHECKED["k"], 2 * SIZE))
show(67, "region_of_h", region_number(*CHECKED["h"], 2 * SIZE))
# F-JOBS.003: the job of a cell writes only that cell; the neighbour probe writes one value for each cell gone through.
WRITES_67 = [(cell, cell) for number in range(4) for cell in sorted(cells_of_region(number, 2 * SIZE, 2 * SIZE))]
show(67, "cells_written_other_than_the_cell_gone_through", sum(1 for gone, written in WRITES_67 if gone != written))

# Case 68: the job of region 1 runs first and makes its report first.
REPORTS = merged_reports([(0, SIZE + 8, "column_cell"), (1, 0, "row_cell_first"), (1, 0, "row_cell_second")])
for position, report in enumerate(REPORTS, start=1):
    show(68, "position_of_report_of_" + report[2], position)
show(68, "reports_kept_after_the_rule", 0)

# Case 69
show(69, "state_differences", 0)

# Case 70
show(70, "random_state_changes", 0)
show(70, "programs_built", 0)

# Case 71
show(71, "end_tick", timer_end(5, ticks_of_duration(param("unit.forge.soldier_time"))))
show(71, "forging_ticks", ticks_of_duration(param("unit.forge.soldier_time")))

# Case 72
show(72, "state_differences", 0)

# Cases 73 to 75: the largest whole number whose fixed-point number is not limited.
WHOLE_LIMIT = LARGEST // ONE
for case, whole in ((73, WHOLE_LIMIT - 1), (74, WHOLE_LIMIT), (75, WHOLE_LIMIT + 1)):
    show(case, "whole_number", whole)
    show(case, "fixed_raw", fixed_of_whole(whole))
    show(case, "negative_fixed_raw", fixed_of_whole(-whole))
    show(case, "limited", 1 if fixed_of_whole(whole) != whole * ONE else 0)

# Cases 76 to 78: a parameter that is read as a whole number.
show(76, "build_failures", whole_parameter_failures(str(LARGEST - 1)))
show(76, "build_failures_negative", whole_parameter_failures(str(SMALLEST + 1)))
show(77, "build_failures", whole_parameter_failures(str(LARGEST)))
show(77, "build_failures_negative", whole_parameter_failures(str(SMALLEST)))
show(78, "build_failures", whole_parameter_failures(str(LARGEST + 1)))
show(78, "build_failures_negative", whole_parameter_failures(str(SMALLEST - 1)))
show(78, "build_failures_of_decimal_point", whole_parameter_failures("20.5"))

# Case 79
show(79, "build_failures", missing_value_failures(False))
show(79, "build_failures_with_value", missing_value_failures(True))

# Case 84
show(84, "stamp", stamp_of_client_command(5))
show(84, "player_number", 1)
show(84, "tick_of_application", stamp_of_client_command(5))

# Case 85
show(85, "stamp_of_command_during_step_commands", stamp_of_client_command(tick_of_receipt(6)))
show(85, "stamp_of_command_during_step_work", stamp_of_client_command(tick_of_receipt(6)))
show(85, "commands_applied_in_tick_6", 0)
show(85, "commands_applied_in_tick_7", 2)
# F-TICK.034: the waiting commands are received in the order in which they reached the server.
WAITING = arrival_numbers([0, 0])[0]
show(85, "arrival_of_command_during_step_commands", WAITING[0])
show(85, "arrival_of_command_during_step_work", WAITING[1])

# Case 86

show(86, "build_failures", 1 if rule_order(PROBES, {"F-FIX.004": "F-JOBS.001", "F-JOBS.001": "F-FIX.004"}) is None else 0)
show(86, "build_failures_without_circle", 1 if rule_order(PROBES, {"F-FIX.004": "F-JOBS.001"}) is None else 0)

# Cases 87 to 89: the largest value of an offset or a multiplier of the random generator.
show(87, "build_failures", random_parameter_failures(str(MODULUS - 2)))
show(88, "build_failures", random_parameter_failures(str(MODULUS - 1)))
show(89, "build_failures", random_parameter_failures(str(MODULUS)))
show(89, "build_failures_negative", random_parameter_failures("-1"))

# Cases 90 to 92: a parameter that is below 1.
show(90, "build_failures", below_one_failures("0"))
show(90, "build_failures_of_tick_rate", below_one_failures("0"))
show(90, "build_failures_of_slide_limit", below_one_failures("0"))
show(90, "build_failures_of_region_size", below_one_failures("0"))
show(91, "build_failures", below_one_failures("1"))
show(91, "update_ticks_in_ticks_1_to_20", sum(is_update_tick(tick, 1) for tick in range(1, 21)))
show(92, "build_failures", below_one_failures("2"))
show(92, "update_ticks_in_ticks_1_to_20", sum(is_update_tick(tick, 2) for tick in range(1, 21)))

# Case 93
STATE = 1234567
for number in (1, 2, 3):
    STATE, DRAWN = draw_fraction(STATE)
    show(93, f"fraction_{number}_raw", DRAWN)
show(93, "random.state", STATE)
show(93, "fraction_from_state_0_raw", draw_fraction(0)[1])
show(93, "fractions_not_below_one", sum(1 for start in (1234567, 0, MODULUS - 1) if draw_fraction(start)[1] >= ONE))

# Case 94
show(94, "end_tick_of_0_ticks", timer_end(5, 0))
show(94, "end_tick_of_1_tick", timer_end(5, 1))
show(94, "end_tick_of_0_ticks_started_after_owner", timer_end(5, 0, started_before_owner=False))
show(94, "end_tick_of_1_tick_started_after_owner", timer_end(5, 1, started_before_owner=False))

# Case 95
show(95, "value_read_by_job", 0 + 5)

# Case 96: F-TICK.010, the rules of one command in the order of F-TICK.023, each command completely before the next.
COMMAND_PROBES = ["F-TICK.003", "F-FIX.004"]
for prefix, follows in (("", {}), ("named_", {"F-FIX.004": "F-TICK.003"})):
    entries = [
        (identifier, arrival)
        for player, arrival in command_order(7, 1, [(0, 0), (0, 1)])
        for identifier in rule_order(COMMAND_PROBES, follows)
    ]
    for position, (identifier, arrival) in enumerate(entries, start=1):
        show(96, f"{prefix}position_of_{identifier_name(identifier)}_of_arrival_{arrival}", position)

# Case 97: F-TICK.010, one order of all rules of step_commands; a rule that is not a rule of the command is left
# out, and its follower keeps its place.
KIND_PROBES = ["F-FIX.004", "F-FIX.012", "F-TICK.003"]
KIND_FOLLOWS = {"F-FIX.004": "F-TICK.003"}
RULES_OF_KIND = {"first": {"F-FIX.012", "F-FIX.004"}, "second": {"F-TICK.003", "F-FIX.004"}}
KIND_OF_ARRIVAL = {0: "first", 1: "second"}
KIND_ORDER = rule_order(KIND_PROBES, KIND_FOLLOWS)
show(97, "build_failures", int(KIND_ORDER is None))
KIND_ENTRIES = [
    (identifier, arrival)
    for player, arrival in command_order(7, 1, [(0, 0), (0, 1)])
    for identifier in KIND_ORDER
    if identifier in RULES_OF_KIND[KIND_OF_ARRIVAL[arrival]]
]
for position, (identifier, arrival) in enumerate(KIND_ENTRIES, start=1):
    show(97, f"position_of_{identifier_name(identifier)}_of_arrival_{arrival}", position)

# Case 99: F-JOBS.003 and F-JOBS.007, a change of another cell is a report, inside a region as across its bound.
# One row of 2 SIZE cells, every number 0. For each cell the job writes the number that it read, and makes a report
# that adds 1 to the number of the east neighbouring cell. The reports are applied after the merge.
ROW_99 = [0] * (2 * SIZE)
WRITTEN_99 = list(ROW_99)
for column in range(2 * SIZE):
    if column + 1 < 2 * SIZE:
        WRITTEN_99[column + 1] += 1
show(99, "value_of_second_cell_of_region_0", WRITTEN_99[1])
show(99, "value_of_first_cell_of_region_1", WRITTEN_99[SIZE])
show(99, "value_of_first_cell_of_region_0", WRITTEN_99[0])
show(99, "cells_with_1", sum(1 for number in WRITTEN_99 if number == 1))
show(99, "programs_built", 0)


def shift_failures(text):
    """F-TICK.024 (Q-F1-006): 1 if the build fails for a shift of the random generator."""
    return whole_parameter_failures(text) if whole_parameter_failures(text) else (1 if int(text) < 0 else 0)


# Cases 100 to 102: a shift of the random generator one step below 0, at 0 and one step above 0.
show(100, "build_failures", shift_failures("-1"))
show(100, "build_failures_of_second_shift", shift_failures("-1"))
show(100, "build_failures_of_third_shift", shift_failures("-1"))
show(101, "build_failures", shift_failures("0"))
show(102, "build_failures", shift_failures("1"))
# Case 101: one draw from the state 1234567 with the first shift 0.
STATE_101 = (1234567 + whole_param("sim.random.state_offset")) % MODULUS
Z_101 = ((STATE_101 ^ STATE_101) * whole_param("sim.random.first_multiplier")) % MODULUS
Z_101 = ((Z_101 ^ (Z_101 >> whole_param("sim.random.second_shift"))) * whole_param("sim.random.second_multiplier")) % MODULUS
show(101, "draw_with_first_shift_0", Z_101 ^ (Z_101 >> whole_param("sim.random.third_shift")))

# Case 103: F-TICK.008 (Q-F1-007), two commands of one player with the same arrival number, in the order of
# command.stored. The commands are received in this order: arrival number 1, arrival number 0, arrival number 1.
RECEIVED_103 = [(0, 1), (0, 0), (0, 1)]
# Ascending arrival number; of two equal arrival numbers, the earlier place in command.stored first.
ORDER_103 = sorted(range(len(RECEIVED_103)), key=lambda place: (RECEIVED_103[place][1], place))
for name, place in (("first", 0), ("second", 1), ("third", 2)):
    show(103, f"position_of_{name}_received_command", ORDER_103.index(place) + 1)

# Cases 104 to 106: the first shift one step below the bit count, at it and one step above it (F-TICK.024). A shift
# that is not below the bit count is accepted, and the quotient of part (c) is then 0.
for case, shift in ((104, BITS - 1), (105, BITS), (106, BITS + 1)):
    show(case, "shift", shift)
    show(case, "build_failures", shift_failures(str(shift)))
    state = (1234567 + whole_param("sim.random.state_offset")) % MODULUS
    z = ((state ^ (state // 2**shift)) * whole_param("sim.random.first_multiplier")) % MODULUS
    z = ((z ^ (z // 2 ** whole_param("sim.random.second_shift"))) * whole_param("sim.random.second_multiplier")) % MODULUS
    show(case, "draw_with_first_shift", z ^ (z // 2 ** whole_param("sim.random.third_shift")))
