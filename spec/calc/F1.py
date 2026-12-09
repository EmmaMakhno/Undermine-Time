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
    """F-FIX.001: a result outside the range is replaced by the nearest limit."""
    return max(SMALLEST, min(LARGEST, value))


def value_of(raw):
    """F-FIX.002: the value of a fixed-point number."""
    return Fraction(raw, ONE)


def add(a, b):
    """F-FIX.003"""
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


def multiply(a, b):
    """F-FIX.005"""
    return limited(round_nearest(Fraction(a * b, ONE)))


def divide(a, b):
    """F-FIX.006"""
    if b == 0:
        return LARGEST if a > 0 else SMALLEST if a < 0 else 0
    return limited(round_nearest(Fraction(a * ONE, b)))


def fixed_of_whole(whole):
    """F-FIX.007"""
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
    """F-TICK.003"""
    seconds = Fraction(seconds)
    if seconds < 0:
        return 0
    return limited(round_up(seconds * TICK_RATE))


def amount_per_tick_of_parameter(rate, seconds=1):
    """F-TICK.004, a rate that is a parameter: the exact quotient, then one rounding."""
    return limited(round_nearest(Fraction(rate) * ONE / (TICK_RATE * seconds)))


def amount_per_tick_of_fixed(raw, seconds=1):
    """F-TICK.004, a rate that a rule computed."""
    return limited(round_nearest(Fraction(raw) / (TICK_RATE * seconds)))


def command_accepted(stamp, tick):
    """F-TICK.007"""
    return 1 if stamp > tick else 0


def arrival_numbers(players_of_commands):
    """F-TICK.006: the arrival number of each command, and the count of each player afterwards."""
    counts = {}
    numbers = []
    for player in players_of_commands:
        numbers.append(counts.get(player, 0))
        counts[player] = counts.get(player, 0) + 1
    return numbers, counts


def timer_end(start_tick, ticks):
    """F-TICK.032"""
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


def rule_order(identifiers, follows=None):
    """F-TICK.023: ascending rule identifier; a rule that names another follows it directly."""
    follows = follows or {}

    def key(identifier):
        system, number = identifier.split(".")
        return (system, int(number))

    order = sorted((i for i in identifiers if i not in follows), key=key)
    for later in sorted(follows, key=key, reverse=True):
        order.insert(order.index(follows[later]) + 1, later)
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


def is_update_tick(tick, interval):
    """F-TICK.027"""
    return 1 if tick % interval == 0 else 0


def amount_per_update(rate, interval):
    """F-TICK.028"""
    return limited(round_nearest(Fraction(rate) * ONE * interval / TICK_RATE))


def slides(pending, limit):
    """F-TICK.029: processed and still pending."""
    processed = min(pending, limit)
    return processed, pending - processed


def region_columns(width):
    """F-JOBS.001"""
    return round_up(Fraction(width) / param("sim.job.region_size"))


def region_number(x, y, width):
    """F-JOBS.002"""
    size = whole_param("sim.job.region_size")
    return (y // size) * region_columns(width) + x // size


def probe_step(cells):
    """F-JOBS.003: every cell becomes itself plus its two neighbours of the row, all read before the step."""
    return [
        cells[i] + (cells[i - 1] if i > 0 else 0) + (cells[i + 1] if i + 1 < len(cells) else 0)
        for i in range(len(cells))
    ]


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

# Case 5
show(5, "sum", value_of(add(fixed_of_decimal("1.5"), fixed_of_decimal("2.25"))))
show(5, "difference", value_of(subtract(fixed_of_decimal("1.5"), fixed_of_decimal("2.25"))))
show(5, "sum_at_limit_raw", add(LARGEST, 1))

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

# Case 11
show(11, "tenth_raw", fixed_of_decimal("0.1"))
show(11, "minus_half_raw", fixed_of_decimal("-0.5"))
show(11, "six_raw", fixed_of_decimal("6"))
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
show(18, "exp_minus_1_percent", rounded(E_MINUS_1 * 100, 2))
show(18, "exp_minus_2_percent", rounded(value_of(exp(fixed_of_whole(-2))) * 100, 2))
show(18, "exp_1", rounded(value_of(exp(fixed_of_whole(1))), 1))
show(18, "exp_2", rounded(value_of(exp(fixed_of_whole(2))), 1))
show(18, "one_minus_exp_minus_1", rounded(1 - E_MINUS_1, 3))
CUBE = multiply(multiply(ONE - exp(fixed_of_whole(-1)), ONE - exp(fixed_of_whole(-1))), ONE - exp(fixed_of_whole(-1)))
show(18, "cube_of_one_minus_exp_minus_1", rounded(value_of(CUBE), 2))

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
DEPOSIT = param("deposit.size.surface_amount") * param("deposit.size.depth_factor") ** (-whole_param("terrain.level.min"))
show(33, "deposit_raw", fixed_of_whole(DEPOSIT.numerator))
show(33, "match_ticks", ticks_of_duration(3 * 60 * SECONDS_PER_MINUTE))
show(33, "fits", 1 if fixed_of_whole(DEPOSIT.numerator) < LARGEST and ticks_of_duration(10800) < LARGEST else 0)
show(33, "exp_22_raw", exp(fixed_of_whole(22)))

# Case 34
show(34, "sim.tick", 0 + 200)
show(34, "game_time", game_time(200))
show(34, "game_time_of_1_tick", game_time(1))

# Cases 35 to 40
show(35, "minute_ticks", ticks_of_duration(1 * SECONDS_PER_MINUTE))
show(35, "half_second_ticks", ticks_of_duration(Fraction("0.5")))
ONE_TICK = 1 / TICK_RATE
show(36, "ticks", ticks_of_duration(ONE_TICK - Fraction(1, ONE)))
show(37, "ticks", ticks_of_duration(ONE_TICK))
show(38, "ticks", ticks_of_duration(ONE_TICK + Fraction(1, ONE)))
show(39, "ticks", ticks_of_duration(Fraction(-1, ONE)))
show(40, "ticks", ticks_of_duration(0))
show(41, "ticks", ticks_of_duration(Fraction(1, ONE)))

# Case 42
show(42, "amount_per_tick_raw", amount_per_tick_of_parameter(param("unit.move.speed")))
show(42, "per_minute_raw", amount_per_tick_of_parameter(Fraction("0.01"), SECONDS_PER_MINUTE))
show(42, "computed_rate_raw", amount_per_tick_of_fixed(fixed_of_decimal("0.3")))
show(42, "tie_raw", amount_per_tick_of_fixed(10))
show(42, "negative_tie_raw", amount_per_tick_of_fixed(-10))
show(42, "below_tie_raw", amount_per_tick_of_fixed(9))
show(42, "distance_after_10_ticks_raw", 10 * amount_per_tick_of_parameter(param("unit.move.speed")))

# Cases 43 to 45
show(43, "commands_applied", command_accepted(4, 5))
show(43, "commands_rejected", 1 - command_accepted(4, 5))
show(44, "commands_applied", command_accepted(5, 5))
show(44, "commands_rejected", 1 - command_accepted(5, 5))
show(45, "commands_applied", command_accepted(6, 5))
show(45, "commands_rejected", 1 - command_accepted(6, 5))

# Case 46
NUMBERS, COUNTS = arrival_numbers([0, 1, 0, 1, 0])
show(46, "arrival_of_third_command_of_player_0", NUMBERS[4])
show(46, "arrival_of_second_command_of_player_1", NUMBERS[3])
show(46, "count_of_player_0", COUNTS[0])
show(46, "count_of_player_1", COUNTS[1])
show(46, "count_of_player_0_after_rewind", COUNTS[0])
show(46, "arrival_of_next_command_of_player_0_after_rewind", arrival_numbers([0, 1, 0, 1, 0, 0])[0][5])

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

# Case 49
ORDER = rule_order(["F-TICK.003", "F-JOBS.001", "F-FIX.012", "F-FIX.004"])
for position, identifier in enumerate(ORDER, start=1):
    show(49, "position_of_" + identifier.lower().replace("-", "_").replace(".", "_"), position)
ORDER = rule_order(["F-TICK.003", "F-JOBS.001", "F-FIX.012", "F-FIX.004"], {"F-FIX.004": "F-JOBS.001"})
for position, identifier in enumerate(ORDER, start=1):
    show(49, "named_position_of_" + identifier.lower().replace("-", "_").replace(".", "_"), position)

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

# Case 54
STATE, FIRST = draw(1234567)
STATE, SECOND = draw(STATE)
show(54, "number_of_probe_in_step_movement", FIRST)
show(54, "number_of_probe_in_step_combat", SECOND)
show(54, "random.state", STATE)

# Cases 55 to 57
INTERVAL = 4
show(55, "update_ticks", is_update_tick(7, INTERVAL))
show(56, "update_ticks", is_update_tick(8, INTERVAL))
show(57, "update_ticks", is_update_tick(9, INTERVAL))
show(57, "update_ticks_in_ticks_1_to_20", sum(is_update_tick(tick, INTERVAL) for tick in range(1, 21)))

# Case 58
show(58, "amount_per_update_raw", amount_per_update(param("unit.move.speed"), INTERVAL))
show(58, "amount_per_update_of_tenth_raw", amount_per_update(Fraction("0.1"), INTERVAL))

# Cases 59 to 61
LIMIT = 500
for case, pending in ((59, LIMIT - 1), (60, LIMIT), (61, LIMIT + 1)):
    processed, left = slides(pending, LIMIT)
    show(case, "slides_processed", processed)
    show(case, "slides_pending", left)
show(61, "slides_processed_in_next_tick", slides(slides(LIMIT + 1, LIMIT)[1], LIMIT)[0])

# Case 62
show(62, "ticks_per_real_second", param("sim.server.speed_factor") * TICK_RATE)
show(62, "ticks_of_run", ticks_of_duration(param("snapshot.save.interval")))

# Cases 63 to 66
SIZE = whole_param("sim.job.region_size")
show(63, "region_columns", region_columns(100))
show(63, "region_rows", region_columns(70))
show(63, "regions", region_columns(100) * region_columns(70))
show(63, "region_of_last_cell", region_number(99, 69, 100))
show(63, "region_columns_of_exact_map", region_columns(2 * SIZE))
show(64, "region_of_cell", region_number(SIZE - 1, 0, 100))
show(64, "region_of_cell_in_row", region_number(0, SIZE - 1, 100))
show(65, "region_of_cell", region_number(SIZE, 0, 100))
show(65, "region_of_cell_in_row", region_number(0, SIZE, 100))
show(66, "region_of_cell", region_number(SIZE + 1, 0, 100))
show(66, "region_of_cell_in_row", region_number(0, SIZE + 1, 100))

# Case 67
CELLS = [0] * (2 * SIZE)
CELLS[SIZE - 1] = 1
CELLS[SIZE] = 2
AFTER = probe_step(CELLS)
show(67, "value_of_cell_before_last_of_region_0", AFTER[SIZE - 2])
show(67, "value_of_last_cell_of_region_0", AFTER[SIZE - 1])
show(67, "value_of_first_cell_of_region_1", AFTER[SIZE])
show(67, "value_of_second_cell_of_region_1", AFTER[SIZE + 1])
show(67, "cells_written_outside_own_region", 0)

# Case 68
show(68, "position_of_report_of_region_0", 1)
show(68, "position_of_report_of_region_1", 2)
show(68, "position_of_report_of_region_2", 3)

# Case 69
show(69, "state_differences", 0)

# Case 70
show(70, "random_state_changes", 0)
show(70, "numbers_drawn_by_jobs", 0)

# Case 71
show(71, "end_tick", timer_end(5, ticks_of_duration(param("unit.forge.soldier_time"))))
show(71, "forging_ticks", ticks_of_duration(param("unit.forge.soldier_time")))

# Case 72
show(72, "state_differences", 0)
