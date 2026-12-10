# N1 Protocol, match server, bridge and C interface

## 1. Header

- Systems: `N-PROTO`, `N-SERVER`, `N-BRIDGE`, `N-FFI`
- GDD sections: §19.3, §19.6, §19.8
- Needs: F1-numbers-time-jobs.md, F2-state-snapshots.md, F3-parameters-match-setup.md
- Status: draft
- Version: 1

## 2. Function

A match is computed by one server, and the game of each player is a client of that server. The client sends the orders of its player to the server as commands and receives a view: the part of the world that its player sees. A client never receives the rest of the world, so a changed client cannot show hidden units. The client does not compute an outcome ahead of the server: it draws the last two views and moves between them, and an order takes effect when the server has applied it. A match of one person and a match that one game hosts run the same server inside the game, through the bridge, which is the part that connects the server to what Godot draws. A second, small interface in the language C keeps the way to consoles open. Every later rule file adds its orders to the list of commands that the server accepts.

## 3. Coverage of the GDD

| GDD section | Sentence | Stated by |
|---|---|---|
| §19.3 | The repository holds one Rust workspace and one Godot project: | Other file: `A1-automated-build.md` states the parts of the repository that the automated build builds (A-CI.004) and the dependencies among them that it checks (A-CI.032) |
| §19.3 | `crates/sim` Rust library, no standard library | N-PROTO.001 |
| §19.3 | `crates/protocol` Rust library, no standard library | N-PROTO.001, N-PROTO.002, N-PROTO.003, N-PROTO.004, N-PROTO.005, N-PROTO.006, N-PROTO.007, N-PROTO.008 |
| §19.3 | `crates/server` Rust program | N-SERVER.001, N-SERVER.002, N-SERVER.003, N-SERVER.004, N-SERVER.005, N-SERVER.006, N-SERVER.007, N-SERVER.008, N-SERVER.009, N-SERVER.010, N-SERVER.011, N-SERVER.012, N-SERVER.013, N-SERVER.014, N-SERVER.016, N-SERVER.017 |
| §19.3 | `crates/godot-bridge` Rust library loaded by Godot | N-BRIDGE.001, N-BRIDGE.002, N-BRIDGE.003, N-BRIDGE.004, N-BRIDGE.005, N-BRIDGE.008 |
| §19.3 | `crates/sim-ffi` Rust library with a C interface | N-FFI.001, N-FFI.002, N-FFI.004, N-FFI.005, N-FFI.006, N-FFI.007, N-FFI.008, N-FFI.009 |
| §19.3 | `godot/` Godot project | N-BRIDGE.001, N-BRIDGE.005, N-BRIDGE.007 |
| §19.3 | The simulation needs no standard library. | N-PROTO.001 |
| §19.3 | Rust's standard library is the part of Rust that calls | Explanation: defines a term of the language Rust; no rule follows from it |
| §19.3 | `crates/sim` is written without it. | N-PROTO.001 |
| §19.3 | Rust calls such code `no_std`: it uses only the core | Explanation: names the kind of code; the rule is N-PROTO.001 |
| §19.3 | This costs little, because a deterministic simulation must not read | Other file: `F1-numbers-time-jobs.md` states that the rules read no clock, no random source of the operating system and no file (F-TICK.031) |
| §19.3 | The library gets each of the four things it would otherwise | Explanation: introduces the list of four items that follows |
| §19.3 | Memory: the program that embeds the library supplies the allocator. | N-SERVER.018, N-FFI.003 |
| §19.3 | Time: the simulation counts ticks (§19.4) and never reads a clock. | Other file: `F1-numbers-time-jobs.md` states the tick and the game time (F-TICK.001, F-TICK.002) |
| §19.3 | Randomness: a seeded random generator whose state is part of | N-SERVER.007, N-SERVER.019 |
| §19.3 | Parallel work: the simulation splits a tick's work into independent jobs | N-SERVER.018, N-FFI.003 |
| §19.3 | Consequence: `crates/sim` compiles for any processor that Rust's compiler supports | Explanation: follows from N-PROTO.001; N-FFI.001 states the build for a processor with no operating system |
| §19.3 | Godot scripts hold no rules. | N-BRIDGE.007 |
| §19.3 | GDScript, Godot's own scripting language, is used for scene logic: | Explanation: describes what the scripts of the Godot project do; N-BRIDGE.007 states what they cannot reach |
| §19.3 | Any number that decides an outcome — a range, a cost, | N-BRIDGE.007 |
| §19.3 | Consequence: a balance change is a change to Rust code and | Explanation: follows from N-BRIDGE.007 |
| §19.6 | The server is the only authority (§19.1). | N-SERVER.001 |
| §19.6 | Each client sends commands and receives a view: the part | N-PROTO.004, N-PROTO.008, N-SERVER.009, N-SERVER.014 |
| §19.6 | A client never receives the full world. | N-SERVER.015, N-SERVER.019 |
| §19.6 | Consequence: a modified client cannot reveal hidden units, soldiers inside | Explanation: follows from N-SERVER.015 |
| §19.6 | A design where each client runs the full simulation from | Explanation: gives the reason for N-SERVER.001 and N-SERVER.015 by naming the design that is not used |
| §19.6 | The client does not predict outcomes ahead of the server. | N-BRIDGE.004 |
| §19.6 | It draws the last two views it received and moves | N-BRIDGE.005, N-BRIDGE.006, N-BRIDGE.004, N-SERVER.013 |
| §19.6 | In a real-time strategy game, a delay of about 0.1 | Explanation: gives the reason why the delay of N-BRIDGE.004 is accepted; no program reads the number |
| §19.6 | Single-player and local matches run the same server inside the | N-SERVER.001, N-SERVER.002, N-BRIDGE.002 |
| §19.6 | The network library and the online platform services (matchmaking, accounts) | Other file: `N3-network-online-services.md` states the network transport, the network library and the online services |
| §19.8 | Windows, macOS, Linux Godot export with `godot-bridge` | N-BRIDGE.001 |
| §19.8 | PlayStation, Xbox, Switch Port by a Godot console porting | Explanation: names a port that a porting company makes under a licence; N-FFI.001 states what the repository keeps ready for it |
| §19.8 | Web, Android, iOS — Not targets. | Explanation: names the platforms for which nothing is built; N-BRIDGE.001 and N-FFI.001 list every build |
| §19.8 | godot-rust support there is experimental. | Explanation: gives the reason for the row |
| §19.8 | Consoles. Console development tools are confidential, so whether godot-rust | Explanation: states what cannot be checked without a licence; no program does anything for it |
| §19.8 | The two possible obstacles and their answers: | Explanation: introduces the list of two items that follows |
| §19.8 | Rust's standard library may not exist for a console. | Explanation: names the obstacle that N-PROTO.001 and N-FFI.001 answer |
| §19.8 | `crates/sim` does not use it (§19.3). | N-PROTO.001 |
| §19.8 | It needs only Rust's compiler to produce code for the | N-FFI.001 |
| §19.8 | The networking in `crates/server` does use the standard library and | N-SERVER.002 |
| §19.8 | A console may not load libraries at runtime, and godot-rust | Explanation: names the obstacle that N-FFI.001 answers; N-BRIDGE.001 states that Godot loads the bridge at runtime |
| §19.8 | The answer is `crates/sim-ffi`: it is compiled into a static | N-FFI.001, N-FFI.002 |
| §19.8 | A module is compiled into the engine itself, and console | Explanation: describes how a porting company builds Godot; the repository holds no module |
| §19.8 | Two checks remain that only a licensed porting company can | Explanation: names work of a console port, which is no part of the repository |
| §19.8 | If Rust proved impossible on one console, only `crates/sim` would | Explanation: follows from N-PROTO.001, N-SERVER.001 and N-BRIDGE.007: no other part holds a rule of the game |
| §19.8 | Web, Android and iOS remain possible later by the same | Explanation: names a later possibility; nothing is built for these platforms |

## 4. State

This file stores no value.

## 5. Rules

### N-PROTO.001

The libraries `crates/sim` and `crates/protocol` are written without the standard library of Rust: the source text of each declares `no_std`, and each depends only on libraries that declare the same. `crates/protocol` depends on `crates/sim` and on no other part of the repository. The checks are those of A-CI.021 and A-CI.032. `crates/protocol` holds the kinds of protocol message (N-PROTO.002) and the functions that encode and decode a protocol message (N-PROTO.004, N-PROTO.005, N-PROTO.008). The functions that encode and decode a value (N-PROTO.003) are functions of `crates/sim`, and `crates/protocol` calls them, because `crates/sim-ffi` depends on `crates/sim` alone and hands out the same bytes (N-FFI.005, N-FFI.007, N-FFI.008). No other part of the repository encodes or decodes a protocol message or a value in another way.

Origin: GDD §19.3

### N-PROTO.002

A protocol message is one byte sequence that a client and a server exchange. There are exactly these kinds of protocol message, and the kind number of a kind is its position in this list, counted from 0: `hello`, `setup`, `command`, `request`, `welcome`, `refused`, `view`, `event`, `match_removed`. A client sends the kinds `hello`, `setup`, `command` and `request`, and a server sends the other kinds. A transport (N-SERVER.002) hands over each protocol message whole, and the protocol messages of one connection in the order in which they were sent.

Origin: GDD §19.3

### N-PROTO.003

A value is encoded as bytes in one of these ways. (a) A whole number (F-FIX.001) is encoded as param:sim.number.bit_count bits in bytes of eight bits each: the number in two's complement, the byte with the lowest bits first. (b) A fixed-point number is encoded as its raw value (F-FIX.002), as part (a) states. (c) A value that is true or false is encoded as one byte, which holds 1 for true and 0 for false. (d) A text is encoded as the count of its bytes, as part (a) states, followed by its bytes in the Unicode transformation format with units of eight bits. A name is a text. (e) A list is encoded as the count of its entries, as part (a) states, followed by its entries in their order, each as a tagged value. (f) A tagged value is one byte that holds the type number of the value, followed by the value. The value types are `whole`, `fixed`, `truth`, `text` and `list`, for the parts (a) to (e) in this order, and the type number of a value type is its position in this list, counted from 0. (g) A row of named values is encoded as the count of the named values, as part (a) states, followed by the named values in their order; a named value is a name, as part (d) states, followed by a tagged value. Equal values have equal bytes. The build fails and produces no program if param:sim.number.bit_count is not a whole multiple of eight.

Origin: GDD §19.3

### N-PROTO.004

A protocol message is encoded as one byte that holds its kind number (N-PROTO.002), followed by the fields of its kind, in the order in which this rule and N-PROTO.008 name them, each encoded as N-PROTO.003 states. The fields of the kinds that a client sends are these. `hello`: the protocol version of the client, a whole number. `setup`: the setup values, a row of named values; then the count of seats, a whole number; then the seats, each a whole number (N-SERVER.006). `command`: the rewind count that the client holds (N-BRIDGE.004), a whole number; then the name of the command, a text; then the arguments, a row of named values. `request`: the name of the direct request (F-SETUP.032), a text; then the arguments, a row of named values. A protocol message has the same bytes on every transport (N-SERVER.002).

Origin: GDD §19.3

### N-PROTO.008

The fields of the kinds of protocol message that a server sends are these, encoded as N-PROTO.004 states. `welcome`: the connection number, a whole number. `refused`: the reason, a text that is `version` or `match_exists`. `view`: the fields of a view, which are the tick number, the rewind count and the player number, each a whole number; then the count of events, a whole number, followed by the events in their order; then the count of view entries, a whole number, followed by the view entries. `event`: one event. `match_removed`: no field. An event is encoded as its name, a text, followed by its content, a row of named values under the names and in the order in which the line `Content:` of the event names them in its rule file. The form of a view entry is stated by `N2-player-views.md`; a program that holds no rule of that file sends the count 0 and no view entry.

Origin: GDD §19.3

### N-PROTO.005

Decoding a byte sequence gives a protocol message, or it fails. It fails in each of these cases and in no other. (a) The byte sequence is empty, or its first byte holds a number that is no kind number. (b) The byte sequence ends before the last field of the kind ends, or bytes follow the last field. (c) The bits of a whole number are the bits of the number that lies 1 below the smallest whole number. (d) A count is below 0 or above the count of bytes that follow it in the byte sequence. (e) The byte of a value that is true or false holds a number above 1. (f) The bytes of a text are not in the format that part (d) of N-PROTO.003 names. (g) The first byte of a tagged value holds a number that is no type number. (h) A client sent the byte sequence, and it holds more than param:protocol.message.client_byte_count_max bytes; such a byte sequence is not read further. Decoding the bytes that encoding gave for a protocol message returns that protocol message. The rule needs param:protocol.message.client_byte_count_max as a whole number (F-FIX.021); with a value below 1, decoding fails for every byte sequence of a client.

Origin: GDD §19.3

### N-PROTO.006

The program holds a command registry: one entry for each kind of command that the simulation applies, with the name of the command and its arguments in their order, each argument with its name and its value type (N-PROTO.003). The build reads the section "Commands and events" of every rule file in the directory `spec` of the repository: from each heading that starts with `Command:` the name of the command, and from the line `Arguments:` below it the names of the arguments in their order. The name of an argument is the word that stands directly before an opening bracket that lies inside no other bracket, and a line that holds `none` names no argument. The build fails and produces no program if an entry of the command registry has a name that no such heading holds, or if the names of its arguments differ from the names of that line in their count, their spelling or their order. A heading whose name has no entry does not stop the build: the program then holds no command of that name. A probe command of a test build (A-CI.041) is an entry that no heading holds, and the check leaves it out. A direct request (F-SETUP.032) has no entry.

Origin: GDD §19.3

### N-PROTO.007

The `text` of a direct request `message` (F-SETUP.034) has the form that F-SETUP.037 names if all of these hold: its tagged value has the value type `text`; the count of its characters is not below 1; and the count of its characters is not above param:message.text.character_count_max. A character is one code point of the text. Every other value does not have the form. The rule needs param:message.text.character_count_max as a whole number (F-FIX.021); with a value below 1, no text has the form.

Origin: GDD §5.8
Question: Q-N1-001

### N-SERVER.001

The match server is the library `crates/server`. It holds the world state of a match, has the rules of the library `crates/sim` evaluated and is the only program that changes a state value of the match. A client holds no state value: it holds the protocol messages that the server sent to it. The headless server program and the in-process server of the bridge (N-BRIDGE.002) are this one library, built from the same source text. For the same setup and the same commands with the same stamps, player numbers and arrival numbers, both send the same bytes in every `view` protocol message.

Origin: GDD §19.6

### N-SERVER.002

The server reaches clients only through a transport: the part of a program that hands the server the byte sequences of each connection and takes from the server the byte sequences for each connection. A connection is one path between the server and one client. There are two transports. The in-process transport is part of `crates/godot-bridge` and has one connection, to the bridge of the same game process (N-BRIDGE.002). The network transport, the network library that it uses, the use of both transports by one server and the moments at which a connection of the network transport starts and ends are stated by `N3-network-online-services.md`; no other part of `crates/server` uses the networking of the standard library. The server program is started in one of the two ways of F-SETUP.036. (a) With clients: the headless server program on the network transport, or the in-process server on the in-process transport (N-BRIDGE.002). (b) Without clients: the headless server program receives the path of a match file as its one argument and computes the match file as A-CI.043 states, with no transport; or the in-process server computes a match file for the bridge (N-BRIDGE.003). A server that is started without clients sends no protocol message and accepts none, with one exception: the in-process server sends the bridge the `view` protocol messages of the player with the player number 0, at the moments and with the fields that N-SERVER.014 states for a seat.

Origin: GDD §19.3

### N-SERVER.003

When the server handles a `hello` protocol message of a connection that is not welcomed, it answers on that connection with one protocol message. (a) If the protocol version of the `hello` differs from param:protocol.version.number, the answer is `refused` with the reason `version`. (b) Otherwise, if a match exists (F-SETUP.039), the answer is `refused` with the reason `match_exists`. (c) Otherwise the answer is `welcome` with the connection number, and the connection is welcomed from this moment until it ends. The connection number is the count of connections that the server program has welcomed before, since it was started. A refused connection stays open and is not welcomed, and a later `hello` of it is handled by this rule again. The connections that a server welcomes while a match exists, for a person who watches a match or who comes back to it, are stated by `A3-saving-recordings-spectators.md`; this rule welcomes none. The server program holds the welcomed connections with their connection numbers outside the library `crates/sim`: they are no state value, no snapshot holds them, and neither a rewind nor the removal of a match (N-SERVER.017) changes them. The rule needs param:protocol.version.number as a whole number (F-FIX.021).

Origin: GDD §19.3

### N-SERVER.004

The server rejects a byte sequence that a connection hands it in each of these cases. (a) Decoding fails (N-PROTO.005). (b) The protocol message is of a kind that a server sends (N-PROTO.002). (c) The connection is not welcomed, and the kind is not `hello`. (d) The connection is welcomed, and the kind is `hello`. For a rejected byte sequence the server sends no protocol message, stores nothing, reports no event and changes no state value, and the connection stays as it is. The server checks the cases at the moment at which it handles the byte sequence (N-SERVER.012).

Origin: GDD §19.6

### N-SERVER.005

The server accepts a `setup` protocol message only from the connection with the connection number 0. For a `setup` of another welcomed connection, the server hands nothing to match setup and reports the event `setup_rejected` once to that connection (N-SERVER.016).

Origin: GDD §19.3
Question: Q-N1-002

### N-SERVER.006

A seat is the tie of one human player of a match to one connection. For a `setup` that N-SERVER.005 accepts, the server checks the seats before it forms the seed (N-SERVER.007). The count of human entries is the count of entries of the setup value `player_kinds` that are the text `human`; it is 0 if the row of named values holds no value of that name, holds several, or holds one that is no list. The check fails if the count of seats differs from the count of human entries, if a seat is not the connection number of a connection that is welcomed at this moment, or if two seats are equal. If the check fails, the server hands nothing to match setup and reports the event `setup_rejected` once to the connection that sent the `setup` (N-SERVER.016).

Origin: GDD §19.3

### N-SERVER.007

For a `setup` whose seats N-SERVER.006 accepts, the server makes these acts in this order. (a) If the row of named values holds a value under the name `seed`, the server hands nothing to match setup and reports the event `setup_rejected` once to the connection that sent the `setup` (N-SERVER.016); act (b) is then not made. (b) The server takes from the random source of the operating system as many bytes as the bytes of one whole number (N-PROTO.003), reads them as a number without sign with the first byte as the lowest bits, and forms the seed as the remainder of that number divided by two to the power (param:sim.number.bit_count minus 1). It adds the seed to the end of the row under the name `seed`, as a `whole` value, and hands the row to match setup as the setup (F-SETUP.001), at this moment (F-SETUP.002). The random source is read outside the library `crates/sim`. A setup of a match file names its seed, and this rule does not hold for it.

Origin: GDD §19.3
Question: Q-F3-014

### N-SERVER.008

When match setup has ended for a setup of N-SERVER.007 without rejecting it, the server sets the seat table: the seat at the position k of the `setup`, counted from 0, ties its connection to the human player that has the position k among the human players in ascending order of their player numbers (F-SETUP.007). The connection that the seat table names for a player is the client of that player in the sense of F-TICK.033, F-TICK.006, F-SETUP.033 and F-SETUP.034. The server program holds the seat table outside the library `crates/sim`: it is no state value, no snapshot holds it, and a rewind does not change it. It does not change while the match exists, and the removal of the match empties it (N-SERVER.017). Directly after the seat table is set, the server sends the first views (N-SERVER.014).

Origin: GDD §19.6

### N-SERVER.009

When the server receives a `command` protocol message (F-TICK.034, N-SERVER.012), it rejects the command in each of these cases. (a) The seat table names no player for the connection. (b) The command registry (N-PROTO.006) holds no entry under the name of the command. (c) The arguments differ from the arguments of that entry: in their count, in the name of the argument at a position, or in the value type of the argument at a position. For a rejected command the server does not add a command to `command.stored`, `command.arrival_count` does not change, the simulation applies nothing, and no state value changes. A command that neither this rule nor N-SERVER.010 rejects is a command of the client of the player that the seat table names, and the server receives it as F-TICK.033, F-TICK.006 and F-TICK.005 state; its content is the name and the values of the arguments. F-SETUP.030, F-SETUP.040 and part (a) of F-SNAP.021 reject a command at the same moment, each under its own condition. A command that one of these rules, this rule or N-SERVER.010 rejects is rejected, whichever of them is checked first, because each of them changes nothing.

Origin: GDD §19.6

### N-SERVER.010

When the server receives a `command` protocol message that N-SERVER.009 does not reject, it compares the rewind count of the protocol message with the count of pairs that `snapshot.rewinds` holds at this moment. If the two differ, the server rejects the command, with the effects that N-SERVER.009 states for a rejected command. A client holds the rewind count of the last view that it received (N-BRIDGE.004), so a command that a client sent before it received the first view after a rewind is rejected.

Origin: GDD §19.6
Question: Q-F2-003

### N-SERVER.011

A `request` protocol message of a connection for which the seat table names a player is a direct request (F-SETUP.032) of that player: its name is the name of the protocol message, and its arguments are the named values of the protocol message. The server handles it at the moments that F-SETUP.032 and N-SERVER.012 state, and F-SETUP.037 states the direct requests that it rejects. For F-SETUP.037, an argument whose name stands more than once in the row is a further argument, and the `recipients` is the name `all` or the name `team` only if its tagged value has the value type `text`. The server rejects a `request` of a connection for which the seat table names no player, with the effects that F-SETUP.037 states for a rejected direct request.

Origin: GDD §19.6

### N-SERVER.012

After `step_snapshot` of a tick that is not a replayed tick has ended, the server makes these acts in this order, each completely before the next, before `step_commands` of the next tick starts. (a) The reading of F-SNAP.009, with the rewind that it carries out. (b) It takes the waiting `command` protocol messages one after another, in the order in which they reached the server (F-TICK.034, F-SNAP.021, N-SERVER.009, N-SERVER.010). (c) It sends the views (N-SERVER.014). (d) The reading of F-SETUP.028. (e) It handles every other waiting byte sequence, in the order in which they reached the server: a `request` (F-SETUP.032, N-SERVER.011), a `hello` (N-SERVER.003), a `setup` (N-SERVER.005) and a byte sequence that N-SERVER.004 rejects; a byte sequence that reaches the server during this act is handled in this act, after the last waiting one. It then carries out a removal of the match that was ordered (N-SERVER.017). (f) While the match is paused (F-SETUP.028), it waits for the end of the pause (F-SETUP.029). (g) It waits for the due time (N-SERVER.013). A byte sequence that reaches the server from the start of `step_commands` of a tick to the end of act (d) after that tick waits. The server takes a waiting byte sequence in act (b) if decoding gives a `command` protocol message (N-PROTO.005) and the connection is welcomed, and in act (e) in every other case. A byte sequence that reaches the server during the acts (f) and (g), before the first tick of a match or while no match exists is handled at the moment at which it reaches the server. The server program holds the waiting byte sequences outside the library `crates/sim`: they are no state value, and no snapshot holds them.

Origin: GDD §19.3

### N-SERVER.013

A server that is started with clients holds a due time: a whole number of nanoseconds of the clock that F-SETUP.029 names. The tick duration is the whole quotient (F-FIX.008) of one thousand million, which is the count of nanoseconds of one second, and param:sim.tick.rate. When the seat table of a match is set (N-SERVER.008), the due time becomes the reading of the clock plus the tick duration. Before `step_commands` of the first tick of the match starts, the server waits as in act (g). In act (g) of N-SERVER.012 the server waits until the reading of the clock is not below the due time; it does not wait if the reading is not below the due time already. Directly before `step_commands` of the next tick starts, the due time changes: if the reading of the clock minus the due time is above the tick duration, the due time becomes the reading plus the tick duration; otherwise the due time rises by the tick duration. When a pause ends (F-SETUP.029), the due time becomes the reading of the clock at that moment, so that act (g) does not wait. The server program holds the due time outside the library `crates/sim`: it is no state value, no rule of the simulation reads it, and a rewind does not change it. A server that is started without clients holds no due time and does not wait in act (g) (F-SETUP.036, A-CI.043). The rule needs param:sim.tick.rate as a whole number (F-FIX.021); F-TICK.035 excludes a value below 1.

Origin: GDD §19.6

### N-SERVER.014

The server sends views at two moments: directly after the seat table is set (N-SERVER.008), and in act (c) of N-SERVER.012 after every tick that is not a replayed tick. At each of these moments it sends one `view` protocol message to the connection of each seat, in ascending order of the player numbers of the seats. The fields (N-PROTO.008) are: the tick number, which is `sim.tick` at this moment; the rewind count, which is the count of pairs that `snapshot.rewinds` holds at this moment; the player number of the seat; the events of the view event list of that player (N-SERVER.016), in the order of the list; and the view entries that `N2-player-views.md` states for that player. The server sends no view during a rewind, for a replayed tick or while the match is paused. After a tick whose rewind was carried out, the view of act (c) holds the tick number to which the rewind went and the events of the tick before the rewind.

Origin: GDD §19.6

### N-SERVER.015

A protocol message that the server sends to a connection holds nothing of the world state except what the fields of N-PROTO.008 name: the tick number, the rewind count, the player number, the events that were reported to the view of the player of that connection, and the view entries that `N2-player-views.md` states for that player. The server sends no snapshot, no command of `command.stored` or of `snapshot.discarded_commands`, no state entry as such, and no event that was reported to the view of another player. A connection for which the seat table names no player receives no `view` protocol message.

Origin: GDD §19.6

### N-SERVER.016

An event that is reported to the view of a player reaches the client of that player in one of two ways. (a) An event that a rule reports in a step of a tick is added to the end of the view event list of that player. The view event list of a player is a list that the server program holds outside the world state: it is no state value, and no snapshot holds it; it is empty when the seat table is set; the sending of a view to the player (N-SERVER.014) empties it; and in a replayed tick nothing is added to it (F-SNAP.022). (b) An event that the server reports outside a step (F-SETUP.034) is sent at the moment of the report, as one `event` protocol message, to the connection of the seat of that player. An event for a player without a seat is not sent and, in case (a), not added. The event `setup_rejected` (F-SETUP.003, N-SERVER.005, N-SERVER.006, N-SERVER.007) is sent at the moment of the report, as one `event` protocol message, to the connection that sent the `setup`; a program that handed the server a match file receives the report as the result of its call.

Origin: GDD §19.3

### N-SERVER.017

The server program removes a match when the program that holds the server orders the removal, and at no other moment: the bridge orders it as N-BRIDGE.008 states, and the headless server program orders it directly before it ends. An order that is given from the start of `step_commands` of a tick to the end of act (d) of N-SERVER.012 waits and is carried out at the end of act (e); every other order is carried out at once. The removal makes these acts in this order: the match no longer exists (F-SETUP.039); the server drops the world state of the match, its parameter set, the seat table, the view event lists and the due time; and the server sends one `match_removed` protocol message to every welcomed connection, in ascending order of the connection numbers. The welcomed connections stay welcomed with their connection numbers. If no match exists, the order changes nothing, and no protocol message is sent.

Origin: GDD §19.3

### N-SERVER.018

The program that holds the server is the embedding program of the simulation (F-JOBS.005). The headless server program and the game process with the bridge supply the allocator of the operating system to the library `crates/sim`, as the global allocator of the program. They run the jobs of a parallel rule on a thread count that equals the count of processors that the operating system reports when the server is started, and on one thread if the operating system reports no count or a count below 1. The thread count does not change while the server runs.

Origin: GDD §19.3

### N-SERVER.019

While a match exists (F-SETUP.039), no protocol message that the server sends holds the setup value `seed`, the value of `setup.seed`, the value of `random.state` or a number that a draw of F-TICK.024 gave.

Origin: GDD §19.3
Question: Q-F3-014

### N-BRIDGE.001

The bridge is the library `crates/godot-bridge`. It is built with the library godot-rust as a library that Godot loads at runtime, for Windows, for macOS and for Linux, and the Godot project `godot/` names it in the file `godot/undermine_time.gdextension`. It depends on `crates/protocol`, on `crates/server` and on godot-rust (A-CI.032). It registers exactly two classes in Godot: `MatchBridge`, a node, and `MatchView`, an object that holds the fields of one view (N-PROTO.008). `MatchBridge` has exactly these methods: `start_local`, `start_match_file`, `send_command`, `send_request`, `end_match`, `latest_view`, `previous_view` and `draw_fraction`; and exactly these signals: `view_received`, `event_received`, `match_removed` and `match_file_finished`. `MatchView` has no method that changes it, and it has these values for reading: `tick_number`, `rewind_count`, `player_number`, `events` and `entries`.

Origin: GDD §19.3

### N-BRIDGE.002

`start_local` has one argument: a dictionary of the setup values of F-SETUP.001 without `seed`, each under its name. The method first converts the dictionary as N-BRIDGE.004 states; if the conversion fails, or if the bridge holds a server that was started without clients (N-BRIDGE.003), it starts nothing, sends nothing and returns false. Otherwise, if the bridge holds no server, it starts the in-process server with clients (N-SERVER.002) on a thread of its own and sends a `hello` protocol message with param:protocol.version.number. It then sends one `setup` protocol message with the converted values, in the order of the dictionary, and with exactly one seat, the connection number 0, and returns true. The in-process server is the server of N-SERVER.001, and every protocol message between it and the bridge passes the in-process transport as the bytes of N-PROTO.004 and N-PROTO.008. If the server rejects the setup, the scripts learn it from the event `setup_rejected` (N-BRIDGE.005).

Origin: GDD §19.6

### N-BRIDGE.003

`start_match_file` has one argument, the path of a match file (A-CI.041). If the bridge holds a server, or if the match file cannot be read (A-CI.041), the method starts nothing and returns false. Otherwise it starts the in-process server without clients (N-SERVER.002) on a thread of its own, which computes the match file as A-CI.043 states, and returns true. In the first frame (N-BRIDGE.005) after that server has stopped (A-CI.043), the bridge emits the signal `match_file_finished` once, after the signals of every view that the server sent, with two whole numbers: the value of `sim.tick` at the stop, and the count of commands of the list that the server rejected. The bridge then holds no server.

Origin: GDD §19.3

### N-BRIDGE.004

`send_command` has two arguments: the name of a command, a text, and a dictionary of its arguments. `send_request` has the same two arguments for a direct request. Each converts the dictionary to a row of named values in the order of the dictionary: a key is the name and is a Godot text; a Godot integer becomes a `whole` value, a Godot boolean a `truth` value, a Godot text a `text` value, and a Godot array a `list` value whose entries are converted in the same way. The conversion fails if a key is no Godot text, if an integer is no whole number (F-FIX.001), or if a value is of another Godot type. If the conversion fails, or if the bridge holds no server that was started with clients, the method sends nothing and returns false. Otherwise it sends one `command` or one `request` protocol message and returns true. The rewind count of a `command` is the rewind count of the latest view (N-BRIDGE.005), and 0 if the bridge holds no view. The method changes no view that the bridge holds and hands the scripts nothing: the client predicts no outcome, and the scripts see the effect of a command first in the view of the tick of its stamp (F-TICK.033).

Origin: GDD §19.6

### N-BRIDGE.005

In every frame in which Godot processes the node `MatchBridge`, the bridge takes the byte sequences that the server has sent since the frame before, in the order in which the server sent them, and handles each completely before the next. For a `view`, the bridge makes a new `MatchView` from the fields, makes its latest view the previous view and the new one the latest view, stores the reading of the clock of this frame (N-BRIDGE.006) and emits `view_received` with the new view. For an `event`, it emits `event_received` with the name of the event and a dictionary of its content. For a `match_removed`, it emits `match_removed`. For a `welcome` and for a `refused`, it emits no signal. A byte sequence for which decoding fails (N-PROTO.005), or that is a protocol message of a kind that a client sends, is dropped: no signal is emitted, and the views that the bridge holds do not change. Each view and each event reaches the scripts exactly once.

Origin: GDD §19.3

### N-BRIDGE.006

The bridge holds at most two views, the previous view and the latest view (N-BRIDGE.005); `previous_view` and `latest_view` return them, or nothing where the bridge holds none. `draw_fraction` returns a ratio from 0 to 1 that tells a script where between the previous view and the latest view it draws. It returns 1 if the bridge holds fewer than two views, if the rewind counts of the two views differ, or if the tick number of the latest view is not the tick number of the previous view plus 1. Otherwise it returns the exact quotient of two counts of nanoseconds, replaced by 1 if it is above 1: the reading of the clock of the present frame minus the reading that was stored when the latest view was handed over, divided by the tick duration of N-SERVER.013. The clock is a clock of the operating system that never goes backwards, read once at the start of each frame. The ratio is handed to the script as the Godot floating-point number with the smallest distance from it. The views, the stored reading and the ratio are values of the game process outside the library `crates/sim`: they are no state values, and no rule of the simulation reads them.

Origin: GDD §19.6

### N-BRIDGE.007

A script of the Godot project reaches a match only through the methods and the signals of `MatchBridge` (N-BRIDGE.001). No method returns a state value, a parameter or a snapshot: a number of the match reaches a script only as a field of a `MatchView` or as the content of an event. No call of a script changes a state value: `send_command` and `send_request` send a protocol message, and the server alone changes the world state (N-SERVER.001). The Godot project holds no copy of the parameter file, and the bridge hands no value of the parameter set of the match to a script.

Origin: GDD §19.3

### N-BRIDGE.008

`end_match` has no argument. If the bridge holds a server, the method orders the removal of the match (N-SERVER.017) and, when the removal has been carried out, stops the in-process server and its thread; the bridge then holds no server. If a match existed, the `match_removed` protocol message of the removal reaches the scripts as the signal `match_removed` in the next frame (N-BRIDGE.005), and the bridge then drops the previous view and the latest view. If the bridge holds no server, the method does nothing. The bridge makes the same order when Godot removes the node `MatchBridge` from the scene and when Godot ends the game process.

Origin: GDD §19.6

### N-FFI.001

The C interface is the library `crates/sim-ffi`. It depends on `crates/sim` and on no other part of the repository (A-CI.032), it is written without the standard library of Rust (N-PROTO.001), and it is built as a static library together with one header file in the language C, `crates/sim-ffi/include/undermine_time.h`, which declares its functions and its types. In every run of the automated build, the Linux machine builds the library for its own target and for the target `aarch64-unknown-none`, and it compiles a C program that calls every function of N-FFI.002 and links it with the build for its own target. The run fails if one of the two builds, the compiling or the linking fails. No program of the game for Windows, for macOS or for Linux holds the library.

Origin: GDD §19.8

### N-FFI.002

The C interface has exactly these functions: `ut_protocol_version`, `ut_match_create`, `ut_match_destroy`, `ut_command_apply`, `ut_tick_step`, `ut_tick_number`, `ut_snapshot_save`, `ut_snapshot_restore` and `ut_view_read`. `ut_protocol_version` has no argument and returns param:protocol.version.number. A match of the C interface is reached through a match pointer, which `ut_match_create` returns. The calling program calls the functions of one match one after another and never two at the same time. A function that receives the null pointer as its match pointer changes nothing and returns its failure value; `ut_match_destroy` returns nothing. A whole number and a count of bytes are passed in the C type `int64_t`, a status in the C type `int32_t`, and a byte sequence as a pointer to bytes with its count of bytes. A match of the C interface is not paused: no function makes the reading of F-SETUP.028.

Origin: GDD §19.3

### N-FFI.003

`ut_match_create` receives a caller table: three function pointers that the calling program supplies. `allocate` receives a count of bytes and an alignment and returns a pointer to that many bytes, or the null pointer. `release` receives a pointer that `allocate` returned, with the same count and the same alignment. `run_jobs` receives a count of jobs, a job function and a context pointer; it calls the job function once for each job number from 0 to the count minus 1, with the context pointer, on the threads and in the order that the calling program chooses, and returns when every call has ended (F-JOBS.005). The library takes every byte of memory that it uses for a match through `allocate` and gives it back through `release`, and it runs the jobs of every parallel rule through `run_jobs`. If `allocate` returns the null pointer in a function other than `ut_match_create`, the library ends the program through the panic handler of the calling program.

Origin: GDD §19.3

### N-FFI.004

`ut_match_create` receives a caller table (N-FFI.003) and a byte sequence that is a row of named values (N-PROTO.003): a setup with every setup value of F-SETUP.001, the `seed` included. It has match setup evaluated for this setup (F-SETUP.002) and returns the match pointer of the new match. It returns the null pointer, and gives back every byte that it took, if a function pointer of the caller table is the null pointer, if the byte sequence is not a row of named values with no byte after it, if match setup rejects the setup, or if `allocate` returns the null pointer. Each match pointer is a match of its own, and F-SETUP.039 holds for each apart. `ut_match_destroy` receives a match pointer and removes the match: it gives back every byte of the match through `release`, and the calling program does not use the match pointer afterwards.

Origin: GDD §19.3

### N-FFI.005

`ut_command_apply` receives a match pointer, a player number and a byte sequence: the name of a command, a text, followed by its arguments, a row of named values (N-PROTO.003). These are the fields of a `command` protocol message without the rewind count (N-PROTO.004). The function stands in the place of the receiving of a command from the client of that player. It rejects the command and returns 1, its failure value, if the byte sequence does not have this form with no byte after it, if the player number is not a player number of the match, or in the cases (b) and (c) of N-SERVER.009; a rejected command changes no state value. Otherwise the command is received as F-TICK.033, F-TICK.006 and F-TICK.005 state, and the function returns 0. The calling program calls the function between two calls of `ut_tick_step`, which is between two ticks (F-TICK.034). N-SERVER.010 does not hold for the C interface, because the calling program stands in the place of the server.

Origin: GDD §19.3

### N-FFI.006

`ut_tick_step` receives a match pointer. It has one tick computed with the steps of F-TICK.009, then makes the reading of F-SNAP.009 with the rewind that this reading carries out, and returns the value that `sim.tick` has afterwards. `ut_tick_number` receives a match pointer and returns `sim.tick` without changing a state value. The failure value of both is the whole number that lies 1 below 0.

Origin: GDD §19.3

### N-FFI.007

`ut_snapshot_save` receives a match pointer, a buffer and the capacity of the buffer in bytes. It forms the bytes of a full snapshot (F-SNAP.001) of the reversible state as it is at this moment: the tick number, a whole number; the count of state entries, a whole number; and the state entries in the order of F-SNAP.023, each as the three whole numbers of its key followed by its value as a tagged value (N-PROTO.003). A whole number is a `whole` value; a fixed-point number a `fixed` value; a value that is true or false a `truth` value; a name a `text` value; a collection a `list` value of its entries in the order in which F-STATE.007 walks it, with the key of an entry of an ordered map directly before the entry; an entry or a key of several parts a `list` value of its parts in the order in which its rule names them; and a number without sign of F-TICK.024 a `list` value of two whole numbers, which are its quotient by two to the power (param:sim.number.bit_count minus 1), rounded down, and the remainder of that division. The function returns the count of these bytes. It writes them into the buffer only if the capacity is not below that count, and it changes no state value. Its failure value is 0.

Origin: GDD §19.3

### N-FFI.009

`ut_snapshot_restore` receives a match pointer and a byte sequence. If the byte sequence has the form of N-FFI.007 with no byte after it, and the first number of every key is a position of a name of the state registry (F-SNAP.023), the function sets the reversible state to the state entries of the byte sequence, as F-SNAP.011 sets it to the state of a stored snapshot: every state entry of the byte sequence receives its value, and every state entry of the reversible state that the byte sequence lacks is removed. It changes no value of the ledger and returns 0. Otherwise it changes nothing and returns 1, its failure value. The calling program calls the function between two calls of `ut_tick_step`.

Origin: GDD §19.3

### N-FFI.008

`ut_view_read` receives a match pointer, a player number, a buffer and the capacity of the buffer in bytes. It forms the fields of a view of that player (N-PROTO.008) with the values that N-SERVER.014 states, without the byte of the kind number, and with the view event list of that player, which the library `crates/sim` holds for each player of a match of the C interface as part (a) of N-SERVER.016 states. It returns the count of these bytes. If the capacity is not below that count, it writes the bytes into the buffer and empties the view event list of that player; otherwise it writes nothing, and the list stays as it is. If the player number is not a player number of the match, the function changes nothing and returns 0, its failure value. N-SERVER.015 and N-SERVER.019 hold for these bytes.

Origin: GDD §19.3

## 6. Parameters

- param:sim.number.bit_count
- param:sim.tick.rate
- param:protocol.version.number
- param:protocol.message.client_byte_count_max
- param:message.text.character_count_max

## 7. Commands and events

This file has no command and no event.

## 8. Interactions

| Rule | Kind | Other rule | State value |
|---|---|---|---|
| N-SERVER.010 | reads | F-SNAP.018 | `snapshot.rewinds` |
| N-SERVER.014 | reads | F-SNAP.018 | `snapshot.rewinds` |
| N-SERVER.014 | reads | F-TICK.001 | `sim.tick` |
| N-BRIDGE.003 | reads | F-TICK.001 | `sim.tick` |
| N-FFI.006 | reads | F-TICK.001 | `sim.tick` |
| N-FFI.007 | reads | F-TICK.001 | `sim.tick` |
| N-FFI.007 | reads | F-TICK.024 | `random.state` |
| N-FFI.007 | reads | F-STATE.010 | `state.next_identifier` |
| N-FFI.009 | changes | F-TICK.001 | `sim.tick` |
| N-FFI.009 | changes | F-TICK.024 | `random.state` |
| N-FFI.009 | changes | F-STATE.010 | `state.next_identifier` |

## 9. Tests

A probe and a test parameter file are those that section 9 of `F1-numbers-time-jobs.md` defines. The small test parameter file, a test build, the probe value `probe.value`, the probe commands of the kinds `add` and `order`, the base match and the names commands_stored, replayed_ticks, rewinds_carried_out, snapshots, state_entries, reversible_state_differences and the arrival counts are those that section 9 of `F2-state-snapshots.md` defines. The setup test parameter file, the foundation build, the base setup, the computer setup, the test clock and the names matches_started, setup_rejected_events, state_differences, view_events, waits and build_failures are those that section 9 of `F3-parameters-match-setup.md` defines.

**The protocol build.** A protocol build is a foundation build that also holds the rules of this file. Every case is built as a protocol build with the setup test parameter file, unless the case states another build. No rule of `N2-player-views.md` exists, so every view holds the count 0 of view entries (N-PROTO.008). The command registry of a protocol build holds the probe commands `add`, `create` and `order`, each with the one argument `content` of the value type `whole`, beside the commands `pause` and `surrender`.

**The test transport.** In a protocol build the server is started with clients on a transport that the test drives. The test opens connections; client c is the connection that the test opened as the c-th, counted from 0. The test hands the server a byte sequence as a client sent it, and it records every byte sequence that the server sends to each connection, in the order of the sending. A welcomed client has sent a `hello` with the protocol version of the build and has received its `welcome`. Unless a case says otherwise, a byte sequence reaches the server while no tick is computed, so that it is handled at once (N-SERVER.012).

**The client setup.** The client setup is a `setup` protocol message whose named values are the setup values of the base setup without `seed`, in the order in which F-SETUP.001 names them, with the seats that the case states. `player_count`, `map_width`, `map_height` and `map_number` are `whole` values; `player_kinds` is a `list` value of `text` values and `teams` a `list` value of `whole` values; `map_kind`, `match_speed` and `victory_condition` are `text` values; `parameter_changes` is a `list` value with no entry.

**The test random source.** In a test build the random source of N-SERVER.007 gives the bytes that the case states, in their order. Where a case states none, every byte that it gives is 0, so that the seed is 0.

**The two-client match.** The clients 0 and 1 are welcomed, and client 0 sends the client setup with the seats 0, 1. Match setup starts the match, client 0 is the client of the player 0, and client 1 is the client of the player 1. The test clock stands at 0 when the seat table is set. To let the server compute one tick, the test sets the test clock to the due time (N-SERVER.013); "after the tick n" names the moment at which the server waits in act (g) of N-SERVER.012 after the tick with the tick number n.

**Probe events.** A probe event has the name `probe_event` and the content `amount`, a whole number. A probe reports it to the view of the player that the case states.

**Bridge cases.** The cases 30 to 37 run in Godot with no window, started as A-CI.028 starts it, with a script of the test that calls the methods of `MatchBridge` and records its signals. The bridge of these cases is built as a protocol build, and its clock (N-BRIDGE.006) and the clock of its server are the test clock. A frame is one processing of the node `MatchBridge`; the test waits before a frame until the thread of the server waits. The tests in code of these cases are written when the Godot project exists.

**C cases.** In the cases 38 to 46 a C program of the test calls the functions of the C interface. Its caller table (N-FFI.003) counts the bytes that `allocate` handed out and `release` took back, and the calls of the job function. The library is built as a protocol build. A match of these cases is created from the base setup, encoded as a row of named values with the `seed` 1234567 as a `whole` value after `map_number`.

**What a test counts.** A name that starts with bytes_of is the count of bytes of the named byte sequence, and a name that names a byte is the number that this byte holds; bytes are counted from the first. A name that starts with returned is the value that the named call returned, with true written as 1 and false as 0. A name that starts with decoded is 1 if decoding gives a protocol message and 0 if it fails. A name that starts with stored is the count of commands that the named `command` protocol message added to `command.stored`. A name that starts with started is 1 if a match exists after the named setup, as in `F3-parameters-match-setup.md`. views_of_client_c is the count of `view` protocol messages that client c has received, and protocol_messages_sent the count of byte sequences that the server sent during the action. A position is counted from 1.

### Case 1: the libraries without the standard library

- Rules: N-PROTO.001
- Start: a test repository in which no check fails. Second start: the source text of `crates/sim` names a function of the standard library. Third start: the source text of `crates/protocol` names a function of the standard library. Fourth start: the first start; the test encodes the row of named values of case 3 once with the function of `crates/sim` and once as the arguments of a `command` protocol message with the function of `crates/protocol`
- Action: the two builds of A-CI.021 with each of the first three starts; in the fourth start byte_differences_between_sim_and_protocol is the count of bytes of the row that differ between the two
- Expected: build_failures = 0; computed N1.py
- Expected: build_failures_with_standard_library_in_sim = 1; computed N1.py
- Expected: build_failures_with_standard_library_in_protocol = 1; computed N1.py
- Expected: byte_differences_between_sim_and_protocol = 0; computed N1.py

### Case 2: the kinds of protocol message

- Rules: N-PROTO.002
- Start: none
- Action: the program states the kind number of each kind and the count of kinds
- Expected: kind_number_of_hello = 0; computed N1.py
- Expected: kind_number_of_setup = 1; computed N1.py
- Expected: kind_number_of_command = 2; computed N1.py
- Expected: kind_number_of_request = 3; computed N1.py
- Expected: kind_number_of_welcome = 4; computed N1.py
- Expected: kind_number_of_refused = 5; computed N1.py
- Expected: kind_number_of_view = 6; computed N1.py
- Expected: kind_number_of_event = 7; computed N1.py
- Expected: kind_number_of_match_removed = 8; computed N1.py
- Expected: kinds = 9; computed N1.py

### Case 3: the bytes of values

- Rules: N-PROTO.003
- Start: the whole numbers 258 and −2, the largest and the smallest whole number; the fixed-point number 1.5 as a tagged value; the values true and false as tagged values; the text of the two characters a and ñ, which has 3 bytes; the tagged `list` value of the whole number 1, the value false and the text b; the row of the two named values `content`, the whole number 5, and `on`, the value true. Second start: a test parameter file in which `sim.number.bit_count` is 60
- Action: each value is encoded. The value bytes of a tagged value are the bytes after its type byte; count_field_of_text is the whole number of the first bytes of the text. With the second start the build is run
- Expected: bytes_of_whole_number = 8; computed N1.py
- Expected: first_byte_of_258 = 2; computed N1.py
- Expected: second_byte_of_258 = 1; computed N1.py
- Expected: third_byte_of_258 = 0; computed N1.py
- Expected: first_byte_of_minus_2 = 254; computed N1.py
- Expected: last_byte_of_minus_2 = 255; computed N1.py
- Expected: last_byte_of_largest = 127; computed N1.py
- Expected: first_byte_of_smallest = 1; computed N1.py
- Expected: last_byte_of_smallest = 128; computed N1.py
- Expected: bytes_of_tagged_fixed = 9; computed N1.py
- Expected: type_byte_of_fixed = 1; computed N1.py
- Expected: fourth_value_byte_of_fixed = 128; computed N1.py
- Expected: fifth_value_byte_of_fixed = 1; computed N1.py
- Expected: bytes_of_tagged_truth = 2; computed N1.py
- Expected: value_byte_of_true = 1; computed N1.py
- Expected: value_byte_of_false = 0; computed N1.py
- Expected: bytes_of_text = 11; computed N1.py
- Expected: count_field_of_text = 3; computed N1.py
- Expected: bytes_of_tagged_list = 30; computed N1.py
- Expected: type_byte_of_list = 4; computed N1.py
- Expected: type_byte_of_first_entry = 0; computed N1.py
- Expected: type_byte_of_second_entry = 2; computed N1.py
- Expected: type_byte_of_third_entry = 3; computed N1.py
- Expected: bytes_of_named_values = 44; computed N1.py
- Expected: build_failures_with_60_bits = 1; computed N1.py

### Case 4: the protocol messages of a client

- Rules: N-PROTO.004
- Start: a `hello` with the protocol version of the build; the client setup with the seats 0, 1; a `command` with the rewind count 0, the name `add` and the argument `content`, the whole number 5; a `request` with the name `resume` and no argument; a `request` with the name `message` and the arguments `recipients`, the text team, and `text`, the text hi
- Action: each protocol message is encoded
- Expected: bytes_of_hello = 9; computed N1.py
- Expected: first_byte_of_hello = 0; computed N1.py
- Expected: second_byte_of_hello = 1; computed N1.py
- Expected: bytes_of_setup = 382; computed N1.py
- Expected: bytes_of_command = 52; computed N1.py
- Expected: first_byte_of_command = 2; computed N1.py
- Expected: second_byte_of_command = 0; computed N1.py
- Expected: tenth_byte_of_command = 3; computed N1.py
- Expected: bytes_of_request_resume = 23; computed N1.py
- Expected: bytes_of_request_message = 78; computed N1.py

### Case 5: the protocol messages of the server

- Rules: N-PROTO.008
- Start: a `welcome` with the connection number 1; a `refused` with each of the two reasons; a `view` with the tick number 3, the rewind count 0, the player number 1, no event and no view entry; the same `view` with one probe event whose `amount` is 7; an `event` with the event `message_received` whose `sender` is 0, whose `recipients` is the text all and whose `text` is the text hi; a `match_removed`
- Action: each protocol message is encoded
- Expected: bytes_of_welcome = 9; computed N1.py
- Expected: second_byte_of_welcome = 1; computed N1.py
- Expected: bytes_of_refused_version = 16; computed N1.py
- Expected: bytes_of_refused_match_exists = 21; computed N1.py
- Expected: bytes_of_view_without_events = 41; computed N1.py
- Expected: bytes_of_view_with_one_event = 91; computed N1.py
- Expected: bytes_of_event = 109; computed N1.py
- Expected: bytes_of_match_removed = 1; computed N1.py

### Case 6: byte sequences that are no protocol message

- Rules: N-PROTO.005
- Start: four byte sequences that encoding gave: the `hello`, the `command` and the `request` with the name `resume` of case 4, and the client setup. Ten byte sequences of a client: the empty byte sequence; one byte that holds the count of kinds, followed by the whole number 0; the `hello` without its last byte; the `hello` followed by one byte 0; a `hello` whose whole number has the bits of the number 1 below the smallest whole number; the `request` `resume` with the count −1 of arguments; the same with the count 1 and no argument; a `request` whose name has the count 2 and the bytes 255, 254; the `request` `resume` with one argument `a` whose type byte holds the count of value types; the same with the type byte of `truth` and the value byte 2. Three `request` protocol messages with the name `a` and one argument `b` of the value type `truth`, whose value byte is 0, 1 and 2. A `match_removed` of a server, and one byte of a server that holds the count of kinds
- Action: each byte sequence is decoded. decoded is the count of the four for which decoding gives a protocol message, and decode_failures the count of the ten for which it fails
- Expected: decoded = 4; computed N1.py
- Expected: decode_failures = 10; computed N1.py
- Expected: decoded_truth_byte_0 = 1; computed N1.py
- Expected: decoded_truth_byte_1 = 1; computed N1.py
- Expected: decoded_truth_byte_2 = 0; computed N1.py
- Expected: decoded_highest_kind_number = 1; computed N1.py
- Expected: decoded_kind_number_above_highest = 0; computed N1.py

### Case 7: the largest byte sequence of a client

- Rules: N-PROTO.005
- Start: `protocol.message.client_byte_count_max` is 65536. Three `request` protocol messages with the name `message` and the one argument `text`, a text of the letter a repeated so often that the byte sequence has 65536, 65535 and 65537 bytes
- Action: each is decoded as a byte sequence of a client; the one of 65537 bytes also as a byte sequence of a server
- Expected: bytes_at_limit = 65536; computed N1.py
- Expected: decoded_at_limit = 1; computed N1.py
- Expected: decoded_below_limit = 1; computed N1.py
- Expected: decoded_above_limit = 0; computed N1.py
- Expected: decoded_above_limit_from_server = 1; computed N1.py

### Case 8: the command registry and the rule files

- Rules: N-PROTO.006
- Start: a test build whose directory `spec` holds one rule file with two commands: `add` with the line `Arguments: content (whole number, any)`, and `swap` with the line `Arguments: first (identifier of a unit (of the player)), second (whole number, 0 or more)`. The command registry holds the entries `add` with `content` and `swap` with `first`, `second`. Second start: the registry also holds an entry `grow` with `content`. Third start: the entry `add` has the argument `amount`. Fourth start: the entry `swap` has `second`, `first`. Fifth start: the entry `swap` has `first` alone. Sixth start: the first start, and the rule file holds a third command `idle` with the line `Arguments: none` and no entry
- Action: the build with each start
- Expected: build_failures = 0; computed N1.py
- Expected: build_failures_without_heading = 1; computed N1.py
- Expected: build_failures_with_other_argument_name = 1; computed N1.py
- Expected: build_failures_with_other_order = 1; computed N1.py
- Expected: build_failures_with_missing_argument = 1; computed N1.py
- Expected: build_failures_with_heading_without_entry = 0; computed N1.py

### Case 9: the length of a text message

- Rules: N-PROTO.007, N-SERVER.011
- Start: the two-client match; `message.text.character_count_max` is 200. Client 0 sends six `request` protocol messages with the name `message`, the `recipients` all and these values of `text`: the character ñ 200 times, which has 400 bytes; 199 times; 201 times; the empty text; the text a; the whole number 5
- Action: each request is handled. Each name that starts with view_events is the count of `event` protocol messages that client 1 received for that request
- Expected: characters_at_limit = 200; computed N1.py
- Expected: bytes_of_text_at_limit = 400; computed N1.py
- Expected: view_events_at_limit = 1; computed N1.py
- Expected: view_events_below_limit = 1; computed N1.py
- Expected: view_events_above_limit = 0; computed N1.py
- Expected: view_events_of_empty_text = 0; computed N1.py
- Expected: view_events_of_one_character = 1; computed N1.py
- Expected: view_events_of_whole_number = 0; computed N1.py

### Case 10: only the server changes the world

- Rules: N-SERVER.001, N-SERVER.004
- Start: the two-client match after the tick 3. Client 1 sends a `view` protocol message with the tick number 9, the player number 0 and no event, and a `welcome` with the connection number 0. Second start: the two-client match of a server on the test transport, and a local match of a bridge (case 31) from the same setup with the same seed; in both, client 0 sends an `add` with the `content` 5 after the tick 2, and 6 ticks are computed
- Action: the server handles the two byte sequences; state_differences is counted over this handling. In the second start view_byte_differences is the count of `view` protocol messages of the player 0 that differ in a byte between the two servers
- Expected: state_differences = 0; computed N1.py
- Expected: commands_stored = 0; computed N1.py
- Expected: view_byte_differences = 0; computed N1.py

### Case 11: the ways to start a server

- Rules: N-SERVER.002
- Start: a match file with the base setup, the tick count 20 and no command. First start: the headless server program receives its path as its one argument. Second start: a script hands its path to `start_match_file` of a bridge and, when a view has arrived, calls `send_command` with the name `add` and the `content` 5
- Action: each server computes the match file. ticks_without_clients is `sim.tick` when the headless server program has stopped; views_of_watcher is the count of views that the bridge handed to the script
- Expected: ticks_without_clients = 20; computed N1.py
- Expected: protocol_messages_sent_without_clients = 0; computed N1.py
- Expected: views_of_watcher = 21; computed N1.py
- Expected: player_number_of_watcher_views = 0; computed N1.py
- Expected: commands_stored_from_watcher = 0; computed N1.py

### Case 12: the answer to a hello

- Rules: N-SERVER.003
- Start: a server on the test transport, no match; `protocol.version.number` is 1. The clients 0, 1 and 2 send a `hello` with the version 1. Client 3 sends a `hello` with the version 0, then one with the version 2, then one with the version 1. Client 0 then sends the client setup with the seats 0, 1. Client 4 then sends a `hello` with the version 1 and then one with the version 2
- Action: each `hello` is handled. An answer kind is the kind number of the answer; the three names of connection numbers belong to the clients 0, 1 and 2; refused_while_match_exists is 1 if the first answer to client 4 is a `refused` with the reason `match_exists`, and refused_for_version_while_match_exists is 1 if the second is a `refused` with the reason `version`
- Expected: answer_kind_at_version = 4; computed N1.py
- Expected: answer_kind_below_version = 5; computed N1.py
- Expected: answer_kind_above_version = 5; computed N1.py
- Expected: connection_number_of_first = 0; computed N1.py
- Expected: connection_number_of_second = 1; computed N1.py
- Expected: connection_number_of_third = 2; computed N1.py
- Expected: connection_number_of_refused_client_after_right_hello = 3; computed N1.py
- Expected: bytes_of_refusal_of_version = 16; computed N1.py
- Expected: refused_while_match_exists = 1; computed N1.py
- Expected: bytes_of_refusal_while_match_exists = 21; computed N1.py
- Expected: refused_for_version_while_match_exists = 1; computed N1.py

### Case 13: byte sequences that the server rejects

- Rules: N-SERVER.004
- Start: the two-client match after the tick 2, and a client 2 that is not welcomed. Client 2 sends the `command` of case 4. Client 0 sends a `hello` with the protocol version of the build. Client 1 sends the empty byte sequence and a `match_removed`
- Action: the server handles the four byte sequences. connections_welcomed is the count of welcomed connections afterwards
- Expected: protocol_messages_sent = 0; computed N1.py
- Expected: state_differences = 0; computed N1.py
- Expected: commands_stored = 0; computed N1.py
- Expected: connections_welcomed = 2; computed N1.py

### Case 14: only the first client sends the setup

- Rules: N-SERVER.005, N-SERVER.016
- Start: a server on the test transport with the welcomed clients 0 and 1, no match. Client 1 sends the client setup with the seats 0, 1. Client 0 then sends the same client setup
- Action: each `setup` is handled. matches_started_by_client_1 is counted before client 0 sends
- Expected: matches_started_by_client_1 = 0; computed N1.py
- Expected: setup_rejected_events_of_client_1 = 1; computed N1.py
- Expected: setup_rejected_events_of_client_0 = 0; computed N1.py
- Expected: matches_started_by_client_0 = 1; computed N1.py

### Case 15: the seats of a setup

- Rules: N-SERVER.006
- Start: a server on the test transport with the welcomed clients 0, 1 and 2. Client 0 sends the client setup nine times, and after each match that started the test has the server program remove it: with the seats 0, 1; with 2, 0; with the one seat 0; with 0, 1, 2; with 1, 1; with 0, 3; with 0, −1; with the `player_kinds` computer, computer and no seat; with the whole number 5 as `player_kinds` and the one seat 0
- Action: each `setup` is handled. setup_rejected_events is the count of `event` protocol messages `setup_rejected` that client 0 received in the first seven and in the ninth start
- Expected: started_with_seats_0_1 = 1; computed N1.py
- Expected: started_with_seats_2_0 = 1; computed N1.py
- Expected: started_with_one_seat = 0; computed N1.py
- Expected: started_with_three_seats = 0; computed N1.py
- Expected: started_with_seat_twice = 0; computed N1.py
- Expected: started_with_unknown_connection = 0; computed N1.py
- Expected: started_with_negative_connection = 0; computed N1.py
- Expected: started_with_computers_and_no_seat = 1; computed N1.py
- Expected: started_with_kinds_that_are_no_list_and_one_seat = 0; computed N1.py
- Expected: setup_rejected_events = 6; computed N1.py

### Case 16: the seed of a match

- Rules: N-SERVER.007
- Start: a server on the test transport with the welcomed clients 0 and 1. Client 0 sends the client setup with the seats 0, 1 four times, and the test has the server program remove each match. The test random source gives for the four matches: 1 and seven bytes 0; eight bytes 255; seven bytes 0 and 128; 2, 1 and six bytes 0. Fifth start: the client setup holds, after `map_number`, the named value `seed` with the whole number 5
- Action: each `setup` is handled, and the test reads `setup.seed` of each match. The names that start with bytes_taken count the bytes that the server took from the test random source
- Expected: seed_of_first_match = 1; computed N1.py
- Expected: seed_of_second_match = 9223372036854775807; computed N1.py
- Expected: seed_of_third_match = 0; computed N1.py
- Expected: seed_of_fourth_match = 258; computed N1.py
- Expected: started_with_seed_in_setup = 0; computed N1.py
- Expected: bytes_taken_for_rejected_setup = 0; computed N1.py
- Expected: bytes_taken_for_one_match = 8; computed N1.py

### Case 17: the seat table

- Rules: N-SERVER.008, N-SERVER.014
- Start: a server on the test transport with the welcomed clients 0, 1 and 2. Client 0 sends the client setup with `player_count` 4, the `player_kinds` computer, human, human, computer, the `teams` 2, 0, 2, 1 and the seats 1, 0. After the tick 1, client 0 sends the `command` of case 4
- Action: the `setup` is handled and 2 ticks are computed. The test reads the player number in the views of each client and the player number of the stored command
- Expected: player_number_in_views_of_client_0 = 2; computed N1.py
- Expected: player_number_in_views_of_client_1 = 1; computed N1.py
- Expected: views_of_client_2 = 0; computed N1.py
- Expected: tick_number_of_first_view = 0; computed N1.py
- Expected: player_number_of_command_of_client_0 = 2; computed N1.py

### Case 18: the receiving of a command

- Rules: N-SERVER.009
- Start: the two-client match, with a welcomed client 2 that has no seat, after the tick 3. Client 0 sends eight `command` protocol messages with the rewind count 0: `add` with `content` 5; `grow` with `content` 5; `add` with no argument; `add` with `content` 5 and `more` 1; `add` with `amount` 5; `add` with `content` true; `add` with `content` as the text 5. Client 2 then sends `add` with `content` 5
- Action: the server receives each. commands_stored and stamp_of_stored_command belong to the first
- Expected: commands_stored = 1; computed N1.py
- Expected: stamp_of_stored_command = 4; computed N1.py
- Expected: stored_with_unknown_name = 0; computed N1.py
- Expected: stored_without_argument = 0; computed N1.py
- Expected: stored_with_further_argument = 0; computed N1.py
- Expected: stored_with_other_argument_name = 0; computed N1.py
- Expected: stored_with_truth_as_content = 0; computed N1.py
- Expected: stored_with_text_as_content = 0; computed N1.py
- Expected: stored_from_client_without_seat = 0; computed N1.py
- Expected: arrival_count_of_player_0 = 1; computed N1.py

### Case 19: a command of a client that has not seen the rewind

- Rules: N-SERVER.010
- Start: the two-client match. After the tick 5, client 0 sends the probe command `order` with the `content` 2 and the rewind count 0; in the tick 6 it orders a rewind to the tick 2, which is carried out after that tick. Client 0 then sends three `command` protocol messages `add` with `content` 5: with the rewind count 1, with 0 and with 2
- Action: the server receives each of the three
- Expected: rewinds_carried_out = 1; computed N1.py
- Expected: stored_with_rewind_count_at_server_count = 1; computed N1.py
- Expected: stored_with_rewind_count_below = 0; computed N1.py
- Expected: stored_with_rewind_count_above = 0; computed N1.py
- Expected: arrival_count_of_player_0 = 2; computed N1.py

### Case 20: direct requests of clients

- Rules: N-SERVER.011
- Start: the two-client match, with a welcomed client 2 that has no seat. After the tick 3, client 0 sends the command `pause`; the match is paused after the tick 4. Client 2 sends a `request` with the name `resume`, and the test sets the test clock forward by one tick duration. Client 1 then sends a `request` `resume`, and the test sets the test clock forward by one tick duration. Client 1 then sends a `request` `message` with the `recipients` all and the `text` hi, and one with the whole number 1 as `recipients` and the `text` hi
- Action: each request is handled. The names that start with ticks are `sim.tick` after each of the two steps of the clock; the names that start with view_events count the `event` protocol messages `message_received` that the clients 0 and 1 received for each of the two requests
- Expected: waits = 1; computed N1.py
- Expected: ticks_after_resume_of_client_without_seat = 4; computed N1.py
- Expected: ticks_after_resume_of_client_1 = 5; computed N1.py
- Expected: view_events_of_message = 2; computed N1.py
- Expected: view_events_of_message_with_whole_number_as_recipients = 0; computed N1.py

### Case 21: the order of the acts between two ticks

- Rules: N-SERVER.012
- Start: the two-client match, and a client 2 that is not welcomed. After the tick 5, client 0 sends the probe command `order` with the `content` 2. While the tick 6 is computed, a probe in `step_work` lets these byte sequences reach the server, in this order: a `request` `message` of client 1 with the `recipients` all and the `text` hi; a `hello` of client 2; a `command` `add` of client 1 with `content` 5 and the rewind count 0
- Action: the tick 6 and the acts after it. The test records in which order these five things happen: the rewind ends; the server takes the `command`; client 1 is sent its `view`; client 1 is sent the `event` of the request; client 2 is sent its `refused`. tick_number_of_view and rewind_count_of_view are fields of that `view`
- Expected: position_of_rewind = 1; computed N1.py
- Expected: position_of_command = 2; computed N1.py
- Expected: position_of_view = 3; computed N1.py
- Expected: position_of_request = 4; computed N1.py
- Expected: position_of_hello = 5; computed N1.py
- Expected: commands_stored_after_rewind = 0; computed N1.py
- Expected: tick_number_of_view = 2; computed N1.py
- Expected: rewind_count_of_view = 1; computed N1.py

### Case 22: the pace of a server with clients

- Rules: N-SERVER.013
- Start: the two-client match; the test clock stands at 0 when the seat table is set; `sim.tick.rate` is 20. The test sets the test clock to these readings in nanoseconds, one after another, and each time lets the server go on until it waits: 49999999; 50000000; 50000001; 100000000; 200000001; 250000000; 250000001. Second start: the readings 100000000 and then 200000000. Third start: a server without clients computes a match file with the base setup, the tick count 20 and no command while the test clock stands at 0
- Action: the server runs. Each name that starts with ticks is `sim.tick` at one reading, in the order of the readings; ticks_when_late_by_one_tick_duration belongs to the second start
- Expected: tick_duration = 50000000; computed N1.py
- Expected: ticks_one_nanosecond_before_first_due_time = 0; computed N1.py
- Expected: ticks_at_first_due_time = 1; computed N1.py
- Expected: ticks_one_nanosecond_after_first_due_time = 1; computed N1.py
- Expected: ticks_at_second_due_time = 2; computed N1.py
- Expected: ticks_when_late_by_more_than_one_tick_duration = 3; computed N1.py
- Expected: ticks_one_nanosecond_before_new_due_time = 3; computed N1.py
- Expected: ticks_at_new_due_time = 4; computed N1.py
- Expected: ticks_when_late_by_one_tick_duration = 4; computed N1.py
- Expected: ticks_without_clients_at_clock_0 = 20; computed N1.py

### Case 23: the views of a match

- Rules: N-SERVER.014
- Start: the two-client match
- Action: 5 ticks are computed. The two positions are those of the two `view` protocol messages that the server sends after the tick 5
- Expected: views_of_client_0 = 6; computed N1.py
- Expected: views_of_client_1 = 6; computed N1.py
- Expected: tick_number_of_last_view = 5; computed N1.py
- Expected: bytes_of_each_view = 41; computed N1.py
- Expected: position_of_view_of_player_0 = 1; computed N1.py
- Expected: position_of_view_of_player_1 = 2; computed N1.py

### Case 24: the views of a rewind

- Rules: N-SERVER.014
- Start: the two-client match. After the tick 26, client 0 sends the probe command `order` with the `content` 17; the rewind restores the snapshot of the tick 10 and replays the ticks 11 to 17
- Action: 27 ticks are computed that are not replayed ticks
- Expected: views_of_client_0 = 28; computed N1.py
- Expected: tick_number_of_view_after_rewind = 17; computed N1.py
- Expected: rewind_count_of_view_after_rewind = 1; computed N1.py
- Expected: rewind_count_of_view_before_rewind = 0; computed N1.py
- Expected: replayed_ticks = 7; computed N1.py

### Case 25: a client never receives the full world

- Rules: N-SERVER.015, N-SERVER.016
- Start: the two-client match. After the tick 1, client 0 sends `add` with `content` 150, so that `probe.value` is 150. A probe in `step_work` of the tick 4 reports a probe event with the `amount` 7 to the view of the player 1
- Action: 4 ticks are computed. The two names that start with bytes_of_view belong to the views of the tick 4; protocol_messages_of_other_kinds counts the byte sequences that the server sent after the tick 0 and that are no `view`
- Expected: bytes_of_view_of_client_0 = 41; computed N1.py
- Expected: bytes_of_view_of_client_1 = 91; computed N1.py
- Expected: snapshots = 1; computed N1.py
- Expected: commands_stored = 1; computed N1.py
- Expected: protocol_messages_of_other_kinds = 0; computed N1.py

### Case 26: the delivery of events

- Rules: N-SERVER.016, N-SERVER.014
- Start: the two-client match. A probe reports to the view of the player 1 a probe event with the `amount` 7 in `step_work` of the tick 3 and one with the `amount` 9 in `step_combat` of the tick 3. After the tick 4, client 0 sends the command `pause`; while the match is paused after the tick 5, client 0 sends a `request` `message` with the `recipients` all and the `text` hi. Second start: the match of case 24 with a probe that reports one probe event to the view of the player 0 in `step_work` of every tick
- Action: the ticks are computed. views_during_pause counts the `view` protocol messages that the server sends from the reading that finds the pause to the handling of the request. events_of_replayed_ticks is the count of probe events in the view after the rewind, minus 1 for the event of the tick 27
- Expected: events_in_view_of_tick_3_of_client_1 = 2; computed N1.py
- Expected: events_in_view_of_tick_3_of_client_0 = 0; computed N1.py
- Expected: events_in_view_of_tick_4_of_client_1 = 0; computed N1.py
- Expected: first_amount_in_view_of_client_1 = 7; computed N1.py
- Expected: second_amount_in_view_of_client_1 = 9; computed N1.py
- Expected: event_messages_during_pause_of_client_0 = 1; computed N1.py
- Expected: event_messages_during_pause_of_client_1 = 1; computed N1.py
- Expected: bytes_of_event_message = 109; computed N1.py
- Expected: views_during_pause = 0; computed N1.py
- Expected: events_of_replayed_ticks = 0; computed N1.py

### Case 27: the seed stays with the server

- Rules: N-SERVER.019, N-SERVER.007
- Start: the two-client match; the test random source gives the bytes 21, 124, 74, 127, 185, 121, 55, 30. A probe in `step_work` makes one draw below 1000 (F-TICK.025) in every tick
- Action: 10 ticks are computed. The test searches every byte sequence that the server sent, which are 2 `welcome` and 22 `view` protocol messages, for the bytes of the seed as a whole number and for the bytes of each value that `random.state` had after match setup and after each tick
- Expected: occurrences_of_seed = 0; computed N1.py
- Expected: occurrences_of_random_state = 0; computed N1.py
- Expected: protocol_messages_searched = 24; computed N1.py

### Case 28: the removal of a match

- Rules: N-SERVER.017
- Start: the two-client match after the tick 3, in which client 0 has sent one `add`. The test has the server program order the removal, sets the test clock forward by 3 tick durations, and has it order the removal a second time. Client 2 then sends a `hello`, and client 0 sends the client setup with the seats 0, 1
- Action: the acts in this order. commands_stored_after_removal is the count of stored commands that the server holds after the first order, and views_after_removal the count of `view` protocol messages between the first order and the new `setup`
- Expected: match_removed_messages_of_client_0 = 1; computed N1.py
- Expected: match_removed_messages_of_client_1 = 1; computed N1.py
- Expected: commands_stored_after_removal = 0; computed N1.py
- Expected: views_after_removal = 0; computed N1.py
- Expected: matches_started_after_removal = 1; computed N1.py
- Expected: tick_number_of_first_view_of_second_match = 0; computed N1.py
- Expected: connection_number_after_removal = 2; computed N1.py
- Expected: protocol_messages_sent_for_order_without_match = 0; computed N1.py

### Case 29: the threads of the jobs

- Rules: N-SERVER.018
- Start: the base match of `F2-state-snapshots.md`, computed three times by a server whose test operating system reports 4 processors, 1 processor and no count
- Action: 30 ticks are computed in each run. state_differences is the count of state entries whose value differs between any two of the runs
- Expected: threads_with_4_processors = 4; computed N1.py
- Expected: threads_with_1_processor = 1; computed N1.py
- Expected: threads_with_no_count = 1; computed N1.py
- Expected: state_differences = 0; computed N1.py

### Case 30: the classes of the bridge

- Rules: N-BRIDGE.001
- Start: Godot starts on the Godot project and a script lists what the library `crates/godot-bridge` registered. Second start: the file `godot/undermine_time.gdextension` names a library file that does not exist
- Action: the start of Godot, as the check of A-CI.028 makes it
- Expected: classes_registered = 2; computed N1.py
- Expected: methods_of_match_bridge = 8; computed N1.py
- Expected: signals_of_match_bridge = 4; computed N1.py
- Expected: godot_start_failures = 0; computed N1.py
- Expected: godot_start_failures_without_library = 1; computed N1.py

### Case 31: a local match

- Rules: N-BRIDGE.002
- Start: a bridge that holds no server. A script calls `start_local` with a dictionary that holds a Godot node under the name `teams`; then with the base setup without `seed`; and, after one frame, with the base setup without `seed` a second time
- Action: the calls and two frames. The test records the byte sequences that the bridge sends on the in-process transport; views_handed and the two fields belong to the first frame, and setup_rejected_events counts the signals `event_received` with that name in the second frame
- Expected: returned_by_start_local = 1; computed N1.py
- Expected: bytes_of_first_protocol_message = 9; computed N1.py
- Expected: kind_of_second_protocol_message = 1; computed N1.py
- Expected: views_handed = 1; computed N1.py
- Expected: tick_number_of_first_view = 0; computed N1.py
- Expected: player_number_of_first_view = 0; computed N1.py
- Expected: returned_by_second_start_local = 1; computed N1.py
- Expected: returned_for_dictionary_with_node = 0; computed N1.py
- Expected: setup_rejected_events = 1; computed N1.py

### Case 32: a match file in the bridge

- Rules: N-BRIDGE.003, N-SERVER.002
- Start: a match file with the base setup, the tick count 20 and no command. A script calls `start_match_file` with its path. Second start: with the path of a file that does not exist. Third start: the match file holds one probe command with the stamp 0, which F-TICK.007 rejects
- Action: the call, and frames until the signal `match_file_finished` arrives
- Expected: returned_by_start_match_file = 1; computed N1.py
- Expected: views_handed = 21; computed N1.py
- Expected: ticks_of_signal = 20; computed N1.py
- Expected: commands_rejected_of_signal = 0; computed N1.py
- Expected: returned_for_absent_file = 0; computed N1.py
- Expected: commands_rejected_with_stamp_0 = 1; computed N1.py

### Case 33: a command of a script

- Rules: N-BRIDGE.004
- Start: the local match of case 31, in which the bridge has handed over the view of the tick 3. A script calls `send_command` with the name `add` and a dictionary that holds under `content`: the integer 5; the floating-point number 0.5; the integer that lies 1 below the smallest whole number; true; the text 5; an empty array. Second start: the bridge has handed over the view after a rewind that was carried out
- Action: the calls, with no frame between them. bytes_sent belongs to the first call, and the three type bytes are the type bytes of the argument in the `command` protocol messages of the last three calls. rewind_count_sent_after_rewind is the rewind count of a `command` that the script sends in the second start
- Expected: returned_by_send_command = 1; computed N1.py
- Expected: bytes_sent = 52; computed N1.py
- Expected: tick_number_of_latest_view_after_send = 3; computed N1.py
- Expected: stamp_of_stored_command = 4; computed N1.py
- Expected: returned_for_float = 0; computed N1.py
- Expected: returned_for_number_beyond_whole_numbers = 0; computed N1.py
- Expected: bytes_sent_for_rejected_values = 0; computed N1.py
- Expected: type_byte_of_bool = 2; computed N1.py
- Expected: type_byte_of_string = 3; computed N1.py
- Expected: type_byte_of_array = 4; computed N1.py
- Expected: rewind_count_sent_after_rewind = 1; computed N1.py

### Case 34: the frames of the bridge

- Rules: N-BRIDGE.005
- Start: the local match of case 31 after the frame that handed over the view of the tick 0. First frame: the server has sent nothing more. Before the second frame the server computes the tick 1, handles a `request` `message` of the script with the `recipients` all and the `text` hi, and computes the tick 2. Before the third frame the test lets the empty byte sequence and a `hello` reach the bridge on the in-process transport
- Action: the three frames. The positions are those of the signals of the second frame
- Expected: signals_in_first_frame = 0; computed N1.py
- Expected: signals_in_second_frame = 3; computed N1.py
- Expected: position_of_view_of_tick_1 = 1; computed N1.py
- Expected: position_of_event = 2; computed N1.py
- Expected: position_of_view_of_tick_2 = 3; computed N1.py
- Expected: signals_for_byte_sequence_that_is_no_protocol_message = 0; computed N1.py

### Case 35: the draw fraction

- Rules: N-BRIDGE.006
- Start: a bridge with the test clock; `sim.tick.rate` is 20. The bridge has handed over the view of the tick 1 alone. It then hands over the view of the tick 2 in a frame at the reading 0, and further frames follow at the readings 25000000, 49999999, 50000000 and 50000001 nanoseconds. Second start: the two views have the tick numbers 27 and 17 and the rewind counts 0 and 1. Third start: a test server sends two views with the tick number 2
- Action: `draw_fraction` is called before the view of the tick 2, in the frame of that view and in each further frame; in the second and third start it is called at the reading 25000000. fraction_one_nanosecond_before_tick_duration_below_1 is 1 if the value at 49999999 is below 1
- Expected: fraction_with_one_view = 1; computed N1.py
- Expected: fraction_at_hand_over = 0; computed N1.py
- Expected: fraction_at_half = 0.5; computed N1.py
- Expected: fraction_one_nanosecond_before_tick_duration_below_1 = 1; computed N1.py
- Expected: fraction_at_tick_duration = 1; computed N1.py
- Expected: fraction_one_nanosecond_after_tick_duration = 1; computed N1.py
- Expected: fraction_after_rewind = 1; computed N1.py
- Expected: fraction_with_equal_tick_numbers = 1; computed N1.py
- Expected: tick_number_of_previous_view = 1; computed N1.py
- Expected: tick_number_of_latest_view = 2; computed N1.py

### Case 36: what a script reaches

- Rules: N-BRIDGE.007
- Start: the local match of case 31 after the tick 3, with `probe.value` 150
- Action: a script calls `latest_view`, `previous_view` and `draw_fraction`. methods_that_return_a_state_value is the count of methods of N-BRIDGE.001 that return anything but true, false, a ratio, nothing or a `MatchView`; parameter_files_in_godot_project is the count of files of `godot/` whose name is `params.toml`
- Expected: methods_that_return_a_state_value = 0; computed N1.py
- Expected: state_differences_after_calls_of_scripts = 0; computed N1.py
- Expected: parameter_files_in_godot_project = 0; computed N1.py

### Case 37: the end of a local match

- Rules: N-BRIDGE.008
- Start: the local match of case 31 after the tick 3. A script calls `end_match`. Second start: a bridge that holds no server
- Action: the call and three frames, in which the test clock is set forward by 3 tick durations; then `start_local` is called with the base setup without `seed`. views_held_after_end is the count of views that `latest_view` and `previous_view` return after the first frame
- Expected: match_removed_signals = 1; computed N1.py
- Expected: views_after_end = 0; computed N1.py
- Expected: views_held_after_end = 0; computed N1.py
- Expected: returned_by_start_local_after_end = 1; computed N1.py
- Expected: match_removed_signals_without_match = 0; computed N1.py

### Case 38: the library of the C interface

- Rules: N-FFI.001, N-FFI.002
- Start: a test repository in which no check fails. Second start: the source text of `crates/sim-ffi` names a function of the standard library
- Action: the two builds, the compiling and the linking of N-FFI.001. functions_exported is the count of functions of the static library whose name starts with `ut_`
- Expected: build_failures = 0; computed N1.py
- Expected: build_failures_for_aarch64 = 0; computed N1.py
- Expected: build_failures_with_standard_library = 1; computed N1.py
- Expected: functions_exported = 9; computed N1.py
- Expected: c_program_link_failures = 0; computed N1.py

### Case 39: the null pointer and the protocol version

- Rules: N-FFI.002
- Start: `protocol.version.number` is 1
- Action: the C program calls `ut_protocol_version`, and each function that takes a match pointer with the null pointer
- Expected: protocol_version = 1; computed N1.py
- Expected: returned_by_command_apply_for_null = 1; computed N1.py
- Expected: returned_by_tick_step_for_null = -1; computed N1.py
- Expected: returned_by_tick_number_for_null = -1; computed N1.py
- Expected: returned_by_snapshot_save_for_null = 0; computed N1.py
- Expected: returned_by_snapshot_restore_for_null = 1; computed N1.py
- Expected: returned_by_view_read_for_null = 0; computed N1.py

### Case 40: the caller table

- Rules: N-FFI.003
- Start: three caller tables that each lack one of the three function pointers. A fourth caller table with all three; the match has a probe map of 64 by 64 cells and a parallel probe (F-JOBS.001); `sim.job.region_size` is 32
- Action: `ut_match_create` with each of the first three. With the fourth: the match is created, one tick is computed twice from the same start, once with a `run_jobs` that calls the job numbers in ascending order and once in descending order, and the match is destroyed. allocations_outside_caller_table is the count of bytes that the library took in the build for `aarch64-unknown-none` from anything but `allocate`
- Expected: matches_created_without_allocate = 0; computed N1.py
- Expected: matches_created_without_release = 0; computed N1.py
- Expected: matches_created_without_run_jobs = 0; computed N1.py
- Expected: allocations_not_released_after_destroy = 0; computed N1.py
- Expected: allocations_outside_caller_table = 0; computed N1.py
- Expected: jobs_run_by_caller = 4; computed N1.py
- Expected: state_differences_between_job_orders = 0; computed N1.py

### Case 41: creating a match through the C interface

- Rules: N-FFI.004
- Start: the base setup with the `seed` 1234567 as a row of named values. Second start: the same row without `seed`. Third start: the row without its last byte
- Action: `ut_match_create` with each start. In the first start the test reads `ut_tick_number` and `setup.seed`
- Expected: matches_created = 1; computed N1.py
- Expected: tick_number_after_create = 0; computed N1.py
- Expected: seed_of_match = 1234567; computed N1.py
- Expected: matches_created_without_seed = 0; computed N1.py
- Expected: matches_created_from_bytes_that_are_no_named_values = 0; computed N1.py
- Expected: allocations_not_released_after_rejected_setup = 0; computed N1.py

### Case 42: a command through the C interface

- Rules: N-FFI.005
- Start: a match of the C interface in which no tick is computed. The byte sequence is the name `add` and the argument `content`, the whole number 5
- Action: `ut_command_apply` with the player number 1; then with the player numbers 2 and −1; then with the name `grow`; then with one more byte 0 at the end
- Expected: returned_for_command = 0; computed N1.py
- Expected: commands_stored = 1; computed N1.py
- Expected: stamp_of_stored_command = 1; computed N1.py
- Expected: arrival_count_of_player_1 = 1; computed N1.py
- Expected: returned_for_player_number_2 = 1; computed N1.py
- Expected: returned_for_player_number_minus_1 = 1; computed N1.py
- Expected: returned_for_unknown_name = 1; computed N1.py
- Expected: returned_for_bytes_with_one_more_byte = 1; computed N1.py
- Expected: bytes_of_command = 43; computed N1.py

### Case 43: ticks through the C interface

- Rules: N-FFI.006
- Start: a match of the C interface. Before the first tick the C program applies `add` with `content` 5 for the player 0. Before the tick 27 it applies the probe command `order` with `content` 17
- Action: `ut_tick_step` is called 27 times, then `ut_tick_number`
- Expected: returned_by_first_tick_step = 1; computed N1.py
- Expected: probe_value_after_first_tick = 5; computed N1.py
- Expected: returned_by_tick_step_of_tick_27 = 17; computed N1.py
- Expected: returned_by_tick_number = 17; computed N1.py
- Expected: replayed_ticks = 7; computed N1.py

### Case 44: saving a snapshot through the C interface

- Rules: N-FFI.007
- Start: a match of the C interface after 3 ticks, with `probe.value` 150. The key of the state entry of `probe.value` has the numbers 2, 0, 0 in this build. Second start: `random.state` holds the largest number without sign
- Action: `ut_snapshot_save` with the capacity 0, whose result is the count needed; then with a capacity at that count, 1 below it and 1 above it. The two numbers of the second start are the two whole numbers of the value of `random.state` in the bytes
- Expected: tick_number_in_bytes = 3; computed N1.py
- Expected: entries_in_bytes_minus_state_entries = 0; computed N1.py
- Expected: bytes_of_entry_of_probe_value = 33; computed N1.py
- Expected: bytes_of_entry_of_random_state = 51; computed N1.py
- Expected: first_number_of_largest_random_state = 1; computed N1.py
- Expected: second_number_of_largest_random_state = 9223372036854775807; computed N1.py
- Expected: bytes_written_at_needed_minus_needed = 0; computed N1.py
- Expected: bytes_written_below_needed = 0; computed N1.py
- Expected: bytes_written_above_needed_minus_needed = 0; computed N1.py
- Expected: returned_below_needed_minus_needed = 0; computed N1.py
- Expected: state_differences = 0; computed N1.py

### Case 45: restoring a snapshot through the C interface

- Rules: N-FFI.009
- Start: a match of the C interface with two stored commands `add`, with the stamps 1 and 5. The bytes of `ut_snapshot_save` after the tick 3 are kept, and 3 more ticks are computed
- Action: `ut_snapshot_restore` with the kept bytes; then with the kept bytes without the last byte, with one more byte, and with a first key number that equals the count of names of the state registry
- Expected: returned_by_restore = 0; computed N1.py
- Expected: tick_number_after_restore = 3; computed N1.py
- Expected: reversible_state_differences = 0; computed N1.py
- Expected: commands_stored_after_restore = 2; computed N1.py
- Expected: ledger_differences_after_restore = 0; computed N1.py
- Expected: returned_for_cut_bytes = 1; computed N1.py
- Expected: returned_for_one_more_byte = 1; computed N1.py
- Expected: returned_for_name_position_beyond_registry = 1; computed N1.py
- Expected: state_differences_after_rejected_restores = 0; computed N1.py

### Case 46: a view through the C interface

- Rules: N-FFI.008
- Start: a match of the C interface after 3 ticks; a probe in `step_work` of the tick 3 reports a probe event with the `amount` 7 to the view of the player 1
- Action: `ut_view_read` for the player 1 with the capacity 0, twice; then with the capacity 90, twice; then for the player number 2. bytes_needed is the result of the first call and bytes_needed_at_second_reading the result of the fourth; byte_differences_to_view_protocol_message compares the bytes of the third call with the `view` protocol message of the same fields without its first byte
- Expected: bytes_needed = 90; computed N1.py
- Expected: bytes_needed_at_second_reading = 40; computed N1.py
- Expected: bytes_written_with_capacity_below_needed = 0; computed N1.py
- Expected: bytes_needed_after_reading_with_capacity_below_needed = 90; computed N1.py
- Expected: returned_for_player_number_2 = 0; computed N1.py
- Expected: byte_differences_to_view_protocol_message = 0; computed N1.py

## 10. Questions for the owner

- Q-N1-001 (written for the recommended option)
- Q-N1-002 (written for the recommended option)
- Q-F2-003 (written for the recommended option)
- Q-F3-014 (written for the recommended option)

## 11. Choices of the specification

| Choice | Rule | Why a player cannot see or use the difference |
|---|---|---|
| The functions that encode a value are part of `crates/sim`, and `crates/protocol` holds the kinds of protocol message and their fields. §19.3 places the encoding in `crates/protocol` | N-PROTO.001 | Which library holds a function changes no byte and no outcome. `crates/sim-ffi` depends on `crates/sim` alone (§19.3) and hands out a view and a snapshot as bytes, so the functions lie where both can reach them |
| The kinds of protocol message, their numbers and their fields; a whole number as eight bytes with the lowest first; a type byte before each argument and each setup value | N-PROTO.002, N-PROTO.003, N-PROTO.004, N-PROTO.008 | A player never sees a byte. Every client of one protocol version reads the same bytes in the same way |
| A byte sequence that cannot be decoded, that has more bytes than the limit for a client or that the sender is not allowed to send is dropped, and nothing else happens | N-PROTO.005, N-SERVER.004, N-BRIDGE.005 | The game of a player sends no such byte sequence; the case arises only from a changed client, whose bytes then change nothing |
| The program holds a list of all commands with their arguments, and the build compares it with the rule files | N-PROTO.006 | A failed build never reaches a player. The rule that rejects a command with wrong arguments exists for a changed client: the game sends only commands of the list |
| A client and a server compare one number, the protocol version, when a connection starts, and the server refuses a client with another number | N-SERVER.003 | A client of another protocol version cannot read the bytes of the server, so no match can be played between them. The check of the version of the game that a player sees is a rule of `N3-network-online-services.md` (`PLAN.md`, gap `GO-05`) |
| While a match exists the server welcomes no further connection | N-SERVER.003 | No rule of a rule file that exists lets a person watch a running match or come back to it. What a spectator sees and how a player comes back are gaps `GW-05` and `GW-06` of `PLAN.md`, which `A3-saving-recordings-spectators.md` answers; until then every person of a match is connected before it starts |
| The seats of a setup name the connection of each human player, and the seat table ties connections to player numbers | N-SERVER.006, N-SERVER.008 | The rule fixes how the choice is carried, not who chooses: which person plays which player is decided where the setup is made (`Q-N1-002`) |
| The seed is formed from as many random bytes as a whole number has, without the highest bit | N-SERVER.007 | Every seed from 0 to the largest whole number is equally likely, and no player learns the seed during the match (`Q-F3-014`) |
| A command with wrong arguments or of a client without a player is rejected when the server receives it, before it is stored | N-SERVER.009 | The game of a player sends no such command. Rejecting it later, when it is applied, would change nothing a player sees |
| The order of the acts between two ticks: the rewind, the waiting commands, the views, the reading of the pause, the other waiting byte sequences, the waits | N-SERVER.012 | Another order moves a view or the handling of a request by less than one tick, 0.05 s at the provisional tick rate |
| One view is sent to each client after every tick | N-SERVER.014 | §19.4 states that Godot places each object between its last two tick positions, so a client needs the positions of every tick. Fewer views would delay what a player sees by a further tick; the rule sends as many as the tick rate allows |
| The view after a rewind holds the events of the one tick in which the rewind was ordered | N-SERVER.014, N-SERVER.016 | The notice of the rewind (§15.4) is one of these events. The other events of that tick cover 0.05 s of game time that the player had already begun to see |
| A server with clients starts each tick one tick duration after the one before; a server that is late by more than one tick duration does not compute the missed ticks in a burst | N-SERVER.013 | The game time then passes at the tick rate. The second half applies only when the computer of the server cannot compute a tick in its duration, which §19.4 excludes by a factor of 20 |
| The clock of the pace counts whole nanoseconds, and the tick duration is rounded down to a whole nanosecond | N-SERVER.013, N-BRIDGE.006 | At 20 ticks per second the division leaves no remainder; at another tick rate the rounding is below one nanosecond for each tick |
| An event that is reported outside a tick, such as a text message during a pause, is sent at once and not with the next view | N-SERVER.016 | No view is sent during a pause, so the text message would otherwise arrive only when the pause has ended |
| The server program removes a match only on an order of the program that holds it | N-SERVER.017 | For the in-process server the order is the leaving of the match by the person whose game holds it. When a match over a network ends for the other players is a rule of `N3-network-online-services.md` |
| The jobs run on as many threads as the computer has processors | N-SERVER.018 | F-JOBS.005 makes the result of a tick the same for every thread count |
| The names of the two Godot classes, of their methods and signals, and of the file that names the library | N-BRIDGE.001, N-BRIDGE.002, N-BRIDGE.003, N-BRIDGE.004, N-BRIDGE.005, N-BRIDGE.008 | A player sees no name of the program |
| A script cannot send a fixed-point number: a Godot floating-point number is not converted | N-BRIDGE.004 | No command of §18.10 carries a fraction that a script would have to compute; a script that held such a number would hold a number that decides an outcome (§19.3) |
| The ratio between the two views is the real time since the latest view was handed over, divided by the tick duration, and it is 1 after a rewind and after a pause | N-BRIDGE.006 | §19.6 states that the client moves between the last two views. Another ratio moves a drawn position by less than the way of one tick; after a rewind the world is drawn at once where it was restored |
| The C interface has nine functions with the names and types of the rules; memory and jobs reach it through three function pointers | N-FFI.002, N-FFI.003, N-FFI.004 | §19.3 states that the interface is unused on PC, so no player of the game runs it |
| A match of the C interface is not paused, takes no command for a rewind count, and ends the program when memory runs out | N-FFI.002, N-FFI.003, N-FFI.005 | The interface is unused on PC. The program that calls it stands in the place of the server and carries out the pause and the check of N-SERVER.010 itself when a console port is made |
| The byte form of a snapshot of the C interface, and that restoring it changes no value of the ledger | N-FFI.007, N-FFI.009 | The interface is unused on PC. The form holds every state entry of the reversible state, so a restored state is the saved state in every bit |
| The automated build builds the C interface for the target `aarch64-unknown-none` and links a C program with it | N-FFI.001 | A failed build never reaches a player. §19.3 states that the library is kept compiling, and the Switch uses a 64-bit ARM processor (§19.8) |

## 12. Change history

- Version 1, 2026-12-10: first version, task `PP1-05a`.
