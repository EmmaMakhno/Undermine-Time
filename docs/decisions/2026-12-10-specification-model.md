# The model of this session writes and reviews the specification, and sessions work without the owner, 2026-12-10

## 1. Who writes and reviews the specification

The owner's words: "relax the rules about requiring the highest model; this session's model writes and reviews the specification".

In force from this date, in place of item 2 of `docs/decisions/2026-12-09-gdd-changes-approved.md`: `GDD.md`, `PLAN.md`, `spec/glossary.md`, `spec/params.toml` and every specification file may be written, reviewed and corrected by the model of the session the owner started on 2026-12-10, and by workflow agents that run on the same model. Item 1 of `docs/decisions/2026-12-09-pipeline.md` applies to these agents as it applies to agents of a session on the highest model.

## 2. Sessions work without the owner

The owner's order of 2026-12-10: sessions work autonomously. A session asks the owner nothing and waits for no confirmation: not for pushes to `main`, for creating or deleting its scheduled task, for starting or resuming workflows, for creating git worktrees, for publishing the answer form, or for writing the files its task allows.

1. Each decision a question would ask the owner is taken by its recommended option and recorded: a question about a game rule in `spec/questions.md`, every other decision in `docs/decisions/`.
2. A tool call that is refused, or a permission that is denied, is not tried again. The session records it as a defect line in `STATUS.md`, takes the next task that does not need it, and reports it to the owner at the end.
3. A stop by the usage limit is resumed by the session's scheduled task, which fires into the session every hour.
4. Sessions that work in the repository at the same time follow the claim rule and the shared-file rules of `CLAUDE.md`, section "Rules of work".
