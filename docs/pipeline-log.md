# Pipeline log

One entry per workflow of the specification pipeline (`docs/decisions/2026-12-09-pipeline.md`). Each entry has three lines: the tasks that finished, the number of differences the reviews found, and the number of questions open for the owner in `spec/questions.md`.

## Workflow 1, 2026-12-09, 06:59 to 13:40 UTC

- Tasks finished: `PP1-00a` to `PP1-00g` (review and correction of the changes of 2026-12-09 to `GDD.md`, the parameter file, the glossary and the questions file), `PP1-18` (file format and the ten checks of `tools/spec-index`; its review is not yet made), `PP1-01a` to `PP1-01i` (file `F1-numbers-time-jobs.md`, status "reviewed" after two extra rounds), `PP1-19` (review of the procedure; waiting for the owner).
- Differences found by reviews: 157. Changed design document: 17 + 29 + 45 in the three reviews, 3 in the closing review, 0 in the second closing review. File `F1`: 23 in step b, 32 in step c, 5 in the closing review, 3 in the second, 0 in the third. All are closed.
- Questions open for the owner: 29 (`Q-GEN-018` to `Q-GEN-040`, `Q-F1-001` to `Q-F1-005`, and one earlier question); 17 are answered. Each rule that depends on an open question is written for the recommended option and marked with the question identifier.
