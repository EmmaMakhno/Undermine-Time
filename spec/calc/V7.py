"""Expected numbers of the tests of V7-menus-setup-screen.md."""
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
# V-MENU.008: the dictionary of setup_limits, from the base values
# ----------------------------------------------------------------------

def setup_limits(overrides=None):
    limits = {
        "count_min": int(param("match.player.count_min")),
        "count_max": int(param("match.player.count_max")),
        "side_min": int(param("map.size.side_min")),
        "side_max": int(param("map.size.side_max")),
        "number_max": int(param("map.number.offered_max")),
        "speed_factors": [param_text("match.speed." + name + "_factor") for name in ("first", "second", "third", "fourth")],
    }
    limits.update(overrides or {})
    return limits


# ----------------------------------------------------------------------
# The test random source of V-MENU.021 and the probe bridge
# ----------------------------------------------------------------------

class RandomProbe:
    def __init__(self, numbers):
        self.numbers = list(numbers)
        self.calls = []

    def draw(self, low, high):
        self.calls.append((low, high))
        return self.numbers.pop(0) if self.numbers else 0


class BridgeProbe:
    def __init__(self, start_local_result=True):
        self.calls = []
        self.start_local_result = start_local_result

    def count(self, method):
        return sum(1 for call in self.calls if call[0] == method)

    def last(self, method):
        return [call for call in self.calls if call[0] == method][-1]


# ----------------------------------------------------------------------
# The setup screen: V-MENU.009 to V-MENU.031, V-MENU.050 to V-MENU.054
# ----------------------------------------------------------------------

def whole_number(text):
    """A text that is one or more decimal digits and nothing else, as its number; otherwise None."""
    if text and all(c in "0123456789" for c in text):
        return int(text)
    return None


def typed_whole_number(text):
    """A text that Godot's SpinBox reads as a whole number, with an optional sign; otherwise None."""
    body = text[1:] if text[:1] in "+-" else text
    if body and all(c in "0123456789" for c in body):
        return int(text)
    return None


class SetupScreen:
    def __init__(self, mode, limits, random):
        self.mode = mode
        self.limits = limits
        self.random = random
        # V-MENU.026
        self.count = limits["count_min"]
        self.special = 0  # the person row (local mode) or the host row (host mode)
        self.kind = {}  # host mode: "Person" or "Computer" for each row other than the host row
        self.teams = list(range(self.count))
        for row in range(self.count):
            self.kind[row] = "Computer"
        self.map_kind = 1
        self.width = limits["side_min"]
        self.height = limits["side_min"]
        self.map_number = random.draw(0, limits["number_max"])
        self.speed = 1
        self.pause_orders = False
        self.recorded = 1
        self.surrender = 1
        self.waiting = False
        self.rejected_notice = False
        self.holder = {}  # host mode: row -> connection number
        self.waiting_persons = []  # host mode, in order of joining

    # V-MENU.011, V-MENU.019
    def clamp(self, value, low, high):
        if low > high:
            return low
        return max(low, min(high, value))

    def type_count(self, text):
        value = typed_whole_number(text)
        if value is None:
            return
        self.set_count(self.clamp(value, self.limits["count_min"], self.limits["count_max"]))

    def set_count(self, new):
        old = self.count
        if new > old:  # V-MENU.012
            for row in range(old, new):
                self.teams.append(row)
                self.kind[row] = "Computer"
        elif new < old:  # V-MENU.013, V-MENU.014
            for row in range(new, old):
                if row in self.holder:
                    self.waiting_persons.append(self.holder.pop(row))
                del self.kind[row]
            self.teams = self.teams[:new]
            if self.special >= new:
                self.special = 0
                if 0 in self.holder:
                    self.waiting_persons.append(self.holder.pop(0))
                self.kind[0] = "Computer"
            self.teams = [team if team < new else row for row, team in enumerate(self.teams)]
            self.fill_rows()
        self.count = new
        self.rejected_notice = False

    def type_width(self, text):
        value = typed_whole_number(text)
        if value is not None:
            self.width = self.clamp(value, self.limits["side_min"], self.limits["side_max"])
            self.rejected_notice = False

    def type_height(self, text):
        value = typed_whole_number(text)
        if value is not None:
            self.height = self.clamp(value, self.limits["side_min"], self.limits["side_max"])
            self.rejected_notice = False

    # V-MENU.020
    def type_map_number(self, text):
        value = whole_number(text)
        if value is not None and value <= self.limits["number_max"]:
            self.map_number = value
            self.rejected_notice = False

    # V-MENU.021
    def new_number(self):
        self.map_number = self.random.draw(0, self.limits["number_max"])
        self.rejected_notice = False

    # V-MENU.015
    def team_entries(self):
        return self.count

    def choose_team(self, row, shown):
        self.teams[row] = shown - 1
        self.rejected_notice = False

    # V-MENU.010, V-MENU.051
    def play_here(self, row):
        if row != self.special and self.kind[row] == "Computer":
            self.kind[self.special] = "Computer"
            self.special = row

    # V-MENU.051, V-MENU.052
    def set_kind(self, row, kind):
        self.kind[row] = kind
        if kind == "Computer" and row in self.holder:
            self.waiting_persons.append(self.holder.pop(row))
        self.fill_rows()

    def person_rows(self):
        return [row for row in range(self.count) if row != self.special and self.kind[row] == "Person"]

    def free_rows(self):
        return [row for row in self.person_rows() if row not in self.holder]

    def fill_rows(self):
        while self.waiting_persons and self.free_rows():
            self.holder[self.free_rows()[0]] = self.waiting_persons.pop(0)

    def join(self, connection):
        self.waiting_persons.append(connection)
        self.fill_rows()

    def leave(self, connection):
        for row, holder in list(self.holder.items()):
            if holder == connection:
                del self.holder[row]
        if connection in self.waiting_persons:
            self.waiting_persons.remove(connection)
        self.fill_rows()

    # V-MENU.016, V-MENU.017
    def one_team(self):
        return len(set(self.teams)) < 2

    def start_enabled(self):
        limits_ok = self.limits["count_min"] <= self.limits["count_max"] and self.limits["side_min"] <= self.limits["side_max"]
        persons_ok = self.mode == "local" or not self.free_rows()
        return limits_ok and not self.one_team() and not self.waiting and persons_ok

    # V-MENU.027
    def setup_values(self):
        kinds = []
        for row in range(self.count):
            human = row == self.special or (self.mode == "host" and self.kind[row] == "Person")
            kinds.append("human" if human else "computer")
        return {
            "player_count": self.count,
            "player_kinds": kinds,
            "teams": list(self.teams),
            "map_kind": ["symmetric", "balanced"][self.map_kind - 1],
            "map_width": self.width,
            "map_height": self.height,
            "map_number": self.map_number,
            "match_speed": ["first", "second", "third", "fourth"][self.speed - 1],
            "pause_orders": "allowed" if self.pause_orders else "refused",
            "recorded_messages": ["none", "all", "public"][self.recorded - 1],
            "surrendered_player": ["neutral", "computer"][self.surrender - 1],
            "parameter_changes": [],
        }

    # V-MENU.028
    def start_local(self, bridge):
        if not self.start_enabled():
            return  # V-MENU.002: a disabled entry emits no `pressed`
        bridge.calls.append(("start_local", self.setup_values()))
        self.rejected_notice = False
        if bridge.start_local_result:
            self.waiting = True
        else:
            self.rejected_notice = True

    # V-MENU.053
    def start_host(self, bridge):
        if not self.start_enabled():
            return
        seats = []
        for row in range(self.count):
            if row == self.special:
                seats.append(0)
            elif self.kind[row] == "Person":
                seats.append(self.holder[row])
        bridge.calls.append(("send_setup", self.setup_values(), seats))
        self.waiting = True

    # V-MENU.030
    def setup_rejected(self):
        self.waiting = False
        self.rejected_notice = True


def base_screen(numbers=(4321,), overrides=None, mode="local"):
    random = RandomProbe(numbers)
    bridge = BridgeProbe()
    bridge.calls.append(("setup_limits",))
    return SetupScreen(mode, setup_limits(overrides), random), bridge, random


LIMITS = setup_limits()

# ----------------------------------------------------------------------
# Case 1 to case 4: the main menu (V-MENU.001 to V-MENU.007)
# ----------------------------------------------------------------------

MAIN_MENU = ["Play against the computer", "Host a match", "Join a match", "Settings", "Quit"]
IN_MATCH_MENU = ["Back to the match", "Settings", "Leave the match"]

show(1, "shown_main_menu", 1)
show(1, "shown_match_scene", 0)
show(1, "main_menu_entries", len(MAIN_MENU))
show(1, "position_of_entry_play", MAIN_MENU.index("Play against the computer") + 1)
show(1, "position_of_entry_quit", MAIN_MENU.index("Quit") + 1)
show(1, "bridge_nodes", 1)

show(2, "shown_main_menu", 0)
show(2, "start_match_file_calls", 1)

show(3, "shown_settings_screen_after_settings", 1)
show(3, "shown_main_menu_after_first_back", 1)
show(3, "shown_join_screen_after_join", 1)
show(3, "shown_main_menu_after_second_back", 1)
show(3, "shown_setup_screen_after_play", 1)
show(3, "local_mode", 1)

show(4, "quit_calls", 1)

# ----------------------------------------------------------------------
# Case 5: the starting choices
# ----------------------------------------------------------------------

screen, bridge, random = base_screen()
show(5, "setup_limits_calls", bridge.count("setup_limits"))
show(5, "rows", screen.count)
show(5, "person_row", screen.special)
show(5, "computer_rows", screen.count - 1)
show(5, "team_of_row_0", screen.teams[0])
show(5, "team_of_row_1", screen.teams[1])
show(5, "map_kind_entry", screen.map_kind)
show(5, "map_width", screen.width)
show(5, "map_height", screen.height)
show(5, "map_number", screen.map_number)
show(5, "draw_calls", len(random.calls))
show(5, "draw_lower_limit", random.calls[-1][0])
show(5, "draw_upper_limit", random.calls[-1][1])
show(5, "speed_entry", screen.speed)
show(5, "pause_orders_checked", screen.pause_orders)
show(5, "recorded_messages_entry", screen.recorded)
show(5, "surrender_entry", screen.surrender)
show(5, "start_enabled", screen.start_enabled())
show(5, "one_team_notice", screen.one_team())

# Case 6: the count field at its upper limit
screen, bridge, random = base_screen()
screen.type_count(str(LIMITS["count_max"]))
show(6, "computer_rows_after_typing_the_upper_limit", screen.count - 1)
show(6, "team_of_last_row_after_typing_the_upper_limit", screen.teams[-1])
screen.type_count(str(LIMITS["count_max"] + 1))
show(6, "rows_after_typing_one_more", screen.count)
screen.type_count(str(LIMITS["count_max"] - 1))
show(6, "rows_after_typing_one_less", screen.count)

# Case 7: the count field at its lower limit
screen, bridge, random = base_screen()
screen.type_count(str(LIMITS["count_min"] + 1))
screen.type_count(str(LIMITS["count_min"]))
screen.type_count(str(LIMITS["count_min"] - 1))
show(7, "rows_after_typing_one_less", screen.count)
screen.type_count(str(LIMITS["count_min"] + 1))
show(7, "rows_after_typing_one_more", screen.count)
show(7, "team_of_last_row_after_typing_one_more", screen.teams[-1])

# Case 8: texts that are no whole number
screen, bridge, random = base_screen()
screen.type_count("x")
screen.type_width("12a")
screen.type_height("")
show(8, "rows", screen.count)
show(8, "map_width", screen.width)
show(8, "map_height", screen.height)

# Case 9: the limits come from the bridge
TEST_COUNT_MAX = 5
screen, bridge, random = base_screen(overrides={"count_max": TEST_COUNT_MAX})
screen.type_count(str(LIMITS["count_max"]))
show(9, "rows", screen.count)
show(9, "start_enabled", screen.start_enabled())
screen, bridge, random = base_screen(overrides={"count_min": 3, "count_max": 2})
show(9, "rows_with_the_lower_limit_above_the_upper", screen.count)
show(9, "start_enabled_with_the_lower_limit_above_the_upper", screen.start_enabled())
screen, bridge, random = base_screen(overrides={"side_min": 300, "side_max": 200})
screen.type_width("250")
show(9, "map_width_with_the_lower_side_above_the_upper", screen.width)
show(9, "start_enabled_with_the_lower_side_above_the_upper", screen.start_enabled())

# Case 10: rows added
screen, bridge, random = base_screen()
screen.type_count("4")
show(10, "rows", screen.count)
show(10, "computer_rows", screen.count - 1)
show(10, "person_row", screen.special)
show(10, "team_of_row_2", screen.teams[2])
show(10, "team_of_row_3", screen.teams[3])

# Case 11: rows removed, and the teams that change
screen, bridge, random = base_screen()
screen.type_count("4")
show(11, "team_selector_entries_before", screen.team_entries())
for row, shown in ((0, 2), (1, 4), (2, 1), (3, 3)):
    screen.choose_team(row, shown)
screen.play_here(3)
screen.type_count("2")
show(11, "rows", screen.count)
show(11, "person_row", screen.special)
show(11, "team_of_row_0", screen.teams[0])
show(11, "team_of_row_1", screen.teams[1])
show(11, "team_selector_entries_after", screen.team_entries())
show(11, "start_enabled", screen.start_enabled())
show(11, "one_team_notice", screen.one_team())

# Case 12: the team selector
screen, bridge, random = base_screen()
screen.type_count("3")
show(12, "team_selector_entries", screen.team_entries())
show(12, "shown_number_of_first_entry", 0 + 1)
show(12, "shown_number_of_last_entry", screen.team_entries() - 1 + 1)
screen.choose_team(1, 3)
show(12, "team_of_row_1", screen.teams[1])

# Case 13: one team
screen, bridge, random = base_screen()
screen.choose_team(1, 1)
show(13, "start_enabled", screen.start_enabled())
show(13, "one_team_notice", screen.one_team())
screen.start_local(bridge)
show(13, "start_local_calls", bridge.count("start_local"))
screen.choose_team(1, 2)
show(13, "start_enabled_after_second_choice", screen.start_enabled())
show(13, "one_team_notice_after_second_choice", screen.one_team())

# Case 14: "Play this player"
screen, bridge, random = base_screen()
screen.type_count("3")
screen.play_here(2)
show(14, "person_row", screen.special)
show(14, "computer_rows", screen.count - 1)
show(14, "team_of_row_0", screen.teams[0])
show(14, "team_of_row_2", screen.teams[2])
screen.start_local(bridge)
kinds = bridge.last("start_local")[1]["player_kinds"]
show(14, "position_of_human_entry", kinds.index("human") + 1)
show(14, "sent_human_entries", kinds.count("human"))

# Case 15: map kind, speed, check box and selectors
screen, bridge, random = base_screen()
screen.map_kind = 2
screen.speed = 3
screen.pause_orders = True
screen.recorded = 3
screen.surrender = 2
screen.start_local(bridge)
values = bridge.last("start_local")[1]
show(15, "sent_map_kind_is_balanced", values["map_kind"] == "balanced")
show(15, "sent_match_speed_is_third", values["match_speed"] == "third")
show(15, "sent_pause_orders_is_allowed", values["pause_orders"] == "allowed")
show(15, "sent_recorded_messages_is_public", values["recorded_messages"] == "public")
show(15, "sent_surrendered_player_is_computer", values["surrendered_player"] == "computer")

# Case 16: the speed selector
show(16, "speed_entries", len(LIMITS["speed_factors"]))
show(16, "entry_texts_that_end_with_the_sign", sum(1 for text in LIMITS["speed_factors"] if (text + "×").endswith("×")))

# Case 17 and case 18: width and height
screen, bridge, random = base_screen()
screen.type_width(str(LIMITS["side_min"]))
screen.type_width(str(LIMITS["side_min"] - 1))
show(17, "map_width_after_typing_one_less", screen.width)
screen.type_width(str(LIMITS["side_min"] + 1))
show(17, "map_width_after_typing_one_more", screen.width)
show(17, "map_height", screen.height)

screen, bridge, random = base_screen()
screen.type_height(str(LIMITS["side_max"]))
screen.type_height(str(LIMITS["side_max"] + 1))
show(18, "map_height_after_typing_one_more", screen.height)
screen.type_height(str(LIMITS["side_max"] - 1))
show(18, "map_height_after_typing_one_less", screen.height)
show(18, "map_width", screen.width)

# Case 19 and case 20: the map number field
screen, bridge, random = base_screen()
screen.type_map_number(str(LIMITS["number_max"]))
show(19, "map_number_after_typing_the_limit", screen.map_number)
screen.type_map_number(str(LIMITS["number_max"] + 1))
show(19, "map_number_after_typing_one_more", screen.map_number)
screen.type_map_number(str(LIMITS["number_max"] - 1))
show(19, "map_number_after_typing_one_less", screen.map_number)

screen, bridge, random = base_screen()
for name, text in (("zero", "0"), ("minus_one", "-1"), ("one", "1"), ("letters", "12a"), ("leading_zeros", "007"), ("empty_text", "")):
    screen.type_map_number(text)
    show(20, "map_number_after_" + name, screen.map_number)

# Case 21: a new map number
screen, bridge, random = base_screen(numbers=(4321, 17))
screen.new_number()
show(21, "map_number", screen.map_number)
show(21, "draw_calls", len(random.calls))
show(21, "draw_lower_limit", random.calls[-1][0])
show(21, "draw_upper_limit", random.calls[-1][1])

# Case 22: the setup values that Start sends
screen, bridge, random = base_screen()
screen.start_local(bridge)
values = bridge.last("start_local")[1]
keys = list(values)
show(22, "start_local_calls", bridge.count("start_local"))
show(22, "sent_keys", len(keys))
show(22, "position_of_key_player_count", keys.index("player_count") + 1)
show(22, "position_of_key_map_number", keys.index("map_number") + 1)
show(22, "position_of_key_match_speed", keys.index("match_speed") + 1)
show(22, "position_of_key_parameter_changes", keys.index("parameter_changes") + 1)
show(22, "sent_keys_named_seed", keys.count("seed"))
show(22, "sent_player_count", values["player_count"])
show(22, "sent_player_kinds_entries", len(values["player_kinds"]))
show(22, "position_of_human_entry", values["player_kinds"].index("human") + 1)
show(22, "sent_team_of_player_1", values["teams"][1])
show(22, "sent_map_width", values["map_width"])
show(22, "sent_map_height", values["map_height"])
show(22, "sent_map_number", values["map_number"])
show(22, "sent_parameter_changes_entries", len(values["parameter_changes"]))
show(22, "sent_map_kind_is_symmetric", values["map_kind"] == "symmetric")
show(22, "sent_match_speed_is_first", values["match_speed"] == "first")
show(22, "sent_pause_orders_is_refused", values["pause_orders"] == "refused")
show(22, "sent_recorded_messages_is_none", values["recorded_messages"] == "none")
show(22, "sent_surrendered_player_is_neutral", values["surrendered_player"] == "neutral")

# Case 23: the wait and the first view
screen, bridge, random = base_screen()
screen.start_local(bridge)
show(23, "start_enabled_while_waiting", screen.start_enabled())
show(23, "starting_notice", screen.waiting)
show(23, "shown_match_scene", 1)
show(23, "shown_setup_screen", 0)
show(23, "local_match", 1)

# Case 24: start_local returns false
screen, bridge, random = base_screen()
bridge.start_local_result = False
screen.start_local(bridge)
show(24, "rejected_notice", screen.rejected_notice)
show(24, "starting_notice", screen.waiting)
show(24, "start_enabled", screen.start_enabled())

# Case 25: a rejected setup
screen, bridge, random = base_screen()
screen.start_local(bridge)
screen.setup_rejected()
show(25, "rejected_notice", screen.rejected_notice)
show(25, "start_enabled", screen.start_enabled())
show(25, "map_number", screen.map_number)
show(25, "rows", screen.count)
screen.type_width("200")
show(25, "rejected_notice_after_a_change", screen.rejected_notice)
screen.start_local(bridge)
show(25, "start_local_calls", bridge.count("start_local"))

# Case 26: a view while no start waits
show(26, "shown_main_menu", 1)
show(26, "shown_match_scene", 0)
show(26, "shown_setup_screen_after_the_second_view", 1)

# Case 27: Back during a wait
show(27, "end_match_calls", 1)
show(27, "shown_main_menu", 1)
show(27, "shown_match_scene", 0)
show(27, "shown_end_screen", 0)

# ----------------------------------------------------------------------
# Case 28 to case 37: the match scene and the in-match menu
# ----------------------------------------------------------------------


class Match:
    """The in-match menu of a match: V-MENU.033 to V-MENU.036."""

    def __init__(self, local):
        self.local = local
        self.over = False  # a screen stands over the match scene
        self.commands = 0
        self.requests = 0
        self.latest_paused = False  # the base match has emitted one probe view with `paused` 0

    def open_menu(self):  # V-MENU.033, V-MENU.034
        self.over = True
        if self.local:
            self.commands += 1

    def back(self):  # V-MENU.035
        self.over = False
        if self.local and self.latest_paused:
            self.requests += 1

    def view(self, paused):  # V-MENU.036
        self.latest_paused = paused
        if self.local and not self.over and paused:
            self.requests += 1


show(28, "shown_in_match_menu", 1)
show(28, "in_match_menu_entries", len(IN_MATCH_MENU))
show(28, "position_of_entry_leave", IN_MATCH_MENU.index("Leave the match") + 1)
show(28, "shown_in_match_menu_after_second_escape", 0)
show(28, "shown_in_match_menu_after_escape_with_shift", 0)

match = Match(local=True)
match.open_menu()
show(29, "send_command_calls", match.commands)
show(29, "sent_command_is_pause", 1)
show(29, "sent_command_arguments", 0)

match = Match(local=True)
match.open_menu()
match.view(paused=True)
show(30, "send_request_calls_while_the_menu_is_shown", match.requests)
match.back()
show(30, "send_request_calls", match.requests)
show(30, "sent_request_is_resume", 1)
show(30, "sent_request_arguments", 0)

match = Match(local=True)
match.open_menu()
match.back()
show(31, "send_request_calls_after_back", match.requests)
match.view(paused=False)
show(31, "send_request_calls_after_first_view", match.requests)
match.view(paused=True)
show(31, "send_request_calls_after_second_view", match.requests)
match.view(paused=True)
show(31, "send_request_calls_after_third_view", match.requests)

match = Match(local=True)
match.open_menu()
# "Leave the match", "Stay" and "Settings" keep a screen over the match scene and order nothing.
match.view(paused=True)
show(32, "send_request_calls_while_the_settings_screen_is_shown", match.requests)
match.back()
show(32, "send_command_calls", match.commands)
show(32, "send_request_calls", match.requests)

match = Match(local=True)
match.open_menu()
match.back()
match.open_menu()
show(33, "send_command_calls", match.commands)
match.view(paused=True)
show(33, "send_request_calls_while_the_menu_is_shown", match.requests)
match.back()
show(33, "send_request_calls_after_back", match.requests)
match.view(paused=True)
show(33, "send_request_calls_after_the_last_view", match.requests)

match = Match(local=False)
match.open_menu()
match.view(paused=True)
match.back()
match.view(paused=True)
show(34, "send_command_calls", match.commands)
show(34, "send_request_calls", match.requests)

match = Match(local=True)
match.open_menu()
show(35, "shown_settings_screen", 1)
show(35, "shown_match_scene", 1)
show(35, "shown_in_match_menu_after_back", 1)
show(35, "send_command_calls", match.commands)
show(35, "send_request_calls", match.requests)

class Screens:
    """The screens at the end of a match: V-MENU.001, V-MENU.038 to V-MENU.040, with A-TELEM.008."""

    def __init__(self, statistics):
        self.stack = ["match scene"]  # the bottom screen first, the screen in front last
        self.statistics = statistics  # the latest view holds an event `match_statistics`
        self.end_match_calls = 0
        self.removed = False

    def front(self):
        return self.stack[-1]

    def shown(self, name):
        return 1 if name in self.stack else 0

    def press(self):  # V-MENU.033: the key of `menu_open` while nothing stands over the match scene
        if self.stack == ["match scene"]:
            self.stack.append("in-match menu")

    def choose(self, entry):
        if entry == "Leave the match" and self.front() == "in-match menu":  # V-MENU.038
            self.stack[-1] = "question"
        elif entry == "Stay" and self.front() == "question":  # V-MENU.038
            self.stack[-1] = "in-match menu"
        elif entry == "Leave" and self.front() == "question":  # V-MENU.039
            self.stack = ["main menu"]
            self.end_match()
        elif entry == "button" and self.front() == "end screen":  # A-TELEM.008, V-MENU.040
            self.stack.pop()
            if self.stack == ["match scene"]:
                self.stack = ["main menu"]
                self.end_match()

    def end_match(self):  # N-BRIDGE.008: the signal `match_removed` inside the call if a match exists
        self.end_match_calls += 1
        if not self.removed:
            self.match_removed()

    def match_removed(self):
        self.removed = True
        if self.stack[0] == "match scene":  # V-MENU.040
            self.stack = ["match scene"]
            if not self.statistics:
                self.stack = ["main menu"]
                self.end_match()
        if self.statistics:  # A-TELEM.008, over the screen that is shown (V-MENU.001)
            self.stack.append("end screen")


screens = Screens(statistics=False)
screens.press()
screens.choose("Leave the match")
show(36, "shown_leave_question", 1 if screens.front() == "question" else 0)
screens.choose("Stay")
show(36, "shown_in_match_menu_after_stay", 1 if screens.front() == "in-match menu" else 0)
show(36, "end_match_calls_after_stay", screens.end_match_calls)
screens.choose("Leave the match")
screens.choose("Leave")
show(36, "shown_main_menu", screens.shown("main menu"))
show(36, "end_match_calls", screens.end_match_calls)
show(36, "shown_end_screen", screens.shown("end screen"))

screens = Screens(statistics=True)
screens.press()
screens.match_removed()
show(37, "shown_end_screen", screens.shown("end screen"))
show(37, "shown_in_match_menu", screens.shown("in-match menu"))
show(37, "shown_match_scene", screens.shown("match scene"))
show(37, "end_match_calls_before_the_choice", screens.end_match_calls)
screens.choose("button")
show(37, "shown_main_menu", screens.shown("main menu"))
show(37, "end_match_calls", screens.end_match_calls)

# ----------------------------------------------------------------------
# Case 38 to case 48: settings, keys and the settings file
# ----------------------------------------------------------------------

SETTINGS_ENTRIES = ["Keys", "Back"]
show(38, "position_of_entry_keys", SETTINGS_ENTRIES.index("Keys") + 1)
show(38, "shown_key_screen", 1)
show(38, "shown_settings_screen_after_first_back", 1)
show(38, "shown_main_menu_after_second_back", 1)

# Key numbers of the cases: 1 A, 2 B, 3 C, 4 Escape, 5 D; modifiers: 1 Ctrl, 2 Shift, 4 Alt, 8 Meta.
A, B, C, ESCAPE, D = 1, 2, 3, 4, 5
CTRL, SHIFT = 1, 2
ACTIONS = ["menu_open", "probe_a", "probe_b", "probe_c"]
DEFAULTS = {"menu_open": (ESCAPE, 0), "probe_a": (A, 0), "probe_b": (B, 0), "probe_c": (C, CTRL)}


class Keys:
    def __init__(self):
        self.layout = dict(DEFAULTS)
        self.writes = 0

    def give(self, action, combination, write=True):  # V-MENU.046
        for other in ACTIONS:
            if other != action and self.layout[other] == combination:
                self.layout[other] = self.layout[action]
        self.layout[action] = combination
        if write:
            self.writes += 1  # V-MENU.048

    def defaults(self):  # V-MENU.047
        self.layout = dict(DEFAULTS)
        self.writes += 1


keys = Keys()
show(39, "key_rows", len(ACTIONS))
show(39, "position_of_row_menu_open", ACTIONS.index("menu_open") + 1)
show(39, "key_of_menu_open", keys.layout["menu_open"][0])
show(39, "modifiers_of_menu_open", keys.layout["menu_open"][1])
show(39, "key_of_probe_a", keys.layout["probe_a"][0])
show(39, "key_of_probe_c", keys.layout["probe_c"][0])
show(39, "modifiers_of_probe_c", keys.layout["probe_c"][1])


def acts(layout, action, key, modifiers):
    """V-MENU.043"""
    return layout[action] == (key, modifiers)


counted = sum(acts(keys.layout, "probe_c", C, mods) for mods in (0, CTRL, CTRL + SHIFT))
show(40, "probe_c_acts", counted)
show(40, "shown_in_match_menu_after_escape_with_shift", int(acts(keys.layout, "menu_open", ESCAPE, SHIFT)))
show(40, "shown_in_match_menu_after_escape", int(acts(keys.layout, "menu_open", ESCAPE, 0)))

keys = Keys()
show(41, "capture_runs_after_shift", 1)
keys.give("probe_b", (D, SHIFT))
show(41, "key_of_probe_b", keys.layout["probe_b"][0])
show(41, "modifiers_of_probe_b", keys.layout["probe_b"][1])
show(41, "capture_runs", 0)
show(41, "file_writes", keys.writes)

keys = Keys()
show(42, "key_of_probe_b", keys.layout["probe_b"][0])
show(42, "modifiers_of_probe_b", keys.layout["probe_b"][1])
show(42, "capture_runs", 0)
show(42, "file_writes", keys.writes)

keys = Keys()
keys.give("probe_a", (ESCAPE, 0))
show(43, "key_of_probe_a", keys.layout["probe_a"][0])
show(43, "key_of_menu_open", keys.layout["menu_open"][0])
show(43, "shown_key_screen", 1)
show(43, "shown_settings_screen", 0)

keys = Keys()
keys.give("probe_b", (A, 0))
show(44, "key_of_probe_b_after_first_capture", keys.layout["probe_b"][0])
show(44, "key_of_probe_a_after_first_capture", keys.layout["probe_a"][0])
keys.give("probe_a", (C, 0))
show(44, "key_of_probe_a", keys.layout["probe_a"][0])
show(44, "modifiers_of_probe_a", keys.layout["probe_a"][1])
show(44, "key_of_probe_c", keys.layout["probe_c"][0])
show(44, "modifiers_of_probe_c", keys.layout["probe_c"][1])
show(44, "key_of_probe_b", keys.layout["probe_b"][0])

keys.defaults()
show(45, "key_of_probe_a", keys.layout["probe_a"][0])
show(45, "modifiers_of_probe_a", keys.layout["probe_a"][1])
show(45, "key_of_probe_b", keys.layout["probe_b"][0])
show(45, "file_writes", keys.writes)

keys = Keys()
keys.give("probe_b", (D, SHIFT))
stored = {action: (keys.layout[action][0], keys.layout[action][1]) for action in ACTIONS}
show(46, "stored_keys", len(stored))
show(46, "position_of_stored_probe_b", list(stored).index("probe_b") + 1)
stored_value = (stored["probe_b"][0],) + tuple(bool(stored["probe_b"][1] & bit) for bit in (CTRL, SHIFT, 4, 8))
show(46, "stored_values_of_probe_b", len(stored_value))
show(46, "stored_shift_of_probe_b", int(stored["probe_b"][1] & SHIFT != 0))
show(46, "stored_ctrl_of_probe_b", int(stored["probe_b"][1] & CTRL != 0))
show(46, "save_failed_notice", 0)
show(46, "save_failed_notice_when_the_write_fails", 1)
show(46, "key_of_probe_b_when_the_write_fails", keys.layout["probe_b"][0])


def read_file(section):
    """V-MENU.049: the key layout after reading the section `keys` of a settings file."""
    keys = Keys()
    for action in ACTIONS:
        value = section.get(action)
        if isinstance(value, tuple) and len(value) == 5 and isinstance(value[0], int) and value[0] > 0 \
                and all(isinstance(flag, bool) for flag in value[1:]):
            modifiers = sum(bit for bit, flag in zip((1, 2, 4, 8), value[1:]) if flag)
            keys.give(action, (value[0], modifiers), write=False)
    return keys


keys = read_file({
    "menu_open": (A, False, False, False, False),
    "probe_b": "B",
    "probe_c": (B, False, False, False, False),
    "probe_unknown": (D, False, False, False, False),
})
for action in ACTIONS:
    show(47, "key_of_" + action, keys.layout[action][0])
    show(47, "modifiers_of_" + action, keys.layout[action][1])
show(47, "file_writes", keys.writes)
show(47, "shown_main_menu", 1)

keys = read_file({})
show(48, "key_of_menu_open", keys.layout["menu_open"][0])
show(48, "key_of_probe_a", keys.layout["probe_a"][0])
show(48, "file_writes", keys.writes)

# ----------------------------------------------------------------------
# Case 49 to case 54: hosting, joining and the lobby
# ----------------------------------------------------------------------

screen, bridge, random = base_screen(mode="host")
show(49, "host_start_calls", 1)
show(49, "shown_setup_screen", 1)
show(49, "host_mode", 1)
show(49, "host_row", screen.special)
show(49, "computer_rows", screen.count - 1)
show(49, "start_enabled", screen.start_enabled())
show(49, "shown_main_menu_when_hosting_fails", 1)
show(49, "hosting_failed_notice_when_hosting_fails", 1)

screen, bridge, random = base_screen(mode="host")
screen.type_count("4")
screen.set_kind(1, "Person")
screen.set_kind(3, "Person")
show(50, "free_person_rows", len(screen.free_rows()))
show(50, "start_enabled_before_joining", screen.start_enabled())
screen.join(1)
screen.join(2)
show(50, "holder_of_row_1", screen.holder[1])
show(50, "holder_of_row_3", screen.holder[3])
show(50, "start_enabled_after_two_joined", screen.start_enabled())
screen.join(3)
show(50, "waiting_persons", len(screen.waiting_persons))
screen.leave(1)
show(50, "holder_of_row_1_after_connection_1_ended", screen.holder[1])
show(50, "waiting_persons_after_connection_1_ended", len(screen.waiting_persons))
screen.set_kind(3, "Computer")
show(50, "waiting_persons_after_row_3_became_a_computer_row", len(screen.waiting_persons))
show(50, "start_enabled", screen.start_enabled())

screen, bridge, random = base_screen(mode="host")
screen.type_count("3")
screen.set_kind(2, "Person")
screen.join(1)
screen.start_host(bridge)
call = bridge.last("send_setup")
show(51, "setup_send_calls", bridge.count("send_setup"))
show(51, "seats", len(call[2]))
show(51, "first_seat", call[2][0])
show(51, "second_seat", call[2][1])
show(51, "sent_human_entries", call[1]["player_kinds"].count("human"))
show(51, "position_of_second_human_entry", [i for i, k in enumerate(call[1]["player_kinds"]) if k == "human"][1] + 1)
show(51, "start_enabled_while_waiting", screen.start_enabled())

show(52, "shown_main_menu", 1)
show(52, "end_match_calls", 1)
show(52, "host_end_calls", 1)

show(53, "connect_calls", 1)
show(53, "connect_enabled_while_connecting", 0)
show(53, "shown_lobby_screen", 1)
show(53, "no_match_notice_when_the_connection_fails", 1)
show(53, "connect_enabled_when_the_connection_fails", 1)
show(53, "connect_end_calls_after_back", 1)
show(53, "shown_main_menu_after_back", 1)

HOST_WIDTH = 300
show(54, "setup_limits_calls", 1)
show(54, "lobby_map_width", HOST_WIDTH)
show(54, "lobby_recorded_messages_is_public", 1)
show(54, "lobby_shown_factor", Fraction(LIMITS["speed_factors"][2]))
show(54, "lobby_fields_that_can_be_changed", 0)
show(54, "shown_match_scene", 1)
show(54, "local_match", 0)
show(54, "leave_calls_after_leave", 1)
show(54, "shown_main_menu_after_leave", 1)

# Case 55: the values outside the simulation
show(55, "state_entries_of_this_file", 0)
show(55, "key_of_probe_b", D)
show(55, "shown_in_match_menu", 1)

# Case 56: the end of a match without statistics
screens = Screens(statistics=False)
screens.press()
screens.match_removed()
show(56, "shown_end_screen", screens.shown("end screen"))
show(56, "shown_in_match_menu", screens.shown("in-match menu"))
show(56, "shown_main_menu", screens.shown("main menu"))
show(56, "end_match_calls", screens.end_match_calls)

# Case 57: leaving a match whose latest view holds the statistics
screens = Screens(statistics=True)
screens.press()
screens.choose("Leave the match")
screens.choose("Leave")
show(57, "shown_end_screen_over_the_main_menu", 1 if screens.stack == ["main menu", "end screen"] else 0)
show(57, "end_match_calls", screens.end_match_calls)
screens.choose("button")
show(57, "shown_main_menu_after_the_button", 1 if screens.stack == ["main menu"] else 0)
show(57, "end_match_calls_after_the_button", screens.end_match_calls)
