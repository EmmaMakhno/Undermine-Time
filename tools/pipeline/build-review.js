export const meta = {
  name: 'undermine-build-review',
  description: 'Undermine Time: one review and one fix of a built code task of PP1 (args: code, owner)',
  phases: [{ title: 'Review' }, { title: 'Fix' }],
}

const SESSION = 'session_01BsZbzUeWQeGbYzqHWib8AK'
const TRAILER = 'Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\nClaude-Session: https://claude.ai/code/session_01BsZbzUeWQeGbYzqHWib8AK'
const RESULT = {
  type: 'object',
  properties: {
    code: { type: 'string' }, final_state: { type: 'string' },
    differences: { type: 'integer', description: 'Review: differences found. Fix: differences left open.' },
    questions_recorded: { type: 'integer' },
    commit: { type: 'string' }, pushed: { type: 'boolean' },
    blocked: { type: 'string', description: 'Empty if the step finished; otherwise why not.' },
    summary: { type: 'string' },
  },
  required: ['code', 'final_state', 'differences', 'questions_recorded', 'commit', 'pushed', 'blocked', 'summary'],
}
const code = args.code
const failed = (r) => !r || (!!r.blocked && !r.pushed)
const doneState = args.owner ? 'waiting for the owner' : 'done'
const COMMON = `CLAUDE.md is in your context; follow it (shared-file rules 12, rules of work 3 to 6, rule 8). The owner ordered on 2026-12-10 in session ${SESSION} that agents work in parallel, push to main without asking, and that each code task gets one review and one fix (docs/decisions/2026-12-10-faster-procedure.md). Nobody can be asked.
Start: \`git fetch origin main && git reset --hard origin/main\` in your worktree. If a branch checkpoint/<this step's task code, with \":review\" written as \"-review\" or \"-fix\">  exists on origin, merge it and continue from it.
Finish: fetch, merge, run tools/spec-index and \`cargo test\` in tools/spec-index, \`cargo test --workspace\`, commit with explicit paths, \`git push origin HEAD:main\` (repeat up to 5 times on rejection; never force-push). Every commit message ends with:
${TRAILER}
A refused tool call is not retried: record a defect line at the end of STATUS.md's defects table and mention it in the summary.
Shell commands: run one plain command per call. The check that keeps a workflow agent inside its worktree refuses a call that joins a git command with other commands, writes files with an inline script, or loops; use the editing tool to write files and separate calls for each command.`

phase('Review')
const review = await agent(`You are the one reviewer of the code of task \`${code}\` of Undermine Time, in your own git worktree. ${COMMON}

If docs/tasks/${code}-review.md already exists on main, return its count and change nothing. Read docs/tasks/${code}.md down to "Result" (not the Result section, not any conversation), the code and tests the task wrote (git log on main), and the rules of the rule files it implements (spec/index.md). Compare: each rule implemented as stated (condition, effect, arithmetic, rounding, order); each function and test cites its rule; each test's expected numbers equal the rule file's cases; no number typed into code; crates/sim without floating point, hash maps or the standard library; questions recorded by the build have a recommended option that the code follows. Run the tests yourself.
Write docs/tasks/${code}-review.md, one numbered difference per finding (place, rule quoted, why), in the form of docs/tasks/PP1-05b-review.md. Correct nothing. Set the task's STATUS.md state to "waiting for correction (review: N differences)", or "${doneState} (T passed; review: 0 differences)" when N is 0. Commit and push. Return the structured result.`, { label: `${code} review`, phase: 'Review', isolation: 'worktree', schema: RESULT })
log(`${code} review: ${review ? review.final_state : 'failed'}`)
if (failed(review) || review.differences === 0) return { review }

phase('Fix')
const fix = await agent(`You are the one correction of task \`${code}\` of Undermine Time after its review, in your own git worktree. ${COMMON}

Read docs/tasks/${code}-review.md. Correct every difference in code and tests; mark each with "Disposition: corrected" or "Disposition: not a defect" and a reason citing the rule. A difference that shows a defect of the rule file itself becomes a question in spec/questions.md or a defect line; do not change the rule file. Never change a test's expected number unless the rule file states that number. Add "Correction after review" to the Result section of docs/tasks/${code}.md. Final state: "${doneState} (T passed; review N differences, N corrected)". Commit and push; check the automated build of your commit with \`gh api "repos/EmmaMakhno/Undermine-Time/actions/runs?head_sha=<sha>"\` (poll up to 15 minutes). Return the structured result.`, { label: `${code} fix`, phase: 'Fix', isolation: 'worktree', schema: RESULT })
log(`${code} fix: ${fix ? fix.final_state : 'failed'}`)
return { review, fix }
