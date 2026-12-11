export const meta = {
  name: 'undermine-spec-file',
  description: 'Undermine Time: write, review once and correct once one rule file of PP3 or PP4 (args: task, fc, name)',
  phases: [{ title: 'Write' }, { title: 'Review' }, { title: 'Correct' }],
}

const SESSION = 'session_01BsZbzUeWQeGbYzqHWib8AK'
const OLD = 'session_01BsZbzXWZzc9Um7AZ5QnhBS'
const TRAILER = 'Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\nClaude-Session: https://claude.ai/code/session_01BsZbzUeWQeGbYzqHWib8AK'
const RESULT = {
  type: 'object',
  properties: {
    code: { type: 'string' }, final_state: { type: 'string' },
    differences: { type: 'integer', description: 'Review: differences found. Correction: differences left open. Writing: 0.' },
    questions_recorded: { type: 'integer' },
    commit: { type: 'string' }, pushed: { type: 'boolean' },
    blocked: { type: 'string', description: 'Empty if the step finished; otherwise why not. Notes about refused commands that did not stop the step go into summary.' },
    summary: { type: 'string' },
  },
  required: ['code', 'final_state', 'differences', 'questions_recorded', 'commit', 'pushed', 'blocked', 'summary'],
}
const { task, fc, name } = args
const failed = (r) => !r || (!!r.blocked && !r.pushed)

function base(code, body) {
  return `You are one agent of the Undermine Time specification lane. You do exactly one task: \`${code}\`, in your own git worktree. CLAUDE.md is in your context; follow it (claim rule 11, shared-file rules 12, "Who writes what", "Writing").

The owner's orders, given in session ${SESSION} on 2026-12-10: "figure out how to continue building undermine time game with as many parallel agents as needed ... now you have permission"; "do this: ... 2. Cut the review rounds. Use one review and one fix per rule file"; "make sure you have as many working in parallel as possible on all the tasks possible". Agents of this session claim tasks and push to main without asking. Records: docs/decisions/2026-12-10-parallel-lanes.md and docs/decisions/2026-12-10-faster-procedure.md (read it first). Nobody can be asked: each question about a game rule goes into spec/questions.md in the section of this file (Q-${fc}-NNN) with options, effects in a match and a recommended option, and the text is written for that option. You write and review all of GDD.md, PLAN.md and spec/ yourself; never give any part of it to a subagent. Never change GDD.md, PLAN.md, spec/README.md or another rule file: a defect there becomes a question or a defect line (rule 12.6).

Start:
1. \`git fetch origin main && git reset --hard origin/main\` in your worktree. Then run \`git ls-remote origin refs/heads/checkpoint/${code}\`: if that branch exists, it holds the unfinished work of an agent of this session that a usage limit stopped; fetch it and merge it (\`git fetch origin checkpoint/${code} && git merge --no-edit FETCH_HEAD\`), read what it holds, and continue from it instead of starting over.
2. Read the task's line in STATUS.md. If its state is "done", "waiting for the owner", "not performed", or the state this step writes, return it and change nothing. A claim of a session other than ${SESSION} or ${OLD}: return blocked "claimed by another". A claim of ${SESSION}: an earlier agent of this session was stopped; take the task over.
3. Claim by rule 11 ("in work (session ${SESSION}, agent ${code}, <UTC time>)"), commit only STATUS.md "claim ${code}", push.

${body}

Finish:
- Fill the Result section of the task file; set the final state in STATUS.md with the commit and 1 session.
- Fetch, merge, run tools/spec-index (rewrites spec/index.md) and \`cargo test\` in tools/spec-index, commit with explicit paths, \`git push origin HEAD:main\`; on rejection repeat up to 5 times; never force-push. On a merge conflict in spec/glossary.md, spec/params.toml or spec/questions.md keep the entries of both sides (rule 12.5). Every commit message ends with:
${TRAILER}
- A refused tool call or denied permission is not retried: record a defect line at the end of STATUS.md's defects table and mention it in the summary.

- Shell commands: run one plain command per call. The check that keeps a workflow agent inside its worktree refuses a call that joins a git command with other commands, writes files with an inline script, or loops; use the editing tool to write files and separate calls for each command.
Return the structured result.`
}

const part = task.startsWith('PP4') ? 'PP4' : 'PP3'

phase('Write')
const a = await agent(base(`${task}a`, `Task: write spec/${name} (file code ${fc}), step a of PLAN.md Part 5.7, under the three-step procedure of docs/decisions/2026-12-10-faster-procedure.md.

First, for each of docs/tasks/${task}a.md, ${task}b.md and ${task}d.md that does not exist on origin/main (rule 11.4), write it in the form of docs/tasks/PP1-05a.md, PP1-05b.md and PP1-05d.md from the row of \`${task}\` in PLAN.md Part 4, section ${part} (GDD sections read, files read, report read, gaps and §21 items answered). The b task applies the checklists of steps b and c of PLAN.md 5.7 in one report docs/tasks/${task}b-review.md; the d task also sets the status "reviewed" and writes docs/acceptance/${fc}.md.

Then write the file as PLAN.md 5.7 step a and spec/README.md prescribe: the twelve sections; the coverage table filled before any rule; rules in the form of 5.8; tests; spec/calc/${fc}.py written and run; the choices of the specification. Read the GDD sections of the row completely, the files it reads, the glossary, the parameter entries and the open questions for the file. Read the reports under docs/measurements/ that the row names if they exist; if one does not exist yet, write the rule for the provisional value and say so. Do not build a question form. New glossary entries and parameters follow rule 12.5. Run tools/spec-index until it passes. Final state: "done (status \\"draft\\", N rules, M test cases, K questions)".`), { label: `${task}a ${fc}`, phase: 'Write', isolation: 'worktree', schema: RESULT })
log(`${task}a ${fc}: ${a ? a.final_state : 'failed'}`)
if (failed(a)) return { a }

phase('Review')
const b = await agent(base(`${task}b`, `This step is the one review of spec/${name}. Do not read the Result section of docs/tasks/${task}a.md, any conversation or notes of step a.

First read only the GDD sections of the row of \`${task}\` in PLAN.md Part 4 and write your own list of the rules you expect. Then read the file and report by the checklist of step b of PLAN.md 5.7, and, as a programmer who reads only the file, the files it needs, the glossary and the parameter file, by the checklist of step c (two programs could differ, unhandled states, invalid commands, weak tests, untestable rules). Recompute the expected numbers of the tests with your own script, then delete the script. Write docs/tasks/${task}b-review.md in the form of docs/tasks/PP1-05b-review.md, each difference marked with its checklist item. Correct nothing. Final state: "done, N differences".`), { label: `${task}b ${fc}`, phase: 'Review', isolation: 'worktree', schema: RESULT })
log(`${task}b ${fc}: ${b ? b.final_state : 'failed'}`)
if (failed(b)) return { a, b }

phase('Correct')
const d = await agent(base(`${task}d`, `This step is the one correction of spec/${name}, PLAN.md 5.7 step d, under docs/decisions/2026-12-10-faster-procedure.md. Read docs/tasks/${task}b-review.md. Correct the file for every difference, or reject it only with a reason that cites the GDD or an owner decision; mark each "Disposition: corrected" or "Disposition: not a defect". Run the calculation script and tools/spec-index again. Treat every rule and test case you changed or added as new: read each against the nine conditions of 5.8, and every other rule or case that names the same rule, state value, parameter or term (spec/README.md section 13.4, points 8 to 11). Set the file's status to "reviewed" (if tools/spec-index refuses "reviewed" while questions are open, keep "draft" and say so in the state). Write docs/acceptance/${fc}.md in the form of docs/acceptance/F1.md. Final state: "waiting for the owner (N of M differences corrected, K not a defect; status reviewed; check O)".`), { label: `${task}d ${fc}`, phase: 'Correct', isolation: 'worktree', schema: RESULT })
log(`${task}d ${fc}: ${d ? d.final_state : 'failed'}`)
return { a, b, d }
