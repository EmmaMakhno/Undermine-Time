# Changes to accepted rules

This file records every change to a rule of an accepted specification file. A specification file is accepted when the owner has accepted it; its header then shows the status "accepted". A change to an accepted rule is made only by the change procedure of `PLAN.md` Part 9.4: the owner decides, the decision is recorded in `docs/decisions/`, and then a session corrects the rule and adds one line here.

Changes to a file with the status "draft" or "reviewed" are not recorded here. They are recorded in the section "Change history" of that file.

## Format

One line of the table is one change to one rule. New lines are added at the end, so the table is in order of date.

| Column | Content |
|---|---|
| Date | The date of the change, as YYYY-MM-DD |
| Rule | The rule identifier. The identifier stays the same when the rule changes |
| File and version | The specification file and its new version number |
| Kind | `changed`, `withdrawn`, `split` or `moved` |
| Change | What the rule stated before and what it states now, in one sentence. For `split`, the identifier of the new second rule. For `moved`, the old file and the new file |
| Decision | The decision file in `docs/decisions/` |

## Changes

| Date | Rule | File and version | Kind | Change | Decision |
|---|---|---|---|---|---|
