# Plan of the switch from square cells to hexagonal cells

This file holds the decision whether Undermine Time changes its world from square cells to hexagonal cells, and the ordered tasks that perform the change. Tasks `HX-01` and `HX-02` of `STATUS.md` write it.

## Rollback point

The commit of `main` before the first change of this work is `3a014ab` ("Revert \"Add Godot development guide for Undermine Time\""). Restoring the files `GDD.md`, `spec/`, `crates/`, `tools/` and `godot/` to that commit undoes every change of the switch.

The rest of this file is written after the research of task `HX-01` is complete.
