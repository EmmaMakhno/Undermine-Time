# How to read and write specification files

The specification states every rule of the game precisely enough that one session can program it, a second session can check it, and a test can prove it. `GDD.md` is the source of design decisions. The specification is derived from `GDD.md` and never decides a design question itself. This file states the format of every file under `spec/`. Its source is `PLAN.md` Part 5. Where Part 5 leaves a detail of a format open, section 8 of this file lists the choice that was made.

Four terms are used in this file:

- A **rule** is one statement of what the game does, with a fixed identifier.
- A **rule file** is a file of `spec/` that states rules. Every Markdown file of `spec/` is a rule file, except the seven files named in section 1.
- A **parameter** is one number of the game. Every parameter has one entry in `spec/params.toml`.
- An **entry** is one table of `spec/params.toml`. Section 5.1 names the three kinds of entry.

## 1. Files of `spec/`

| File | Content | Written by |
|---|---|---|
| `README.md` | This file | task `PP0-02` |
| `glossary.md` | Every term, defined once | sessions |
| `params.toml` | Every number, defined once. The code reads this file | sessions |
| `index.md` | For each rule: where it is stated, which tests prove it, which source files implement it | the tool `tools/spec-index`; never by hand |
| `questions.md` | Open questions for the owner, grouped by file | sessions |
| `changes.md` | Every change to an accepted rule, with date and decision | sessions |
| `tests.md` | The planned test for every number that `GDD.md` states as a result | sessions |
| `first-playable.md` | The rule identifiers that the first playable version contains | sessions |
| `F1-numbers-time-jobs.md` to `A6-statistics-crash-reports.md` | The 57 rule files of `PLAN.md` Part 5.5 | sessions |

The seven files that are not rule files are `README.md`, `glossary.md`, `index.md`, `questions.md`, `changes.md`, `tests.md` and `first-playable.md`. The tool reads no rule from them. It reads the citations of `tests.md` and `first-playable.md` and the question identifiers of `questions.md` (section 7).

## 2. Template of a rule file

Every rule file has the same ten sections, in this order, with these headings. Copy the template and replace the text in angle brackets. The tool fails if a section is missing, if a section stands twice or out of order, or if a heading of level 2 is not exactly one of the ten headings of the template (section 7).

````markdown
# <file code> <title>

## 1. Header

- Systems: <system identifiers, for example `W-WATER`>
- GDD sections: <for example §8.1, §8.2>
- Needs: <the rule files this file needs, or "none">
- Status: <draft | reviewed | accepted>
- Version: <whole number, starting at 1>

## 2. Function

<What the system does for the player, in a few sentences.>

## 3. State

<Every value the system stores: name, type, unit, range, and whether it is
reversible state or ledger (GDD §15.2, §15.3). A value missing from this
list may not exist in code.>

## 4. Rules

### <rule identifier, for example W-WATER.014>

<One statement. It cites parameters as param:<identifier> and never repeats a number.>

Origin: <GDD section or owner decision the rule comes from>

## 5. Parameters

<The identifiers of the numbers the rules use, one per line, each written as param:<identifier>.>

## 6. Commands and events

<What a player can order, and what the system reports to other systems and to the view.>

## 7. Interactions

<The rule identifiers of other files that this file reads or changes.>

## 8. Tests

<For each rule, a case with starting state, action and expected result in
numbers. Every number that the GDD states as a result of the rule appears here (GDD §19.7).>

## 9. Questions for the owner

<Each question states what the GDD says, the options with their practical
effects, and a recommendation. The file cannot be accepted while a question is open.>

## 10. Change history

<One line per version: version, date, what changed.>
````

The header is a list of exactly five lines: `- Systems:`, `- GDD sections:`, `- Needs:`, `- Status:` and `- Version:`. The systems are separated by commas, and each is a system identifier of `PLAN.md` Part 5.5. The version is a whole number, starting at 1.

Meaning of the three values of "Status" in the header:

- **draft**: a session wrote the file and no review has taken place.
- **reviewed**: a review session checked the file and a correction session closed the differences.
- **accepted**: the owner accepted the file. An accepted file changes only by the change procedure of `PLAN.md` Part 9.4.

## 3. Rule identifiers

A rule identifier is the system identifier, a dot and a number. Example: `W-WATER.014`.

- The **system identifier** is one or more capital letters, a hyphen, a capital letter, and then capital letters or digits. Examples: `W-WATER`, `F-FIX`, `A-L10N`. `PLAN.md` Part 5.5 lists the 88 system identifiers. The tool holds the same list and fails for a rule whose system identifier is not in it.
- The **number** has exactly three digits and is filled with zeros on the left: `001`, `014`, `120`. The first number of a system is `001`; `000` is not a number. A system therefore has at most 999 rules.

Four rules keep an identifier the same for the whole life of the project.

1. The number is assigned once, in order of creation, and is never reused or renumbered. The next new rule of a system takes the highest number that system ever used, plus one.
2. The identifier contains no file name and no section number. A rule that moves to another section or file keeps its identifier. Only `index.md` changes.
3. A withdrawn rule keeps its identifier with the status "withdrawn" and the decision that withdrew it. A rule split in two keeps its identifier for the first part and takes a new number for the second.
4. Every test and every source function that implements a rule carries the identifier in a comment of fixed form. The form of that comment is not fixed yet (section 9).

A **citation** of a rule is the rule identifier written anywhere in a rule file, in `tests.md` or in `first-playable.md`, outside a fenced code block. The tool fails if the cited rule does not exist.

## 4. Format of a rule

Rules stand in the section with the heading `## 4. Rules`. Each rule has this form:

```markdown
### S-TOWER.007

A tower attacks a target that is at most param:tower.range.base away.

Origin: GDD §4.3
```

- The rule starts with a heading of level 3 (three `#` characters). The text of the heading is the rule identifier and nothing else.
- The statement follows the heading. It is one statement. A rule without a statement is an error.
- A line that starts with `Origin:` names the GDD section or the owner decision the rule comes from. A GDD section is written with the sign `§`. An owner decision is named by its file in `docs/decisions/`. A rule whose `Origin:` line is missing, or names neither, is an error.
- A withdrawn rule has two more lines. The statement stays in the file.

```markdown
### S-TOWER.003

A tower attacks the target with the fewest hit points.

Origin: GDD §4.3
Status: withdrawn
Withdrawn by: docs/decisions/2027-01-15-tower-targets.md
```

A rule without a `Status:` line has the status "active". The line `Status:` accepts only `active` and `withdrawn`. A withdrawn rule needs the line `Withdrawn by:`. An active rule may not have it.

Inside the section "Rules", every piece of text must belong to a rule with an identifier. The section therefore contains no introduction before the first rule heading. Headings of level 4 and deeper are allowed inside a rule, if their text does not have the form of a rule identifier. A heading whose text has the form of a rule identifier is allowed only as a heading of level 3 inside the section "Rules"; anywhere else it is an error.

A section of `GDD.md` is cited as `§` followed by its number, for example `§10.5`. The tool fails if a rule file cites a section that `GDD.md` does not have.

## 5. Parameters

### 5.1 `spec/params.toml`

`spec/params.toml` has one entry per number:

```toml
[tower.range.base]          # identifier used in rule text and in code
value  = "6"                # exact decimal text; converted to fixed-point at build time
unit   = "cells"
status = "decided"          # decided | provisional | set
gdd    = "§4.3"
gdd_rows = ['Tower range and sight']
gdd_text = '\(6+h\)'
rules  = ["S-TOWER.007"]
```

- **decided**: the GDD states the value as decided. It changes only by the change procedure of `PLAN.md` Part 9.4.
- **provisional**: GDD §21 lists the value as open, or the specification had to supply it. The entry cites the question that the owner answered, with the key `question`.
- **set**: a balance round fixed the value. The entry cites the report of that round, with the key `report`.

The status of an entry that comes from GDD §23 follows the row of §23. Where §23 and the section it cites disagree, the entry keeps the status of §23, a question in `questions.md` states the disagreement, and the entry cites the question.

An entry has these keys. The tool fails for a key that is not in this table.

| Key | Required | Content |
|---|---|---|
| `value` | one of three, see below | The number, as exact decimal text in a string: an optional `-`, digits, and an optional decimal point with digits |
| `value_missing` | one of three | `true`: `GDD.md` states no value yet. The entry has no `value`. No session invents a value |
| `formula_only` | one of three | `true`: the number follows from a formula, from a definition or from other entries. The entry has no `value` and has the keys `formula` and `derived_from` |
| `unit` | yes | The unit of the value: one text of the list in section 5.4 |
| `status` | yes | `decided`, `provisional` or `set` |
| `gdd` | yes | The GDD section that defines the number, written with `§`. The section must exist in `GDD.md` |
| `gdd_rows` | one of `gdd_rows` and `origin` | The rows of GDD §23 the entry belongs to (section 5.3) |
| `origin` | one of `gdd_rows` and `origin` | For an entry that no row of §23 states: what requires the entry. The text starts with `PLAN.md Part ` and the number of the part, or with `docs/decisions/` and the name of a decision file |
| `gdd_text` | for every entry with `value` and `gdd_rows` | The exact part of the value cell of the §23 row that states the value (section 5.3) |
| `gdd_results` | no; only with `formula_only` and `gdd_rows` | The exact parts of the value cell of the §23 row that state results of the formula (section 5.3) |
| `formula` | for `formula_only` | The formula as plain text. For an entry with `value` or `value_missing`: the formula in which the number is a constant. Every constant of a formula has its own entry. The numbers e, pi and the golden ratio phi are not parameters; a value that the GDD states as a rounded result of phi, such as `unit.move.uphill_percent`, is an entry with that rounded value |
| `derived_from` | for `formula_only`; not allowed otherwise | The identifiers of the entries that the formula uses. The array is empty if the formula uses no entry. Each identifier must be another entry |
| `rules` | no | The rule identifiers that use the number. If the key is present, it must name exactly the rules whose text refers to the entry |
| `range` | no | Two decimal texts: the lower and the upper limit for balance searches. Absent for decided values |
| `question` | for every entry that a question of `questions.md` concerns | The identifier of the question, for example `Q-GEN-015`. The question must exist in `questions.md` |
| `report` | for the status `set` | The report of the balance round that fixed the value |
| `note` | no | One or two sentences that a reader needs to use the number correctly |

Every entry has exactly one of `value`, `value_missing = true` and `formula_only = true`.

**Deviation from `PLAN.md` Part 5.4.** Part 5.4 states "one entry per number", and its example entry has a value. This file allows two kinds of entry without a number:

- `value_missing = true`: the GDD names the number and states no value. The entry reserves the identifier, so rule files can cite the number before the owner decides it. A rule that cites such an entry cannot be programmed until the entry receives a value.
- `formula_only = true`: the number is a result. It follows from other entries or from a formula without a constant. The entry holds no value, so that the result cannot differ from the numbers it follows from. Examples: `ladder.reach.max` is `ladder.stack.soldiers_max` plus `ladder.reach.offset`; `gate.open.time` is `gate.close.time` divided by `gate.open.time_divisor`. A rule that cites such an entry also cites the entries of `derived_from`. The build step of Part 5.4 computes the result from the formula; file `F3` fixes how.

A number that appears in two places of the GDD has one entry. A number that the GDD states as a result of other numbers is `formula_only`. A constant that a formula of the GDD uses and that §23 does not list has an entry with `origin` in place of `gdd_rows`.

A table of `params.toml` that has a key of its own is an entry and must have this form. A table that holds only other tables, such as `[tower]`, is not an entry. An entry may not contain another table.

### 5.2 Parameter references in rule files

A rule file refers to a parameter by the text `param:` followed directly by the parameter identifier, with no space: `param:tower.range.base`. Rule text cites the parameter in this way and never repeats the number. The section "Parameters" of a rule file lists every parameter the file uses in the same way.

The reference ends at the first character that is not a small letter, a digit, an underscore or a dot. A dot at the end of the reference is read as the end of a sentence and is not part of the identifier.

A rule file can refer to an entry of each of the three kinds. `index.md` shows for each parameter which kind it is.

### 5.3 Link between `params.toml` and GDD §23

GDD §23 is the table of numbers for readers. `params.toml` is the file the code reads. A test compares the two, so they cannot differ.

**Linking method.** Every entry that comes from §23 has the key `gdd_rows`. It is an array of strings. Each string is the exact text of the first cell of one row of §23, the cell in the column "Parameter". An entry with a value also has the key `gdd_text`: the exact part of the value cell of the row that states the value. The strings are TOML literal strings in single quotes, so the backslashes of a formula such as `\(C_d\)` stay unchanged:

```toml
[ladder.climb.up_percent]
value = "90"
unit = "percent"
status = "provisional"
gdd = "§5.6"
gdd_rows = ['Ladder climbing speed']
gdd_text = '90% up'
```

The value cell of the row "Ladder climbing speed" is `90% up, 110% down`. The text `90% up` occurs in it once and holds one number, 90, which is the value of the entry. The words around the number show which number of the cell the entry holds, so two entries of one row cannot exchange their values without a failure of the test.

An entry with `formula_only = true` can have the key `gdd_results`, an array of such texts. Each text marks numbers of the cell that are results of the formula, for example `'13 levels'` for `ladder.reach.max`.

One row can have several entries. One entry without `gdd_text` and `gdd_results` can belong to several rows when §23 lists the same number twice. If the text of a cell changes in `GDD.md`, the same change is made in `gdd_rows`, `gdd_text` and `gdd_results`.

**The test.** `tools/spec-index/tests/params_gdd23.rs` reads `GDD.md`, `spec/params.toml` and `spec/questions.md`. It runs with `cargo test --manifest-path tools/spec-index/Cargo.toml`. The rows of §23 are the table rows between the heading `# 23.` and the next heading of level 1. The test first runs the checks of the tool on `params.toml` (section 7, cases 14 and 15), so every entry has the form of section 5.1 and 5.4. It then fails in these cases:

1. A row of §23 has no entry that cites it, or two rows have the same first cell.
2. An entry cites a row that §23 does not have.
3. The key `gdd` of an entry differs from the cell "Section" of a row it cites.
4. The status differs. A row with the status `settled` needs `decided`. A row with the status `provisional` or `open` needs `provisional` or `set`. Three rows have a status cell with more words. The test holds a list of these cells (`MIXED_STATUS_CELLS`) with the status that an entry of each kind must have: for `settled form; \(C\), \(a\), \(H_0\) open`, a `formula_only` entry needs `decided` and a `value_missing` entry needs `provisional`; for `\(\beta\) open`, a `value_missing` entry needs `provisional`; for `settled form`, a `formula_only` entry needs `decided`. Any other kind of entry in these rows, and any status cell that is not in the list, is a failure.
5. A row has the value `—` and an entry that cites it lacks `value_missing = true`; or an entry has `value_missing = true` and neither the value cell nor the status cell of the row contains the word "open".
6. An entry with `value` and `gdd_rows` has no `gdd_text`; or an entry with `gdd_text` or `gdd_results` cites more than one row; or a text of `gdd_text` or `gdd_results` does not occur exactly once in the value cell of the row.
7. The part of the cell that `gdd_text` marks does not hold exactly one number, or that number is not the `value` of the entry, compared as text.
8. A number that the value cell states outside its formulas is marked by no entry, or by more than one. A number that is not a parameter is marked by a line of the list `NOT_A_PARAMETER` of the test, which holds the row, the part of the cell and the reason. The list has one line: the numerator 1 of "1/3 of its maximum hit points".
9. The value cell of a row holds a formula, and no entry that cites the row has the key `formula`.

A formula in a cell is the text between `\(` and `\)`. A number in a cell is a run of digits, with an optional decimal part. `1,400` is read as 1400. The minus sign `−` before a number makes it negative. Digits after `_` are a subscript and are not a number. Numbers written as words ("one cube") are not read. A number inside a formula need not be marked; if an entry holds it, `gdd_text` marks it.

The test file also proves that each of the seven changes of finding 15 of `docs/tasks/PP0-02-review.md` fails: two values of one row exchanged (three cases), another number of the same cell (two cases), a changed unit, and a new table without `gdd_rows`.

### 5.4 Identifiers, scales and units of entries

**Pattern.** A parameter identifier is the name of the table. It has exactly three parts, joined by dots: `system.subject.quantity`. Each part starts with a small letter and holds small letters, digits and underscores.

| Part | Content | Examples |
|---|---|---|
| `system` | The thing or the mechanism of the game that the number belongs to. A noun in the singular; never a verb | `tower`, `unit`, `spy`, `water`, `time_worm` |
| `subject` | The part, the case or the activity of the system that the number describes | `move` in `unit.move.speed`, `permaculture` in `farm.permaculture.yield_factor`, `build` in `glider.build.time` |
| `quantity` | What the number measures. Its last word is the kind of quantity | `speed`, `uphill_percent`, `grace_time`, `soldiers_max` |

Rules for the part `quantity`:

1. The identifier holds no symbol of a GDD formula. The entry names the symbol in `note`, for example "Constant C".
2. An upper limit ends with `max`, a lower limit with `min`. The word stands after the word of the quantity: `time_max`, `soldiers_max`.
3. A duration ends with `time`. The time between two repetitions of one event ends with `interval`.
4. A payment made once ends with `cost`, with the resource before it if the entry is for one resource: `timber_cost`. A payment per second ends with `cost_rate`.
5. A number that divides another ends with `divisor`. A number that is added to another ends with `offset`.

**Scale.** The last word of the identifier fixes the scale of the value, so the build step of `PLAN.md` Part 5.4 can read it without the unit text:

| Last word | Scale | Unit |
|---|---|---|
| `_percent` | A percentage: 90 means 90 percent, the ratio 0.9 | `percent`, `percent per minute`, `percent per second`, `percent per level` |
| `_factor` | A plain ratio that multiplies another quantity: 2 means two times | `none` |
| `_fraction` | A plain ratio between 0 and 1 | `none` |

A unit that starts with `percent` is allowed only for an identifier that ends with `_percent`. What the percentage or the ratio refers to stands in `note`.

Five more last words fix the unit: `time` allows `s` and `minutes`; `interval` allows `s`, `minutes` and `ticks`; `radius` allows `cells`; `speed` allows `cells per second`; `hit_points` allows `hit points` and `hit points per level`.

**Units.** `unit` holds one text of this list: `none`, `not stated in GDD`, `percent`, `percent per minute`, `percent per second`, `percent per level`, `s`, `minutes`, `ticks`, `ticks per second`, `cells`, `cells per second`, `cells per soldier`, `levels`, `degrees`, `cubes`, `hit points`, `hit points per level`, `hit points per second`, `damage per second`, `hits per second`, `soldiers`, `workers`, `spies`, `units`, `worms`, `gliders`, `population`, `players`, `slides per tick`, `levels per second squared`, `resources`, `food`, `timber`, `stone`, `metal`, `crystals`, `crystals per second`. `none` is for a number without unit. `not stated in GDD` is for a number whose unit the GDD does not give. A session that needs a new unit adds it to the list `ALLOWED_UNITS` of the tool and to this paragraph in the same commit.

## 6. `questions.md` and `changes.md`

- A session that finds a contradiction or a gap in `GDD.md` does not resolve it. It writes the finding into `questions.md`, and the owner decides. `questions.md` states the format of an entry: what the GDD says with its numbers, the options with their effect in play, and a recommendation.
- A question has a heading of level 3 that starts with the question identifier and a colon: `### Q-GEN-015: ...`. An entry of `params.toml` that the question concerns cites the identifier with the key `question`.
- Every change to a rule of an accepted file adds one line to `changes.md`. `changes.md` states the format of a line.

## 7. The tool `tools/spec-index`

The tool is a Rust program. Run it from the root of the repository:

```
cargo run --manifest-path tools/spec-index/Cargo.toml -- spec
```

The argument is the specification directory. Without an argument the tool uses `spec`.

**What it reads.** Every Markdown file in the directory, `params.toml` in the directory, and `GDD.md` in the directory above. From a rule file (section 1) it reads rules, citations and parameter references. From `tests.md` and `first-playable.md` it reads citations and parameter references. From `questions.md` it reads the question identifiers. From `GDD.md` it reads the section numbers: the number at the start of each heading. It does not read the other four files of section 1. If `params.toml` does not exist, the tool treats it as a file without parameters. If `GDD.md` does not exist, the tool treats it as a file without sections, so every citation of a GDD section fails.

In every file, the tool ignores the lines of a fenced code block. A fenced code block opens with a line that starts with three or more backticks or three or more tildes. It closes with a line that holds only the same character, at least as many times as the opening line. A shorter fence or a fence of the other character inside the block is text of the block.

**What it checks.** The tool reports an error in these cases:

1. **Duplicate identifier.** Two rule headings, in one file or in two files, have the same identifier.
2. **Rule without identifier.** A heading of level 3 inside the section "Rules" is not a rule identifier as section 3 defines it; or text stands inside the section "Rules" and belongs to no rule.
3. **Misplaced rule heading.** A heading has the form of a rule identifier, with any count of digits, and is not a heading of level 3 inside the section "Rules".
4. **Unknown system.** The system identifier of a rule is not one of `PLAN.md` Part 5.5.
5. **Rule without statement.**
6. **Rule without origin.** The rule has no `Origin:` line, or the line names neither a GDD section (`§`) nor a file of `docs/decisions/`.
7. **Invalid status.** The text after `Status:` is neither `active` nor `withdrawn`.
8. **Withdrawn rule without decision.** A withdrawn rule has no `Withdrawn by:` line; or an active rule has one.
9. **Missing section.** A rule file lacks one of the ten sections of section 2. A rule file without the section `## 4. Rules` is this error.
10. **Malformed file.** A heading of level 2 is not one of the ten headings; a section stands twice or after a later section; the header lacks one of its five lines, has a line twice, has another line, names a system that Part 5.5 does not list, has a status other than draft, reviewed and accepted, or has a version that is not a whole number from 1.
11. **Parameter that `params.toml` lacks.** A rule file, `tests.md` or `first-playable.md` contains `param:<identifier>`, and `params.toml` has no entry of that name. The check covers every section of a rule file. The text `param:` without an identifier directly after it is also this error.
12. **Citation of a rule that does not exist.** A rule file, `tests.md` or `first-playable.md` contains a text of the form of a rule identifier, with any count of digits, and no rule has this identifier.
13. **Citation of a GDD section that does not exist.** A rule file, `tests.md` or `first-playable.md` contains `§<number>`, and `GDD.md` has no heading that starts with this number.
14. **`params.toml` cannot be read as TOML**, or a key stands outside every table. A table that is defined twice is this error.
15. **Invalid entry of `params.toml`.** An entry does not have the form of sections 5.1 and 5.4: the identifier does not have three parts; a key is unknown; the entry does not have exactly one of the three kinds; `value` is not decimal text in a string; `unit` is missing, is not in the list, or does not fit the last word of the identifier; `status` is not one of the three values; the status is `set` and `report` is missing; `gdd` is missing, names no section, or names a section that `GDD.md` does not have; the entry has neither `gdd_rows` nor `origin`, or both; `origin` names neither a part of `PLAN.md` nor a decision file; `gdd_text` or `gdd_results` stands in an entry of the wrong kind; a `formula_only` entry lacks `formula` or `derived_from`, or `derived_from` names something that is not another entry; `range` is not two ordered decimal texts or stands in a decided entry; `rules` differs from the rules whose text refers to the entry, or names a rule that does not exist; `question` names a question that `questions.md` does not have.

**What it writes.** If no check fails, the tool writes `index.md` into the directory and ends with exit code 0. If a check fails, the tool prints every error with file name and line number, does not write `index.md`, and ends with exit code 1. If a file cannot be read or written, the tool ends with exit code 2.

**Format of `index.md`.** Six count lines, then the section "Rules" with one table, then the section "Parameters" with one table.

The six count lines state the number of rules, of rule files, of parameters in `params.toml`, of parameters with a value, of parameters with a missing value, and of parameters that are formula only. The last three numbers add up to the third.

The table of the section "Rules" has one row per rule. The rows are sorted by system identifier and then by number.

| Column | Content |
|---|---|
| Rule | The rule identifier |
| Status | "active" or "withdrawn" |
| Withdrawn by | The text of the rule's `Withdrawn by:` line: the decision that withdrew the rule |
| Stated in | The rule file and the line number of the rule heading. Every rule stands in the section "4. Rules" of its file |
| Origin | The text of the rule's `Origin:` line |
| Parameters | The parameters that the text of the rule refers to. A parameter without a value is followed by its kind in brackets: `(value missing)` or `(formula only)` |
| Tests | The tests that prove the rule. Always `-` in this version of the tool (section 9) |
| Source files | The source files that implement the rule. Always `-` in this version of the tool (section 9) |

The table of the section "Parameters" has one row per parameter of `params.toml`. The rows are sorted by parameter identifier.

| Column | Content |
|---|---|
| Parameter | The parameter identifier |
| Kind | `value`: the entry has the key `value`. `value missing`: the entry has `value_missing = true`. `formula only`: the entry has `formula_only = true` |
| Rules | The rules whose text refers to the parameter |

An empty cell is written as `-`. The file contains no date, so two runs on the same input write the same file.

## 8. Choices made where `PLAN.md` Part 5 leaves a format open

1. A rule is a heading of level 3 inside the section "Rules", and the heading text is only the identifier (section 4).
2. The number of a rule identifier has exactly three digits, from `001` (section 3).
3. The origin of a rule is a line that starts with `Origin:`. The status of a withdrawn rule is the line `Status: withdrawn`, and the decision is a line that starts with `Withdrawn by:` (section 4).
4. A parameter reference is `param:` followed by the identifier (section 5.2).
5. A table of `params.toml` with a key of its own is an entry, and an entry has exactly one of the key `value`, the key `value_missing = true` and the key `formula_only = true` (section 5.1). The two kinds without a number are a deviation from Part 5.4; section 5.1 states it.
6. A parameter identifier has three parts, `system.subject.quantity`, and its last word fixes the scale (section 5.4). The example of Part 5.4, `tower.range_base`, has two parts; the entry is `tower.range.base`.
7. The keys `gdd_rows`, `gdd_text`, `gdd_results`, `origin`, `formula`, `derived_from`, `question`, `report` and `note` are additions to the keys of Part 5.4 (section 5.1).
8. The section headings of a rule file carry their number: `## 4. Rules`. The tool accepts no other spelling.
9. The header of a rule file is a list of five lines (section 2).
10. The tool reads no rule from the seven files named in section 1.
11. The tool ignores fenced code blocks.
12. `index.md` has two Markdown tables, one of rules and one of parameters (section 7).
13. An entry of `questions.md` and a line of `changes.md` have the formats those files state.

## 9. What the tool does not do yet

`PLAN.md` Part 5.3 names work of the tool that needs tests and source code to exist. Task `PP1-06` creates the crates; that task or a later one adds the following.

- The tool does not read tests or source code. The columns "Tests" and "Source files" of `index.md` are therefore empty, and the fixed form of the comment that carries a rule identifier is not defined (`PLAN.md` Part 5.3, rule 4).
- The tool does not fail for a rule of a built system without a test.
- The tool does not fail for a parameter that is defined and not used. No rule file exists yet, so every entry is unused today. The half "used and not defined" is implemented (section 7, case 11).
- The case "a GDD section cited that no longer exists" of Part 5.3 is implemented as case 13 of section 7: the tool compares each cited section with the headings of the present `GDD.md`. It does not know which sections an earlier version of `GDD.md` had.

Limits of the present checks:

- The tool does not check that a statement is one statement, and does not check the content of the sections other than "Header" and "Rules".
- The tool does not read files in a subdirectory of `spec/`.
- The tool does not check that no entry is derived from itself through other entries.
- An entry with `value_missing = true` cites a question only if a question exists. The session that writes the rule file which uses the entry writes the question (`STATUS.md`, defects outside tasks).
- The comparison of GDD §23 with `params.toml` is a test of the tool (section 5.3), not a check of the command line.
