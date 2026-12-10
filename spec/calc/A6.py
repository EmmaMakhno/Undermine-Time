"""Expected numbers of the tests of A6-statistics-crash-reports.md."""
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
    """F-FIX.021: a parameter without a decimal point is read as a whole number."""
    value = param(identifier)
    if value.denominator != 1:
        raise ValueError(f"{identifier} is not a whole number")
    return value.numerator


BIT_COUNT = whole_param("sim.number.bit_count")
LARGEST = 2 ** (BIT_COUNT - 1) - 1  # F-FIX.001
SMALLEST = -LARGEST
TICK_RATE = whole_param("sim.tick.rate")
PROTOCOL_VERSION = whole_param("protocol.version.number")

STATISTICS = [
    "cubes_excavated",
    "structures_collapsed",
    "excavation_wait_ticks",
    "soil_carry_ticks",
    "idle_ticks",
    "worker_ticks",
]

# The small test parameter file of F2-state-snapshots.md: a starting value of the cases.
SMALL_SNAPSHOT_INTERVAL_S = Fraction(1, 2)


def limited(value):
    """F-FIX.018: limiting to the range of whole numbers."""
    return max(SMALLEST, min(LARGEST, value))


def whole_quotient(dividend, divisor):
    """F-FIX.008: the exact quotient rounded down."""
    if divisor == 0:
        return LARGEST if dividend > 0 else (SMALLEST if dividend < 0 else 0)
    return dividend // divisor


def setup(player_count):
    """A-TELEM.001: six statistics values of 0 for each player number."""
    return {(name, player): 0 for player in range(player_count) for name in STATISTICS}


def left_out(state, event):
    """A-TELEM.003: an event that A-TELEM.002 leaves out."""
    statistic, player, amount = event
    if statistic not in STATISTICS:
        return True
    if (statistic, player) not in state:
        return True
    return amount < 0


def count(state, events):
    """A-TELEM.002: raise the statistics values by the events, in the order of the event list."""
    for event in events:
        if left_out(state, event):
            continue
        statistic, player, amount = event
        state[(statistic, player)] = limited(state[(statistic, player)] + amount)


def end_report(state, requests):
    """A-TELEM.004: one event match_statistics if the tick holds a request, else none."""
    if requests == 0:
        return None
    players = sorted({player for (_, player) in state})
    content = [("tick_rate", TICK_RATE)]
    for name in STATISTICS:
        content.append((name, [state[(name, player)] for player in players]))
    return content


def statistics_file(view, events):
    """A-TELEM.007: the lines of a statistics file, as pairs of key and value."""
    tick_number, rewind_count, player_number = view
    lines = [("player_number", player_number), ("tick_number", tick_number), ("rewind_count", rewind_count)]
    reports = [content for content in events if content is not None]
    lines.append(("statistics_received", 1 if reports else 0))
    if reports:
        lines.extend(reports[0])
    return lines


def file_name(prefix, stamp, extension, folder):
    """A-TELEM.006: the date stamp, and a number after a hyphen for a name that the folder holds."""
    year, month, day, hour, minute, second = stamp
    text = f"{year:04d}{month:02d}{day:02d}-{hour:02d}{minute:02d}{second:02d}"
    name = prefix + text + extension
    number = 1
    while name in folder:
        name = f"{prefix}{text}-{number}{extension}"
        number += 1
    return name


def seconds(ticks, tick_rate):
    """A-TELEM.009: a count of ticks converted to whole seconds."""
    return whole_quotient(ticks, tick_rate)


def end_screen(lines):
    """A-TELEM.008, A-TELEM.009: the rows and the match length that the end screen shows."""
    values = dict(lines)
    if not values["statistics_received"]:
        return None
    rate = values["tick_rate"]
    length = seconds(values["tick_number"], rate)
    rows = []
    for index in range(len(values["cubes_excavated"])):
        rows.append({
            "cubes_excavated": values["cubes_excavated"][index],
            "structures_collapsed": values["structures_collapsed"][index],
            "excavation_wait_seconds": seconds(values["excavation_wait_ticks"][index], rate),
            "soil_carry_seconds": seconds(values["soil_carry_ticks"][index], rate),
            "idle_seconds": seconds(values["idle_ticks"][index], rate),
            "worker_seconds": seconds(values["worker_ticks"][index], rate),
        })
    # Whole minutes and the whole seconds that remain.
    return {"minutes": length // 60, "seconds": length % 60, "rows": rows}


CRASH_KEYS = ["version", "system", "thread", "place", "message"]


def crash_report(version):
    """A-TELEM.011: the five keys of a crash report, in their order."""
    return [("version", version), ("system", "os"), ("thread", ""), ("place", "probe"), ("message", "probe panic")]


def is_crash_report(name):
    """A-TELEM.013: a file name that the crash notice counts."""
    return name.startswith("crash-") and name.endswith(".txt")


def crash_notice(crash_folder):
    """A-TELEM.013: the count that the notice states, or None for no notice."""
    reports = [name for name in crash_folder if is_crash_report(name)]
    return len(reports) if reports else None


def move_shown(crash_folder, shown_folder):
    """A-TELEM.014: move the counted files into the folder shown, with a number where the name exists."""
    for name in sorted(crash_folder):
        if not is_crash_report(name):
            continue
        target = name
        number = 1
        while target in shown_folder:
            target = name[: -len(".txt")] + f"-{number}.txt"
            number += 1
        shown_folder.add(target)
        crash_folder.discard(name)


def run_ticks(state, events_by_tick, first, last):
    """Compute the ticks first to last with the counting events of each tick."""
    for tick in range(first, last + 1):
        count(state, events_by_tick.get(tick, []))


# Case 1
state = setup(2)
show(1, "statistics_entries", len(state))
show(1, "cubes_excavated_of_player_1", state[("cubes_excavated", 1)])
show(1, "worker_ticks_of_player_0", state[("worker_ticks", 0)])
snapshot_of_tick_0 = dict(state)  # F-SETUP.002 act (i) follows act (h)
show(1, "statistics_entries_in_snapshot_of_tick_0", len(snapshot_of_tick_0))
three = setup(3)
show(1, "statistics_entries_with_three_players", len(three))
show(1, "idle_ticks_of_player_2_with_three_players", three[("idle_ticks", 2)])

# Case 2
state = setup(2)
events = {
    1: [("cubes_excavated", 0, 12), ("structures_collapsed", 1, 2), ("excavation_wait_ticks", 0, 39),
        ("soil_carry_ticks", 1, 130), ("idle_ticks", 0, 61), ("worker_ticks", 1, 880), ("cubes_excavated", 0, 5)],
    2: [("cubes_excavated", 1, 7), ("worker_ticks", 0, 900)],
}
run_ticks(state, events, 1, 1)
show(2, "cubes_excavated_of_player_0_after_tick_1", state[("cubes_excavated", 0)])
show(2, "cubes_excavated_of_player_1_after_tick_1", state[("cubes_excavated", 1)])
run_ticks(state, events, 2, 2)
show(2, "cubes_excavated_of_player_0", state[("cubes_excavated", 0)])
show(2, "cubes_excavated_of_player_1", state[("cubes_excavated", 1)])
show(2, "structures_collapsed_of_player_0", state[("structures_collapsed", 0)])
show(2, "structures_collapsed_of_player_1", state[("structures_collapsed", 1)])
show(2, "excavation_wait_ticks_of_player_0", state[("excavation_wait_ticks", 0)])
show(2, "soil_carry_ticks_of_player_1", state[("soil_carry_ticks", 1)])
show(2, "idle_ticks_of_player_0", state[("idle_ticks", 0)])
show(2, "idle_ticks_of_player_1", state[("idle_ticks", 1)])
show(2, "worker_ticks_of_player_0", state[("worker_ticks", 0)])
show(2, "worker_ticks_of_player_1", state[("worker_ticks", 1)])

# Case 3: the event list of a tick, with the step of each report; A-TELEM.002 receives
# the events that stand in the list when it is evaluated in step_control (F-STATE.018).
state = setup(2)
tick_1 = [
    ("step_combat", ("cubes_excavated", 0, 3)),
    ("step_control before A-TELEM.002", ("cubes_excavated", 1, 6)),
    ("step_control after A-TELEM.002", ("cubes_excavated", 0, 9)),
    ("step_sight", ("cubes_excavated", 0, 4)),
]
received = [event for place, event in tick_1 if place in ("step_combat", "step_control before A-TELEM.002")]
count(state, received)
show(3, "cubes_excavated_of_player_0_after_tick_1", state[("cubes_excavated", 0)])
show(3, "cubes_excavated_of_player_1_after_tick_1", state[("cubes_excavated", 1)])
count(state, [])  # the tick 2 holds no event: the list was emptied at the end of the tick 1
show(3, "cubes_excavated_of_player_0_after_tick_2", state[("cubes_excavated", 0)])
show(3, "cubes_excavated_of_player_1_after_tick_2", state[("cubes_excavated", 1)])

# Case 4
state = setup(2)
count(state, [
    ("cubes_excavated", 0, 10), ("cubes_excavated", 2, 5), ("cubes_excavated", -1, 5), ("cubes_excavated", 1, 1),
    ("cubes_excavated", 0, -1), ("cubes_excavated", 1, 0), ("cubes_dug", 0, 5),
    ("statistics.cubes_excavated", 0, 5), ("worker_ticks", 0, 2),
])
show(4, "cubes_excavated_of_player_0", state[("cubes_excavated", 0)])
show(4, "cubes_excavated_of_player_1", state[("cubes_excavated", 1)])
show(4, "worker_ticks_of_player_0", state[("worker_ticks", 0)])
show(4, "statistics_entries", len(state))

# Case 5
state = setup(2)
count(state, [
    ("worker_ticks", 0, LARGEST - 5), ("worker_ticks", 0, 5),
    ("worker_ticks", 1, LARGEST - 6), ("worker_ticks", 1, 5),
    ("idle_ticks", 0, LARGEST - 4), ("idle_ticks", 0, 5), ("idle_ticks", 0, 1),
])
show(5, "worker_ticks_of_player_0", state[("worker_ticks", 0)])
show(5, "worker_ticks_of_player_1", state[("worker_ticks", 1)])
show(5, "idle_ticks_of_player_0", state[("idle_ticks", 0)])

# Case 6: the reversible state is restored from the snapshot of the tick 10 and the ticks 11 to 17 are replayed.
interval_ticks = SMALL_SNAPSHOT_INTERVAL_S * TICK_RATE
assert interval_ticks.denominator == 1
interval_ticks = int(interval_ticks)
ORDER_STAMP = 27
REWIND_TARGET = 17
state = setup(2)
saved = {0: dict(state)}
values_after = {}
for tick in range(1, ORDER_STAMP + 1):
    count(state, [("cubes_excavated", 0, 1)])
    values_after[tick] = state[("cubes_excavated", 0)]
    if tick % interval_ticks == 0:
        saved[tick] = dict(state)
show(6, "cubes_excavated_of_player_0_after_tick_26", values_after[26])
show(6, "cubes_excavated_of_player_0_after_tick_27", values_after[27])
restored_tick = max(tick for tick in saved if tick <= REWIND_TARGET)
state = dict(saved[restored_tick])
replayed = 0
for tick in range(restored_tick + 1, REWIND_TARGET + 1):
    count(state, [("cubes_excavated", 0, 1)])
    replayed += 1
show(6, "rewinds_carried_out", 1)
show(6, "replayed_ticks", replayed)
show(6, "cubes_excavated_of_player_0", state[("cubes_excavated", 0)])

# Case 7
state = setup(2)
requests_by_tick = {2: 2}
reports = {}
for tick in range(1, 4):
    if tick == 1:
        count(state, [("cubes_excavated", 0, 12), ("cubes_excavated", 1, 7), ("soil_carry_ticks", 1, 130)])
    reports[tick] = end_report(state, requests_by_tick.get(tick, 0))


def events_in_view(tick):
    """N-SERVER.016: an event to the view with no player named reaches the view of every player once."""
    return 0 if reports[tick] is None else 1


show(7, "statistics_events_in_view_of_tick_1_of_client_0", events_in_view(1))
show(7, "statistics_events_in_view_of_tick_2_of_client_0", events_in_view(2))
show(7, "statistics_events_in_view_of_tick_2_of_client_1", events_in_view(2))
show(7, "statistics_events_in_view_of_tick_3_of_client_1", events_in_view(3))
content = reports[2]
names = [name for name, _ in content]
values = dict(content)
show(7, "content_values", len(content))
show(7, "tick_rate", values["tick_rate"])
show(7, "position_of_cubes_excavated", names.index("cubes_excavated") + 1)
show(7, "position_of_worker_ticks", names.index("worker_ticks") + 1)
show(7, "first_entry_of_cubes_excavated", values["cubes_excavated"][0])
show(7, "second_entry_of_cubes_excavated", values["cubes_excavated"][1])
show(7, "second_entry_of_soil_carry_ticks", values["soil_carry_ticks"][1])
show(7, "first_entry_of_structures_collapsed", values["structures_collapsed"][0])

# Cases 8 to 11: the local match of a Godot case; the script is the client of the player 0.
STAMP = (2027, 1, 5, 14, 3, 9)
GODOT_EVENTS = [("cubes_excavated", 0, 12), ("cubes_excavated", 1, 7), ("excavation_wait_ticks", 0, 39),
                ("soil_carry_ticks", 1, 130), ("idle_ticks", 0, 61), ("worker_ticks", 0, 900),
                ("worker_ticks", 1, 880)]


def godot_match(request_tick, last_tick, folder):
    """The local match: counting in the tick 1, a request in request_tick, removal after last_tick."""
    state = setup(2)
    latest_events = []
    for tick in range(1, last_tick + 1):
        if tick == 1:
            count(state, GODOT_EVENTS)
        latest_events = [end_report(state, 1 if tick == request_tick else 0)]
    lines = statistics_file((last_tick, 0, 0), latest_events)  # A-TELEM.005: the latest view
    name = file_name("statistics-", STAMP, ".toml", folder)
    folder.add(name)
    return lines, name


def file_value(lines, key):
    return dict(lines)[key]


# Case 8
folder = set()
lines, name = godot_match(3, 3, folder)
show(8, "statistics_files", len(folder))
show(8, "files_named_statistics_20270105_140309_toml", 1 if "statistics-20270105-140309.toml" in folder else 0)
show(8, "file_lines", len(lines))
show(8, "file_player_number", file_value(lines, "player_number"))
show(8, "file_tick_number", file_value(lines, "tick_number"))
show(8, "file_rewind_count", file_value(lines, "rewind_count"))
show(8, "file_statistics_received", file_value(lines, "statistics_received"))
show(8, "file_tick_rate", file_value(lines, "tick_rate"))
show(8, "file_line_of_cubes_excavated", [key for key, _ in lines].index("cubes_excavated") + 1)
show(8, "file_first_entry_of_excavation_wait_ticks", file_value(lines, "excavation_wait_ticks")[0])
show(8, "file_second_entry_of_cubes_excavated", file_value(lines, "cubes_excavated")[1])
show(8, "file_second_entry_of_worker_ticks", file_value(lines, "worker_ticks")[1])

# Case 9
folder = set()
lines, name = godot_match(2, 3, folder)
show(9, "statistics_files", len(folder))
show(9, "file_lines", len(lines))
show(9, "file_tick_number", file_value(lines, "tick_number"))
show(9, "file_statistics_received", file_value(lines, "statistics_received"))
show(9, "end_screens_shown", 0 if end_screen(lines) is None else 1)
second_folder = set()  # A-TELEM.005: no latest view, no file
show(9, "statistics_files_of_second_start", len(second_folder))

# Case 10
folder = {"statistics-20270105-140309.toml", "statistics-20270105-140309-1.toml", "statistics-20270105-140309-3.toml"}
lines, name = godot_match(1, 1, folder)
show(10, "statistics_files", len(folder))
show(10, "files_named_statistics_20270105_140309_2_toml", 1 if "statistics-20270105-140309-2.toml" in folder else 0)

# Case 11
folder = set()
lines, name = godot_match(1257, 1257, folder)
screen = end_screen(lines)
show(11, "end_screens_shown", 0 if screen is None else 1)
show(11, "shown_rows", len(screen["rows"]))
show(11, "shown_match_minutes", screen["minutes"])
show(11, "shown_match_seconds", screen["seconds"])
show(11, "shown_cubes_excavated_of_player_0", screen["rows"][0]["cubes_excavated"])
show(11, "shown_structures_collapsed_of_player_1", screen["rows"][1]["structures_collapsed"])
show(11, "shown_excavation_wait_seconds_of_player_0", screen["rows"][0]["excavation_wait_seconds"])
show(11, "shown_soil_carry_seconds_of_player_1", screen["rows"][1]["soil_carry_seconds"])
show(11, "shown_idle_seconds_of_player_0", screen["rows"][0]["idle_seconds"])
show(11, "shown_worker_seconds_of_player_0", screen["rows"][0]["worker_seconds"])
show(11, "shown_worker_seconds_of_player_1", screen["rows"][1]["worker_seconds"])
show(11, "end_screens_shown_after_button", 0)  # A-TELEM.008: until the button is pressed
# Second start: the folder user://statistics/ cannot be created (A-TELEM.005); the end screen reads the view (A-TELEM.008).
show(11, "statistics_files_of_second_start", 0)
show(11, "end_screens_shown_of_second_start", 0 if screen is None else 1)

# Case 12
report = crash_report(PROTOCOL_VERSION)
show(12, "crash_reports", 1)
show(12, "report_lines", len(report))
show(12, "report_version", dict(report)["version"])
show(12, "report_message_is_probe_text", 1 if dict(report)["message"] == "probe panic" else 0)
show(12, "report_system_is_os_constant", 1)
show(12, "report_place_names_probe_file", 1)
show(12, "output_lines", 0)  # N-SERVER.023 writes its line only after the server has stopped

# Case 13
show(13, "crash_reports_in_crash_folder", 1)
show(13, "report_lines", len(crash_report(PROTOCOL_VERSION)))
show(13, "statistics_files", 0)  # the game process ends at the panic; no match is removed

# Case 14: A-TELEM.012
show(14, "crash_reports", 0)
show(14, "report_keys_in_error_output", len(CRASH_KEYS))

# Case 15
crash_folder = {"crash-20270105-140309.txt", "crash-20270106-090000.txt", "notes.txt"}
shown_folder = {"crash-20270105-140309.txt"}
notice = crash_notice(crash_folder)
show(15, "notices_shown", 0 if notice is None else 1)
show(15, "shown_report_count", notice)
move_shown(crash_folder, shown_folder)
show(15, "notices_shown_after_button", 0)
show(15, "reports_in_crash_folder", len([name for name in crash_folder if is_crash_report(name)]))
show(15, "files_in_crash_folder", len(crash_folder))
show(15, "files_in_shown_folder", len(shown_folder))
show(15, "files_named_crash_20270105_140309_1_txt_in_shown_folder", 1 if "crash-20270105-140309-1.txt" in shown_folder else 0)
show(15, "notices_shown_at_second_start", 0 if crash_notice(crash_folder) is None else 1)
show(15, "notices_shown_at_third_start", 0 if crash_notice(set()) is None else 1)
# Fourth start: the folder shown cannot be created, so the file stays (A-TELEM.014) and is counted again.
fourth_crash_folder = {"crash-20270105-140309.txt", "shown"}
fourth_notice = crash_notice(fourth_crash_folder)
show(15, "reports_in_crash_folder_of_fourth_start", len([name for name in fourth_crash_folder if is_crash_report(name)]))
show(15, "shown_report_count_at_restart_of_fourth_start", crash_notice(fourth_crash_folder))

# Case 16: the parameter set of the match holds the changed tick rate (F-PARAM.006).
CHANGED_TICK_RATE = 25
state = setup(2)
report = end_report(state, 1)
report = [(name, CHANGED_TICK_RATE if name == "tick_rate" else value) for name, value in report]
show(16, "statistics_events_in_latest_view", 1)  # N-SERVER.020: the view after the tick 2, at which the server stops
show(16, "tick_rate_in_latest_view", dict(report)["tick_rate"])
