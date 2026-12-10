"""Expected numbers of the tests of N1-protocol-server-bridge.md."""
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


BITS_OF_A_BYTE = 8  # the count of bits of one byte; no number of the game
BIT_COUNT = whole_param("sim.number.bit_count")
FRACTION_BITS = whole_param("sim.fixed.fraction_bit_count")
WHOLE_BYTES = BIT_COUNT // BITS_OF_A_BYTE
LARGEST = 2 ** (BIT_COUNT - 1) - 1
SMALLEST = -LARGEST
VERSION = whole_param("protocol.version.number")
CLIENT_BYTES_MAX = whole_param("protocol.message.client_byte_count_max")
TEXT_CHARACTERS_MAX = whole_param("message.text.character_count_max")
TICK_RATE = whole_param("sim.tick.rate")
NANOSECONDS_OF_A_SECOND = 10 ** 9  # one thousand million; no number of the game

KINDS = ["hello", "setup", "command", "request", "welcome", "refused", "view", "event", "match_removed"]
CLIENT_KINDS = KINDS[:4]
TYPES = ["whole", "fixed", "truth", "text", "list"]


class Fixed:
    """A fixed-point number with its raw value (F-FIX.002)."""

    def __init__(self, value):
        raw = Fraction(value) * 2 ** FRACTION_BITS
        if raw.denominator != 1:
            raise ValueError("the starting value of a case is no fixed-point number")
        self.raw = raw.numerator


def encode_whole(value):
    """N-PROTO.003, part (a)"""
    if not SMALLEST <= value <= LARGEST:
        raise ValueError("no whole number")
    return (value % 2 ** BIT_COUNT).to_bytes(WHOLE_BYTES, "little")


def encode_text(value):
    """N-PROTO.003, part (d)"""
    data = value.encode("utf-8")
    return encode_whole(len(data)) + data


def encode_tagged(value):
    """N-PROTO.003, part (f)"""
    if isinstance(value, bool):
        return bytes([TYPES.index("truth")]) + bytes([1 if value else 0])
    if isinstance(value, int):
        return bytes([TYPES.index("whole")]) + encode_whole(value)
    if isinstance(value, Fixed):
        return bytes([TYPES.index("fixed")]) + encode_whole(value.raw)
    if isinstance(value, str):
        return bytes([TYPES.index("text")]) + encode_text(value)
    if isinstance(value, list):
        return bytes([TYPES.index("list")]) + encode_list(value)
    raise ValueError("no value type")


def encode_list(values):
    """N-PROTO.003, part (e)"""
    data = encode_whole(len(values))
    for value in values:
        data += encode_tagged(value)
    return data


def encode_named(pairs):
    """N-PROTO.003, part (g)"""
    data = encode_whole(len(pairs))
    for name, value in pairs:
        data += encode_text(name) + encode_tagged(value)
    return data


def kind_byte(kind):
    """N-PROTO.002"""
    return bytes([KINDS.index(kind)])


def message_hello(version):
    """N-PROTO.004"""
    return kind_byte("hello") + encode_whole(version)


def message_setup(pairs, seats):
    """N-PROTO.004"""
    data = kind_byte("setup") + encode_named(pairs) + encode_whole(len(seats))
    for seat in seats:
        data += encode_whole(seat)
    return data


def message_command(rewind_count, name, pairs):
    """N-PROTO.004"""
    return kind_byte("command") + encode_whole(rewind_count) + encode_text(name) + encode_named(pairs)


def message_request(name, pairs):
    """N-PROTO.004"""
    return kind_byte("request") + encode_text(name) + encode_named(pairs)


def message_welcome(connection):
    """N-PROTO.008"""
    return kind_byte("welcome") + encode_whole(connection)


def message_refused(reason):
    """N-PROTO.008"""
    return kind_byte("refused") + encode_text(reason)


def encode_event(name, pairs):
    """N-PROTO.008"""
    return encode_text(name) + encode_named(pairs)


def view_fields(tick, rewind_count, player, events):
    """N-PROTO.008: the fields of a view, with no view entry."""
    data = encode_whole(tick) + encode_whole(rewind_count) + encode_whole(player)
    data += encode_whole(len(events))
    for name, pairs in events:
        data += encode_event(name, pairs)
    return data + encode_whole(0)


def message_view(tick, rewind_count, player, events):
    """N-PROTO.008"""
    return kind_byte("view") + view_fields(tick, rewind_count, player, events)


def message_event(name, pairs):
    """N-PROTO.008"""
    return kind_byte("event") + encode_event(name, pairs)


def message_match_removed():
    """N-PROTO.008"""
    return kind_byte("match_removed")


class Failure(Exception):
    pass


class Reader:
    """N-PROTO.005: reads a byte sequence and fails where the rule states."""

    def __init__(self, data):
        self.data = data
        self.position = 0

    def take(self, count):
        if count < 0 or self.position + count > len(self.data):
            raise Failure()
        part = self.data[self.position:self.position + count]
        self.position += count
        return part

    def whole(self):
        number = int.from_bytes(self.take(WHOLE_BYTES), "little")
        if number >= 2 ** (BIT_COUNT - 1):
            number -= 2 ** BIT_COUNT
        if number < SMALLEST:
            raise Failure()
        return number

    def count(self):
        number = self.whole()
        if number < 0 or number > len(self.data) - self.position:
            raise Failure()
        return number

    def text(self):
        try:
            return self.take(self.count()).decode("utf-8")
        except UnicodeDecodeError:
            raise Failure()

    def tagged(self):
        number = self.take(1)[0]
        if number >= len(TYPES):
            raise Failure()
        kind = TYPES[number]
        if kind in ("whole", "fixed"):
            return self.whole()
        if kind == "truth":
            byte = self.take(1)[0]
            if byte > 1:
                raise Failure()
            return byte == 1
        if kind == "text":
            return self.text()
        return [self.tagged() for _ in range(self.count())]

    def named(self):
        return [(self.text(), self.tagged()) for _ in range(self.count())]


def decodes(data, from_client):
    """N-PROTO.005: 1 if the byte sequence is a protocol message, 0 if decoding fails."""
    if from_client and len(data) > CLIENT_BYTES_MAX:
        return 0
    reader = Reader(data)
    try:
        number = reader.take(1)[0]
        if number >= len(KINDS):
            raise Failure()
        kind = KINDS[number]
        if kind in ("hello", "welcome"):
            reader.whole()
        elif kind == "setup":
            reader.named()
            for _ in range(reader.count()):
                reader.whole()
        elif kind == "command":
            reader.whole()
            reader.text()
            reader.named()
        elif kind in ("request", "event"):
            reader.text()
            reader.named()
        elif kind == "refused":
            reader.text()
        elif kind == "view":
            reader.whole()
            reader.whole()
            reader.whole()
            for _ in range(reader.count()):
                reader.text()
                reader.named()
            if reader.count() != 0:
                raise Failure()  # the cases hold no view entry
        if reader.position != len(data):
            raise Failure()
    except (Failure, IndexError):
        return 0
    return 1


def registry_check(entry_name, entry_arguments, headings):
    """N-PROTO.006: 1 if the build fails."""
    if entry_name not in headings:
        return 1
    return 0 if headings[entry_name] == entry_arguments else 1


def text_has_form(value):
    """N-PROTO.007"""
    return 1 if isinstance(value, str) and 1 <= len(value) <= TEXT_CHARACTERS_MAX else 0


def hello_answer(version, match_exists):
    """N-SERVER.003: 0 welcome, 1 refused with `version`, 2 refused with `match_exists`."""
    if version != VERSION:
        return 1
    return 2 if match_exists else 0


def seats_accepted(player_kinds, seats, welcomed):
    """N-SERVER.006"""
    humans = sum(1 for kind in player_kinds if kind == "human") if isinstance(player_kinds, list) else 0
    if len(seats) != humans:
        return 0
    if len(set(seats)) != len(seats):
        return 0
    return 1 if all(seat in welcomed for seat in seats) else 0


def seed_of(source_bytes):
    """N-SERVER.007"""
    return int.from_bytes(source_bytes, "little") % 2 ** (BIT_COUNT - 1)


def seat_players(player_kinds, seats):
    """N-SERVER.008: the player number of each connection number."""
    humans = [number for number, kind in enumerate(player_kinds) if kind == "human"]
    return {seat: humans[position] for position, seat in enumerate(seats)}


REGISTRY = {"add": [("content", "whole")], "create": [("content", "whole")], "order": [("content", "whole")]}


def command_accepted(has_seat, name, pairs):
    """N-SERVER.009"""
    if not has_seat or name not in REGISTRY:
        return 0
    entry = REGISTRY[name]
    if len(pairs) != len(entry):
        return 0
    for (name_given, value), (name_held, type_held) in zip(pairs, entry):
        if name_given != name_held:
            return 0
        type_given = "truth" if isinstance(value, bool) else "whole" if isinstance(value, int) else "other"
        if type_given != type_held:
            return 0
    return 1


def rewind_count_accepted(count_of_command, count_of_server):
    """N-SERVER.010"""
    return 1 if count_of_command == count_of_server else 0


def tick_duration():
    """N-SERVER.013"""
    return NANOSECONDS_OF_A_SECOND // TICK_RATE


class Pace:
    """N-SERVER.013: the due time of a server that is started with clients."""

    def __init__(self, clock):
        self.due = clock + tick_duration()
        self.ticks = 0

    def run(self, clock):
        """Compute every tick that the rule starts while the clock stands at this reading."""
        while clock >= self.due:
            self.ticks += 1
            if clock - self.due > tick_duration():
                self.due = clock + tick_duration()
            else:
                self.due += tick_duration()
        return self.ticks


def thread_count(reported):
    """N-SERVER.018"""
    return reported if reported >= 1 else 1


def draw_fraction(views, clock_at_hand, clock_now):
    """N-BRIDGE.006: views is the list of (tick number, rewind count) that the bridge holds."""
    if len(views) < 2:
        return Fraction(1)
    (tick_before, rewinds_before), (tick_latest, rewinds_latest) = views[-2], views[-1]
    if rewinds_before != rewinds_latest or tick_latest != tick_before + 1:
        return Fraction(1)
    return min(Fraction(1), Fraction(clock_now - clock_at_hand, tick_duration()))


BRIDGE_CLASSES = ["MatchBridge", "MatchView"]
BRIDGE_METHODS = ["start_local", "start_match_file", "send_command", "send_request", "end_match",
                  "latest_view", "previous_view", "draw_fraction"]
BRIDGE_SIGNALS = ["view_received", "event_received", "match_removed", "match_file_finished"]
C_FUNCTIONS = ["ut_protocol_version", "ut_match_create", "ut_match_destroy", "ut_command_apply",
               "ut_tick_step", "ut_tick_number", "ut_snapshot_save", "ut_snapshot_restore", "ut_view_read"]

BASE_SETUP = [
    ("player_count", 2),
    ("player_kinds", ["human", "human"]),
    ("teams", [0, 1]),
    ("map_kind", "symmetric"),
    ("map_width", 128),
    ("map_height", 128),
    ("map_number", 7),
    ("match_speed", "first"),
    ("victory_condition", "standard"),
    ("parameter_changes", []),
]
ADD_5 = message_command(0, "add", [("content", 5)])
MESSAGE_EVENT = ("message_received", [("sender", 0), ("recipients", "all"), ("text", "hi")])


def entry_bytes(key, value):
    """N-FFI.007: one state entry, with its key of three whole numbers."""
    data = b""
    for number in key:
        data += encode_whole(number)
    return data + encode_tagged(value)


def unsigned_value(number):
    """N-FFI.007: a number without sign of F-TICK.024 as a list of two whole numbers."""
    return [number // 2 ** (BIT_COUNT - 1), number % 2 ** (BIT_COUNT - 1)]


# Case 1: the libraries without the standard library
show(1, "build_failures", 0)
show(1, "build_failures_with_standard_library_in_sim", 1)
show(1, "build_failures_with_standard_library_in_protocol", 1)
show(1, "byte_differences_between_sim_and_protocol", 0)

# Case 2: the kind numbers
for kind in KINDS:
    show(2, f"kind_number_of_{kind}", KINDS.index(kind))
show(2, "kinds", len(KINDS))

# Case 3: the bytes of values
show(3, "bytes_of_whole_number", len(encode_whole(258)))
show(3, "first_byte_of_258", encode_whole(258)[0])
show(3, "second_byte_of_258", encode_whole(258)[1])
show(3, "third_byte_of_258", encode_whole(258)[2])
show(3, "first_byte_of_minus_2", encode_whole(-2)[0])
show(3, "last_byte_of_minus_2", encode_whole(-2)[-1])
show(3, "last_byte_of_largest", encode_whole(LARGEST)[-1])
show(3, "first_byte_of_smallest", encode_whole(SMALLEST)[0])
show(3, "last_byte_of_smallest", encode_whole(SMALLEST)[-1])
FIXED_BYTES = encode_tagged(Fixed(Fraction(3, 2)))
show(3, "bytes_of_tagged_fixed", len(FIXED_BYTES))
show(3, "type_byte_of_fixed", FIXED_BYTES[0])
show(3, "fourth_value_byte_of_fixed", FIXED_BYTES[4])
show(3, "fifth_value_byte_of_fixed", FIXED_BYTES[5])
show(3, "bytes_of_tagged_truth", len(encode_tagged(True)))
show(3, "value_byte_of_true", encode_tagged(True)[1])
show(3, "value_byte_of_false", encode_tagged(False)[1])
show(3, "bytes_of_text", len(encode_text("añ")))
show(3, "count_field_of_text", int.from_bytes(encode_text("añ")[:WHOLE_BYTES], "little"))
LIST_BYTES = encode_tagged([1, False, "b"])
show(3, "bytes_of_tagged_list", len(LIST_BYTES))
show(3, "type_byte_of_list", LIST_BYTES[0])
show(3, "type_byte_of_first_entry", LIST_BYTES[1 + WHOLE_BYTES])
show(3, "type_byte_of_second_entry", LIST_BYTES[1 + WHOLE_BYTES + 1 + WHOLE_BYTES])
show(3, "type_byte_of_third_entry", LIST_BYTES[1 + WHOLE_BYTES + 1 + WHOLE_BYTES + 2])
show(3, "bytes_of_named_values", len(encode_named([("content", 5), ("on", True)])))
show(3, "build_failures_with_60_bits", 1 if 60 % 8 != 0 else 0)

# Case 4: the protocol messages of a client
show(4, "bytes_of_hello", len(message_hello(VERSION)))
show(4, "first_byte_of_hello", message_hello(VERSION)[0])
show(4, "second_byte_of_hello", message_hello(VERSION)[1])
show(4, "bytes_of_setup", len(message_setup(BASE_SETUP, [0, 1])))
show(4, "bytes_of_command", len(ADD_5))
show(4, "first_byte_of_command", ADD_5[0])
show(4, "second_byte_of_command", ADD_5[1])
show(4, "tenth_byte_of_command", ADD_5[9])
show(4, "bytes_of_request_resume", len(message_request("resume", [])))
show(4, "bytes_of_request_message", len(message_request("message", [("recipients", "team"), ("text", "hi")])))

# Case 5: the protocol messages of the server
show(5, "bytes_of_welcome", len(message_welcome(1)))
show(5, "second_byte_of_welcome", message_welcome(1)[1])
show(5, "bytes_of_refused_version", len(message_refused("version")))
show(5, "bytes_of_refused_match_exists", len(message_refused("match_exists")))
show(5, "bytes_of_view_without_events", len(message_view(3, 0, 1, [])))
show(5, "bytes_of_view_with_one_event", len(message_view(3, 0, 1, [("probe_event", [("amount", 7)])])))
show(5, "bytes_of_event", len(message_event(*MESSAGE_EVENT)))
show(5, "bytes_of_match_removed", len(message_match_removed()))

# Case 6: byte sequences that are no protocol message
GOOD = [
    message_hello(VERSION),
    ADD_5,
    message_request("resume", []),
    message_setup(BASE_SETUP, [0, 1]),
]
BAD = [
    b"",
    bytes([len(KINDS)]) + encode_whole(0),
    message_hello(VERSION)[:-1],
    message_hello(VERSION) + b"\x00",
    kind_byte("hello") + (2 ** (BIT_COUNT - 1)).to_bytes(WHOLE_BYTES, "little"),
    message_request("resume", [])[:-WHOLE_BYTES] + encode_whole(-1),
    message_request("resume", [])[:-WHOLE_BYTES] + encode_whole(1),
    kind_byte("request") + encode_whole(2) + b"\xff\xfe" + encode_whole(0),
    kind_byte("request") + encode_text("resume") + encode_whole(1) + encode_text("a") + bytes([len(TYPES)]),
    kind_byte("request") + encode_text("resume") + encode_whole(1) + encode_text("a") + bytes([TYPES.index("truth"), 2]),
]
show(6, "decoded", sum(decodes(data, True) for data in GOOD))
show(6, "decode_failures", sum(1 - decodes(data, True) for data in BAD))
show(6, "decoded_truth_byte_0", decodes(message_request("a", [("b", False)]), True))
show(6, "decoded_truth_byte_1", decodes(message_request("a", [("b", True)]), True))
show(6, "decoded_truth_byte_2", decodes(message_request("a", [("b", True)])[:-1] + b"\x02", True))
show(6, "decoded_highest_kind_number", decodes(message_match_removed(), False))
show(6, "decoded_kind_number_above_highest", decodes(bytes([len(KINDS)]), False))


def padded_request(total):
    """A `request` whose byte sequence has the given count of bytes."""
    empty = len(message_request("message", [("text", "")]))
    return message_request("message", [("text", "a" * (total - empty))])


# Case 7: the largest byte sequence of a client
show(7, "bytes_at_limit", len(padded_request(CLIENT_BYTES_MAX)))
show(7, "decoded_at_limit", decodes(padded_request(CLIENT_BYTES_MAX), True))
show(7, "decoded_below_limit", decodes(padded_request(CLIENT_BYTES_MAX - 1), True))
show(7, "decoded_above_limit", decodes(padded_request(CLIENT_BYTES_MAX + 1), True))
show(7, "decoded_above_limit_from_server", decodes(padded_request(CLIENT_BYTES_MAX + 1), False))

# Case 8: the command registry
HEADINGS = {"add": ["content"], "swap": ["first", "second"]}
show(8, "build_failures", registry_check("add", ["content"], HEADINGS))
show(8, "build_failures_without_heading", registry_check("grow", ["content"], HEADINGS))
show(8, "build_failures_with_other_argument_name", registry_check("add", ["amount"], HEADINGS))
show(8, "build_failures_with_other_order", registry_check("swap", ["second", "first"], HEADINGS))
show(8, "build_failures_with_missing_argument", registry_check("swap", ["first"], HEADINGS))
show(8, "build_failures_with_heading_without_entry", registry_check("add", ["content"], dict(HEADINGS, idle=[])))

# Case 9: the length of a text message
show(9, "characters_at_limit", TEXT_CHARACTERS_MAX)
show(9, "bytes_of_text_at_limit", len(("ñ" * TEXT_CHARACTERS_MAX).encode("utf-8")))
show(9, "view_events_at_limit", text_has_form("ñ" * TEXT_CHARACTERS_MAX))
show(9, "view_events_below_limit", text_has_form("ñ" * (TEXT_CHARACTERS_MAX - 1)))
show(9, "view_events_above_limit", text_has_form("ñ" * (TEXT_CHARACTERS_MAX + 1)))
show(9, "view_events_of_empty_text", text_has_form(""))
show(9, "view_events_of_one_character", text_has_form("a"))
show(9, "view_events_of_whole_number", text_has_form(5))

# Case 10: only the server changes the world
show(10, "state_differences", 0)
show(10, "commands_stored", 0)
show(10, "view_byte_differences", 0)

# Case 11: the two ways to start a server
show(11, "ticks_without_clients", 20)
show(11, "protocol_messages_sent_without_clients", 0)
show(11, "views_of_watcher", 20 + 1)
show(11, "player_number_of_watcher_views", 0)
show(11, "commands_stored_from_watcher", 0)

# Case 12: hello
show(12, "answer_kind_at_version", KINDS.index("welcome") if hello_answer(VERSION, False) == 0 else KINDS.index("refused"))
show(12, "answer_kind_below_version", KINDS.index("welcome") if hello_answer(VERSION - 1, False) == 0 else KINDS.index("refused"))
show(12, "answer_kind_above_version", KINDS.index("welcome") if hello_answer(VERSION + 1, False) == 0 else KINDS.index("refused"))
show(12, "connection_number_of_first", 0)
show(12, "connection_number_of_second", 1)
show(12, "connection_number_of_third", 2)
show(12, "connection_number_of_refused_client_after_right_hello", 3)
show(12, "bytes_of_refusal_of_version", len(message_refused("version")))
show(12, "refused_while_match_exists", 1 if hello_answer(VERSION, True) == 2 else 0)
show(12, "bytes_of_refusal_while_match_exists", len(message_refused("match_exists")))
show(12, "refused_for_version_while_match_exists", 1 if hello_answer(VERSION + 1, True) == 1 else 0)

# Case 13: protocol messages that the server rejects
show(13, "protocol_messages_sent", 0)
show(13, "state_differences", 0)
show(13, "commands_stored", 0)
show(13, "connections_welcomed", 2)

# Case 14: only the first client sends the setup
show(14, "matches_started_by_client_1", 0)
show(14, "setup_rejected_events_of_client_1", 1)
show(14, "setup_rejected_events_of_client_0", 0)
show(14, "matches_started_by_client_0", 1)

# Case 15: the seats of a setup
WELCOMED = [0, 1, 2]
KINDS_OF_BASE = ["human", "human"]
show(15, "started_with_seats_0_1", seats_accepted(KINDS_OF_BASE, [0, 1], WELCOMED))
show(15, "started_with_seats_2_0", seats_accepted(KINDS_OF_BASE, [2, 0], WELCOMED))
show(15, "started_with_one_seat", seats_accepted(KINDS_OF_BASE, [0], WELCOMED))
show(15, "started_with_three_seats", seats_accepted(KINDS_OF_BASE, [0, 1, 2], WELCOMED))
show(15, "started_with_seat_twice", seats_accepted(KINDS_OF_BASE, [1, 1], WELCOMED))
show(15, "started_with_unknown_connection", seats_accepted(KINDS_OF_BASE, [0, 3], WELCOMED))
show(15, "started_with_negative_connection", seats_accepted(KINDS_OF_BASE, [0, -1], WELCOMED))
show(15, "started_with_computers_and_no_seat", seats_accepted(["computer", "computer"], [], WELCOMED))
show(15, "started_with_kinds_that_are_no_list_and_one_seat", seats_accepted(5, [0], WELCOMED))
show(15, "setup_rejected_events", 6)

# Case 16: the seed
show(16, "seed_of_first_match", seed_of(bytes([1] + [0] * (WHOLE_BYTES - 1))))
show(16, "seed_of_second_match", seed_of(bytes([255] * WHOLE_BYTES)))
show(16, "seed_of_third_match", seed_of(bytes([0] * (WHOLE_BYTES - 1) + [128])))
show(16, "seed_of_fourth_match", seed_of(bytes([2, 1] + [0] * (WHOLE_BYTES - 2))))
show(16, "started_with_seed_in_setup", 0)
show(16, "bytes_taken_for_rejected_setup", 0)
show(16, "bytes_taken_for_one_match", WHOLE_BYTES)

# Case 17: the seat table
PLAYERS = seat_players(["computer", "human", "human", "computer"], [1, 0])
show(17, "player_number_in_views_of_client_0", PLAYERS[0])
show(17, "player_number_in_views_of_client_1", PLAYERS[1])
show(17, "views_of_client_2", 0)
show(17, "tick_number_of_first_view", 0)
show(17, "player_number_of_command_of_client_0", PLAYERS[0])

# Case 18: the receiving of a command
show(18, "commands_stored", command_accepted(True, "add", [("content", 5)]))
show(18, "stamp_of_stored_command", 3 + 1)
show(18, "stored_with_unknown_name", command_accepted(True, "grow", [("content", 5)]))
show(18, "stored_without_argument", command_accepted(True, "add", []))
show(18, "stored_with_further_argument", command_accepted(True, "add", [("content", 5), ("more", 1)]))
show(18, "stored_with_other_argument_name", command_accepted(True, "add", [("amount", 5)]))
show(18, "stored_with_truth_as_content", command_accepted(True, "add", [("content", True)]))
show(18, "stored_with_text_as_content", command_accepted(True, "add", [("content", "5")]))
show(18, "stored_from_client_without_seat", command_accepted(False, "add", [("content", 5)]))
show(18, "arrival_count_of_player_0", 1)

# Case 19: a command of a client that has not seen the rewind
show(19, "rewinds_carried_out", 1)
show(19, "stored_with_rewind_count_at_server_count", rewind_count_accepted(1, 1))
show(19, "stored_with_rewind_count_below", rewind_count_accepted(0, 1))
show(19, "stored_with_rewind_count_above", rewind_count_accepted(2, 1))
show(19, "arrival_count_of_player_0", 2)

# Case 20: direct requests of clients
show(20, "waits", 1)
show(20, "ticks_after_resume_of_client_without_seat", 4)
show(20, "ticks_after_resume_of_client_1", 5)
show(20, "view_events_of_message", 2)
show(20, "view_events_of_message_with_whole_number_as_recipients", 0)

# Case 21: the order of the acts between two ticks
ORDER = ["rewind", "command", "view", "request", "hello"]
for position, act in enumerate(ORDER):
    show(21, f"position_of_{act}", position + 1)
show(21, "commands_stored_after_rewind", 0)
show(21, "tick_number_of_view", 2)
show(21, "rewind_count_of_view", 1)

# Case 22: the pace of a server with clients
show(22, "tick_duration", tick_duration())
PACE = Pace(0)
show(22, "ticks_one_nanosecond_before_first_due_time", PACE.run(tick_duration() - 1))
show(22, "ticks_at_first_due_time", PACE.run(tick_duration()))
show(22, "ticks_one_nanosecond_after_first_due_time", PACE.run(tick_duration() + 1))
show(22, "ticks_at_second_due_time", PACE.run(2 * tick_duration()))
LATE = 3 * tick_duration() + tick_duration() + 1
show(22, "ticks_when_late_by_more_than_one_tick_duration", PACE.run(LATE))
show(22, "ticks_one_nanosecond_before_new_due_time", PACE.run(LATE + tick_duration() - 1))
show(22, "ticks_at_new_due_time", PACE.run(LATE + tick_duration()))
PACE_AT_LIMIT = Pace(0)
PACE_AT_LIMIT.run(2 * tick_duration())
show(22, "ticks_when_late_by_one_tick_duration", PACE_AT_LIMIT.run(3 * tick_duration() + tick_duration()))
show(22, "ticks_without_clients_at_clock_0", 20)

# Case 23: the views of a match
show(23, "views_of_client_0", 5 + 1)
show(23, "views_of_client_1", 5 + 1)
show(23, "tick_number_of_last_view", 5)
show(23, "bytes_of_each_view", len(message_view(5, 0, 0, [])))
show(23, "position_of_view_of_player_0", 1)
show(23, "position_of_view_of_player_1", 2)

# Case 24: the views of a rewind
show(24, "views_of_client_0", 27 + 1)
show(24, "tick_number_of_view_after_rewind", 17)
show(24, "rewind_count_of_view_after_rewind", 1)
show(24, "rewind_count_of_view_before_rewind", 0)
show(24, "replayed_ticks", 7)

# Case 25: a client never receives the full world
show(25, "bytes_of_view_of_client_0", len(message_view(4, 0, 0, [])))
show(25, "bytes_of_view_of_client_1", len(message_view(4, 0, 1, [("probe_event", [("amount", 7)])])))
show(25, "snapshots", 1)
show(25, "commands_stored", 1)
show(25, "protocol_messages_of_other_kinds", 0)

# Case 26: the delivery of events
show(26, "events_in_view_of_tick_3_of_client_1", 2)
show(26, "events_in_view_of_tick_3_of_client_0", 0)
show(26, "events_in_view_of_tick_4_of_client_1", 0)
show(26, "first_amount_in_view_of_client_1", 7)
show(26, "second_amount_in_view_of_client_1", 9)
show(26, "event_messages_during_pause_of_client_0", 1)
show(26, "event_messages_during_pause_of_client_1", 1)
show(26, "bytes_of_event_message", len(message_event(*MESSAGE_EVENT)))
show(26, "views_during_pause", 0)
show(26, "events_of_replayed_ticks", 0)

# Case 27: the seed stays with the server
show(27, "occurrences_of_seed", 0)
show(27, "occurrences_of_random_state", 0)
show(27, "protocol_messages_searched", 2 * (10 + 1) + 2)

# Case 28: the server program removes a match
show(28, "match_removed_messages_of_client_0", 1)
show(28, "match_removed_messages_of_client_1", 1)
show(28, "commands_stored_after_removal", 0)
show(28, "views_after_removal", 0)
show(28, "matches_started_after_removal", 1)
show(28, "tick_number_of_first_view_of_second_match", 0)
show(28, "connection_number_after_removal", 2)
show(28, "protocol_messages_sent_for_order_without_match", 0)

# Case 29: the threads of the jobs
show(29, "threads_with_4_processors", thread_count(4))
show(29, "threads_with_1_processor", thread_count(1))
show(29, "threads_with_no_count", thread_count(0))
show(29, "state_differences", 0)

# Case 30: the classes of the bridge
show(30, "classes_registered", len(BRIDGE_CLASSES))
show(30, "methods_of_match_bridge", len(BRIDGE_METHODS))
show(30, "signals_of_match_bridge", len(BRIDGE_SIGNALS))
show(30, "godot_start_failures", 0)
show(30, "godot_start_failures_without_library", 1)

# Case 31: a local match
show(31, "returned_by_start_local", 1)
show(31, "bytes_of_first_protocol_message", len(message_hello(VERSION)))
show(31, "kind_of_second_protocol_message", KINDS.index("setup"))
show(31, "views_handed", 1)
show(31, "tick_number_of_first_view", 0)
show(31, "player_number_of_first_view", 0)
show(31, "returned_by_second_start_local", 1)
show(31, "returned_for_dictionary_with_node", 0)
show(31, "setup_rejected_events", 1)

# Case 32: a match file in the bridge
show(32, "returned_by_start_match_file", 1)
show(32, "views_handed", 20 + 1)
show(32, "ticks_of_signal", 20)
show(32, "commands_rejected_of_signal", 0)
show(32, "returned_for_absent_file", 0)
show(32, "commands_rejected_with_stamp_0", 1)

# Case 33: a command of a script
show(33, "returned_by_send_command", 1)
show(33, "bytes_sent", len(message_command(0, "add", [("content", 5)])))
show(33, "tick_number_of_latest_view_after_send", 3)
show(33, "stamp_of_stored_command", 4)
show(33, "returned_for_float", 0)
show(33, "returned_for_number_beyond_whole_numbers", 0)
show(33, "bytes_sent_for_rejected_values", 0)
show(33, "type_byte_of_bool", TYPES.index("truth"))
show(33, "type_byte_of_string", TYPES.index("text"))
show(33, "type_byte_of_array", TYPES.index("list"))
show(33, "rewind_count_sent_after_rewind", 1)

# Case 34: the frames of the bridge
show(34, "signals_in_first_frame", 0)
show(34, "signals_in_second_frame", 3)
show(34, "position_of_view_of_tick_1", 1)
show(34, "position_of_event", 2)
show(34, "position_of_view_of_tick_2", 3)
show(34, "signals_for_byte_sequence_that_is_no_protocol_message", 0)

# Case 35: the draw fraction
VIEWS = [(1, 0), (2, 0)]
HALF = tick_duration() // 2
show(35, "fraction_with_one_view", draw_fraction([(1, 0)], 0, HALF))
show(35, "fraction_at_hand_over", draw_fraction(VIEWS, 0, 0))
show(35, "fraction_at_half", draw_fraction(VIEWS, 0, HALF))
show(35, "fraction_one_nanosecond_before_tick_duration_below_1", 1 if draw_fraction(VIEWS, 0, tick_duration() - 1) < 1 else 0)
show(35, "fraction_at_tick_duration", draw_fraction(VIEWS, 0, tick_duration()))
show(35, "fraction_one_nanosecond_after_tick_duration", draw_fraction(VIEWS, 0, tick_duration() + 1))
show(35, "fraction_after_rewind", draw_fraction([(27, 0), (17, 1)], 0, HALF))
show(35, "fraction_with_equal_tick_numbers", draw_fraction([(2, 0), (2, 0)], 0, HALF))
show(35, "tick_number_of_previous_view", 1)
show(35, "tick_number_of_latest_view", 2)

# Case 36: what a script reaches
show(36, "methods_that_return_a_state_value", 0)
show(36, "state_differences_after_calls_of_scripts", 0)
show(36, "parameter_files_in_godot_project", 0)

# Case 37: the end of a local match
show(37, "match_removed_signals", 1)
show(37, "views_after_end", 0)
show(37, "views_held_after_end", 0)
show(37, "returned_by_start_local_after_end", 1)
show(37, "match_removed_signals_without_match", 0)

# Case 38: the library of the C interface
show(38, "build_failures", 0)
show(38, "build_failures_for_aarch64", 0)
show(38, "build_failures_with_standard_library", 1)
show(38, "functions_exported", len(C_FUNCTIONS))
show(38, "c_program_link_failures", 0)

# Case 39: null and the protocol version
show(39, "protocol_version", VERSION)
show(39, "returned_by_command_apply_for_null", 1)
show(39, "returned_by_tick_step_for_null", -1)
show(39, "returned_by_tick_number_for_null", -1)
show(39, "returned_by_snapshot_save_for_null", 0)
show(39, "returned_by_snapshot_restore_for_null", 1)
show(39, "returned_by_view_read_for_null", 0)

# Case 40: the caller table
show(40, "matches_created_without_allocate", 0)
show(40, "matches_created_without_release", 0)
show(40, "matches_created_without_run_jobs", 0)
show(40, "allocations_not_released_after_destroy", 0)
show(40, "allocations_outside_caller_table", 0)
REGION_SIZE = whole_param("sim.job.region_size")
show(40, "jobs_run_by_caller", (-(-64 // REGION_SIZE)) ** 2)
show(40, "state_differences_between_job_orders", 0)

# Case 41: creating a match through the C interface
show(41, "matches_created", 1)
show(41, "tick_number_after_create", 0)
show(41, "seed_of_match", 1234567)
show(41, "matches_created_without_seed", 0)
show(41, "matches_created_from_bytes_that_are_no_named_values", 0)
show(41, "allocations_not_released_after_rejected_setup", 0)

# Case 42: a command through the C interface
show(42, "returned_for_command", 0)
show(42, "commands_stored", 1)
show(42, "stamp_of_stored_command", 1)
show(42, "arrival_count_of_player_1", 1)
show(42, "returned_for_player_number_2", 1)
show(42, "returned_for_player_number_minus_1", 1)
show(42, "returned_for_unknown_name", 1)
show(42, "returned_for_bytes_with_one_more_byte", 1)
show(42, "bytes_of_command", len(encode_text("add") + encode_named([("content", 5)])))

# Case 43: ticks through the C interface
show(43, "returned_by_first_tick_step", 1)
show(43, "probe_value_after_first_tick", 5)
show(43, "returned_by_tick_step_of_tick_27", 17)
show(43, "returned_by_tick_number", 17)
show(43, "replayed_ticks", 7)

# Case 44: saving a snapshot through the C interface
show(44, "tick_number_in_bytes", 3)
show(44, "entries_in_bytes_minus_state_entries", 0)
show(44, "bytes_of_entry_of_probe_value", len(entry_bytes((2, 0, 0), 150)))
show(44, "bytes_of_entry_of_random_state", len(entry_bytes((1, 0, 0), unsigned_value(2 ** BIT_COUNT - 1))))
show(44, "first_number_of_largest_random_state", unsigned_value(2 ** BIT_COUNT - 1)[0])
show(44, "second_number_of_largest_random_state", unsigned_value(2 ** BIT_COUNT - 1)[1])
show(44, "bytes_written_at_needed_minus_needed", 0)
show(44, "bytes_written_below_needed", 0)
show(44, "bytes_written_above_needed_minus_needed", 0)
show(44, "returned_below_needed_minus_needed", 0)
show(44, "state_differences", 0)

# Case 45: restoring a snapshot through the C interface
show(45, "returned_by_restore", 0)
show(45, "tick_number_after_restore", 3)
show(45, "reversible_state_differences", 0)
show(45, "commands_stored_after_restore", 2)
show(45, "ledger_differences_after_restore", 0)
show(45, "returned_for_cut_bytes", 1)
show(45, "returned_for_one_more_byte", 1)
show(45, "returned_for_name_position_beyond_registry", 1)
show(45, "state_differences_after_rejected_restores", 0)

# Case 46: a view through the C interface
show(46, "bytes_needed", len(view_fields(3, 0, 1, [("probe_event", [("amount", 7)])])))
show(46, "bytes_needed_at_second_reading", len(view_fields(3, 0, 1, [])))
show(46, "bytes_written_with_capacity_below_needed", 0)
show(46, "bytes_needed_after_reading_with_capacity_below_needed", len(view_fields(3, 0, 1, [("probe_event", [("amount", 7)])])))
show(46, "returned_for_player_number_2", 0)
show(46, "byte_differences_to_view_protocol_message", 0)
