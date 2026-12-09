# Calculation scripts

This directory holds one script per rule file. The script computes the expected numbers of the test cases of the file from `spec/params.toml` (`PLAN.md` Part 5.4). `spec/README.md` section 14 states the rules that a script obeys and how the tool `tools/spec-index` compares its output with the rule file. This file states the form of a script.

The tool does not read this file. It reads no Markdown file in a subdirectory of `spec/`.

## Name and run

The script of a rule file has the file code as its name: `F1.py` for `F1-numbers-time-jobs.md`. Run it from the root of the repository:

```
python3 spec/calc/F1.py spec/params.toml
```

The tool runs the same command for every rule file whose script exists, and fails if the script ends with an exit code other than 0. The automated build has `python3` and no network; a script imports the standard library of Python 3.11 or later and nothing else.

## Form

A script has four parts, in this order.

1. **The shared lines.** They read `params.toml` and print a number. Every script holds the same lines, copied from below; a script does not import another script, so each script can be read alone.
2. **One function per rule** that the script computes. The first line of the function is a comment string with the rule identifier. The function computes with `Fraction` and applies the rounding that the rule states.
3. **The cases**, in the order of the rule file. Each case calls the functions with the starting state of the case and prints one line per number.
4. Nothing else. A script holds no number of the game: it reads each from `params.toml` with `param(...)`. The starting states of the cases stand in the script as they stand in the rule file.

The shared lines:

```python
"""Expected numbers of the tests of <file name>."""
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
```

- `param("tower.range.base")` fails for an entry without the key `value`. A rule that cites an entry with `value_missing = true` has no computed number until the entry has a value; its test case states the question in its line `Start:`. For an entry with `formula_only = true`, the script computes the formula from the entries of `derived_from`.
- `show(1, "tower_range", value)` prints `case 1: tower_range = 11`. The case number and the name are those of the line `- Expected:` of the rule file.
- `decimal_text` never rounds. A value such as 1/3 stops the script: the rule must state the rounding, and the function of the rule applies it.

## Output

One line per computed number, and no other line:

```
case 1: height_advantage = 5
case 1: tower_range = 11
```

`spec/README.md` section 12.2 holds a complete script as an example.

## What a script does not do

- It does not use floating-point numbers, the module `math`, or the module `random`.
- It does not read the rule file. The numbers of the rule file are copied from the output of the script, never the reverse.
- It does not read the network, the clock or the environment.
