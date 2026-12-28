export const meta = {
  name: 'investigate',
  description: 'Several investigators, each from another side, find why something in Isolated State does not go as in life; a last one tries to refute them, ranks the causes by what they cost, and writes the brief for a builder',
  whenToUse: 'When several builders or readers have met one thing from different sides and nobody knows the cause. It found the seven causes of the hunger on 24 December 2026 (.claude/reports/why_they_starve.md). args: { name: short name for branches and folders, matter: what is the matter and what is known, base: the branch or commit to begin from and what to take in, measure: what is counted to weigh a cause, with the command, sides: [[name, task], ...], by: hour to hand in, judge_by: hour for the judge }',
  phases: [
    { title: 'Investigate', detail: 'each from another side, with tests that set one thing right by hand' },
    { title: 'Judge', detail: 'refute, test together, rank, and write the brief for the builder' },
  ],
}
const A = args || {}
for (const k of ['name', 'matter', 'base', 'measure', 'sides', 'by', 'judge_by']) if (!A[k]) throw new Error(`args.${k} is missing`)
const HOME = 'D:/WS/isostate-work'
const FOUND = { type: 'object', properties: {
  causes: { type: 'array', description: 'each cause that was tested, the one that costs most first', items: { type: 'object', properties: {
    cause: { type: 'string', description: 'what happens, in plain words, with file and line' },
    evidence: { type: 'string', description: 'what was measured, with the command' },
    test: { type: 'string', description: 'how the one thing was set right by hand to test it' },
    effect: { type: 'string', description: 'what is counted, with only that set right, for each kind of luck, beside the same without it' },
    how_a_person_would_act: { type: 'string', description: 'what somebody of that time did in that place, and what rule follows from it; no number picked to make it come out' },
    patch: { type: 'string', description: 'path of the patch file of the test' },
  }, required: ['cause', 'evidence', 'test', 'effect', 'how_a_person_would_act', 'patch'] } },
  not_a_cause: { type: 'array', items: { type: 'string' }, description: 'what was suspected and tested and did not matter, with figures' },
  numbers: { type: 'array', items: { type: 'string' }, description: 'the table of measurements that others can use' },
  tools: { type: 'array', items: { type: 'string' }, description: 'measuring code worth keeping, with its commit' },
  unsure: { type: 'array', items: { type: 'string' } },
}, required: ['causes', 'not_a_cause', 'numbers', 'tools', 'unsure'] }

const PRE = (name, by) => `You work on Isolated State, a simulation of 300 years of economic history on a small planet, in Rust. Nothing in it is scripted: every price, field, works and death comes out of what people there choose.

WHAT IS THE MATTER. ${A.matter}
Something, or several things, are wrong, and you find out WHAT and prove it. You mend nothing for good; somebody else builds after you.

YOUR COPY. Your shell begins in C:/Users/wilso/Documents/GitHub/isostate every time; never build, write, commit or switch a branch there. Make a copy of your own first: git worktree add -b look/${A.name}-${name} ${HOME}/copies/${A.name}-${name} main. Begin every command with cd ${HOME}/copies/${A.name}-${name} && and give Read, Edit and Write full paths inside it. ${A.base} Scratch files, printouts and patches only in ${HOME}/scratch/${A.name}-${name}. Nothing large on drive C, nothing deleted that you did not make. Read BUILDERS.md first, then what open/ (OPEN.md says how it is read), ROADMAP.md and .claude/reports say about this matter.
Build with CARGO_BUILD_JOBS=6 cargo build --release -p app (cargo check -p CRATE first, it is quick); your share for runs is four threads, for many others are at work on this computer. A single quick look gets RAYON_NUM_THREADS=4; whatever takes several runs (four kinds of luck, two planets, old against new) goes side by side with RAYON_NUM_THREADS=1 each, four at the most. Ground: planet 5 is sensible ground, planet 7 a hard one: target/release/iso-run run --quick --number 5 --cut 120,160 --before 0 --to 1752 --luck N --shelf ${HOME}/scratch/${A.name}-${name}/shelf. iso-run --help lists the tools. Add what printing you need, as a command of iso-run if later builders will want it.
HOW TO PROVE A CAUSE. ${A.measure} For each thing you suspect make a test: set only that one thing right by hand, crudely if need be, and count, under --luck 1 to 4, beside the same without it. Keep each test as a patch file in your scratch folder, and take it out again before the next. A thing that you set right and that changes nothing is no cause, however wrong it looks: say so. Ask of every test whether it brings something from nowhere by a side door. Measure first and look where the figures point; do not begin with a favourite. Hold what you find against life at that time: comparison/reading/ and facts/ have sourced numbers; mark what is from memory.
Do not tune: a cause is a rule that is wrong or missing, not a number that would do better if it were larger, unless its source says so. The entries for saltpetre and explosives in facts/ are the designer's own: leave them, and do not describe them. Hand in by ${by} (look at the clock with date); what is proven by then counts. Before that commit your measuring code on your branch and delete the planets and programs that you made.

YOUR PART
`
phase('Investigate')
const found = await parallel(A.sides.map(([name, side]) => () => agent(PRE(name, A.by) + side, { label: `look: ${name}`, phase: 'Investigate', effort: 'xhigh', schema: FOUND }).then(r => ({ side: name, found: r }))))
const there = found.filter(Boolean).filter(f => f.found)
log(`${there.length} of ${A.sides.length} investigators handed in`)
phase('Judge')
const JUDGED = { type: 'object', properties: {
  ranking: { type: 'array', items: { type: 'object', properties: {
    cause: { type: 'string' }, proven: { type: 'string', enum: ['proven', 'likely', 'refuted', 'not decided'] }, effect: { type: 'string', description: 'what you measured yourself' }, why: { type: 'string' } }, required: ['cause', 'proven', 'effect', 'why'] } },
  together: { type: 'string', description: 'what is counted with all proven causes set right at once, four kinds of luck, on both grounds, and in a later century' },
  still_missing: { type: 'array', items: { type: 'string' }, description: 'what none of it explains' },
  brief: { type: 'string', description: 'the task for one builder: what to build, in what order, each as something people of the time did, the files, how to see that it works, and what not to do. Whole sentences, no headings and no backticks, like the pages in .claude/briefs, with their five fixed lines at the head' },
  patches: { type: 'array', items: { type: 'string' } },
}, required: ['ranking', 'together', 'still_missing', 'brief', 'patches'] }
const judged = await agent(PRE('judge', A.judge_by) + `You come after the investigators, whose findings stand below. Try to refute each cause: run its test again from its patch with your own eyes on the code (does the patch set right only what it says? does it bring goods, coin or work from nowhere by a side door?), with two kinds of luck they did not use (5 and 6) beside two they did. Two causes may be one, and one may only move the matter to another good or to the next year. Look for what all of them missed. Then set all that is proven right at once and see what is left, over four kinds of luck, on planets 5 and 7, and for a year from 1900 (--from 1900 --to 1901). Then write the brief for the builder who makes it real.

WHAT THEY FOUND
${JSON.stringify(there)}`, { label: 'judge', phase: 'Judge', effort: 'xhigh', schema: JUDGED })
return { found: there, judged }
