# How to read and write specification files

The specification states every rule of the game precisely enough that one session can program it, a second session can check it, and a test can prove it. `GDD.md` is the source of design decisions. The specification is derived from `GDD.md` and never decides a design question itself. This file states the format of every file under `spec/`. Its source is `PLAN.md` Part 5. Where Part 5 leaves a detail of a format open, section 8 of this file lists the choice that was made.

Three terms are used in this file:

- A **rule** is one statement of what the game does, with a fixed identifier.
- A **rule file** is a file of `spec/` that states rules. Every Markdown file of `spec/` is a rule file, except the seven files named in section 1.
- A **parameter** is one number of the game. Every parameter has one entry in `spec/params.toml`.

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

The seven files that are not rule files are `README.md`, `glossary.md`, `index.md`, `questions.md`, `changes.md`, `tests.md` and `first-playable.md`. The tool does not scan them.

## 2. Template of a rule file

Every rule file has the same ten sections, in this order, with these headings. Copy the template and replace the text in angle brackets.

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

Meaning of the three values of "Status" in the header:

- **draft**: a session wrote the file and no review has taken place.
- **reviewed**: a review session checked the file and a correction session closed the differences.
- **accepted**: the owner accepted the file. An accepted file changes only by the change procedure of `PLAN.md` Part 9.4.

## 3. Rule identifiers

A rule identifier is the system identifier, a dot and a number. Example: `W-WATER.014`.

- The **system identifier** is one or more capital letters, a hyphen, and one or more capital letters or digits. Examples: `W-WATER`, `F-FIX`, `A-L10N`. `PLAN.md` Part 5.5 lists the system identifiers of every rule file.
- The **number** has at least three digits and is filled with zeros on the left: `001`, `014`, `120`, `1000`.

Four rules keep an identifier the same for the whole life of the project.

1. The number is assigned once, in order of creation, and is never reused or renumbered. The next new rule of a system takes the highest number that system ever used, plus one.
2. The identifier contains no file name and no section number. A rule that moves to another section or file keeps its identifier. Only `index.md` changes.
3. A withdrawn rule keeps its identifier with the status "withdrawn" and the decision that withdrew it. A rule split in two keeps its identifier for the first part and takes a new number for the second.
4. Every test and every source function that implements a rule carries the identifier in a comment of fixed form. The form of that comment is not fixed yet (section 9).

## 4. Format of a rule

Rules stand in the section with the heading `## 4. Rules`. Each rule has this form:

```markdown
### S-TOWER.007

A tower attacks a target that is at most param:tower.range_base away.

Origin: GDD §4.3
```

- The rule starts with a heading of level 3 (three `#` characters). The text of the heading is the rule identifier and nothing else.
- The statement follows the heading. It is one statement.
- A line that starts with `Origin:` names the GDD section or the owner decision the rule comes from. An owner decision is named by its file in `docs/decisions/`.
- A withdrawn rule has two more lines. The statement stays in the file.

```markdown
### S-TOWER.003

A tower attacks the target with the fewest hit points.

Origin: GDD §4.3
Status: withdrawn
Withdrawn by: docs/decisions/2027-01-15-tower-targets.md
```

A rule without a `Status:` line has the status "active". The only other status is "withdrawn".

Inside the section "Rules", every piece of text must belong to a rule with an identifier. The section therefore contains no introduction before the first rule heading. Headings of level 4 and deeper are allowed inside a rule.

## 5. Parameters

### 5.1 `spec/params.toml`

`spec/params.toml` has one entry per number:

```toml
[tower.range_base]          # identifier used in rule text and in code
value  = "6"                # exact decimal text; converted to fixed-point at build time
unit   = "cells"
status = "decided"          # decided | provisional | set
gdd    = "§4.3"
rules  = ["S-TOWER.007"]
range  = ["4", "8"]         # limits for balance searches; absent for decided values
```

- **decided**: the GDD states the value as decided. It changes only by the change procedure of `PLAN.md` Part 9.4.
- **provisional**: GDD §21 lists the value as open, or the specification had to supply it. The entry cites the question that the owner answered.
- **set**: a balance round fixed the value. The entry cites the report of that round.

The parameter identifier is the name of the table, here `tower.range_base`. It consists of parts joined by dots. Each part consists of small letters, digits and underscores.

An entry has these keys:

| Key | Required | Content |
|---|---|---|
| `value` | one of three, see below | The number, as exact decimal text in a string. A value that `GDD.md` states in percent is stored in percent, and `unit` says so |
| `value_missing` | one of three | `true`: `GDD.md` states no value yet. The entry has no `value`. No session invents a value |
| `formula_only` | one of three | `true`: the row of GDD §23 states a formula or a definition and holds no number of its own. The entry has no `value` and has the key `formula` |
| `unit` | yes | The unit of the value. The text `not stated in GDD` where `GDD.md` gives no unit |
| `status` | yes | `decided`, `provisional` or `set` |
| `gdd` | yes | The GDD section that defines the number |
| `gdd_rows` | for every entry that comes from GDD §23 | The rows of GDD §23 the entry belongs to (section 5.3) |
| `formula` | no | The formula in which the number is a constant, as plain text. Every constant of a formula has its own entry, and each of these entries repeats the formula text |
| `rules` | no | The rule identifiers that use the number |
| `range` | no | Limits for balance searches |
| `note` | no | One or two sentences that a reader needs to use the number correctly |

Every entry has exactly one of `value`, `value_missing = true` and `formula_only = true`.

The tool `tools/spec-index` counts a table as a parameter if it has the key `value`, the key `value_missing = true` or the key `formula_only = true` (section 7). A rule file can therefore cite every entry of `params.toml`. `index.md` shows for each parameter which of the three kinds it is. A rule that cites an entry with `value_missing = true` cannot be programmed until the owner answers the open question and the entry receives a value. A rule that cites an entry with `formula_only = true` also cites the entries of the constants of the formula.

### 5.2 Parameter references in rule files

A rule file refers to a parameter by the text `param:` followed directly by the parameter identifier, with no space: `param:tower.range_base`. Rule text cites the parameter in this way and never repeats the number. The section "Parameters" of a rule file lists every parameter the file uses in the same way.

The reference ends at the first character that is not a small letter, a digit, an underscore or a dot. A dot at the end of the reference is read as the end of a sentence and is not part of the identifier.

### 5.3 Link between `params.toml` and GDD §23

GDD §23 is the table of numbers for readers. `params.toml` is the file the code reads. A test compares the two, so they cannot differ.

**Linking method.** Every entry that comes from §23 has the key `gdd_rows`. It is an array of strings. Each string is the exact text of the first cell of one row of §23, the cell in the column "Parameter". The strings are TOML literal strings in single quotes, so the backslashes of a formula such as `\(C_d\)` stay unchanged:

```toml
[sluice.discharge_coefficient]
value = "0.6"
unit = "none"
status = "decided"
gdd = "§7.8"
gdd_rows = ['Sluice discharge coefficient \(C_d\)']
formula = 'Q = C_d * A * sqrt(2 * g * delta_h)'
```

One row can have several entries, for example one per constant of a formula. One entry can belong to several rows when §23 lists the same number twice. If the text of a first cell changes in `GDD.md`, the same change is made in `gdd_rows`.

**The test.** `tools/spec-index/tests/params_gdd23.rs` reads `GDD.md` and `spec/params.toml`. It runs with `cargo test --manifest-path tools/spec-index/Cargo.toml`. The rows of §23 are the table rows between the heading `# 23.` and the next heading of level 1. The test fails in these cases:

1. A row of §23 has no entry that cites it, or two rows have the same first cell.
2. An entry cites a row that §23 does not have.
3. The key `gdd` of an entry differs from the cell "Section" of a row it cites.
4. The status differs. A row with the status `settled` needs `decided`. A row with the status `provisional` or `open` needs `provisional` or `set`. A status cell with any other text, for example `settled form; \(C\), \(a\), \(H_0\) open`, is not compared.
5. A row has the value `—` and an entry that cites it lacks `value_missing = true`; or an entry has `value_missing = true` and neither the value cell nor the status cell of the row contains the word "open".
6. The `value` of an entry is not one of the numbers written in the value cell of a row it cites. This proves that no value was invented.
7. The value cell of a row holds exactly one number outside its formulas, and no entry that cites the row has that value.
8. The value cell of a row holds a formula, and no entry that cites the row has the key `formula`.
9. An entry does not have exactly one of `value`, `value_missing = true` and `formula_only = true`; or `unit`, `status` or `gdd` is missing; or `value` is not decimal text.

A formula in a cell is the text between `\(` and `\)`. A number in a cell is a run of digits, with an optional decimal part. `1,400` is read as 1400. The minus sign `−` before a number makes it negative. Digits after `_` are a subscript and are not a number. Numbers written as words ("one cube") are not read.

## 6. `questions.md` and `changes.md`

- A session that finds a contradiction or a gap in `GDD.md` does not resolve it. It writes the finding into `questions.md`, and the owner decides. `questions.md` states the format of an entry.
- Every change to a rule of an accepted file adds one line to `changes.md`. `changes.md` states the format of a line.

## 7. The tool `tools/spec-index`

The tool is a Rust program. Run it from the root of the repository:

```
cargo run --manifest-path tools/spec-index/Cargo.toml -- spec
```

The argument is the specification directory. Without an argument the tool uses `spec`.

**What it reads.** Every rule file (section 1) in the directory, and `params.toml` in the directory. If `params.toml` does not exist, the tool treats it as a file without parameters. In a rule file, the tool ignores every line inside a fenced code block. A fenced code block is the text between two lines that start with three backticks or three tildes.

**What it checks.** The tool reports an error in these cases:

1. **Duplicate identifier.** Two rule headings, in one file or in two files, have the same identifier.
2. **Rule without identifier.** A heading of level 3 inside the section "Rules" is not a rule identifier as section 3 defines it; or text stands inside the section "Rules" before the first rule heading.
3. **Parameter that `params.toml` lacks.** A rule file contains `param:<identifier>`, and `params.toml` has no parameter of that name. A parameter is a table with the key `value`, the key `value_missing = true` or the key `formula_only = true`. The check covers every section of a rule file, not only the section "Rules". The text `param:` without an identifier directly after it is also this error.
4. **`params.toml` cannot be read as TOML.**

**What it writes.** If no check fails, the tool writes `index.md` into the directory and ends with exit code 0. If a check fails, the tool prints every error with file name and line number, does not write `index.md`, and ends with exit code 1. If a file cannot be read or written, the tool ends with exit code 2.

**Format of `index.md`.** Six count lines, then the section "Rules" with one table, then the section "Parameters" with one table.

The six count lines state the number of rules, of rule files, of parameters in `params.toml`, of parameters with a value, of parameters with a missing value, and of parameters that are formula only. The last three numbers add up to the third.

The table of the section "Rules" has one row per rule. The rows are sorted by system identifier and then by number.

| Column | Content |
|---|---|
| Rule | The rule identifier |
| Status | "active" or "withdrawn" |
| Stated in | The rule file and the line number of the rule heading |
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
2. The number of a rule identifier has at least three digits (section 3).
3. The origin of a rule is a line that starts with `Origin:`. The status of a withdrawn rule is the line `Status: withdrawn`, and the decision is a line that starts with `Withdrawn by:` (section 4).
4. A parameter reference is `param:` followed by the identifier (section 5.2).
5. A table of `params.toml` is a parameter if it has the key `value`, the key `value_missing = true` or the key `formula_only = true` (section 7). If a table has several of these keys, the tool reads `value` first and `value_missing` second; the test of section 5.3 fails for such a table.
6. The section headings of a rule file carry their number: `## 4. Rules`. The tool also accepts `## Rules`.
7. The header of a rule file is a list of five lines (section 2).
8. The seven files named in section 1 are not scanned.
9. The tool ignores fenced code blocks in rule files.
10. `index.md` has two Markdown tables, one of rules and one of parameters (section 7).
11. An entry of `questions.md` and a line of `changes.md` have the formats those files state.

## 9. What the tool does not do yet

`PLAN.md` Part 5.3 names work of the tool that task `PP0-02` did not include. Later tasks add it.

- The tool does not read tests or source code. The columns "Tests" and "Source files" of `index.md` are therefore empty, and the fixed form of the comment that carries a rule identifier is not defined.
- The tool does not fail for: a citation of a rule identifier that does not exist; a rule of a built system without a test; a parameter that is defined and not used; a cited GDD section that no longer exists.
- The tool does not check that a rule has an `Origin:` line, and does not compare GDD §23 with `params.toml`.
