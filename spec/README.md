# How to read and write specification files

The specification states every rule of the game precisely enough that one session can program it, a second session can check it, and a test can prove it. `GDD.md` is the source of design decisions. The specification is derived from `GDD.md` and never decides a design question itself. This file states the format of every file under `spec/` and the procedure by which a rule file is written and reviewed. Its source is `PLAN.md` Part 5. Where Part 5 leaves a detail of a format open, section 8 of this file lists the choice that was made.

**Order of reading.** A session that writes or reviews a rule file reads the whole file. Sections 1 to 9 keep the numbers they had before task `PP1-18`, because other files cite them; sections 10 to 15 were added by that task. The sections by subject:

| Subject | Sections |
|---|---|
| The files of `spec/` and the template of a rule file | 1, 2 |
| The form of each of the twelve sections of a rule file | 2 (header), 3 and 4 (rules), 5.2 (parameter references), 10 (the other sections) |
| The nine conditions of a rule and the words that leave a reading open | 11 |
| One complete example of a rule file | 12 |
| The five steps a to e, their checklists, and the form of a review report | 13 |
| How expected numbers of tests are computed | 14 |
| `params.toml`, `questions.md`, `changes.md` | 5, 6 |
| The comment that carries a rule identifier in tests and source code | 15 |
| The tool: what it checks, what it writes, what it does not check | 7, 9 |

Four terms are used in this file:

- A **rule** is one statement of what the game does, with a fixed identifier.
- A **rule file** is a file of `spec/` that states rules. Every Markdown file of `spec/` is a rule file, except the seven files named in section 1.
- A **parameter** is one number of the game. Every parameter has one entry in `spec/params.toml`.
- An **entry** is one table of `spec/params.toml`. Section 5.1 names the three kinds of entry.

## 1. Files of `spec/`

| File | Content | Written by |
|---|---|---|
| `README.md` | This file | tasks `PP0-02`, `PP1-18`, `PP1-19`, `PP1-18s` and `HX-14` |
| `glossary.md` | Every term, defined once | sessions |
| `params.toml` | Every number, defined once. The code reads this file | sessions |
| `index.md` | For each rule: where it is stated, which tests prove it, which source files implement it | the tool `tools/spec-index`; never by hand |
| `questions.md` | Open questions for the owner, grouped by file | sessions |
| `changes.md` | Every change to a rule of a file that has had the status "reviewed" or "accepted", with date and decision | sessions |
| `tests.md` | The planned test for every number that `GDD.md` states as a result | sessions |
| `first-playable.md` | The rule identifiers that the first playable version contains | sessions |
| `F1-numbers-time-jobs.md` to `A6-statistics-crash-reports.md` | The 57 rule files of `PLAN.md` Part 5.5 | sessions |
| `calc/<file code>.py` | One calculation script per rule file. It computes the expected numbers of the tests of the file from `params.toml` (section 14) | sessions |
| `calc/README.md` | The form of a calculation script | task `PP1-18` |

The **file code** of a rule file is the text of its name before the first hyphen: `F1` for `F1-numbers-time-jobs.md`.

The seven files that are not rule files are `README.md`, `glossary.md`, `index.md`, `questions.md`, `changes.md`, `tests.md` and `first-playable.md`. The tool reads no rule from them. It reads the citations of `tests.md` and `first-playable.md`, the questions of `questions.md` with their status, and the table "Chosen words" of `glossary.md` (section 7).

## 2. Template of a rule file

Every rule file has the same twelve sections, in this order, with these headings (`PLAN.md` Part 5.2). Copy the template and replace the text in angle brackets. The tool fails if a section is missing, if a section stands twice or out of order, or if a heading of level 2 is not exactly one of the twelve headings of the template (section 7). Sections 3, 4, 5.2 and 10 state the exact form of the content of each section, and section 12 shows every form once.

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

## 3. Coverage of the GDD

| GDD section | Sentence | Stated by |
|---|---|---|
| <§ and number> | <the first words of the sentence> | <rule identifiers, or one of the marks "Explanation:", "Other file:", "Question:" with its reason> |

## 4. State

| Name | Type | Unit | Range | Start | Kind |
|---|---|---|---|---|---|
| `<name>` | <type> | <unit> | <range> | <starting value> | <reversible | ledger> |

## 5. Rules

### <rule identifier, for example W-WATER.014>

<One statement. It cites parameters as param:<identifier> and never repeats a number.>

Origin: <GDD section or owner decision the rule comes from>

## 6. Parameters

- param:<identifier>

## 7. Commands and events

### Command: `<name>`

- Given by: <who may give the command>
- Arguments: <each argument with its type and range, or "none">
- Rejected by: <the rule that rejects an invalid command>

### Event: `<name>`

- Reported to: <the systems that receive the event, or "the view">
- Content: <the values the event carries, or "none">
- Reported by: <the rule that reports the event>

## 8. Interactions

| Rule | Kind | Other rule | State value |
|---|---|---|---|
| <rule of this file> | <reads | changes | is read by | is changed by> | <rule of the other file> | `<name>` |

## 9. Tests

### Case <number>: <title>

- Rules: <the rule identifiers the case proves>
- Start: <the starting state, in numbers>
- Action: <what happens>
- Expected: <name> = <number> <unit>; <GDD §<section> | computed <file code>.py>

## 10. Questions for the owner

- <question identifier>

## 11. Choices of the specification

| Choice | Rule | Why a player cannot see or use the difference |
|---|---|---|
| <the detail that the rule fixes and the GDD does not state> | <rule identifier> | <the reason> |

## 12. Change history

- Version <number>, <date as YYYY-MM-DD>: <what changed>
````

The first line of the file that holds text is the title line: a heading of level 1 with the file code, one space and the title, `# S2 Towers` for `S2-towers.md`. No text stands between the title line and the heading `## 1. Header`, and the file has no second heading of level 1. Three sections have headings below their own: "Rules" (section 4), "Commands and events" and "Tests" (sections 10.4 and 10.6), the last two of level 3 only. The other nine sections have none. The tool fails for each difference from this paragraph (section 7, case 10).

The header is a list of exactly five lines: `- Systems:`, `- GDD sections:`, `- Needs:`, `- Status:` and `- Version:`. The systems are separated by commas, and each is a system identifier of `PLAN.md` Part 5.5. The version is a whole number, starting at 1.

Meaning of the three values of "Status" in the header:

- **draft**: a session wrote the file and no review has taken place; or the change procedure of `PLAN.md` Part 9.4 changed a rule of the file, and the review and the correction of that change have not yet taken place.
- **reviewed**: the closing review of step e found no open difference (section 13). Since 2026-12-10, the correction of step d sets this status after the one review of step b, and steps c and e are not performed (`docs/decisions/2026-12-10-faster-procedure.md`, section 2). A later task may start on a reviewed file (`docs/decisions/2026-12-09-pipeline.md`, item 4).
- **accepted**: the owner accepted the file. Only the owner's acceptance sets this status; no session sets it for the owner. An accepted file changes only by the change procedure of `PLAN.md` Part 9.4.

The session that changes a rule of a reviewed or accepted file by the change procedure sets the status "draft". Step 3 of the procedure has a review session check the changed sections; one review and one correction then set a file "reviewed" again, as for a new file since 2026-12-10, and only the owner sets it "accepted" again. Task `PP1-22` set the files `F1`, `F2`, `F3`, `A1` and `N1` to "draft" in this way, the reviews `PP1-21b` and `PP1-21c` checked the change, and task `PP1-21d` corrected the files and set them "reviewed".

## 3. Rule identifiers

A rule identifier is the system identifier, a dot and a number. Example: `W-WATER.014`.

- The **system identifier** is one or more capital letters, a hyphen, a capital letter, and then capital letters or digits. Examples: `W-WATER`, `F-FIX`, `A-L10N`. `PLAN.md` Part 5.5 lists the 88 system identifiers. The tool holds the same list and fails for a rule whose system identifier is not in it.
- The **number** has exactly three digits and is filled with zeros on the left: `001`, `014`, `120`. The first number of a system is `001`; `000` is not a number. A system therefore has at most 999 rules.

Four rules keep an identifier the same for the whole life of the project.

1. The number is assigned once, in order of creation, and is never reused or renumbered. The next new rule of a system takes the highest number that system ever used, plus one.
2. The identifier contains no file name and no section number. A rule that moves to another section or file keeps its identifier. Only `index.md` changes.
3. A withdrawn rule keeps its identifier with the status "withdrawn" and the decision that withdrew it. A rule split in two keeps its identifier for the first part and takes a new number for the second.
4. Every test and every source function that implements a rule carries the identifier in a comment of fixed form. Section 15 states the form.

A **citation** of a rule is the rule identifier written anywhere in a rule file, in `tests.md` or in `first-playable.md`, outside a fenced code block. The tool fails if the cited rule does not exist.

## 4. Format of a rule

Rules stand in the section with the heading `## 5. Rules`. Each rule has this form:

```markdown
### S-TOWER.007

A tower attacks a target that is at most param:tower.range.base away.

Origin: GDD §4.3
```

- The rule starts with a heading of level 3 (three `#` characters). The text of the heading is the rule identifier and nothing else.
- The statement follows the heading. It is one statement. A rule without a statement is an error.
- A line that starts with `Origin:` names the GDD section or the owner decision the rule comes from. A GDD section is written with the sign `§`. An owner decision is named by the path of its file, `docs/decisions/<name>.md`; the text `docs/decisions/` without a file name names no decision. A rule whose `Origin:` line is missing, or names neither, is an error. A named decision file that does not exist is an error (section 7, case 6).
- A withdrawn rule has two more lines. The statement stays in the file.

```markdown
### S-TOWER.003

A tower attacks the target with the fewest hit points.

Origin: GDD §4.3
Status: withdrawn
Withdrawn by: docs/decisions/2027-01-15-tower-targets.md
```

A rule without a `Status:` line has the status "active". The line `Status:` accepts only `active` and `withdrawn`. A withdrawn rule needs the line `Withdrawn by:`. An active rule may not have it.

- A rule that is written for the recommended option of a question that the owner has not answered has one more line, `Question:` with the question identifier (section 10.7). The session that enters the owner's answer removes the line.

```markdown
### S-TOWER.009

A tower attacks the enemy unit with the smallest distance from the tower.

Origin: GDD §4.3
Question: Q-S2-001
```

**The statement.** The statement of a rule is every line between the rule heading and the next rule heading that is not one of the lines `Origin:`, `Status:`, `Withdrawn by:` and `Question:`. The text of a heading of level 4 or deeper inside the rule is part of the statement. Section 11 states the nine conditions that a statement meets. Three points of form follow from them, and the tool checks all three for every active rule (section 7, cases 21, 22 and 23):

1. **Words.** The statement contains no word of the list of section 11, condition 7, and no word that the table "Chosen words" of `glossary.md` lists as no longer used. For this check the tool joins the lines of the statement with one space, so a phrase of several words is found when a line break divides it.
2. **Numbers.** The statement contains no number in digits outside a parameter reference. Two numbers are allowed: `0` and `1`. They are allowed where they are part of the structure of the statement: 0 as the lower limit of a quantity or as "none", 1 as one step of a count ("rises by 1"). A 0 or a 1 that a balance change could alter is a parameter. Digits inside a rule identifier, a question identifier, a citation of a GDD section or a parameter reference are not numbers. Digits that follow a letter or an underscore directly are part of a name and are not numbers: `F1`, `step_3`. Digits that a letter follows directly are a number, and the tool reports them together with the letters: `30s`, `2x`, `3rd`, `1e6`, `0x10`. A quantity with its unit is a parameter, and "the third" is written as a word. A count written as a word is allowed where the count is part of the structure of the statement and never a quantity of the game: "one of two", "both ends", "the first". The tool reads digits only; the review of step b checks numbers written as words.
3. **Formulas.** A formula is written as text inside the statement, not in a fenced code block, because the tool does not read a fenced code block and would see neither the parameters nor the numbers nor the words of the formula. The section "Rules" therefore holds no fenced code block; the tool fails for one (section 7, case 10). A statement holds no numbered list: the tool reads `2.` as a number. Parts of a statement are marked with letters, "(a)", "(b)".

The checks of words and numbers do not apply to a withdrawn rule. Its statement stays as it was when it was withdrawn.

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
- **provisional**: GDD §21 lists the value as open, or the specification had to supply it. The entry cites, with the key `question`, the question that the owner answered or the open question for whose recommended option the value is written.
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
| `question` | for every entry that a question of `questions.md` concerns, answered or open | The identifier of the question, for example `Q-GEN-015`. The question must exist in `questions.md`, and its line `- Parameters:` names the entry. Where several questions concern the entry, it cites one: an open question before an answered one; every one of them names the entry in its line `- Parameters:` |
| `report` | for the status `set` | The report of the balance round that fixed the value |
| `note` | no | One or two sentences that a reader needs to use the number correctly |

Every entry has exactly one of `value`, `value_missing = true` and `formula_only = true`.

**Deviation from `PLAN.md` Part 5.4.** Part 5.4 states "one entry per number", and its example entry has a value. This file allows two kinds of entry without a number:

- `value_missing = true`: the GDD names the number and states no value. The entry reserves the identifier, so rule files can cite the number before the owner decides it. A rule that cites such an entry cannot be programmed until the entry receives a value.
- `formula_only = true`: the number is a result. It follows from other entries or from a formula without a constant. The entry holds no value, so that the result cannot differ from the numbers it follows from. Examples: `ladder.reach.max` is `ladder.stack.soldiers_max` plus `ladder.reach.offset`; `gate.open.time` is `gate.close.time` divided by `gate.open.time_divisor`. A rule that cites such an entry also cites the entries of `derived_from`. The build step of Part 5.4 computes the result from the formula; file `F3` fixes how.

A number that appears in two places of the GDD has one entry. A number that the GDD states as a result of other numbers is `formula_only`. A constant that a formula of the GDD uses and that §23 does not list has an entry with `origin` in place of `gdd_rows`.

A table of `params.toml` that has a key of its own is an entry and must have this form. A table that holds only other tables, such as `[tower]`, is not an entry. An entry may not contain another table.

### 5.2 Parameter references in rule files

A rule file refers to a parameter by the text `param:` followed directly by the parameter identifier, with no space: `param:tower.range.base`. Rule text cites the parameter in this way and never repeats the number. The section "Parameters" of a rule file lists every parameter that an active rule of the file cites, one per line, in the form `- param:<identifier>` and with nothing else on the line. The tool fails if an active rule cites a parameter that the section does not list, if the section lists a parameter that no active rule of the file cites, or if a parameter is listed twice (section 7, case 18). A file whose rules cite no parameter holds the sentence of section 10.10.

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

A formula in a cell is the text between `\(` and `\)`. A number in a cell is a run of digits, with an optional decimal part. `1,400` is read as 1400. The minus sign `−` before a number makes it negative. Digits after `_` are a subscript and are not a number. Numbers written as words ("one prism") are not read. A number inside a formula need not be marked; if an entry holds it, `gdd_text` marks it.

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

**Units.** `unit` holds one text of this list: `none`, `not stated in GDD`, `percent`, `percent per minute`, `percent per second`, `percent per level`, `s`, `minutes`, `ticks`, `ticks per second`, `cells`, `cells per second`, `cells per soldier`, `levels`, `degrees`, `prisms`, `hit points`, `hit points per level`, `hit points per second`, `damage per second`, `hits per second`, `soldiers`, `workers`, `spies`, `units`, `worms`, `gliders`, `population`, `players`, `slides per update`, `loads`, `levels per second squared`, `resources`, `food`, `timber`, `stone`, `metal`, `crystals`, `crystals per second`. `none` is for a number without unit. `not stated in GDD` is for a number whose unit the GDD does not give. A session that needs a new unit adds it to the list `ALLOWED_UNITS` of the tool and to this paragraph in the same commit.

## 6. `questions.md` and `changes.md`

- A session that finds a contradiction or a gap in `GDD.md` does not resolve it. It writes the finding into `questions.md`, and the owner decides. `questions.md` states the format of an entry: what the GDD says with its numbers, the options with their effect in play, and a recommendation.
- A question has a heading of level 3 that starts with the question identifier and a colon: `### Q-GEN-015: ...`. An entry of `params.toml` that the question concerns cites the identifier with the key `question`. The line `- Status:` of the question holds `open` or `answered`; the tool reads it (section 7, case 25). An identifier stands in one heading of `questions.md` only, and a question has one line `- Status:`. The tool fails for an identifier that stands twice, for a second line `- Status:` of one question, and for a status that is neither `open` nor `answered` (section 7, case 10). It reads a question without the line as not answered.
- A question of a rule file has the file code in its identifier: `Q-F1-001` for `F1-numbers-time-jobs.md`. The rule file lists it in its section 10 (section 10.7 of this file).
- Every change to a rule of a file that has had the status "reviewed" or "accepted" adds one line to `changes.md`, and so does every rule that the correction after the review of such a change adds. `changes.md` states the format of a line and the changes it does not record.

## 7. The tool `tools/spec-index`

The tool is a Rust program. Run it from the root of the repository:

```
cargo run --manifest-path tools/spec-index/Cargo.toml -- spec
```

The argument is the specification directory. Without an argument the tool uses `spec`.

**What it reads.** Every Markdown file in the directory, `params.toml` in the directory, `GDD.md` in the directory above, the names of the files of `docs/decisions` in the directory above, and the calculation scripts in the subdirectory `calc`. From a rule file (section 1) it reads the twelve sections. From `tests.md` and `first-playable.md` it reads citations and parameter references. From `questions.md` it reads the question identifiers and the status of each question. From `glossary.md` it reads the table under the heading "Chosen words": the first column holds the chosen words and the second the words no longer used. From `GDD.md` it reads the section numbers: the number at the start of each heading. It does not read the other three files of section 1. If `params.toml` does not exist, the tool treats it as a file without parameters. If `GDD.md` does not exist, the tool treats it as a file without sections, so every citation of a GDD section fails. If `glossary.md` does not exist, the tool knows no replaced word. If the directory `docs/decisions` does not exist beside the specification directory, the tool does not check that a named decision file exists.

For each rule file, the tool runs the script `calc/<file code>.py` if the script exists (section 14). It runs the program `python3` with two arguments: the path of the script and the path of `params.toml`. The environment variable `SPEC_INDEX_PYTHON` names another program. The script needs no network.

In every file, the tool ignores the lines of a fenced code block. A fenced code block opens with a line that starts with three or more backticks or three or more tildes. It closes with a line that holds only the same character, at least as many times as the opening line. A shorter fence or a fence of the other character inside the block is text of the block.

**What it checks.** The tool reports an error in these cases. Cases 1 to 15 exist since task `PP0-02`. Cases 16 to 25 and the forms of case 10 were added by task `PP1-18` for the ten checks of `PLAN.md` Part 5.9; the table after the list names the case of each check. Task `PP1-18s` made the cases 6, 10, 16, 21, 22, 23 and 24 stricter, from the review `docs/tasks/PP1-18-review.md`.

1. **Duplicate identifier.** Two rule headings, in one file or in two files, have the same identifier.
2. **Rule without identifier.** A heading of level 3 inside the section "Rules" is not a rule identifier as section 3 defines it; or text stands inside the section "Rules" and belongs to no rule.
3. **Misplaced rule heading.** A heading has the form of a rule identifier, with any count of digits, and is not a heading of level 3 inside the section "Rules".
4. **Unknown system.** The system identifier of a rule is not one of `PLAN.md` Part 5.5.
5. **Rule without statement.**
6. **Rule without origin.** The rule has no `Origin:` line, or the line names neither a GDD section (`§`) nor a file `docs/decisions/<name>.md`. A line `Origin:` or `Withdrawn by:` that names a file `docs/decisions/<name>.md` which does not exist is reported as case 10.
7. **Invalid status.** The text after `Status:` is neither `active` nor `withdrawn`.
8. **Withdrawn rule without decision.** A withdrawn rule has no `Withdrawn by:` line; or an active rule has one.
9. **Missing section.** A rule file lacks one of the twelve sections of section 2. A rule file without the section `## 5. Rules` is this error.
10. **Malformed file.** A heading of level 2 is not one of the twelve headings; a section stands twice or after a later section; the header lacks one of its five lines, has a line twice, has another line, names a system that Part 5.5 does not list, has a status other than draft, reviewed and accepted, or has a version that is not a whole number from 1. Since task `PP1-18` this case also covers every difference from a form of section 10 that cases 16 to 25 do not name:
    - the first line with text is not the title line `# <file code> <title>`; text stands between the title line and the section "Header"; the file has a second heading of level 1; a section other than "Rules", "Commands and events" and "Tests" holds a heading; the section "Commands and events" or "Tests" holds a heading of a level other than 3;
    - the section "Rules" holds a fenced code block;
    - a line `Origin:` or `Withdrawn by:` of a rule names a file `docs/decisions/<name>.md` that does not exist;
    - `questions.md` holds a question identifier twice; a question has two lines `- Status:`; the status of a question is neither `open` nor `answered`;
    - the section "Function" has no text;
    - a table does not have the columns of its section, or a row has another count of cells or an empty cell;
    - a section states nothing and does not hold its sentence of section 10.10, or holds the sentence beside content or beside any other text;
    - a name of a state value does not have the form of section 10.3, or two files list the same name;
    - a heading of level 3 in the section "Commands and events" starts with neither `Command: ` nor `Event: `; a command or an event lacks one of its three lines or has it empty; the line `Rejected by:` or `Reported by:` cites no rule identifier;
    - a heading of level 3 in the section "Tests" does not have the form `Case <number>: <title>`; a case number stands twice; a case lacks one of the lines `Rules:`, `Start:`, `Action:`, `Expected:` or has it empty; the line `Rules:` cites no rule identifier; an `Expected:` line does not have the form of section 10.6, holds a second `=`, or has a source with more text than `GDD §<section>` or `computed <file code>.py`; a line of a case is not empty and is not one of the four kinds of line, written from the first column;
    - a line of the section "Questions for the owner" does not have the form of section 10.7; it cites a question that `questions.md` does not have; `questions.md` has a question with the file code of the file, and the section does not list it; a `Question:` line of a rule cites a question that does not exist, that is answered, or that the section does not list; a line carries the text `(written for the recommended option)` and the question is answered;
    - the cell "Rule" of a row of the section "Choices of the specification" holds anything but identifiers of rules of the file;
    - a line of the section "Change history" does not have the form of section 10.9, or no line has the version of the header.
11. **Parameter that `params.toml` lacks.** A rule file, `tests.md` or `first-playable.md` contains `param:<identifier>`, and `params.toml` has no entry of that name. The check covers every section of a rule file. The text `param:` without an identifier directly after it is also this error.
12. **Citation of a rule that does not exist.** A rule file, `tests.md` or `first-playable.md` contains a text of the form of a rule identifier, with any count of digits, and no rule has this identifier. The check covers every section of a rule file: the coverage table, the commands and events, the interactions, the tests and the choices.
13. **Citation of a GDD section that does not exist.** A rule file, `tests.md` or `first-playable.md` contains `§<number>`, and `GDD.md` has no heading that starts with this number.
14. **`params.toml` cannot be read as TOML**, or a key stands outside every table. A table that is defined twice is this error.
15. **Invalid entry of `params.toml`.** An entry does not have the form of sections 5.1 and 5.4: the identifier does not have three parts; a key is unknown; the entry does not have exactly one of the three kinds; `value` is not decimal text in a string; `unit` is missing, is not in the list, or does not fit the last word of the identifier; `status` is not one of the three values; the status is `set` and `report` is missing; `gdd` is missing, names no section, or names a section that `GDD.md` does not have; the entry has neither `gdd_rows` nor `origin`, or both; `origin` names neither a part of `PLAN.md` nor a decision file; `gdd_text` or `gdd_results` stands in an entry of the wrong kind; a `formula_only` entry lacks `formula` or `derived_from`, or `derived_from` names something that is not another entry; `range` is not two ordered decimal texts or stands in a decided entry; `rules` differs from the rules whose text refers to the entry, or names a rule that does not exist; `question` names a question that `questions.md` does not have.
16. **Coverage of the GDD.** An active rule of the file stands in no row of the coverage table, and its `Origin:` line names no file `docs/decisions/<name>.md`. Or a row is wrong: the first cell is not one section written as `§<number>`; the section is neither a section of the header line `- GDD sections:` nor a part of one; the third cell neither starts with one of the three marks nor holds rule identifiers only; a row without a mark cites a rule of another file; the mark "Explanation:" has no reason; the mark "Other file:" names no file that ends with `.md`, names the file itself, or names a file that is not one of the 57 rule files of `PLAN.md` Part 5.5; the mark "Question:" cites no question of `questions.md`, or cites a question that section 10 of the file does not list.
17. **Rule without test.** No test case of the section "Tests" names an active rule of the file in its line `Rules:`.
18. **Parameters cited and listed.** An active rule cites a parameter of `params.toml` that the section "Parameters" does not list; the section lists a parameter that no active rule of the file cites; a parameter is listed twice; a line of the section does not have the form `- param:<identifier>`.
19. **State value without kind.** The cell "Kind" of a row of the section "State" is neither `reversible` nor `ledger`.
20. **Interaction.** A row of the section "Interactions" has a kind that is not one of the four; its cell "Rule" is not a rule of the file; its cell "Other rule" is a rule of the file or is not one rule identifier; the state value is not listed in the section "State" of the file that owns it; or the file of the other rule does not list the same interaction from its side (section 10.5). A cited rule that does not exist is case 12.
21. **Open wording.** The statement of an active rule contains a word of the list of section 11, condition 7. The comparison ignores capital letters and finds whole words only. The lines of one statement are joined with one space before the search, and the error names the line on which the word or the phrase starts. The text of a heading of level 4 or deeper inside the rule is searched too.
22. **Replaced word.** The statement of an active rule contains a word that the second column of the table "Chosen words" of `glossary.md` lists. The comparison ignores capital letters, finds whole words only, and also finds the word with an "s" at its end. The lines are joined as in case 21. An occurrence inside a chosen word is not reported: "alert" inside "attack alert". A replaced word that the table gives with a condition in brackets, such as "defeated (of a player)", is not checked (section 9).
23. **Number in a rule.** The statement of an active rule contains a number in digits other than `0` and `1` outside a parameter reference (section 4). Digits that a letter follows directly, such as `30s`, are a number in this sense, also when the digits are `0` or `1`. The text of a heading of level 4 or deeper inside the rule is read too.
24. **Computed number.** An expected number of the section "Tests" has the source `computed`, and one of these holds: the script `calc/<file code>.py` does not exist; the script cannot be started or ends with an exit code other than 0; a line of its output does not have the form of section 14; the output has no line for the case and the name; the number of that line differs, as text, from the number of the file; one case states the same name twice.
25. **Open question.** A file with the status `accepted` lists a question in its section 10 that is not answered. Section 10 lists every question with the file code, every question of a `Question:` line of a rule and every question that a row of the coverage table cites (cases 10 and 16), so each of them is read here. Or a file with the status `reviewed` lists a question that is not answered, and the line of the question does not carry the text `(written for the recommended option)`. Section 10.7 states why the second half differs from `PLAN.md` Part 5.9.

| Check of `PLAN.md` Part 5.9 | Cases |
|---|---|
| 1. The twelve sections in their order | 9, 10 |
| 2. Every rule in the coverage table or with an owner decision; every row with a rule or a mark | 16, 12 |
| 3. Every rule in a test | 17 |
| 4. Parameters cited and listed | 18 |
| 5. Every state value "reversible" or "ledger" | 19 |
| 6. Interactions cite existing rules; both files list an interaction | 20, 12 |
| 7. No open wording, no replaced word | 21, 22 |
| 8. No number in a rule outside a parameter reference | 23 |
| 9. Computed numbers equal the output of the script | 24 |
| 10. No open question in a reviewed or accepted file | 25 |

Each case has a test in `tools/spec-index/src/tests.rs` or `tools/spec-index/src/forms_tests.rs` that gives the tool a file with exactly that defect and expects the error. A test compares the list of the 57 rule files that the tool holds with the table of `PLAN.md` Part 5.5. One more test takes the example of section 12 out of this file, runs its calculation script, and expects no error; a second test compares the list of words of section 11 with the list the tool holds.

**What it writes.** If no check fails, the tool writes `index.md` into the directory and ends with exit code 0. If a check fails, the tool prints every error with file name and line number, does not write `index.md`, and ends with exit code 1. If a file cannot be read or written, the tool ends with exit code 2.

**Format of `index.md`.** Six count lines, then the section "Rules" with one table, then the section "Parameters" with one table.

The six count lines state the number of rules, of rule files, of parameters in `params.toml`, of parameters with a value, of parameters with a missing value, and of parameters that are formula only. The last three numbers add up to the third.

The table of the section "Rules" has one row per rule. The rows are sorted by system identifier and then by number.

| Column | Content |
|---|---|
| Rule | The rule identifier |
| Status | "active" or "withdrawn" |
| Withdrawn by | The text of the rule's `Withdrawn by:` line: the decision that withdrew the rule |
| Stated in | The rule file and the line number of the rule heading. Every rule stands in the section "5. Rules" of its file |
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
8. The section headings of a rule file carry their number: `## 5. Rules`. The tool accepts no other spelling.
9. The header of a rule file is a list of five lines (section 2).
10. The tool reads no rule from the seven files named in section 1.
11. The tool ignores fenced code blocks.
12. `index.md` has two Markdown tables, one of rules and one of parameters (section 7).
13. An entry of `questions.md` and a line of `changes.md` have the formats those files state.

Choices of task `PP1-18`:

14. The coverage table, the state table, the table of interactions and the table of choices have the columns of section 10. A section that has nothing to state holds a fixed sentence (section 10.10).
15. The name of a state value has the form `system.value`, in small letters, and one file lists it (section 10.3).
16. A row of the coverage table that cites rules cites rules of its own file only. A sentence that a rule of another file states carries the mark "Other file:" (section 10.2).
17. The checks 2, 3, 4, 7 and 8 of Part 5.9 apply to active rules. A withdrawn rule needs no row of the coverage table and no test, and its statement is not checked. Part 5.9 states checks 2 and 3 for "every rule identifier of section 5", and Part 5.3, rule 3, keeps a withdrawn rule in section 5, so the tool is narrower than the text of Part 5.9 here. The reason: a withdrawn rule is not in force. No program implements it, so no test case can fail when it is removed, and a case that names it would prove nothing (section 10.6, point 1). The sentence of the GDD that it stated is stated by the rule that replaced it, or the decision that withdrew it changed the sentence; the coverage table shows which rules state the GDD now. Its statement stays as it was when it was withdrawn, with the words and numbers of that time. `docs/decisions/2026-12-09-spec-format-checks.md`, section 2, item 5, records this.
18. An interaction is a reading or a changing of a state value. The file that reads or changes writes `reads` or `changes`; the file that owns the value writes `is read by` or `is changed by`. The session that writes the later file adds the row to the earlier file (section 10.5).
19. A test case is a heading `Case <number>: <title>` with four kinds of line, and an expected number is one line `- Expected: <name> = <number> <unit>; <source>` (section 10.6). An expected result that is not a number, such as "the command is rejected", is written as the number of a state value or of a count.
20. The numbers `0` and `1` are the numbers that may stand in a rule outside a parameter reference (section 4). Part 5.9, check 8, leaves the list to this file.
21. The list of words of section 11, condition 7, holds the eleven words of Part 5.8 and thirteen more with the same defect. The tool rejects "may" in every statement, because it cannot tell an action of the simulation from a permission; a permission is written with "can" or "is allowed to".
22. The calculation script is a Python program that uses the standard library only, takes the path of `params.toml` as its argument and prints one line per computed number (section 14). The tool compares the numbers as text.
23. A reviewed file can list a question that is not answered, if the file is written for the recommended option and says so (section 10.7). This differs from Part 5.9, check 10; `docs/decisions/2026-12-09-spec-format-checks.md` records the reason.
24. The comment that carries a rule identifier is `Rule: <identifiers>` in the comment block directly above the function (section 15).

Choices of task `PP1-18s`:

25. The section "Tests" may hold text before its first case. It defines what the cases use, such as a probe. Inside a case, every line is one of the four kinds of line (section 10.6).
26. The tool reports digits together with the letters that follow them directly, and never allows such a text, also when the digits are `0` or `1` (section 4).

## 9. What the tool does not do yet

`PLAN.md` Part 5.3 names work of the tool that needs tests and source code to exist. Task `PP1-06` creates the crates; that task or a later one adds the following.

- The tool does not read tests or source code. The columns "Tests" and "Source files" of `index.md` are therefore empty. Section 15 states the form of the comment that the tool will read.
- The tool does not fail for a rule of a built system without a test in code. Case 17 of section 7 covers the test cases of the specification only.
- The tool does not fail for a parameter that is defined and not used. Five rule files exist at the end of `PP1`, so most entries are unused until `PP3` ends. The half "used and not defined" is implemented (section 7, case 11).
- The case "a GDD section cited that no longer exists" of Part 5.3 is implemented as case 13 of section 7: the tool compares each cited section with the headings of the present `GDD.md`. It does not know which sections an earlier version of `GDD.md` had.

Parts of the checks of `PLAN.md` Part 5.9 that are not mechanical. The review of step b makes each of them (section 13):

- **Checks 2, 3, 4, 7 and 8, for a withdrawn rule.** The tool applies these checks to active rules only. Section 8, choice 17, states the reason.
- **Check 2.** The tool does not read the sentences of `GDD.md`. It does not know whether the coverage table has a row for every sentence, whether the rows stand in the order of the GDD, or whether a mark is the right one. For the mark "Other file:" it checks that the named file is one of the 57 rule files of `PLAN.md` Part 5.5 and not the file itself; it does not check that the named file is the file that states the sentence. For a rule whose origin is an owner decision it checks that the decision file exists, if the directory `docs/decisions` stands beside the specification directory; it does not read the decision.
- **Check 3.** The tool checks that a test case names each rule. It does not check that the case fails when the rule is removed or changed, and it does not check the three cases at a limit (at the limit, one step below, one step above).
- **Check 5.** The tool checks the mark of every listed value. It does not find a stored value that a rule uses and the section "State" does not list.
- **Check 6.** The tool checks the rows that exist. It does not find an interaction that no file lists.
- **Check 7.** The tool finds a word only in the spelling of the list, and a replaced word also with an "s" at its end. It finds a phrase of several words only if one space or one line break stands between its words. It does not find other forms of a word ("trained" for "train"). It does not check a replaced word that the glossary gives with a condition in brackets: "combining (as a verb for units)" and "defeated (of a player)". It does not check that a term is a glossary term at all.
- **Check 8.** The tool reads digits. It does not read a number written as a word ("six cells"). It does not read digits that follow a letter or an underscore directly: `x2`, `v10`.
- **Check 9.** The tool compares the numbers marked `computed` with the output of the script. It does not check that a number marked `GDD` stands in the cited section, and it does not check that the script computes what the rule states. The second script of step b checks the latter. The tool does not read the text that the section "Tests" holds before its first case; an expected number stands only in a line `- Expected:` of a case.
- **Check 10.** The tool reads the status of the questions that the file lists and of the questions that carry the file code. It does not find a question that concerns the file and stands under another file code, unless the file lists it.

Limits of the other checks:

- The tool does not check that a statement is one statement.
- In a section that holds a table, blocks or listed lines, the tool does not read other text that stands beside them, except in a test case (case 10 of section 7). A paragraph beside the table of the section "State" that names a further stored value is not found; the review of step b reads for it.
- The tool does not report a question of `questions.md` without the line `- Status:`. It reads such a question as not answered, so a reviewed or accepted file that lists it fails as case 25.
- The tool does not check that the text of an argument of a command states a range, and it does not check the content of the cells "Type", "Unit", "Range" and "Start" of a state value.
- The tool does not read files in a subdirectory of `spec/`, except the calculation scripts it runs.
- The tool does not check that no entry is derived from itself through other entries.
- An entry with `value_missing = true` cites a question only if a question exists. The session that writes the rule file which uses the entry writes the question (`STATUS.md`, defects outside tasks).
- The comparison of GDD §23 with `params.toml` is a test of the tool (section 5.3), not a check of the command line.

## 10. Form of the sections of a rule file other than the header and the rules

Section 2 states the form of the header, sections 3 and 4 the form of a rule, and section 5.2 the form of the section "Parameters". This section states the form of the other nine sections. Section 12 shows each form once.

### 10.1 Section 2, "Function"

Two to six sentences in ordinary words: what the system does for the player in a match. The section states no rule and cites no parameter. The tool fails if the section has no text.

### 10.2 Section 3, "Coverage of the GDD"

The coverage table shows that the file leaves out nothing of the GDD. It has one row for every sentence of the GDD sections that the header names, in the order of the GDD. The session of step a fills it before it writes a rule.

| Column | Content |
|---|---|
| GDD section | The section that holds the sentence, written as `§` and the number, for example `§4.3`. One section per row. The section is a section of the header or a part of one: with `§8` in the header, `§8.2` is allowed |
| Sentence | The first words of the sentence, copied exactly, and enough of them to find the sentence in its section: at least six words, or the whole sentence if it is shorter. A vertical bar of the GDD is written with a backslash before it |
| Stated by | The identifiers of the rules of this file that state the sentence, separated by commas and with no other text. Or one of three marks, followed by its reason |

What counts as one sentence:

- A sentence of running text, up to its full stop, question mark or exclamation mark. A displayed formula belongs to the sentence that introduces it.
- One item of a list. An item of several sentences has one row per sentence.
- One row of a table of the GDD. The first words are the content of its first cell and the start of its second.
- A heading is not a sentence and has no row.

The three marks:

| Mark | When | What follows the mark |
|---|---|---|
| `Explanation:` | The sentence gives a reason, an example or a consequence that follows from rules already listed. It states nothing that a program would do differently without it | The reason in a few words, with the rules the consequence follows from |
| `Other file:` | The sentence is a rule of another rule file | The name of that file, for example `W2-water.md`, and what it states there. The name is one of the 57 file names of `PLAN.md` Part 5.5 and not the name of the file itself; the reason holds no other word that ends with `.md`. If that file exists, the rule identifier is added |
| `Question:` | The sentence is unclear or contradicts another sentence | The identifier of the question in `questions.md`. Section 10 of the file lists the question (section 10.7) |

A sentence that states two behaviours has one row that cites two rules. A rule that states several sentences stands in several rows. A sentence without a row is a defect of the file. A sentence marked `Explanation:` that states a rule is a defect of the file; the review of step b reports both.

The tool checks the table as case 16 of section 7. Every active rule of the file stands in a row, unless its `Origin:` line names an owner decision by the path of its file, `docs/decisions/<name>.md`: such a rule states something that no sentence of the GDD states.

### 10.3 Section 4, "State"

The section lists every value that the system stores from one tick to the next. A value that is missing from the list may not exist in code. A value that a rule computes and does not keep after the tick is not state and is not listed.

| Column | Content |
|---|---|
| Name | The name in backticks: `tower.height`. The form is `<thing>.<value>`: small letters, digits and underscores, with dots between the parts. A rule writes the name in backticks, in the same spelling. One file lists a value; another file that reads or changes it states an interaction (section 10.5) |
| Type | What kind of value it is: "whole number", "fixed-point number", "true or false", "identifier of a unit", "one of: open, closed, opening", "list of identifiers of units, in order of arrival". File `F1` fixes the number formats; a file after `F1` names the format by the term of `F1` |
| Unit | The unit of the value, in the words of section 5.4, or `none` |
| Range | The lowest and the highest value: "0 to param:tower.height.max", "0 or more", "any". The rule that changes the value states what happens at the limit (section 11, condition 4) |
| Start | The value at the start of a match, or "set by" and the rule that creates the thing: "set by S-BUILD.004" |
| Kind | `reversible` or `ledger`, and nothing else. `reversible`: the value is part of the reversible state, which a rewind restores (GDD §15.2). `ledger`: the value is part of the ledger, which a rewind does not undo (GDD §15.3) |

The tool checks the mark of the column "Kind" as case 19 of section 7, and the form and the single listing of a name as case 10.

### 10.4 Section 7, "Commands and events"

A **command** is an order that a player gives to the simulation. An **event** is a report of the system to other systems or to the view. Each has a heading of level 3 and three lines.

```markdown
### Command: `tower_target`

- Given by: the player who owns the tower
- Arguments: tower (identifier of a tower of the player), unit (identifier of an enemy unit)
- Rejected by: S-TOWER.003

### Event: `tower_target_rejected`

- Reported to: the view of the player who gave the command
- Content: tower (identifier of the tower), unit (identifier of the unit)
- Reported by: S-TOWER.003
```

- `Given by:` states who may give the command.
- `Arguments:` lists each argument with its type and its range in brackets, or holds `none`.
- `Rejected by:` cites the rule or rules that reject an invalid command. An invalid command is one that the giver may not give, or one with an argument outside its range, or one that the state does not allow. The file states for every such case what happens; "the command is rejected and no state value changes" is such a statement, and it is a rule with an identifier.
- `Reported to:` names the systems that receive the event, by system identifier, or "the view".
- `Content:` lists the values the event carries, or holds `none`.
- `Reported by:` cites the rule or rules that report the event.

The name of a command or an event stands in backticks, in small letters with underscores. A rule writes it in the same spelling. The tool checks the three lines as case 10 of section 7.

### 10.5 Section 8, "Interactions"

An **interaction** is one rule of this file that reads or changes one state value of another file, or one rule of another file that reads or changes one state value of this file. The table has one row per interaction.

| Column | Content |
|---|---|
| Rule | One rule of this file |
| Kind | `reads` or `changes`: the rule of this file reads or changes a value that the other file lists in its section "State". `is read by` or `is changed by`: the rule of the other file reads or changes a value that this file lists |
| Other rule | One rule of the other file. For `reads` and `changes`: the rule of the other file that defines how the value is set, so that a reader finds the meaning of the value. For `is read by` and `is changed by`: the rule that reads or changes |
| State value | The name of the value in backticks, as the section "State" of its file lists it |

Both files list the interaction. If `S2-towers.md` holds the row `| S-TOWER.001 | reads | W-TERRAIN.001 | terrain.ground_level |`, then `W1-terrain.md` holds the row `| W-TERRAIN.001 | is read by | S-TOWER.001 | terrain.ground_level |`. A file can cite a rule only when the rule exists (section 7, case 12). The session that writes the later of the two files therefore adds the row to the earlier file, in the same commit. It raises the version of the earlier file and adds a line to its change history. A new row changes no rule, so it is not a change of the earlier file in the sense of `changes.md`, and the status of the earlier file stays as it is.

The tool checks the rows as case 20 of section 7.

### 10.6 Section 9, "Tests"

The section holds the test cases of the file. A session that programs the file writes one test in code for each case (section 15). A case has a heading of level 3 and four kinds of line. A case ends at the next heading. Every line of a case that is not empty is one of the four kinds of line and starts in the first column with `- Rules:`, `- Start:`, `- Action:` or `- Expected:`; the tool fails for any other line (section 7, case 10), because it would not read a number in such a line. A line is not continued on the next line. Text that the cases share, such as the definition of a probe, stands before the first case.

```markdown
### Case 3: the unit stands at the limit of the tower range

- Rules: S-TOWER.002, S-TOWER.003
- Start: the state of case 1; the distance from the tower to the unit is 11 cells
- Action: the player gives the command `tower_target` for the unit
- Expected: tower.commands_rejected = 0; computed S2.py
```

- The heading is `Case`, a whole number, a colon and a title. The numbers start at 1 and no number stands twice. A number is never reused for another case.
- `Rules:` cites the rules that the case proves. The case fails if one of them is removed or changed.
- `Start:` states the starting state in numbers: every state value that the rules of the case read. It may refer to the start of an earlier case and state what differs.
- `Action:` states what happens: a command with its arguments, or a count of ticks.
- `Expected:` states one expected number. A case has one such line per number, and a line holds one `=`. The form is `<name> = <number> <unit>; <source>`.
  - The name is the name of a state value, or a name of the same form for a value that a rule computes: `tower_range`.
  - The number is exact decimal text: an optional `-`, digits, and an optional decimal point with digits. An expected result that is not a number is written as a number: a rejected command as the unchanged value of a state value or as a count of 0 or 1.
  - The unit is optional text after the number.
  - The source follows a semicolon and is one of two texts, with nothing after it. `GDD §<section>`: the GDD states this number as a result, in that section. `computed <file code>.py`: the calculation script of the file produces the number from `params.toml` (section 14). Every number that follows from a formula or from a parameter is `computed`; nobody types such a number by hand.

Which cases a file needs (`PLAN.md` Part 5.2, section 9):

1. For each active rule, at least one case that fails if the rule is removed or changed.
2. For each limit that a rule states, three cases: at the limit, one step below it, and one step above it. A step is the smallest difference the value can have.
3. One case for every number that the GDD states as a result of a rule of the file (GDD §19.7), with the source `GDD`.

**A probe and a test parameter file.** Section 9 of `F1-numbers-time-jobs.md` and the glossary define two things that a case of any rule file can use. A probe is a rule that exists only in a test; it does what the line `Start:` of its case states, in the step that the case names. A test parameter file is a copy of `params.toml` in which the entries that the case names have the values that the case states. A case whose rules cite an entry without a value names a test parameter file, because the build with `params.toml` fails for such an entry (F-FIX.022). A case that needs a rule of a rule file that does not exist yet says so, names that file, and states that the test in code is written when the file exists.

The tool checks point 1 by the line `Rules:` (section 7, case 17), the form of a case (case 10) and the computed numbers (case 24). The review of step b checks points 2 and 3, and the review of step c checks whether a wrong program could pass a case.

### 10.7 Section 10, "Questions for the owner"

A question itself stands in `questions.md`, under the heading of the rule file, in the format that file states: what the GDD says, the options with their effect in a match, and a recommendation. The identifier of a question of a rule file holds the file code: `Q-F1-001`. Section 10 of the rule file lists the identifiers, one per line:

```markdown
- Q-S2-001
- Q-S2-002 (written for the recommended option)
```

- The section lists every question of `questions.md` that carries the file code, answered or not, every other question that a rule of the file depends on, and every question that a row of the coverage table cites with the mark `Question:`.
- A rule that depends on a question that is not answered is written for the recommended option and carries the line `Question:` with the identifier (section 4).
- The text `(written for the recommended option)` after an identifier states: the question is not answered, and every rule of the file that depends on it is written for the recommended option and carries the line `Question:`. If the recommended option needs no rule, no rule carries the line.
- When the owner answers, the session that enters the answer sets the status of the question in `questions.md` to `answered`, corrects the rules if the owner chose another option, and removes the `Question:` lines and the text in brackets. The identifier stays in the list.

**Open questions and the status of the file.** A file with the status `accepted` has no question that is not answered (`PLAN.md` Part 5.2, section 10). `PLAN.md` Part 5.9, check 10, states the same for the status `reviewed`. The owner's decision `docs/decisions/2026-12-09-pipeline.md` (items 3 and 4) lets a file reach the status `reviewed` while the owner has not answered, if the rule is written for the recommended option and marked with the question. The tool therefore accepts a reviewed file with an unanswered question only if the line of the question carries the text `(written for the recommended option)`, and never accepts an accepted file with an unanswered question (section 7, case 25). `docs/decisions/2026-12-09-spec-format-checks.md` records this.

### 10.8 Section 11, "Choices of the specification"

A **choice of the specification** is a detail that a rule fixes and the GDD does not state, and whose difference no player can see or use: the order of two events in one tick, the direction of a rounding below the smallest unit that a player can observe, which of two equal candidates is taken first.

| Column | Content |
|---|---|
| Choice | The detail, and what the rule fixes: "Of two units with the same distance, the unit with the smaller identifier is taken" |
| Rule | The identifiers of the rules of this file that hold the choice, and nothing else |
| Why a player cannot see or use the difference | The reason, in terms of what a player observes or controls. "It is simpler to program" is not a reason |

A detail whose difference a player can see or use is a game rule. It is not a choice: it becomes a question in `questions.md`, and the session does not decide it. The review of step b reads every row with that test. The tool checks the cell "Rule" as case 10 of section 7.

### 10.9 Section 12, "Change history"

One line per version of the file, the first version first:

```markdown
- Version 1, 2026-12-10: first version, task `PP1-01a`.
- Version 2, 2026-12-11: corrected after the reviews `docs/tasks/PP1-01b-review.md` and `docs/tasks/PP1-01c-review.md`, task `PP1-01d`.
```

The form is `- Version <number>, <date as YYYY-MM-DD>: <what changed>`. Every commit that changes the file raises the version in the header by 1 and adds a line. The tool fails if no line has the version of the header (section 7, case 10). A change to a rule of a file that has had the status "reviewed" or "accepted" also adds a line to `changes.md` (section 6).

### 10.10 A section that has nothing to state

A section is never left empty, so that a reader can tell "nothing" from "forgotten". A section that has nothing to state holds one fixed sentence and nothing else. The tool fails if such a section holds neither content nor its sentence, or both, or the sentence and any other line that is not empty (section 7, case 10).

| Section | Sentence |
|---|---|
| 3. Coverage of the GDD | `This file covers no sentence of the GDD.` |
| 4. State | `This file stores no value.` |
| 6. Parameters | `This file uses no parameter.` |
| 7. Commands and events | `This file has no command and no event.` |
| 8. Interactions | `This file has no interaction.` |
| 9. Tests | `This file has no test.` |
| 10. Questions for the owner | `This file has no question.` |
| 11. Choices of the specification | `This file makes no choice.` |

The sentence of section 9 is possible only in a file without an active rule, because every active rule needs a test case.

## 11. The nine conditions of a rule

A rule is written so that a session can program it and a test can prove it without reading anything except the file, the files it needs, the glossary and the parameter file (`PLAN.md` Part 5.8). Nine conditions make that true. The session of step a reads every rule against all nine before it ends, the review of step b checks every rule against all nine, and the closing review of step e checks every changed rule.

Each condition below has one rule that meets it and one that fails it. The rules are invented for this section. They are not rules of the game, and their identifiers, state values and tick steps exist in no file.

**1. One behaviour.** A rule states one condition and one effect. Two effects are two rules.

- Meets it: "In the tick step of gate movement, a gate whose `gate.state` is opening raises `gate.open_ticks` by 1."
- Fails it: "A gate that is opening raises `gate.open_ticks` by 1, and units that stand in the gate are moved out of it." The second effect is a rule of its own, with its own test.

**2. Complete condition.** The rule states when it applies: the state that must hold, and the step of the tick in which the rule is evaluated. File `F1` lists the steps of a tick in their fixed order, each step as a rule; a rule of a later file cites the rule of its step. A step enters the list only as a new rule of file `F1`, and that rule names the step directly before it and the step directly after it. A session of another file that needs a step which the list lacks does not add it: it records the missing step as a line in `STATUS.md` under "Defects outside tasks", and file `F1` is changed by the change procedure of `CLAUDE.md`.

- Meets it: "In the tick step of gate movement, a gate whose `gate.state` is opening and whose `gate.open_ticks` equals param:gate.open.time, converted to ticks, sets `gate.state` to open."
- Fails it: "A gate becomes open when it has finished opening." The rule names no step of the tick, and "finished" is no state value.

**3. Exact effect.** The rule states which state values change and to what. A quantity is a parameter, a state value, or a formula of the two.

- Meets it: "... sets `gate.state` to open and `gate.open_ticks` to 0."
- Fails it: "... the gate is then open and its timer is reset." The rule names no state value, and "reset" names no number.

**4. Exact arithmetic.** The simulation uses fixed-point numbers (GDD §19.4). A formula states the order of its operations, the direction of every rounding, and what happens when a value leaves its range. File `F1` fixes the number format and the default rounding; a rule states only what departs from the default.

- Meets it: "The cost is `wall.length` multiplied by param:wall.cost.fraction; the product is then rounded up to a whole resource. A cost above the upper limit of `player.stone` rejects the command."
- Fails it: "The cost is the length times the cost fraction." The rule does not say whether the product is rounded, in which direction, or what happens to a cost that the player cannot hold.

**5. Fixed order.** Where a rule acts on several things in one tick, it states their order, so that the result does not depend on the order of storage. Where several candidates are equal, it states which is taken.

- Meets it: "The tower attacks the enemy unit with the smallest distance. Of several units with the same distance, it attacks the unit with the smallest unit identifier."
- Fails it: "The tower attacks the nearest enemy unit." Two units can be equally near, and two programs can then attack different units.

**6. Defined words.** Every word for a concept of the game is the term that `glossary.md` chose. Every state value is one that section 4 of some file lists.

- Meets it: "... of the garrison of the tower." The glossary chose "garrison".
- Fails it: "... of the top unit of the tower." The table "Chosen words" lists "top unit" as no longer used. A rule that writes `tower.ammo`, when no section "State" lists that value, fails the condition too.

**7. No open wording.** A rule contains none of the words that leave a reading open.

- Meets it: "A worker whose distance from the pile is at most param:worker.reach.cells takes one load."
- Fails it: "A worker that is nearby should usually take a load." The words "nearby", "should" and "usually" each leave open what a program does.

**The list.** "about", "roughly", "approximately", "usually", "normally", "generally", "typically", "should", "may", "might", "and so on", "etc", "for example", "e.g", "quickly", "soon", "shortly", "eventually", "nearby", "close to", "as needed", "if needed", "if necessary", "if possible".

The list holds the eleven words that `PLAN.md` Part 5.8 names and thirteen more that have the same defect. The tool holds the same list (`OPEN_WORDS` in `tools/spec-index/src/forms.rs`) and rejects each word in the statement of an active rule (section 7, case 21). A session that changes the list changes both places in the same commit; a test compares them. What to write in place of a word of the list:

| Word | Write |
|---|---|
| "about", "roughly", "approximately" | The exact quantity as a parameter, and the rounding |
| "usually", "normally", "generally", "typically" | The condition under which the rule applies, and a second rule for the other case |
| "should", "may", "might" | What the simulation does, in the present tense: "the tower attacks". For a permission of a player: "can" or "is allowed to", with the rule that rejects the command otherwise |
| "and so on", "etc", "for example", "e.g" | The complete list of cases. An example belongs in a test case |
| "quickly", "soon", "shortly", "eventually" | The duration as a parameter, or the tick step |
| "nearby", "close to" | The distance as a parameter, and how the distance is measured |
| "as needed", "if needed", "if necessary", "if possible" | The condition, as state values |

**8. Origin.** The rule cites the GDD section or the owner decision it comes from. A rule that states more than its origin states is a choice of the specification (section 10.8) or a question.

- Meets it: "Origin: GDD §4.3", for a rule that states the formula of §4.3; the tie between two equal candidates that the rule adds stands in the table of choices.
- Fails it: "Origin: GDD §4.3", for a rule that states a delay between two attacks of a tower, which §4.3 does not state, and no row of the table of choices and no question records the delay.

**9. Test.** Section 9 of the file holds at least one case that fails if the rule is removed or changed.

- Meets it: a case that starts with two units at the same distance and expects the attack on the unit with the smaller identifier. It fails if the tie rule is removed.
- Fails it: a case with one unit in range. A program without the tie rule passes it.

The tool checks conditions 7 and 8 in part, and the parts of conditions 6 and 9 that have a form (section 7, cases 16, 17, 21, 22 and 23). It checks nothing of conditions 1 to 5. Section 9 lists what remains for the review of step b.

## 12. Worked example

This section shows one rule file with every section filled, its calculation script, and the row that the other file of its interaction holds. **It is an example.** Its three rules are invented to show each form once; they are not rules of the game, and the file does not enter `spec/`. It is shorter than a real file in three ways: the coverage table has six rows and not one for every sentence of §4.3; the tick step of each rule is named in words and not by the rule of file `F1` that states the step; and the question `Q-S2-001` and the decision file of `S-TOWER.003` do not exist.

A test of the tool reads this section, runs the script of 12.2 on the present `params.toml`, and expects the tool to accept the file together with a second file that holds the row of 12.3. The example therefore obeys every form of this file.

### 12.1 The rule file `S2-towers.md`

````markdown
# S2 Towers

## 1. Header

- Systems: `S-TOWER`
- GDD sections: §4.3
- Needs: W1-terrain.md
- Status: draft
- Version: 2

## 2. Function

A tower attacks enemy units inside its tower range. The tower range grows with the height of the top of the tower above the ground on which the target stands. A player can name the unit that a tower attacks.

## 3. Coverage of the GDD

| GDD section | Sentence | Stated by |
|---|---|---|
| §4.3 | A tower fires exactly as far as it sees. | Other file: `U5-sight-fog.md` states the sight radius of a tower |
| §4.3 | Its range equals its sight radius (§10.6): D = R_0 + h | S-TOWER.002 |
| §4.3 | where R_0 = 6 and h is the height of the tower's top | S-TOWER.001, S-TOWER.002 |
| §4.3 | The range is the same whatever the size of the unit | Question: Q-S2-001 |
| §4.3 | Each level the tower's top stands above the target's ground | Explanation: restates the formula of S-TOWER.002 in words |
| §4.3 | Consequence: a tower on a hill shoots farther at a target | Explanation: follows from S-TOWER.001 and S-TOWER.002 |

## 4. State

| Name | Type | Unit | Range | Start | Kind |
|---|---|---|---|---|---|
| `tower.foundation_level` | whole number | levels | -7 to 7 | the level of the ground on which the tower is built | reversible |
| `tower.height` | whole number | levels | 0 or more | 0 | reversible |
| `tower.commands_rejected` | whole number | none | 0 or more | 0 | ledger |

## 5. Rules

### S-TOWER.001

In the tick step in which towers attack, the height advantage of a tower over a unit is `tower.foundation_level` plus `tower.height` minus `terrain.ground_level` of the cell on which the unit stands. A result below 0 is replaced by 0.

Origin: GDD §4.3

### S-TOWER.002

In the tick step in which towers attack, the tower range of a tower against a unit is param:tower.range.base plus the height advantage of S-TOWER.001. The unit of the sum is cells.

Origin: GDD §4.3
Question: Q-S2-001

### S-TOWER.003

In the tick step in which commands are applied, a command `tower_target` that names a unit whose distance from the tower is greater than the tower range of S-TOWER.002 is rejected: `tower.commands_rejected` rises by 1, and no other state value changes.

Origin: docs/decisions/2027-01-15-tower-commands.md

## 6. Parameters

- param:tower.range.base

## 7. Commands and events

### Command: `tower_target`

- Given by: the player who owns the tower
- Arguments: tower (identifier of a tower of the player), unit (identifier of an enemy unit)
- Rejected by: S-TOWER.003

### Event: `tower_target_rejected`

- Reported to: the view of the player who gave the command
- Content: tower (identifier of the tower), unit (identifier of the unit)
- Reported by: S-TOWER.003

## 8. Interactions

| Rule | Kind | Other rule | State value |
|---|---|---|---|
| S-TOWER.001 | reads | W-TERRAIN.001 | `terrain.ground_level` |

## 9. Tests

### Case 1: a tower on a hill and a unit in a valley

- Rules: S-TOWER.001, S-TOWER.002
- Start: `tower.foundation_level` = 3, `tower.height` = 4; `terrain.ground_level` of the cell of the unit = 2
- Action: one tick
- Expected: height_advantage = 5 levels; computed S2.py
- Expected: tower_range = 11 cells; computed S2.py

### Case 2: the unit stands above the top of the tower

- Rules: S-TOWER.001, S-TOWER.002
- Start: `tower.foundation_level` = 0, `tower.height` = 2; `terrain.ground_level` of the cell of the unit = 5
- Action: one tick
- Expected: height_advantage = 0 levels; computed S2.py
- Expected: tower_range = 6 cells; GDD §4.3

### Case 3: the unit stands at the limit of the tower range

- Rules: S-TOWER.002, S-TOWER.003
- Start: the state of case 1; `tower.commands_rejected` = 0; the distance from the tower to the unit is 11 cells
- Action: the player gives the command `tower_target` for the unit
- Expected: tower.commands_rejected = 0; computed S2.py

### Case 4: the unit stands one cell inside the limit

- Rules: S-TOWER.003
- Start: the state of case 3; the distance is 10 cells
- Action: the player gives the command `tower_target` for the unit
- Expected: tower.commands_rejected = 0; computed S2.py

### Case 5: the unit stands one cell outside the limit

- Rules: S-TOWER.003
- Start: the state of case 3; the distance is 12 cells
- Action: the player gives the command `tower_target` for the unit
- Expected: tower.commands_rejected = 1; computed S2.py

### Case 6: the top of the tower stands at the level of the ground of the unit

- Rules: S-TOWER.001
- Start: `tower.foundation_level` = 1, `tower.height` = 2; `terrain.ground_level` of the cell of the unit = 3
- Action: one tick
- Expected: height_advantage = 0 levels; computed S2.py

### Case 7: the top of the tower stands one level below the ground of the unit

- Rules: S-TOWER.001
- Start: the state of case 6; `terrain.ground_level` of the cell of the unit = 4
- Action: one tick
- Expected: height_advantage = 0 levels; computed S2.py

### Case 8: the top of the tower stands one level above the ground of the unit

- Rules: S-TOWER.001
- Start: the state of case 6; `terrain.ground_level` of the cell of the unit = 2
- Action: one tick
- Expected: height_advantage = 1 levels; computed S2.py

## 10. Questions for the owner

- Q-S2-001 (written for the recommended option)

## 11. Choices of the specification

| Choice | Rule | Why a player cannot see or use the difference |
|---|---|---|
| The height advantage is limited to 0 before it is added to the base range, not after | S-TOWER.001, S-TOWER.002 | The base range is above 0, so both orders give the same tower range for every height |

## 12. Change history

- Version 1, 2027-01-14: first version.
- Version 2, 2027-01-15: S-TOWER.003 added for the decision on tower commands.
````

What the example shows, section by section:

- **Coverage.** Each of the three marks once, a row with two rules, and a rule in two rows. `S-TOWER.003` stands in no row: its origin is an owner decision.
- **State.** Two reversible values and one ledger value.
- **Rules.** A rule with a limit ("below 0"), a rule with a parameter reference and a `Question:` line, and a rule whose origin is a decision. Each rule names the step of the tick in which it is evaluated. The numbers 0 and 1 are the only digits in a statement.
- **Tests.** Cases 3, 4 and 5 are the three cases of the limit of `S-TOWER.003`: at the limit, one step below, one step above. Cases 6, 7 and 8 are the three cases of the limit of `S-TOWER.001`: the sum before the replacement is 0, -1 and 1. Case 2 holds a number that the GDD states. Every other number is computed.
- **Questions.** The question is not answered, and the file is written for its recommended option.

### 12.2 The calculation script `calc/S2.py`

```python
"""Expected numbers of the tests of S2-towers.md (example of spec/README.md)."""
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


def height_advantage(foundation_level, height, ground_level):
    """S-TOWER.001"""
    return max(Fraction(0), Fraction(foundation_level) + height - ground_level)


def tower_range(advantage):
    """S-TOWER.002"""
    return param("tower.range.base") + advantage


def commands_rejected(distance, limit):
    """S-TOWER.003"""
    return 1 if distance > limit else 0


advantage_1 = height_advantage(3, 4, 2)
range_1 = tower_range(advantage_1)
show(1, "height_advantage", advantage_1)
show(1, "tower_range", range_1)
show(2, "height_advantage", height_advantage(0, 2, 5))
show(3, "tower.commands_rejected", commands_rejected(range_1, range_1))
show(4, "tower.commands_rejected", commands_rejected(range_1 - 1, range_1))
show(5, "tower.commands_rejected", commands_rejected(range_1 + 1, range_1))
show(6, "height_advantage", height_advantage(1, 2, 3))
show(7, "height_advantage", height_advantage(1, 2, 4))
show(8, "height_advantage", height_advantage(1, 2, 2))
```

The script prints nine lines, the first of which is `case 1: height_advantage = 5`. The distances of cases 3 to 5 are computed from the range, so a balance change of `tower.range.base` moves them with it; the session then copies the new numbers of the output into the file.

### 12.3 The other side of the interaction, in `W1-terrain.md`

```markdown
## 4. State

| Name | Type | Unit | Range | Start | Kind |
|---|---|---|---|---|---|
| `terrain.ground_level` | whole number | levels | -7 to 7 | the level that the map gives the cell | reversible |

## 8. Interactions

| Rule | Kind | Other rule | State value |
|---|---|---|---|
| W-TERRAIN.001 | is read by | S-TOWER.001 | `terrain.ground_level` |
```

## 13. The five steps of a rule file

Every rule file passes through five steps (`PLAN.md` Part 5.7). Each step is one task and one session. A session of step b, c or e starts without the conversation, the notes and the result section of an earlier step; it has the repository and what its task file lists. Steps b and c run at the same time. Two sessions that run at the same time do not write the same file: each of the two writes its report and the result section of its own task file, and nothing else. The session of step d then writes both counts into `STATUS.md` and commits both reports (`docs/decisions/2026-12-09-pipeline.md`, item 6). A session of step b or c that runs alone writes its own line in `STATUS.md` and commits its report.

| Step | Task code | Reads | Produces |
|---|---|---|---|
| a | `<code>a` | The GDD sections of the file completely; the files it needs; the glossary; the parameter entries of those sections; the open questions | The file with the status "draft"; `calc/<file code>.py`; questions in `questions.md` |
| b | `<code>b` | First the GDD sections only, then the file | `docs/tasks/<code>b-review.md` |
| c | `<code>c` | The file, the files it needs, the glossary and `params.toml`. Not the GDD | `docs/tasks/<code>c-review.md` |
| d | `<code>d` | Both reports, the owner's answers, the file, its GDD sections | The corrected file; every difference of both reports marked |
| e | `<code>e` | Both reports with their marks, the corrected file, its GDD sections | `docs/tasks/<code>e-review.md`; the file with the status "reviewed" if no difference is open; the page `docs/acceptance/<file code>.md` |

**The owner in the five steps.** `PLAN.md` Part 5.7 and 5.12 let the session of step a show the questions of the file to the owner in one form, and let the owner accept the file after step e. While the owner's decision `docs/decisions/2026-12-09-pipeline.md` is in force and a task runs as an agent of a pipeline, the owner is not available: the session records each question in `questions.md` with its recommended option, writes the rule for that option, marks it (sections 4 and 10.7) and continues. It builds no form and waits for nothing. No session sets the status "accepted".

### 13.1 Step a: write the file

1. Read `spec/README.md` completely, and the task file.
2. Read every GDD section of the header completely, sentence by sentence. Read the rule files that the file needs, the glossary entries of the terms of these sections, the entries of `params.toml` that cite these sections, and the open questions of `questions.md`.
3. Copy the template of section 2 and fill the header: status "draft", version 1.
4. Fill the coverage table (section 10.2): one row for every sentence, in the order of the GDD, before any rule exists. The third cell of a row stays empty until point 9.
5. List every point where the GDD is silent, unclear or contradicts itself, and every parameter of the file that has `value_missing = true`.
6. For each point of the list, decide: can a player see or use the difference between the possible readings? If yes, it is a question. If no, it is a choice of the specification (section 10.8). Do not ask a point that the owner has answered; search `questions.md` and `docs/decisions/` first.
7. Write each question into `questions.md` under the heading of the file: what the GDD says with its numbers, each option with its effect in a match, and the recommended option. For a parameter without a value, the question proposes a provisional value. List the identifiers in section 10 of the file.
8. Write section 4, "State": every value the system stores, with its mark.
9. Write the rules in the form of section 4, each against the nine conditions of section 11. Give each new rule the next number of its system (section 3). Write a rule that depends on an unanswered question for the recommended option and add the line `Question:`. Enter the rule identifiers into the coverage table; mark every other row with one of the three marks.
10. Write section 6, "Parameters", from the references of the rules. Add an entry to `params.toml` only by the rules of section 5.1; add the key `rules` to an entry only with exactly the rules that cite it.
11. Write section 7, "Commands and events". For every command, check that a rule states what happens to an invalid command.
12. Write section 8, "Interactions", and add the row of the other side to each file concerned (section 10.5).
13. Write section 9, "Tests", by the three points of section 10.6. Write the calculation script `calc/<file code>.py` (section 14), run it, and copy its numbers into the cases.
14. Write section 11, "Choices of the specification", from the list of step 6 and from every detail that a rule added in step 9.
15. Add every term that the file uses and the glossary lacks to `glossary.md`, in the same commit.
16. Write section 12, "Change history", and section 2, "Function".
17. Run the tool (section 7) until it reports no error. Never change a check of the tool to make the file pass.
18. Read the file once from the first line to the last against the nine conditions of section 11, with one question per rule: could two sessions program this rule differently? Then make the eight checks that follow this list, each over the whole file, and correct what they find.
19. Commit the file, the script, `questions.md`, `index.md` and the other changed files together.

**The eight checks of point 18.** Task `PP1-19` added them from the 55 differences that steps b and c found in version 1 of file `F1` (`docs/measurements/PP1-19.md`). Each check prevents one kind of defect of which that file had more than 2; the count stands in brackets. The rules of `F1` that a check names are examples of the defect and of its correction.

1. **A case that no rule states (10).** Write for every rule the line that step c writes: the inputs it reads, the state values it changes, the step of the tick. A cell that cannot be filled is a defect. For every condition of a rule, name the rule that holds when the condition is false. For every value that a rule says is "set", state who sets it and to which value. For everything that reaches the system from outside a step of the tick (a command, a message, a restored snapshot), state the moment at which it is received. For every parameter that the file cites, check four things: whether the build reads it as a whole number, as a fixed-point number or as a percentage (F-FIX.009, F-FIX.010, F-FIX.021); which values it may have; what the build does for a value outside them; and what the build does while the entry has no value (F-FIX.022).
2. **An order that is not fixed (4).** F-TICK.023 orders the rules of one step, and F-TICK.010 the rules of one command. Where a rule of the file states another order for the same things, state in both rules which of the two holds. For every list that a rule builds or reads in order, state the order by values of the entries (a row number, a column number, an identifier) and never by the division of the work (regions, jobs, threads). For a rule that is evaluated directly after a named rule, state its place in a tick in which the named rule is not evaluated.
3. **A rounding or a limiting that is not stated (4).** For every formula with more than one operation, state after which operation the value is rounded. Limiting holds after each single operation (F-FIX.018). For every operand, state whether it is a whole number, a fixed-point number or the exact decimal text of a parameter, and cite the rule that converts one into the other (F-FIX.020, F-TICK.003, F-TICK.004). A quantity formed from parameters alone and a quantity that reads a state value are converted by different parts of those rules; state which part holds.
4. **A stored value that is not listed (3).** Search the rules for everything that is kept from one tick to the next: what a rule "stores", "keeps" or "holds", and what "waits" or "is due". Each is a state value of section 4 with its mark, or the rule names the rule file that lists it. For each, state what a rewind does to it. Where the other file does not exist yet, the rule names it, and the session of that file adds the row of section 8 to both files.
5. **A rule with more than one behaviour, or with none (5).** Count the effects of every rule; each effect beyond the first is a rule of its own with its own case. A sentence that states how a rule file is written states no behaviour of the game, and no case can fail when it is removed: it belongs in this file. Remove it from the rule and record it as a line in `STATUS.md` under "Defects outside tasks".
6. **A term that the glossary lacks or defines differently (4).** After the rules and the cases are written, list every term that they use for a concept of the game or of the specification. Each has a glossary entry. Read the definition of each entry beside the rule that states the thing: the two state the same, and where the GDD and the rule differ, a question records the difference.
7. **A test that a wrong program passes (9).** For every case, write one wrong program that obeys every other rule of the file, and name the line `Expected:` that fails for it. A rule that states several results (one for each sign, each branch, each equal case) has one line for each. Inputs are given in an order that is neither the expected order nor its reverse. A value that a program could hold in a narrower type has one input above the range of that type. Every limit has its three cases, and every number that the GDD states as a result has its line, in each precision in which the GDD states it (section 10.6, points 2 and 3).
8. **A test that cannot be written from the file (9).** For every case, everything that the lines `Start:` and `Action:` name is a state value that a section 4 lists, a command of a section 7, an entry of a test parameter file, or a probe (section 10.6). Every name of a line `Expected:` is a state value or a count that a probe makes; a rejection is observed as an unchanged state value. Every starting value is a value that the number format holds. A reference value that the simulation cannot compute has its method in the case. A case that needs a rule file that does not exist yet says so (section 10.6).

### 13.2 Step b: review against the GDD

The session does not open the file before point 3.

1. Read `spec/README.md` completely, and the task file.
2. Read only the GDD sections of the header of the file; the task file names them. Write a list of the rules that these sections require, one line each, with the section. Write a list of every number that the sections state as a result. Keep both lists in the report.
3. Read the file. Write the report (section 13.6) with every difference of these kinds:
   1. A rule of the own list that the file lacks. A rule of the file that the GDD sections do not support and that is neither a choice of the specification nor marked with a question.
   2. A row of the coverage table that is wrong: a sentence of the GDD without a row; a sentence marked `Explanation:` that states a rule; a row whose rules do not state the sentence; a wrong mark.
   3. A rule that fails one of the nine conditions of section 11, with the number of the condition.
   4. An expected number that the own calculation fails to reproduce (point 4), and a number of the own list of results without a test case.
   5. A stored value that a rule uses and section 4 does not list. A listed value with the wrong mark: a value that a rewind must restore marked "ledger", or the reverse.
   6. A choice of the specification whose difference a player can see or use.
   7. A conflict with a rule of a file that this file needs.
   8. A term that is not the chosen word of the glossary, a term that the glossary lacks, and a number written as a word that is a quantity of the game.
   9. A limit of a rule without its three cases (section 10.6, point 2).
4. Write an own calculation script for the numbers marked `computed`, from the rules of the file and `params.toml`, without reading `calc/<file code>.py`. Write it in the scratch directory of the session, outside the repository; it is not committed. Compare its output with the numbers of the file.
5. Run the tool, and try each form of the file that looks unusual on a copy outside the repository.
6. End the report with the count of differences, and write the count into `STATUS.md`, unless step c runs at the same time (section 13, first paragraph).

### 13.3 Step c: read as the programmer

The session does not read `GDD.md`.

1. Read `spec/README.md` completely, and the task file.
2. Read the file, the files it needs, the glossary entries of its terms, and the entries of `params.toml` it cites.
3. For every rule, write into the report one line: the inputs the rule reads (state values, parameters, arguments), the state values it changes, and the step of the tick. Use only the files of point 2. A cell that cannot be filled is a difference.
4. Write the report (section 13.6) with every difference of these kinds:
   1. A rule for which two programs could differ: an order that is not fixed, a rounding that is not stated, a range that is not stated, a case that is not covered.
   2. A state of the system that no rule handles. Find it by listing the conditions that the rules state and their combinations: for each combination, which rule applies?
   3. A command for which the file does not say what happens when it is invalid: a giver who is not allowed, an argument outside its range, a state that does not allow the command.
   4. A test case that a wrong program could pass, with the wrong program in one sentence.
   5. A rule whose test in code the session could not write from the file alone, with what is missing.
   6. A term or a state value that the session had to guess.
5. End the report with the count of differences, and write the count into `STATUS.md`, unless step b runs at the same time (section 13, first paragraph).

### 13.4 Step d: correct

1. Read `spec/README.md` completely, the task file, both reports, the file and its GDD sections. Read the owner's answers, if the owner has answered questions of the file.
2. For every difference of both reports, in the order of the reports: correct the file, or reject the difference. A difference is rejected only with a reason that cites a section of the GDD or an owner decision.
3. Mark every difference in its report, below the difference: `Disposition: corrected` with what was changed, or `Disposition: not a defect` with the reason. Change nothing else in a report.
4. A difference that the GDD does not decide becomes a question (section 13.1, points 6 and 7).
5. Enter the owner's answers: set the status of the question, correct the rules if the owner chose another option, remove the `Question:` lines and the text in brackets of section 10 (section 10.7).
6. Keep every rule identifier. A rule that is removed before the file is accepted is deleted, and its number is not used again. A rule that is split keeps its identifier for the first part (section 3).
7. Run the calculation script again and copy changed numbers into the cases. Never change an expected number by hand to make it agree.
8. Treat every rule and every case that a correction changed or added as new: read it against the nine conditions of section 11, make the eight checks of section 13.1, point 18, for it, and give every detail that it adds to its origin a row of section 11 of the file or a question.
9. For every sentence that a correction changed or added, search the file, the glossary and the questions of the file for every rule, case, row of section 11 and entry that names the same rule identifier, state value, parameter or defined term. Read each against the new sentence. Two of them state different things: correct one. An existing case no longer builds, or no longer tests what it tested: correct the case.
10. Where a correction takes a case out of the condition of a rule, name the rule that now holds for that case. Where a correction repeats an order or a definition of another rule, cite that rule, or repeat every statement of it.
11. Read the diff of the rule file and of the script from the first hunk to the last. Every hunk belongs to a difference of the reports.
12. Raise the version of the header, add a line to the change history, run the tool until it reports no error, and commit.

A correction that needs a file outside the write list of the task is not made. The session records it as a line in `STATUS.md` under "Defects outside tasks" and states this in the disposition.

Points 8 to 11 were added by task `PP1-19`. In file `F1` the corrections of step d closed all 55 differences and introduced 5 new ones; the correction that followed the closing review introduced 3 more (`docs/measurements/PP1-19.md`, question 3). A correction task that follows a closing review obeys the same twelve points.

### 13.5 Step e: closing review

1. Read `spec/README.md` completely, the task file, both reports with their dispositions, the corrected file and its GDD sections.
2. For every difference of both reports: is it closed? A difference marked "corrected" is closed if the corrected file no longer has it. A difference marked "not a defect" is closed if its reason cites the GDD or an owner decision and the citation states what the reason says.
3. Read every rule that step d changed or added against the nine conditions of section 11. The diff of the commit of step d shows them; assign every hunk of that diff to a difference of the reports. For every changed sentence, read the other rules and cases of the file that name the same rule identifier, state value, parameter or defined term.
4. Read the whole file once more against its GDD sections, for anything that the corrections broke: a coverage row that lost its rule, a test that no longer fits its rule, a parameter that is no longer cited.
5. Run the tool and the calculation script.
6. Write the report (section 13.6). It lists every difference of the two reports with "closed" or "open", and every new difference.
7. If no difference is open: set the status of the header to "reviewed", raise the version, add a line to the change history, and write the page `docs/acceptance/<file code>.md` in ordinary words: what the system does in a match, the answers the owner gave, the questions that are not answered with their recommended options, the provisional numbers the file proposes, and the choices of the specification. Do not set the status "accepted".
8. If a difference is open: leave the status "draft", set the task to "split", and write two task files: a correction and a second closing review. `docs/tasks/PP1-01f.md` and `docs/tasks/PP1-01g.md`, down to the heading "Result", show their form. Do not open the task file of step d to find the form: its result section is a note of the step that this session reviews.
9. Write the count of open differences into `STATUS.md`.

### 13.6 Form of a review report

A review report is the file `docs/tasks/<task code>-review.md`. It has this form:

```markdown
# `PP1-01b` — Review of `F1-numbers-time-jobs.md` against the GDD

**Reviewed.** <the file with its version, and what it was compared with>

**Own lists.** <step b: the expected rules and the stated results. Step c: one line per rule>

## Differences

1. **F-FIX.004** — kind: condition 4. The rule states no direction of rounding for the division. Proposed correction: state "rounded toward zero", or cite the default rounding of F-FIX.002.

2. **Coverage table, line 31** — kind: coverage. The sentence "Timers convert to whole ticks" is marked "Explanation:" and states a rule. Proposed correction: a rule of `F-TICK`, with a test case.

## No difference found

<what was checked and found right, in a few lines>

**Differences: 2**
```

- The differences are numbered from 1, in the order of the file. A number is never changed afterwards, because step d and step e cite it.
- Each difference names the rule identifier, or the section and the line of the file if it concerns no rule; then its kind; then what differs, with the sentence of the GDD or of the file; then the proposed correction.
- The kinds are fixed, so that task `PP1-19` and the milestone audits can count them:

| Kind | Meaning | Step |
|---|---|---|
| missing rule | The GDD requires a rule that the file lacks | b |
| unsupported rule | A rule that the GDD sections do not support | b |
| coverage | A wrong or missing row of the coverage table | b |
| condition 1 to condition 9 | A rule fails that condition of section 11 | b, e |
| number | An expected number is not reproduced, or a stated result has no case | b |
| state | A stored value is not listed, or has the wrong mark | b |
| choice | A choice of the specification that a player can see or use | b |
| conflict | A conflict with a rule of another file | b |
| term | A term that is not the chosen word, or that the glossary lacks | b |
| limit | A limit without its three cases | b |
| two programs | Two programs could differ: order, rounding, range, case | c |
| unhandled state | A state that no rule handles | c |
| invalid command | No statement for an invalid command | c |
| weak test | A wrong program could pass the case | c |
| untestable rule | The test cannot be written from the file alone | c |
| guess | A term or a value that the reader had to guess | c |
| form | A difference from a form of this file that the tool does not report | b, c, e |
| not closed | A difference of an earlier report that the corrected file still has | e |
| new | A difference that a correction introduced | e |

- The last line of the report is the count: `**Differences: <number>**`. A report of step e ends with two counts: `**Differences of the earlier reports: <number>, of which open: <number>**` and `**New differences: <number>**`.
- A review session corrects nothing in the file it reviews.
- The session writes the count into the state of its task in `STATUS.md`: "done, 7 differences". These counts are the measurement of risk `RP-09` (`PLAN.md` Part 5.7).
- Step d adds to each difference one line, `Disposition: corrected` or `Disposition: not a defect`, with the change or the reason.

## 14. How expected numbers are computed

Every expected number of a test case that follows from a formula or from a parameter is produced by a script, not typed (`PLAN.md` Part 5.4). A balance change then changes `params.toml`, the script gives the new numbers, and nobody edits an expected number by hand.

- **Where.** The script of a rule file is `spec/calc/<file code>.py`: `spec/calc/F1.py` for `F1-numbers-time-jobs.md`. One file has one script. `spec/calc/README.md` states the form of a script with the lines that every script shares.
- **Language.** Python, version 3.11 or later, with the standard library only. The script needs no network and no installed package, so it runs in the automated build as it runs in a session.
- **Input.** The script takes one argument, the path of `params.toml`, and reads every parameter from that file. It holds no number of the game. The starting states of the test cases, such as "height 4", stand in the script as they stand in the cases.
- **Arithmetic.** The script computes with exact fractions (`fractions.Fraction`), never with floating-point numbers. It applies the rounding that the rule states, at the place where the rule states it. Where file `F1` fixes a default rounding or a function routine (exponential, logarithm, square root), the script applies the same routine in exact arithmetic, so that its result equals the result of the simulation to the last digit.
- **Output.** One line per computed number: `case <number>: <name> = <number>`. The case number and the name are those of the `Expected:` line. The number is exact decimal text. A fraction without exact decimal text is an error of the script: the rule must state a rounding first.
- **Exit code.** 0 if every number was computed. Any other exit code fails the tool.
- **Run.** From the root of the repository: `python3 spec/calc/F1.py spec/params.toml`.

**How the tool compares.** For each rule file, the tool runs the script if it exists and reads its output. For each `Expected:` line with the source `computed <file code>.py`, it looks for the output line with the same case number and the same name, and compares the two numbers as text: `11` and `11.0` differ. It fails in the cases that section 7 lists as case 24. A line of the output that no `Expected:` line names is not an error. A file without a number marked `computed` needs no script.

**The second script.** The session of step b writes its own script from the rules of the file, without reading the first script, and compares the two outputs (section 13.2, point 4). The second script is written outside the repository and is not committed.

**After a balance change.** The session that changes a parameter runs the tool. The tool fails for every computed number that the change moved. The session runs the script, copies the new numbers into the cases, raises the version of the file, and commits `params.toml`, GDD §23 and the rule files together (`CLAUDE.md`, "Change procedure").

## 15. The comment that carries a rule identifier

Every test in code and every source function that implements a rule carries the rule identifier in a comment (`PLAN.md` Part 5.3, rule 4; `CLAUDE.md`, rule 4 of work). The form is fixed, so that the tool can read it when the crates exist (section 9).

- The comment is one line: the comment sign of the language, one space, `Rule:`, one space, and the rule identifiers, separated by a comma and a space. Nothing else stands on the line.
- The line stands in the comment block directly above the function or the test, with no empty line between the block and the function.
- In Rust the comment sign is `///` above a function and `//` above a test function. In GDScript it is `#`.

```rust
/// The height advantage of a tower over a unit, in levels.
/// Rule: S-TOWER.001
pub fn height_advantage(tower: &Tower, ground_level: Level) -> Level {
```

```rust
// Rule: S-TOWER.001, S-TOWER.002
// Case 1 of S2-towers.md.
#[test]
fn tower_on_a_hill_reaches_a_unit_in_a_valley() {
```

```gdscript
# Rule: V-HUD.012
func show_tower_range(tower_id: int) -> void:
```

- A function that implements several rules lists all of them. A rule that several functions implement stands above each.
- A test that proves a test case of a rule file also names the case in the next comment line: `// Case <number> of <file name>.`
- A helper function that implements no rule carries no such line.
- A rule identifier in any other comment is a citation, not a claim that the function implements the rule; it is written without `Rule:` at the start of the line.
