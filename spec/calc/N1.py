"""Expected numbers of the tests of N1-protocol-server-bridge.md."""
import re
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
LIST_DEPTH_MAX = whole_param("protocol.list.depth_max")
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
    """N-PROTO.005: reads a byte sequence and fails where the rule states.

    A value is returned as a pair of its value type and its content, so that
    it can be encoded again with the same value type."""

    def __init__(self, data, depth_max=None):
        self.data = data
        self.position = 0
        self.depth_max = LIST_DEPTH_MAX if depth_max is None else depth_max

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
            raise Failure()  # part (c)
        return number

    def count(self):
        number = self.whole()
        if number < 0 or number > len(self.data) - self.position:
            raise Failure()  # part (d)
        return number

    def text(self):
        try:
            # Part (f): the strict decoder fails for a code point with more bytes than
            # needed, for a half of a pair and for a number above the largest code point.
            return self.take(self.count()).decode("utf-8", errors="strict")
        except UnicodeDecodeError:
            raise Failure()

    def tagged(self, depth=0):
        number = self.take(1)[0]
        if number >= len(TYPES):
            raise Failure()  # part (g)
        kind = TYPES[number]
        if kind in ("whole", "fixed"):
            return (kind, self.whole())
        if kind == "truth":
            byte = self.take(1)[0]
            if byte > 1:
                raise Failure()  # part (e)
            return (kind, byte == 1)
        if kind == "text":
            return (kind, self.text())
        if depth + 1 > self.depth_max:
            raise Failure()  # part (i)
        return (kind, [self.tagged(depth + 1) for _ in range(self.count())])

    def named(self):
        return [(self.text(), self.tagged()) for _ in range(self.count())]


def encode_typed(value):
    """N-PROTO.003, part (f), for a value that the reader returned."""
    kind, content = value
    data = bytes([TYPES.index(kind)])
    if kind in ("whole", "fixed"):
        return data + encode_whole(content)
    if kind == "truth":
        return data + bytes([1 if content else 0])
    if kind == "text":
        return data + encode_text(content)
    data += encode_whole(len(content))
    for entry in content:
        data += encode_typed(entry)
    return data


def encode_typed_named(pairs):
    data = encode_whole(len(pairs))
    for name, value in pairs:
        data += encode_text(name) + encode_typed(value)
    return data


def decode(data, from_client):
    """N-PROTO.005: the kind and the fields of a protocol message, or None if decoding fails."""
    if from_client and len(data) > CLIENT_BYTES_MAX:
        return None  # part (h)
    reader = Reader(data)
    try:
        number = reader.take(1)[0]
        if number >= len(KINDS):
            raise Failure()
        kind = KINDS[number]
        fields = []
        if kind in ("hello", "welcome"):
            fields.append(("whole", reader.whole()))
        elif kind == "setup":
            fields.append(("named", reader.named()))
            fields.append(("wholes", [reader.whole() for _ in range(reader.count())]))
        elif kind == "command":
            fields.append(("whole", reader.whole()))
            fields.append(("text", reader.text()))
            fields.append(("named", reader.named()))
        elif kind in ("request", "event"):
            fields.append(("text", reader.text()))
            fields.append(("named", reader.named()))
        elif kind == "refused":
            fields.append(("text", reader.text()))
        elif kind == "view":
            fields.append(("whole", reader.whole()))
            fields.append(("whole", reader.whole()))
            fields.append(("whole", reader.whole()))
            fields.append(("events", [(reader.text(), reader.named()) for _ in range(reader.count())]))
            if reader.count() != 0:
                raise Failure()  # the cases hold no view entry
            fields.append(("wholes", []))
        if reader.position != len(data):
            raise Failure()  # part (b)
    except (Failure, IndexError):
        return None
    return kind, fields


def encode_decoded(message):
    """N-PROTO.004, N-PROTO.008: the bytes of a protocol message that decoding returned."""
    kind, fields = message
    data = kind_byte(kind)
    for form, content in fields:
        if form == "whole":
            data += encode_whole(content)
        elif form == "text":
            data += encode_text(content)
        elif form == "named":
            data += encode_typed_named(content)
        elif form == "wholes":
            data += encode_whole(len(content))
            for number in content:
                data += encode_whole(number)
        elif form == "events":
            data += encode_whole(len(content))
            for name, pairs in content:
                data += encode_text(name) + encode_typed_named(pairs)
    return data


def decodes(data, from_client):
    """N-PROTO.005: 1 if the byte sequence is a protocol message, 0 if decoding fails."""
    return 0 if decode(data, from_client) is None else 1


def value_decodes(data):
    """N-PROTO.009: 1 if the bytes are one tagged value with no byte after it."""
    reader = Reader(data)
    try:
        reader.tagged()
        if reader.position != len(data):
            raise Failure()
    except (Failure, IndexError):
        return 0
    return 1


def nested_list(depth):
    """A list of the given depth: each list holds one list, and the innermost is empty."""
    value = []
    for _ in range(depth - 1):
        value = [value]
    return value


def value_type_of_words(words):
    """N-PROTO.011: the value type that the first words inside a bracket give, or None."""
    words = words.strip()
    if words.startswith("list of"):
        entry = value_type_of_words(words[len("list of"):])
        return None if entry is None else ("list", entry)
    for start, kind in (("whole number", "whole"), ("tick number", "whole"), ("player number", "whole"),
                        ("count", "whole"), ("identifier", "whole"), ("fixed-point number", "fixed"),
                        ("true or false", "truth"), ("the name", "text"), ("name", "text"),
                        ("the text", "text"), ("text", "text")):
        if words.startswith(start):
            return kind
    return None


def list_depth(kind):
    """N-PROTO.011: the depth of the deepest list of a value type; 0 for a value type that is no list."""
    return 1 + list_depth(kind[1]) if isinstance(kind, tuple) else 0


def list_type(depth, innermost="whole"):
    """The value type of a list of the given depth whose innermost entries have one value type."""
    kind = innermost
    for _ in range(depth):
        kind = ("list", kind)
    return kind


def arguments_of_line(text):
    """N-PROTO.006: the names and the value types that a line `Arguments:` or `Content:` gives.

    Returns None if a bracket starts with none of the words of N-PROTO.011,
    or if its words give a list above the largest depth."""
    text = text.strip()
    if text == "none":
        return []
    arguments = []
    depth = 0
    for position, character in enumerate(text):
        if character == "(":
            if depth == 0:
                name = re.search(r"([a-z0-9_]+) $", text[:position]).group(1)
                closing = position
                inner = 0
                for closing in range(position, len(text)):
                    inner += {"(": 1, ")": -1}.get(text[closing], 0)
                    if inner == 0:
                        break
                kind = value_type_of_words(text[position + 1:closing])
                if kind is None or list_depth(kind) > LIST_DEPTH_MAX:
                    return None
                arguments.append((name, kind))
            depth += 1
        elif character == ")":
            depth -= 1
    return arguments


def registry_check(entry_name, entry_arguments, lines):
    """N-PROTO.006, N-PROTO.012: 1 if the build fails for one entry of a registry.

    `lines` holds the text after `Arguments:` or `Content:` of each heading."""
    for text in lines.values():
        if arguments_of_line(text) is None:
            return 1  # N-PROTO.011
    if entry_name not in lines:
        return 1
    return 0 if arguments_of_line(lines[entry_name]) == entry_arguments else 1


def probe_entry_check(entry_arguments):
    """N-PROTO.011: 1 if the build fails for an entry that no heading holds, a probe command or a probe event."""
    return 1 if any(list_depth(kind) > LIST_DEPTH_MAX for _, kind in entry_arguments) else 0


def type_number(kind):
    """The type number of a value type; a list is given with the value type of its entries."""
    return TYPES.index(kind[0] if isinstance(kind, tuple) else kind)


SETUP_TYPES = {
    "player_count": "whole", "map_width": "whole", "map_height": "whole", "map_number": "whole", "seed": "whole",
    "player_kinds": ("list", "text"), "teams": ("list", "whole"),
    "map_kind": "text", "match_speed": "text", "pause_orders": "text", "recorded_messages": "text",
    "surrendered_player": "text",
    "parameter_changes": ("list", ("pair", "text")),
}


def type_of(value):
    if isinstance(value, bool):
        return "truth"
    if isinstance(value, int):
        return "whole"
    if isinstance(value, Fixed):
        return "fixed"
    if isinstance(value, str):
        return "text"
    return "list"


def has_type(value, kind):
    """N-PROTO.010, N-SERVER.009: 1 if a value has a value type, the entries of a list included."""
    if isinstance(kind, tuple) and kind[0] == "list":
        return type_of(value) == "list" and all(has_type(entry, kind[1]) for entry in value)
    if isinstance(kind, tuple) and kind[0] == "pair":
        return type_of(value) == "list" and len(value) == 2 and all(has_type(entry, kind[1]) for entry in value)
    return type_of(value) == kind


def setup_values_allowed(pairs):
    """N-PROTO.010: 1 if every setup value of a row has the value type of the rule."""
    return 1 if all(name in SETUP_TYPES and has_type(value, SETUP_TYPES[name]) for name, value in pairs) else 0


def with_value(pairs, name, value):
    return [(key, value if key == name else held) for key, held in pairs]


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


REGISTRY = {
    "add": [("content", "whole")], "create": [("content", "whole")], "order": [("content", "whole")],
    "pair": [("first", "whole"), ("second", "whole"), ("items", ("list", "whole"))],
}


def command_accepted(has_seat, name, pairs):
    """N-SERVER.009"""
    if not has_seat or name not in REGISTRY:
        return 0
    entry = REGISTRY[name]
    if len(pairs) != len(entry):
        return 0
    for (name_given, value), (name_held, type_held) in zip(pairs, entry):
        if name_given != name_held or not has_type(value, type_held):
            return 0
    return 1


def rewind_count_accepted(count_of_command, count_of_server):
    """N-SERVER.010"""
    return 1 if count_of_command == count_of_server else 0


def tick_duration(rate=TICK_RATE):
    """N-SERVER.013: the whole quotient of one thousand million and the tick rate."""
    return NANOSECONDS_OF_A_SECOND // rate


class Pace:
    """N-SERVER.013: the due time of a server that is started with clients.

    `pause_after` is the tick number after which the reading of F-SETUP.028 finds the match paused."""

    def __init__(self, clock, rate=TICK_RATE, pause_after=None):
        self.duration = tick_duration(rate)
        self.due = clock + self.duration
        self.ticks = 0
        self.clock = clock
        self.pause_after = pause_after
        self.paused = False
        self.waits = 0

    def run(self, clock, tick_limit=None):
        """Compute every tick that the rule starts while the clock stands at this reading."""
        self.clock = clock
        while not self.paused and clock >= self.due and (tick_limit is None or self.ticks < tick_limit):
            self.ticks += 1
            if clock - self.due > self.duration:
                self.due = clock + self.duration
            else:
                self.due += self.duration
            if self.ticks == self.pause_after:
                self.paused = True  # F-SETUP.028
        if not self.paused and clock < self.due:
            self.waits += 1  # act (g) of N-SERVER.012
        return self.ticks

    def resume(self):
        """F-SETUP.029 with N-SERVER.013: the pause ends, and the due time becomes the reading."""
        self.paused = False
        self.pause_after = None
        self.due = self.clock
        return self.run(self.clock)


def thread_count(reported):
    """N-SERVER.018"""
    return reported if reported is not None and reported >= 1 else 1


def draw_fraction(views, clock_at_hand, clock_now, rate=TICK_RATE):
    """N-BRIDGE.006: views is the list of (tick number, rewind count) that the bridge holds."""
    if len(views) < 2:
        return Fraction(1)
    (tick_before, rewinds_before), (tick_latest, rewinds_latest) = views[-2], views[-1]
    if rewinds_before != rewinds_latest or tick_latest != tick_before + 1:
        return Fraction(1)
    if tick_duration(rate) == 0:
        return Fraction(1)
    return min(Fraction(1), Fraction(clock_now - clock_at_hand, tick_duration(rate)))


def godot_float(value):
    """N-BRIDGE.009: the Godot `float` with the smallest distance, the lowest bit 0 at equal distance.

    The conversion of an exact fraction by Python rounds in this way; the result is given back as an exact fraction."""
    return Fraction(float(Fraction(value)))


def taken_in_act_f(waiting, during_pause, pause_orders):
    """N-SERVER.012 with F-SETUP.030: the commands that the server stores in act (f).

    `waiting` are the commands that waited when the reading of act (b) found the match paused, and
    `during_pause` the commands that reached the server while the match was paused. Returns, for
    each command, 1 if the server stores it and 0 if F-SETUP.030 rejects it."""
    stored = {name: 1 for name in waiting}  # a waiting command keeps waiting through the pause
    for name in during_pause:
        stored[name] = 1 if pause_orders == "allowed" else 0  # parts (c) and (b) of F-SETUP.030
    return stored


def acts_order(waiting_commands, others_in_order_of_arrival, rewind):
    """N-SERVER.012: the order of the acts (a), (c), (e) and (f) after one tick."""
    order = ["view"]  # act (a)
    order += others_in_order_of_arrival  # act (c)
    if rewind:
        order.append("rewind")  # act (e)
    order += waiting_commands  # act (f)
    return order


def replayed_ticks(target, interval_ticks):
    """F-SNAP.011 and F-SNAP.014: the tick numbers of the replayed ticks of a rewind to `target`."""
    restored = (target // interval_ticks) * interval_ticks
    return list(range(restored + 1, target + 1))


def departed(surrendered, computer_played):
    """F-SETUP.045: `match.departed` after the connection of the client of the player has ended."""
    return 1 if surrendered or computer_played else 0


BRIDGE_CLASSES = ["MatchBridge", "MatchView"]
BRIDGE_METHODS = ["start_local", "start_match_file", "send_command", "send_request", "end_match",
                  "latest_view", "previous_view", "draw_fraction"]
BRIDGE_SIGNALS = ["view_received", "event_received", "match_removed", "match_file_finished"]
C_FUNCTIONS = ["ut_protocol_version", "ut_match_create", "ut_match_destroy", "ut_command_apply",
               "ut_tick_step", "ut_tick_number", "ut_snapshot_save", "ut_snapshot_restore", "ut_view_read"]

C_FAILURE_VALUES = {"command_apply": 1, "tick_step": -1, "tick_number": -1, "snapshot_save": 0,
                    "snapshot_restore": 1, "view_read": 0}
EXIT_CODE_DONE = 0
EXIT_CODE_FAILED = 1

BASE_SETUP = [
    ("player_count", 2),
    ("player_kinds", ["human", "human"]),
    ("teams", [0, 1]),
    ("map_kind", "symmetric"),
    ("map_width", 128),
    ("map_height", 128),
    ("map_number", 7),
    ("match_speed", "first"),
    ("pause_orders", "refused"),
    ("recorded_messages", "none"),
    ("surrendered_player", "neutral"),
    ("parameter_changes", []),
]
COMPUTER_SETUP = with_value(BASE_SETUP, "player_kinds", ["computer", "computer"])
LOCAL_SETUP = with_value(BASE_SETUP, "player_kinds", ["human", "computer"])
ADD_5 = message_command(0, "add", [("content", 5)])
PROBE_EVENT_7 = ("probe_event", [("amount", 7)])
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
show(1, "dependency_check_failures_with_further_part", 1)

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


def request_with_name_bytes(name_bytes):
    """A `request` with no argument whose name has the given bytes."""
    return kind_byte("request") + encode_whole(len(name_bytes)) + name_bytes + encode_whole(0)


MORE_BYTES_THAN_NEEDED = bytes([0xC0, 0x80])
HALF_OF_PAIR = bytes([0xED, 0xA0, 0x80])
ABOVE_LARGEST_CODE_POINT = bytes([0xF4, 0x90, 0x80, 0x80])
ONE_OF_EACH_KIND = [
    (message_hello(VERSION), True),
    (message_setup(BASE_SETUP, [0, 1]), True),
    (ADD_5, True),
    (message_request("message", [("recipients", "team"), ("text", "hi")]), True),
    (message_welcome(1), False),
    (message_refused("version"), False),
    (message_view(3, 0, 1, [PROBE_EVENT_7]), False),
    (message_event(*MESSAGE_EVENT), False),
    (message_match_removed(), False),
]
show(6, "decoded", sum(decodes(data, True) for data in GOOD))
show(6, "decode_failures", sum(1 - decodes(data, True) for data in BAD))
show(6, "decoded_smallest_whole_number", decodes(message_hello(SMALLEST), True))
show(6, "decoded_one_above_smallest_whole_number", decodes(message_hello(SMALLEST + 1), True))
show(6, "decoded_truth_byte_0", decodes(message_request("a", [("b", False)]), True))
show(6, "decoded_truth_byte_1", decodes(message_request("a", [("b", True)]), True))
show(6, "decoded_truth_byte_2", decodes(message_request("a", [("b", True)])[:-1] + b"\x02", True))
show(6, "decoded_code_point_with_more_bytes_than_needed", decodes(request_with_name_bytes(MORE_BYTES_THAN_NEEDED), True))
show(6, "decoded_half_of_pair", decodes(request_with_name_bytes(HALF_OF_PAIR), True))
show(6, "decoded_above_largest_code_point", decodes(request_with_name_bytes(ABOVE_LARGEST_CODE_POINT), True))
show(6, "decoded_highest_kind_number", decodes(message_match_removed(), False))
show(6, "decoded_kind_number_above_highest", decodes(bytes([len(KINDS)]), False))
ROUNDTRIPS = [(data, decode(data, from_client)) for data, from_client in ONE_OF_EACH_KIND]
show(6, "roundtrip_messages", sum(1 for data, message in ROUNDTRIPS if message is not None))
show(6, "roundtrip_byte_differences", sum(
    sum(1 for first, second in zip(data, encode_decoded(message)) if first != second)
    + abs(len(data) - len(encode_decoded(message)))
    for data, message in ROUNDTRIPS if message is not None))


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
LINES = {"add": "content (whole number, any)",
         "swap": "first (identifier of a unit (of the player)), second (whole number, 0 or more)"}
ENTRY_ADD = [("content", "whole")]
ENTRY_SWAP = [("first", "whole"), ("second", "whole")]
show(8, "build_failures", max(registry_check("add", ENTRY_ADD, LINES), registry_check("swap", ENTRY_SWAP, LINES)))
show(8, "build_failures_without_heading", registry_check("grow", ENTRY_ADD, LINES))
show(8, "build_failures_with_other_argument_name", registry_check("add", [("amount", "whole")], LINES))
show(8, "build_failures_with_other_order", registry_check("swap", ENTRY_SWAP[::-1], LINES))
show(8, "build_failures_with_missing_argument", registry_check("swap", ENTRY_SWAP[:1], LINES))
LINES_WITH_IDLE = dict(LINES, idle="none")
show(8, "build_failures_with_heading_without_entry", registry_check("add", ENTRY_ADD, LINES_WITH_IDLE))
show(8, "build_failures_with_further_argument", registry_check("add", ENTRY_ADD + [("more", "whole")], LINES))
show(8, "build_failures_with_none_inside_bracket",
     registry_check("add", ENTRY_ADD, dict(LINES, add="content (whole number, or none)")))
show(8, "build_failures_with_other_value_type", registry_check("add", [("content", "text")], LINES))
show(8, "build_failures_with_other_value_type_of_entries",
     registry_check("fill", [("cells", ("list", "text"))], dict(LINES, fill="cells (list of whole number)")))
show(8, "build_failures_with_argument_for_line_none", registry_check("idle", ENTRY_ADD, LINES_WITH_IDLE))

# Case 9: the length of a text message
show(9, "characters_at_limit", TEXT_CHARACTERS_MAX)
show(9, "bytes_of_text_at_limit", len(("ñ" * TEXT_CHARACTERS_MAX).encode("utf-8")))
show(9, "view_events_at_limit", text_has_form("ñ" * TEXT_CHARACTERS_MAX))
show(9, "view_events_below_limit", text_has_form("ñ" * (TEXT_CHARACTERS_MAX - 1)))
show(9, "view_events_above_limit", text_has_form("ñ" * (TEXT_CHARACTERS_MAX + 1)))
show(9, "view_events_of_empty_text", text_has_form(""))
show(9, "view_events_of_one_character", text_has_form("a"))
show(9, "view_events_of_whole_number", text_has_form(5))
TWO_UNITS = chr(0x1D11E)  # one code point that needs two units of sixteen bits
LETTER_WITH_MARK = "a" + chr(0x301)  # two code points
show(9, "view_events_of_200_code_points_of_two_units", text_has_form(TWO_UNITS * TEXT_CHARACTERS_MAX))
show(9, "view_events_of_201_code_points_of_two_units", text_has_form(TWO_UNITS * (TEXT_CHARACTERS_MAX + 1)))
show(9, "view_events_of_100_letters_with_mark", text_has_form(LETTER_WITH_MARK * (TEXT_CHARACTERS_MAX // 2)))
show(9, "view_events_of_101_letters_with_mark", text_has_form(LETTER_WITH_MARK * (TEXT_CHARACTERS_MAX // 2 + 1)))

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
show(11, "tick_number_of_first_watcher_view", 0)
show(11, "tick_number_of_last_watcher_view", 20)
show(11, "events_in_watcher_view_of_tick_5", 1)
show(11, "amount_in_watcher_view_of_tick_5", 7)
show(11, "events_in_all_watcher_views", 1)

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
show(16, "bytes_taken_for_setup_with_seat_twice", WHOLE_BYTES * seats_accepted(["human", "human"], [1, 1], [0, 1]))
show(16, "started_with_failing_random_source", 0)
show(16, "setup_rejected_events_with_failing_random_source", 1)

# Case 17: the seat table
PLAYERS = seat_players(["computer", "human", "human", "computer"], [1, 0])
show(17, "player_number_in_views_of_client_0", PLAYERS[0])
show(17, "player_number_in_views_of_client_1", PLAYERS[1])
show(17, "views_of_client_2", 0)
show(17, "tick_number_of_first_view", 0)
show(17, "player_number_of_command_of_client_0", PLAYERS[0])
ORDER_OF_VIEWS = sorted(PLAYERS, key=lambda connection: PLAYERS[connection])  # ascending player numbers
show(17, "position_of_view_of_client_1", ORDER_OF_VIEWS.index(1) + 1)
show(17, "position_of_view_of_client_0", ORDER_OF_VIEWS.index(0) + 1)

# Case 18: the receiving of a command
SENT_BY_CLIENT_0 = [
    ("commands_stored", "add", [("content", 5)]),
    ("stored_with_unknown_name", "grow", [("content", 5)]),
    ("stored_without_argument", "add", []),
    ("stored_with_further_argument", "add", [("content", 5), ("more", 1)]),
    ("stored_with_other_argument_name", "add", [("amount", 5)]),
    ("stored_with_truth_as_content", "add", [("content", True)]),
    ("stored_with_text_as_content", "add", [("content", "5")]),
    ("stored_with_three_arguments", "pair", [("first", 1), ("second", 2), ("items", [3])]),
    ("stored_with_arguments_in_other_order", "pair", [("second", 2), ("first", 1), ("items", [3])]),
    ("stored_with_list_of_other_value_type", "pair", [("first", 1), ("second", 2), ("items", ["3"])]),
    ("stored_with_whole_number_as_list", "pair", [("first", 1), ("second", 2), ("items", 3)]),
]
for name, command, pairs in SENT_BY_CLIENT_0:
    show(18, name, command_accepted(True, command, pairs))
show(18, "stamp_of_stored_command", 3 + 1)
show(18, "stored_from_client_without_seat", command_accepted(False, "add", [("content", 5)]))
show(18, "arrival_count_of_player_0", sum(command_accepted(True, command, pairs) for _, command, pairs in SENT_BY_CLIENT_0))

# Case 19: a command of a client that has not seen the rewind
show(19, "rewinds_carried_out", 1)
show(19, "stored_with_rewind_count_at_server_count", rewind_count_accepted(1, 1))
show(19, "stored_with_rewind_count_below", rewind_count_accepted(0, 1))
show(19, "stored_with_rewind_count_above", rewind_count_accepted(2, 1))
show(19, "arrival_count_of_player_0", 2)

# Case 20: direct requests of clients
PAUSED = Pace(0, pause_after=4)
for tick in range(1, 5):
    PAUSED.run(tick * tick_duration())  # the test sets the clock to the due time for each tick
show(20, "waits", 1)
# The `resume` of the client without a seat is rejected (N-SERVER.011), so the pause does not end.
show(20, "ticks_after_resume_of_client_without_seat", PAUSED.run(PAUSED.clock + tick_duration()))
show(20, "ticks_after_resume_of_client_1", PAUSED.resume())
show(20, "ticks_after_step_of_clock_after_resume", PAUSED.run(PAUSED.clock + tick_duration()))
show(20, "view_events_of_message", 2)
show(20, "view_events_of_message_with_whole_number_as_recipients", 0)

# Case 21: the order of the acts between two ticks
ORDER = acts_order(["command"], ["hello", "request", "request_that_arrived_in_act_c"], rewind=True)
for position, act in enumerate(ORDER):
    show(21, f"position_of_{act}", position + 1)
show(21, "commands_stored_after_rewind", 0)  # part (a) of F-SNAP.021
show(21, "tick_number_of_view", 6)
show(21, "rewind_count_of_view", 0)
REPLAYED_OF_CASE_21 = replayed_ticks(2, 10)
show(21, "views_of_replayed_ticks_of_client_1", len(REPLAYED_OF_CASE_21))
show(21, "tick_number_of_last_view_of_rewind", REPLAYED_OF_CASE_21[-1])
show(21, "rewind_count_of_last_view_of_rewind", 1)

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
REPLAYED_OF_CASE_24 = replayed_ticks(17, 10)
show(24, "views_of_client_0", 1 + 27 + len(REPLAYED_OF_CASE_24))
show(24, "views_of_replayed_ticks", len(REPLAYED_OF_CASE_24))
show(24, "tick_number_of_first_view_of_rewind", REPLAYED_OF_CASE_24[0])
show(24, "tick_number_of_view_after_rewind", REPLAYED_OF_CASE_24[-1])
show(24, "rewind_count_of_view_after_rewind", 1)
show(24, "rewind_count_of_view_before_rewind", 0)
show(24, "tick_number_of_view_before_rewind", 27)
show(24, "replayed_ticks", len(REPLAYED_OF_CASE_24))
show(24, "waits_for_due_time_in_rewind", len(REPLAYED_OF_CASE_24) - 1)  # N-SERVER.012: not after the last
show(24, "views_without_clients_of_replayed_ticks", 0)

# Case 25: a client never receives the full world
show(25, "bytes_of_view_of_client_0", len(message_view(4, 0, 0, [])))
show(25, "bytes_of_view_of_client_1", len(message_view(4, 0, 1, [("probe_event", [("amount", 7)])])))
show(25, "snapshots", 1)
show(25, "commands_stored", 1)
show(25, "protocol_messages_of_other_kinds", 0)

# Case 26: the delivery of events
show(26, "events_in_view_of_tick_2_of_client_0", 1)
show(26, "events_in_view_of_tick_2_of_client_1", 1)
show(26, "events_in_view_of_tick_3_of_client_1", 2)
show(26, "events_in_view_of_tick_3_of_client_0", 0)
show(26, "events_in_view_of_tick_4_of_client_1", 0)
show(26, "first_amount_in_view_of_client_1", 7)
show(26, "second_amount_in_view_of_client_1", 9)
show(26, "event_messages_during_pause_of_client_0", 1)
show(26, "event_messages_during_pause_of_client_1", 1)
show(26, "bytes_of_event_message", len(message_event(*MESSAGE_EVENT)))
show(26, "views_during_pause", 0)
show(26, "events_in_view_of_tick_27", 1)
show(26, "events_in_each_view_of_replayed_tick", 1)
show(26, "events_of_replayed_ticks", 1 * len(REPLAYED_OF_CASE_24))  # F-SNAP.022

# Case 27: the seed stays with the server
SEED_OF_FIRST = seed_of(bytes([21, 124, 74, 127, 185, 121, 55, 30]))
SEED_OF_SECOND = seed_of(bytes([0] * WHOLE_BYTES))
show(27, "seeds_differ", 1 if SEED_OF_FIRST != SEED_OF_SECOND else 0)
show(27, "random_states_differ", 1 if SEED_OF_FIRST != SEED_OF_SECOND else 0)
MESSAGES_OF_ONE_MATCH = [message_welcome(0), message_welcome(1)]
for tick in range(10 + 1):
    for player in range(2):
        MESSAGES_OF_ONE_MATCH.append(message_view(tick, 0, player, []))  # N-PROTO.008: no field is formed from the seed
show(27, "protocol_messages_compared", len(MESSAGES_OF_ONE_MATCH))
show(27, "protocol_message_byte_differences", 0)

# Case 28: the server program removes a match
show(28, "match_removed_messages_of_client_0", 1)
show(28, "match_removed_messages_of_client_1", 1)
show(28, "commands_stored_after_removal", 0)
show(28, "views_after_removal", 0)
show(28, "matches_started_after_removal", 1)
show(28, "tick_number_of_first_view_of_second_match", 0)
show(28, "connection_number_after_removal", 2)
show(28, "protocol_messages_sent_for_order_without_match", 0)
SENT_IN_TICK_OF_ORDER = ["view_of_client_0_before_removal", "view_of_client_1_before_removal",
                         "match_removed_of_client_0", "match_removed_of_client_1"]
for position, name in enumerate(SENT_IN_TICK_OF_ORDER):
    show(28, f"position_of_{name}", position + 1)
show(28, "tick_number_of_view_before_removal", 5)
show(28, "protocol_messages_sent_in_tick_of_order", len(SENT_IN_TICK_OF_ORDER))

# Case 29: the threads of the jobs
show(29, "threads_with_4_processors", thread_count(4))
show(29, "threads_with_2_processors", thread_count(2))
show(29, "threads_with_1_processor", thread_count(1))
show(29, "threads_with_0_processors", thread_count(0))
show(29, "threads_with_no_count", thread_count(None))
show(29, "state_differences", 0)

# Case 30: the classes of the bridge
show(30, "classes_registered", len(BRIDGE_CLASSES))
show(30, "methods_of_match_bridge", len(BRIDGE_METHODS))
show(30, "signals_of_match_bridge", len(BRIDGE_SIGNALS))
show(30, "godot_start_failures", 0)
show(30, "godot_start_failures_without_library", 1)

# Case 31: a local match
SEATS_OF_START_LOCAL = [0]  # N-BRIDGE.002: exactly one seat, the connection number 0
show(31, "returned_by_start_local", 1)
show(31, "bytes_of_first_protocol_message", len(message_hello(VERSION)))
show(31, "kind_of_second_protocol_message", KINDS.index("setup"))
show(31, "seats_sent", len(SEATS_OF_START_LOCAL))
STARTED_LOCAL = seats_accepted(["human", "computer"], SEATS_OF_START_LOCAL, [0])
show(31, "views_handed", STARTED_LOCAL)
show(31, "tick_number_of_first_view", 0)
show(31, "player_number_of_first_view", seat_players(["human", "computer"], SEATS_OF_START_LOCAL)[0])
show(31, "returned_by_second_start_local", 1)
show(31, "returned_for_dictionary_with_node", 0)
show(31, "setup_rejected_events", STARTED_LOCAL)  # the second setup reaches a server whose match exists
STARTED_WITH_TWO_HUMANS = seats_accepted(["human", "human"], SEATS_OF_START_LOCAL, [0])
show(31, "returned_for_two_human_players", 1)
show(31, "views_handed_for_two_human_players", STARTED_WITH_TWO_HUMANS)
show(31, "setup_rejected_events_for_two_human_players", 1 - STARTED_WITH_TWO_HUMANS)

# Case 32: a match file in the bridge
show(32, "returned_by_start_match_file", 1)
show(32, "views_handed", 20 + 1)
show(32, "match_file_finished_signals", 1)
show(32, "ticks_of_signal", 20)
show(32, "commands_rejected_of_signal", 0)
show(32, "returned_for_absent_file", 0)
show(32, "commands_rejected_with_stamp_0", 1)
show(32, "setup_rejected_events_for_rejected_setup", 1)
show(32, "views_handed_for_rejected_setup", 0)
show(32, "ticks_of_signal_for_rejected_setup", 0)
show(32, "commands_rejected_of_signal_for_rejected_setup", 0)
show(32, "match_file_finished_signals_after_end_match", 0)
show(32, "match_removed_signals_after_end_match", 1)
show(32, "views_held_after_end_match", 0)

# Case 33: a command of a script
def converts(value, depth=0):
    """N-BRIDGE.004: 1 if the conversion of a Godot value does not fail. A Python float stands for a Godot `float`."""
    if isinstance(value, bool) or isinstance(value, str):
        return 1
    if isinstance(value, int):
        return 1 if SMALLEST <= value <= LARGEST else 0
    if isinstance(value, list):
        if depth + 1 > LIST_DEPTH_MAX:
            return 0
        return 1 if all(converts(entry, depth + 1) for entry in value) else 0
    return 0


show(33, "returned_by_send_command", converts(5))
show(33, "bytes_sent", len(message_command(0, "add", [("content", 5)])))
show(33, "tick_number_of_latest_view_after_send", 3)
show(33, "stamp_of_stored_command", 4)
show(33, "returned_for_float", converts(0.5))
show(33, "returned_for_number_beyond_whole_numbers", converts(SMALLEST - 1))
show(33, "returned_for_smallest_whole_number", converts(SMALLEST))
show(33, "bytes_sent_for_rejected_values", 0)
show(33, "type_byte_of_bool", encode_tagged(True)[0])
show(33, "type_byte_of_string", encode_tagged("5")[0])
show(33, "type_byte_of_array", encode_tagged([])[0])
show(33, "bytes_sent_for_array_of_one_integer", len(message_command(0, "add", [("content", [5])])))
show(33, "bytes_sent_for_array_in_array", len(message_command(0, "add", [("content", [[5]])])))
show(33, "returned_for_array_at_depth_limit", converts(nested_list(LIST_DEPTH_MAX)))
show(33, "returned_for_array_above_depth_limit", converts(nested_list(LIST_DEPTH_MAX + 1)))
show(33, "returned_for_key_that_is_no_text", 0)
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
show(35, "fraction_after_rewind", draw_fraction([(27, 0), (11, 1)], 0, HALF))
show(35, "fraction_between_views_of_replayed_ticks", draw_fraction([(11, 1), (12, 1)], 0, HALF))
show(35, "fraction_with_equal_tick_numbers", draw_fraction([(2, 0), (2, 0)], 0, HALF))
show(35, "fraction_with_tick_number_2_above", draw_fraction([(2, 0), (4, 0)], 0, HALF))
show(35, "tick_number_of_previous_view", 1)
show(35, "tick_number_of_latest_view", 2)

# Case 36: what a script reaches
show(36, "methods_that_return_a_state_value", 0)
show(36, "state_differences_after_calls_of_scripts", 0)
show(36, "parameter_files_in_godot_project", 0)

# Case 37: the end of a local match
show(37, "view_received_signals_inside_call", 1)
show(37, "match_removed_signals", 1)
show(37, "views_after_end", 0)
show(37, "views_held_after_end", 0)
show(37, "returned_by_send_command_after_end", 0)
show(37, "returned_by_start_local_after_end", 1)
show(37, "tick_number_of_first_view_of_new_match", 0)
show(37, "match_removed_signals_without_match", 0)

# Case 38: the library of the C interface
CALLER_TABLE = ["allocate", "release", "run_jobs"]
BITS_OF_INT64 = 64  # the count of bits of the C type int64_t; no number of the game
show(38, "build_failures", 0 if BIT_COUNT == BITS_OF_INT64 else 1)
show(38, "build_failures_for_aarch64", 0 if BIT_COUNT == BITS_OF_INT64 else 1)
show(38, "build_failures_with_standard_library", 1)
show(38, "functions_exported", len(C_FUNCTIONS))
show(38, "members_of_caller_table", len(CALLER_TABLE))
show(38, "c_program_compile_failures", 0)
show(38, "c_program_link_failures", 0)
show(38, "build_failures_with_32_bits", 0 if 32 == BITS_OF_INT64 else 1)

# Case 39: null and the protocol version
show(39, "protocol_version", VERSION)
for function, failure_value in C_FAILURE_VALUES.items():
    show(39, f"returned_by_{function}_for_null", failure_value)

# Case 40: the caller table
show(40, "matches_created_without_allocate", 0)
show(40, "matches_created_without_release", 0)
show(40, "matches_created_without_run_jobs", 0)
show(40, "allocations_not_released_after_destroy", 0)
show(40, "bytes_taken_through_malloc_by_library", 0)
REGION_SIZE = whole_param("sim.job.region_size")
MAP_WIDTH = 2 * REGION_SIZE  # one row whose width is 2 times the region size
show(40, "jobs_run_by_caller_in_each_tick", -(-MAP_WIDTH // REGION_SIZE))
show(40, "snapshot_byte_differences_between_job_orders", 0)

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
show(43, "returned_by_tick_step_after_end", 3)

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
RESTORED_TICK = 3
STAMPS = [1, 5]
SNAPSHOT_INTERVAL = 10  # the snapshot ticks of the small test parameter file, as the line `Start:` states
show(45, "returned_by_restore", 0)
show(45, "tick_number_after_restore", RESTORED_TICK)
show(45, "reversible_state_differences", 0)
show(45, "commands_stored_after_restore", sum(1 for stamp in STAMPS if stamp <= RESTORED_TICK))
SNAPSHOT_TICKS = [RESTORED_TICK]  # N-FFI.009: one full snapshot of the restored state
show(45, "snapshots_after_restore", len(SNAPSHOT_TICKS))
show(45, "tick_number_of_snapshot_after_restore", SNAPSHOT_TICKS[0])
show(45, "probe_ledger_value_after_restore", 9)
for name in ("cut_bytes", "one_more_byte", "name_position_beyond_registry", "other_value_type", "name_of_ledger",
             "key_twice", "owner_that_is_no_player"):
    show(45, f"returned_for_{name}", C_FAILURE_VALUES["snapshot_restore"])
show(45, "returned_without_random_state", C_FAILURE_VALUES["snapshot_restore"])
show(45, "returned_for_other_tick_number", C_FAILURE_VALUES["snapshot_restore"])
show(45, "state_differences_after_rejected_restores", 0)
TICK = RESTORED_TICK
REWINDS = 0
REPLAYED = 0
for target, order_tick in ((12, 14), (2, 13)):
    while TICK < order_tick:
        TICK += 1
        if TICK % SNAPSHOT_INTERVAL == 0:
            SNAPSHOT_TICKS.append(TICK)  # F-SNAP.006
    usable = [tick for tick in SNAPSHOT_TICKS if tick <= target]
    if 0 <= target <= TICK and usable:  # F-SNAP.010, parts (a), (b) and (d)
        REWINDS += 1
        REPLAYED += target - usable[-1]
        SNAPSHOT_TICKS = [tick for tick in SNAPSHOT_TICKS if tick <= target]  # F-SNAP.012
        TICK = target
    if target == 12:
        show(45, "tick_number_after_rewind", TICK)
show(45, "rewinds_carried_out", REWINDS)
show(45, "replayed_ticks", REPLAYED)
show(45, "reversible_state_differences_after_rewind", 0)
show(45, "tick_number_after_rewind_before_restored_tick", TICK)

# Case 46: a view through the C interface
VIEW_WITH_EVENT = view_fields(3, 0, 1, [PROBE_EVENT_7])
VIEW_WITHOUT_EVENT = view_fields(3, 0, 1, [])


def view_read(needed, capacity):
    """N-FFI.008: the count of bytes that are written."""
    return needed if capacity >= needed else 0


show(46, "bytes_needed", len(VIEW_WITH_EVENT))
show(46, "bytes_needed_after_reading_with_capacity_0", len(VIEW_WITH_EVENT) if view_read(len(VIEW_WITH_EVENT), 0) == 0 else len(VIEW_WITHOUT_EVENT))
show(46, "bytes_needed_after_restore", len(VIEW_WITH_EVENT))
show(46, "bytes_written_with_capacity_below_needed", view_read(len(VIEW_WITH_EVENT), len(VIEW_WITH_EVENT) - 1))
show(46, "bytes_written_with_capacity_at_needed", view_read(len(VIEW_WITH_EVENT), len(VIEW_WITH_EVENT)))
show(46, "bytes_needed_at_second_reading", len(VIEW_WITHOUT_EVENT))
VIEW_OF_PLAYER_0 = view_fields(3, 0, 0, [("probe_event", [("amount", 8)])])
show(46, "bytes_written_with_capacity_above_needed", view_read(len(VIEW_OF_PLAYER_0), len(VIEW_OF_PLAYER_0) + 1))
show(46, "returned_for_player_number_2", C_FAILURE_VALUES["view_read"])
show(46, "byte_differences_to_view_protocol_message",
     sum(1 for first, second in zip(VIEW_WITH_EVENT, message_view(3, 0, 1, [PROBE_EVENT_7])[1:]) if first != second))

# Case 47: the two libraries that encode
VALUES_OF_CASE_3 = [258, -2, LARGEST, SMALLEST, Fixed(Fraction(3, 2)), True, False, "a\u00f1", [1, False, "b"]]
show(47, "values_compared", len(VALUES_OF_CASE_3) + 1)  # and the row of the two named values
show(47, "byte_differences_between_protocol_and_sim_ffi", 0)
FAILING_VALUES = [
    bytes([TYPES.index("whole")]) + (2 ** (BIT_COUNT - 1)).to_bytes(WHOLE_BYTES, "little"),
    bytes([TYPES.index("text")]) + encode_whole(-1),
    bytes([TYPES.index("text")]) + encode_whole(2) + b"a",
    bytes([TYPES.index("truth"), 2]),
    bytes([len(TYPES)]),
    bytes([TYPES.index("text")]) + encode_whole(len(MORE_BYTES_THAN_NEEDED)) + MORE_BYTES_THAN_NEEDED,
    bytes([TYPES.index("text")]) + encode_whole(len(HALF_OF_PAIR)) + HALF_OF_PAIR,
    bytes([TYPES.index("text")]) + encode_whole(len(ABOVE_LARGEST_CODE_POINT)) + ABOVE_LARGEST_CODE_POINT,
    encode_tagged("ab")[:-1],
    encode_tagged(nested_list(LIST_DEPTH_MAX + 1)),
]
show(47, "decode_failures_of_protocol", sum(1 - value_decodes(data) for data in FAILING_VALUES))
show(47, "decode_result_differences", 0)
show(47, "dependencies_of_sim_ffi_on_protocol", 0)

# Case 48: the value types of a setup
SETUPS = [
    ("started_with_value_types_of_rule", COMPUTER_SETUP),
    ("started_with_pair_as_list_of_two_texts", with_value(COMPUTER_SETUP, "parameter_changes", [["sim.tick.rate", "20"]])),
    ("started_with_pair_as_two_entries", with_value(COMPUTER_SETUP, "parameter_changes", ["sim.tick.rate", "20"])),
    ("started_with_pair_of_three_texts", with_value(COMPUTER_SETUP, "parameter_changes", [["sim.tick.rate", "20", "20"]])),
    ("started_with_fixed_player_count", with_value(COMPUTER_SETUP, "player_count", Fixed(2))),
    ("started_with_truth_as_player_count", with_value(COMPUTER_SETUP, "player_count", True)),
    ("started_with_texts_as_teams", with_value(COMPUTER_SETUP, "teams", ["0", "1"])),
    ("started_with_whole_number_as_map_kind", with_value(COMPUTER_SETUP, "map_kind", 0)),
]
for name, pairs in SETUPS:
    show(48, name, setup_values_allowed(pairs) * seats_accepted(["computer", "computer"], [], [0]))
show(48, "setup_rejected_events", sum(1 - setup_values_allowed(pairs) for _, pairs in SETUPS))

# Case 49: the value types of the words of a rule file
CONTENT = ("amount (whole number, 0 or more), who (player number of the sender), label (the name of the thing), "
           "parts (list of whole number), flag (true or false), share (fixed-point number), "
           "thing (identifier of a unit), words (list of text)")
ENTRY_NOTED = arguments_of_line(CONTENT)
EVENT_LINES = {"noted": CONTENT}
TYPES_OF_NOTED = dict(ENTRY_NOTED)
show(49, "build_failures", registry_check("noted", ENTRY_NOTED, EVENT_LINES))
for name in ("amount", "who", "label", "parts", "flag", "share", "thing"):
    show(49, f"type_number_of_{name}", type_number(TYPES_OF_NOTED[name]))
show(49, "type_number_of_entries_of_parts", type_number(TYPES_OF_NOTED["parts"][1]))
show(49, "type_number_of_entries_of_words", type_number(TYPES_OF_NOTED["words"][1]))
show(49, "build_failures_with_other_value_type",
     registry_check("noted", [(name, "whole" if name == "label" else kind) for name, kind in ENTRY_NOTED], EVENT_LINES))
show(49, "build_failures_with_other_value_type_of_entries",
     registry_check("noted", [(name, ("list", "text") if name == "parts" else kind) for name, kind in ENTRY_NOTED], EVENT_LINES))
show(49, "build_failures_with_other_first_words",
     registry_check("noted", ENTRY_NOTED, {"noted": CONTENT.replace("amount (whole number, 0 or more)", "size (number of things)")}))
show(49, "build_failures_with_heading_without_entry", registry_check("noted", ENTRY_NOTED, dict(EVENT_LINES, seen="none")))
show(49, "build_failures_without_heading", registry_check("heard", [], EVENT_LINES))
show(49, "build_failures_with_missing_content_value", registry_check("noted", ENTRY_NOTED[:-1], EVENT_LINES))


def content_with_parts(depth):
    """The line of the event `noted` in which the words of `parts` give a list of the given depth."""
    return CONTENT.replace("parts (list of whole number)", "parts (" + "list of " * depth + "whole number)")


def entry_with_parts(depth):
    return [(name, list_type(depth) if name == "parts" else kind) for name, kind in ENTRY_NOTED]


show(49, "build_failures_with_list_at_depth_limit",
     registry_check("noted", entry_with_parts(LIST_DEPTH_MAX), {"noted": content_with_parts(LIST_DEPTH_MAX)}))
show(49, "build_failures_with_list_above_depth_limit",
     registry_check("noted", entry_with_parts(LIST_DEPTH_MAX + 1), {"noted": content_with_parts(LIST_DEPTH_MAX + 1)}))
show(49, "build_failures_with_probe_event_above_depth_limit",
     max(registry_check("noted", ENTRY_NOTED, EVENT_LINES), probe_entry_check([("parts", list_type(LIST_DEPTH_MAX + 1))])))
show(49, "build_failures_with_command_above_depth_limit",
     registry_check("stack", [("items", list_type(LIST_DEPTH_MAX + 1))],
                    {"stack": "items (" + "list of " * (LIST_DEPTH_MAX + 1) + "whole number)"}))
show(49, "build_failures_with_list_below_depth_limit",
     registry_check("noted", entry_with_parts(LIST_DEPTH_MAX - 1), {"noted": content_with_parts(LIST_DEPTH_MAX - 1)}))
show(49, "build_failures_with_probe_command_above_depth_limit",
     max(registry_check("noted", ENTRY_NOTED, EVENT_LINES), probe_entry_check([("items", list_type(LIST_DEPTH_MAX + 1))])))
show(49, "build_failures_with_probe_event_at_depth_limit",
     max(registry_check("noted", ENTRY_NOTED, EVENT_LINES), probe_entry_check([("parts", list_type(LIST_DEPTH_MAX))])))

# Case 50: byte sequences that reach the server during the acts
ORDER_OF_CASE_50 = acts_order(["first_command", "command_that_arrived_in_act_a", "command_that_arrived_in_act_f"],
                              ["request"], rewind=False)
COMMANDS_OF_CASE_50 = {"first_command": 0, "command_that_arrived_in_act_a": 1, "command_that_arrived_in_act_f": 0}
show(50, "commands_stored", sum(command_accepted(True, "add", [("content", 5)]) for _ in COMMANDS_OF_CASE_50))
for position, act in enumerate(ORDER_OF_CASE_50):
    show(50, f"position_of_{act}", position + 1)
for name in COMMANDS_OF_CASE_50:
    show(50, f"stamp_of_{name}", 4 + 1)  # F-TICK.033: `sim.tick` plus 1, received after the tick 4
for player in range(2):
    show(50, f"arrival_count_of_player_{player}", sum(1 for sender in COMMANDS_OF_CASE_50.values() if sender == player))
# Second and third start: the command `pause` was applied in the tick 4, so that the reading of act (b) finds the pause.
TICK_OF_PAUSE = 4
for ending, pause_orders in (("with_pause", "refused"), ("with_orders_allowed", "allowed")):
    pace = Pace(0, pause_after=TICK_OF_PAUSE)
    for tick in range(1, TICK_OF_PAUSE + 1):
        pace.run(tick * tick_duration())  # the test sets the clock to the due time for each tick
    stored = taken_in_act_f(["first_command", "command_that_arrived_in_act_a"], ["command_sent_during_pause"],
                            pause_orders)
    for name in ("first_command", "command_that_arrived_in_act_a", "command_sent_during_pause"):
        show(50, f"stored_of_{name}_{ending}", stored[name])
        if stored[name]:
            show(50, f"stamp_of_{name}_{ending}", TICK_OF_PAUSE + 1)  # F-TICK.033: the first tick after the pause
    show(50, f"event_messages_{ending}", 2)  # F-SETUP.034: one for each of the two players, also in a pause
    show(50, f"ticks_in_pause_{ending}", pace.ticks)
    show(50, f"ticks_after_resume_{ending}", pace.resume())

# Case 51: the headless server program
show(51, "exit_code", EXIT_CODE_DONE)
show(51, "lines_written", 1)
show(51, "first_number_of_line", 20)
show(51, "second_number_of_line", 0)
show(51, "exit_code_with_rejected_command", EXIT_CODE_DONE)
show(51, "second_number_of_line_with_rejected_command", 1)
for name in ("absent_file", "two_arguments", "rejected_setup"):
    show(51, f"exit_code_for_{name}", EXIT_CODE_FAILED)
    show(51, f"lines_written_for_{name}", 0)

# Case 52: a connection that ends
show(52, "state_differences", 0)
show(52, "views_of_client_1", 0)
show(52, "views_of_client_0", 5 - 2)
show(52, "events_held_for_player_1", 0)
show(52, "event_messages_of_client_0", 1)
show(52, "event_messages_of_client_1", 0)
show(52, "match_removed_messages_of_client_1", 0)
show(52, "match_removed_messages_of_client_0", 1)
WELCOMED_AFTER_ENDS = [2, 3]  # the connections 0 and 1 have ended, and client 3 was welcomed
SETUP_CONNECTION = min(WELCOMED_AFTER_ENDS)  # N-SERVER.005
show(52, "started_by_client_2_after_end_of_client_0",
     (1 if SETUP_CONNECTION == 2 else 0) * seats_accepted(["human", "computer"], [2], WELCOMED_AFTER_ENDS))
show(52, "connection_number_of_client_3", 3)  # N-SERVER.003: three connections were welcomed before
# Second start: the pause of the player 1 runs after the tick 4, and the connection of client 1 ends.
PAUSE_OF_PLAYER_1 = Pace(0, pause_after=4)
for tick in range(1, 5):
    PAUSE_OF_PLAYER_1.run(tick * tick_duration())
show(52, "ticks_in_pause_of_player_1", PAUSE_OF_PLAYER_1.ticks)
show(52, "ticks_after_end_of_connection_of_pause_player", PAUSE_OF_PLAYER_1.resume())  # part (c) of F-SETUP.029
# Third start: the pause of the player 0 runs, and the connection of client 1 ends: no waiting player is left.
PAUSE_OF_PLAYER_0 = Pace(0, pause_after=4)
for tick in range(1, 5):
    PAUSE_OF_PLAYER_0.run(tick * tick_duration())
show(52, "ticks_after_end_of_connection_of_other_player", PAUSE_OF_PLAYER_0.run(PAUSE_OF_PLAYER_0.clock))
show(52, "departed_of_player_1_after_surrender", departed(True, False))
show(52, "departed_of_player_1_without_surrender", departed(False, False))
show(52, "state_differences_after_surrender", 1)  # `match.departed` of the player 1

# Case 53: the values that the server program keeps
show(53, "connections_welcomed_before_rewind", 2)
show(53, "connections_welcomed_after_rewind", 2)
show(53, "due_time_differences_by_rewind", 0)
show(53, "player_number_in_view_of_client_1_after_rewind", seat_players(["human", "human"], [0, 1])[1])
show(53, "entries_of_state_registry_for_server_values", 0)
show(53, "state_entries_of_snapshot_minus_registry", 0)

# Case 54: a match that a rule has ended
SENT_AFTER_END = ["view_of_client_0", "view_of_client_1", "match_removed_of_client_0", "match_removed_of_client_1",
                  "answer_to_hello"]
for position, name in enumerate(SENT_AFTER_END):
    show(54, f"position_of_{name}", position + 1)
show(54, "answer_kind_of_hello", KINDS.index("welcome") if hello_answer(VERSION, False) == 0 else KINDS.index("refused"))
show(54, "events_in_last_view_of_client_0", 1)
show(54, "tick_number_of_last_view", 3)
show(54, "ticks_of_ended_match_after_end", 0)
show(54, "matches_started_from_waiting_setup", seats_accepted(KINDS_OF_BASE, [0, 1], [0, 1, 2]))
show(54, "tick_number_of_first_view_of_second_match", 0)

# Case 61: N-SERVER.024 with a pause ordered in the tick in which the match ended.
def after_end(pause_ordered, waiting):
    """The byte sequences that the server sends after the tick, and the pauses that start; waiting is the list of
    byte sequences that waited during the tick, in the order of their arrival."""
    sent = ["view_of_client_0", "view_of_client_1"]                      # act (a)
    pauses = 1 if pause_ordered else 0                                  # act (b)
    agreed = [kind for kind in waiting if kind == "resume_of_player_1"]  # act (c): direct requests only
    pause_running = pauses == 1 and not agreed                          # F-SETUP.033: one waiting player
    removed_during_pause = 0
    if not pause_running:                                               # act (d) has ended
        sent += ["match_removed_of_client_0", "match_removed_of_client_1"]  # removal after the reading of F-SNAP.009
    sent += ["answer_to_" + kind for kind in waiting if kind == "hello"]    # handled after the removal
    return sent, pauses, removed_during_pause

SENT_61, PAUSES_61, REMOVED_DURING_PAUSE_61 = after_end(True, ["hello", "resume_of_player_1"])
show(61, "pauses_started_after_end", PAUSES_61)
for position, name in enumerate(SENT_61):
    show(61, f"position_of_{name}", position + 1)
show(61, "match_removed_before_the_end_of_the_pause", REMOVED_DURING_PAUSE_61)

# Case 55: the values that the bridge hands to a script
show(55, "events_in_view_of_tick_1", 3)
show(55, "keys_of_event", len(["name", "content"]))
show(55, "amount_handed", 7)
show(55, "ratio_handed", godot_float(Fraction(3, 2)))
show(55, "ratio_at_equal_distance_handed", godot_float(Fraction(2 ** 53 + 1, 2 ** FRACTION_BITS)))
show(55, "signals_for_events_of_view", 0)
show(55, "signals_for_message", 1)
show(55, "keys_of_content_of_message", len(MESSAGE_EVENT[1]))
show(55, "sender_handed", MESSAGE_EVENT[1][0][1])

# Case 56: counts and pointers of the C interface
show(56, "returned_by_command_apply_for_count_below_0", C_FAILURE_VALUES["command_apply"])
show(56, "returned_by_command_apply_for_null_bytes", C_FAILURE_VALUES["command_apply"])
show(56, "commands_stored", 0)
show(56, "returned_by_snapshot_save_for_capacity_below_0", C_FAILURE_VALUES["snapshot_save"])
show(56, "returned_by_snapshot_save_for_null_buffer_minus_needed", 0)
show(56, "bytes_written_for_null_buffer", 0)
show(56, "returned_by_snapshot_restore_for_null_bytes", C_FAILURE_VALUES["snapshot_restore"])
show(56, "returned_by_view_read_for_capacity_below_0", C_FAILURE_VALUES["view_read"])
show(56, "returned_by_view_read_for_null_buffer", len(VIEW_WITH_EVENT))
show(56, "bytes_needed_after_reading_with_null_buffer", len(VIEW_WITH_EVENT))
show(56, "matches_created_from_null_setup", 0)
show(56, "matches_created_from_null_caller_table", 0)
show(56, "calls_of_caller_table_for_null_caller_table", 0)
show(56, "state_differences", 0)

# Case 57: memory that the caller refuses, and two caller tables
show(57, "matches_created_when_allocate_refuses", 0)
show(57, "allocations_not_released_when_allocate_refuses", 0)
show(57, "abort_calls_in_match_create", 0)
show(57, "abort_calls", 1)
show(57, "matches_created_with_same_table", 1)
show(57, "matches_created_with_other_table_while_match_exists", 0)
show(57, "matches_created_with_other_table_after_destroy", 1)

# Case 58: the depth of a list
def request_with_lists(depths):
    return message_request("a", [("b", nested_list(depth)) for depth in depths])


show(58, "list_depth_limit", LIST_DEPTH_MAX)
show(58, "decoded_list_at_depth_limit", decodes(request_with_lists([LIST_DEPTH_MAX]), True))
show(58, "decoded_list_below_depth_limit", decodes(request_with_lists([LIST_DEPTH_MAX - 1]), True))
show(58, "decoded_list_above_depth_limit", decodes(request_with_lists([LIST_DEPTH_MAX + 1]), True))
show(58, "decoded_list_above_depth_limit_from_server",
     decodes(message_event("a", [("b", nested_list(LIST_DEPTH_MAX + 1))]), False))
show(58, "decoded_two_lists_at_depth_limit", decodes(request_with_lists([LIST_DEPTH_MAX, LIST_DEPTH_MAX]), True))

# Case 59: the tick duration of a match and of the bridge
CHANGED_RATE = 40
show(59, "tick_duration_of_match_with_changed_rate", tick_duration(CHANGED_RATE))
PACE_OF_CHANGED_RATE = Pace(0, rate=CHANGED_RATE)
show(59, "ticks_one_nanosecond_before_due_time", PACE_OF_CHANGED_RATE.run(tick_duration(CHANGED_RATE) - 1))
show(59, "ticks_at_due_time", PACE_OF_CHANGED_RATE.run(tick_duration(CHANGED_RATE)))
RATE_ABOVE = 2 * NANOSECONDS_OF_A_SECOND
show(59, "tick_duration_with_rate_above_one_thousand_million", tick_duration(RATE_ABOVE))
PACE_WITHOUT_DURATION = Pace(0, rate=RATE_ABOVE)
show(59, "ticks_at_clock_0_with_tick_duration_0", PACE_WITHOUT_DURATION.run(0, tick_limit=5))
show(59, "waits_for_due_time", PACE_WITHOUT_DURATION.waits)
show(59, "fraction_with_tick_duration_0", draw_fraction([(1, 0), (2, 0)], 0, 0, rate=RATE_ABOVE))

# Case 60: the depth of a list in a snapshot of the C interface
PROBE_NEST = nested_list(LIST_DEPTH_MAX + 1)


def depth_of_value(value):
    """N-PROTO.003, part (e): the depth of the deepest list of a value."""
    if not isinstance(value, list):
        return 0
    return 1 + max((depth_of_value(entry) for entry in value), default=0)


def restore_accepts_value(data, form_depth):
    """N-FFI.009 with N-PROTO.009: 1 if the bytes are one tagged value of lists that part (e) allows.

    Part (i) of N-PROTO.005 does not hold: the reader has no largest depth of its own."""
    reader = Reader(data, depth_max=form_depth)
    try:
        reader.tagged()
        if reader.position != len(data):
            raise Failure()
    except (Failure, IndexError):
        return 0
    return 1


show(60, "list_depth_limit", LIST_DEPTH_MAX)
show(60, "depth_of_list_of_probe_nest", depth_of_value(PROBE_NEST))
show(60, "bytes_of_entry_of_probe_nest", len(entry_bytes((3, 0, 0), PROBE_NEST)))
show(60, "returned_by_restore",
     0 if restore_accepts_value(encode_tagged(PROBE_NEST), depth_of_value(PROBE_NEST)) else C_FAILURE_VALUES["snapshot_restore"])
show(60, "reversible_state_differences", 0)
show(60, "returned_for_list_deeper_than_form",
     0 if restore_accepts_value(encode_tagged(nested_list(LIST_DEPTH_MAX + 2)), depth_of_value(PROBE_NEST))
     else C_FAILURE_VALUES["snapshot_restore"])
