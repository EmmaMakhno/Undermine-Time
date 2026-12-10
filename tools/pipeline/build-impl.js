export const meta = {
  name: 'undermine-build-impl',
  description: 'Undermine Time: build one code task of PP1 (args: code, review, owner)',
  phases: [{ title: 'Build' }],
}

const SESSION = 'session_01BsZbzUeWQeGbYzqHWib8AK'
const TRAILER = 'Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\nClaude-Session: https://claude.ai/code/session_01BsZbzUeWQeGbYzqHWib8AK'
const RESULT = {
  type: 'object',
  properties: {
    code: { type: 'string' }, final_state: { type: 'string' },
    differences: { type: 'integer' }, questions_recorded: { type: 'integer' },
    commit: { type: 'string' }, pushed: { type: 'boolean' },
    blocked: { type: 'string', description: 'Empty if the task finished; otherwise why it could not finish. Notes about refused commands that did not stop the task go into summary, not here.' },
    summary: { type: 'string' },
  },
  required: ['code', 'final_state', 'differences', 'questions_recorded', 'commit', 'pushed', 'blocked', 'summary'],
}
const code = args.code
const godot = code === 'PP1-14' || code === 'PP1-16' ? ' Run `bash tools/setup.sh` first (pinned Godot, picture packages; idempotent).' : ''
const finalState = args.review
  ? '"waiting for review (T passed: <tests>; N questions)"'
  : args.owner ? '"waiting for the owner (T passed: <tests>; what the owner does; N questions)"' : '"done (T passed: <tests>; N questions)"'

phase('Build')
const r = await agent(`You are one agent of the Undermine Time build lane. You do exactly one task: \`${code}\`, in your own git worktree. CLAUDE.md is in your context; follow it (claim rule 11, shared-file rules 12, rules of work 4 to 6).

The owner's orders, given in session ${SESSION} on 2026-12-10: "figure out how to continue building undermine time game with as many parallel agents as needed ... now you have permission"; "do this: 1. Start the code now, alongside the checking ... 2. Cut the review rounds"; "make sure you have as many working in parallel as possible on all the tasks possible". Agents of this session claim tasks and push to main without asking. Records: docs/decisions/2026-12-10-parallel-lanes.md, docs/decisions/2026-12-10-faster-procedure.md (read section 1). Nobody can be asked: work autonomously.

1. \`git fetch origin main && git reset --hard origin/main\` in your worktree. Then run \`git ls-remote origin refs/heads/checkpoint/${code}\`: if that branch exists, it holds the unfinished work of an agent of this session that a usage limit stopped; fetch it and merge it (\`git fetch origin checkpoint/${code} && git merge --no-edit FETCH_HEAD\`), read what it holds, and continue from it instead of starting over.
2. Read the task's line in STATUS.md. If it is already ${finalState.split(' (')[0]}" or later, return that state and change nothing. A claim of another session: return blocked "claimed by another". A claim of ${SESSION}: an earlier agent of this session was stopped; take the task over.
3. Claim by rule 11 ("in work (session ${SESSION}, agent ${code}, <UTC time>)", commit only STATUS.md "claim ${code}", push).
4. Read the task file docs/tasks/${code}.md and its read list; find rules through spec/index.md. Read the rule files as they stand on main now (the acceptance condition is replaced). Read the Result sections of the build tasks this one depends on, for hand-offs, and the defect lines of STATUS.md that hand work to ${code}.${godot}
5. Build what the task file states, with tests that cite rule identifiers; no number typed into code; crates/sim without floating point, hash maps or the standard library. A rule that cannot be programmed without a guess: record a question in spec/questions.md in that file's section (Q-<file code>-NNN, options, effects, recommended option), program the recommended option, cite the question identifier in code and test, count it.
6. Fill the Result section of the task file; final state ${finalState} with the commit and 1 session.
7. Before pushing: fetch, merge, run tools/spec-index and \`cargo test\` in tools/spec-index, \`cargo test --workspace\`, commit with explicit paths, \`git push origin HEAD:main\`; on rejection repeat up to 5 times; never force-push. Every commit message ends with:
${TRAILER}
8. After the push, check the automated build of your commit with \`gh api "repos/EmmaMakhno/Undermine-Time/actions/runs?head_sha=<sha>"\` (poll up to 15 minutes); correct a failure your change caused.
9. A refused tool call or denied permission is not retried: record a defect line at the end of STATUS.md's defects table, find another way inside the rules, and mention it in the summary.

Shell commands: run one plain command per call. The check that keeps a workflow agent inside its worktree refuses a call that joins a git command with other commands, writes files with an inline script, or loops; use the editing tool to write files and separate calls for each command.

Return the structured result.`, { label: code, phase: 'Build', isolation: 'worktree', schema: RESULT })
return r
