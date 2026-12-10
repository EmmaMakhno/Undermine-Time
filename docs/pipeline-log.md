# Pipeline log

One entry per workflow of the specification pipeline (`docs/decisions/2026-12-09-pipeline.md`). Each entry has three lines: the tasks that finished, the number of differences the reviews found, and the number of questions open for the owner in `spec/questions.md`.

The open questions are shown to the owner in the form `docs/owner-questions-form.html`, built by `python3 tools/questions-form/build.py <date>` from `spec/questions.md` and published at https://claude.ai/artifact/RzUcuz2UQDb8CMAV9iKwy4 (artifact `ca61be60-dc35-4c12-95a1-c595f450f92b`). The page stores each answer under the question identifier, so a rebuilt form keeps the answers already given.

## Workflow 1, 2026-12-09, 06:59 to 13:40 UTC

- Tasks finished: `PP1-00a` to `PP1-00g` (review and correction of the changes of 2026-12-09 to `GDD.md`, the parameter file, the glossary and the questions file), `PP1-18` (file format and the ten checks of `tools/spec-index`; its review is not yet made), `PP1-01a` to `PP1-01i` (file `F1-numbers-time-jobs.md`, status "reviewed" after two extra rounds), `PP1-19` (review of the procedure; waiting for the owner).
- Differences found by reviews: 157. Changed design document: 17 + 29 + 45 in the three reviews, 3 in the closing review, 0 in the second closing review. File `F1`: 23 in step b, 32 in step c, 5 in the closing review, 3 in the second, 0 in the third. All are closed.
- Questions open for the owner: 28 (`Q-GEN-018` to `Q-GEN-040` and `Q-F1-001` to `Q-F1-005`); 17 are answered. Each rule that depends on an open question is written for the recommended option and marked with the question identifier.

## Workflow 2, 2026-12-09 to 2026-12-10, stopped about 09:00 UTC by the usage limit of the highest model

- Tasks finished: `PP1-18r` and `PP1-18s` (review and correction of the file format and the checks of `tools/spec-index`), `PP1-02a` to `PP1-02g` (file `F2`), `PP1-03a` to `PP1-03i` (file `A1`), `PP1-04a` to `PP1-04g` (file `F3`), `PP1-05a` to `PP1-05i` (file `N1`), `PP1-20` (change proposal for the owner's answers of 2026-12-10), `PP1-21a` (answers applied to `GDD.md`, parameters, glossary, questions), `PP1-22` (the five rule files corrected to the answers; each is back to status "draft"). Not run: the reviews `PP1-21b` and `PP1-21c`, the correction `PP1-21d`, the closing review `PP1-21e` and the audit `PP1-17`; they wait for the limit to reset on 2026-12-16, 13:00 UTC.
- Differences found by reviews: 276. `PP1-18r` 14; `F2` 20 + 22 in steps b and c, 5 in the closing review, 0 in the second; `A1` 24 + 39, then 9, 3, 0; `F3` 23 + 31, then 7, 0; `N1` 25 + 41, then 8, 5, 0. All are closed. The changes of `PP1-21a` and `PP1-22` are not yet reviewed.
- Questions open for the owner: 43; 38 of them are follow-up questions that `PP1-21a` recorded from the answers of 2026-12-10.
