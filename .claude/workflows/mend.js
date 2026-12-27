export const meta = {
  name: 'mend',
  description: 'One piece of mending or rebuilding in Isolated State: a builder in a copy of the project, then a second pair of eyes that tries to refute the report and mends what is wrong',
  whenToUse: 'For a fault or a refactor whose cause is known. args: { name: short name for branch and folders, task: the brief in whole sentences, same_history: true if the same game has to come out to the last bit, base: branch to begin from (default main), eyes: false to leave out the second reader }. One run for each piece, so that each is merged as soon as it is done.',
  phases: [{ title: 'Build', detail: 'one builder in a copy of its own' }, { title: 'Second eyes', detail: 'somebody who did not build it tries to refute the report' }],
}
const A = args || {}
for (const k of ['name', 'task']) if (!A[k]) throw new Error(`args.${k} is missing`)
const HOME = 'D:/WS/isostate-work', NAME = A.name, COPY = `${HOME}/copies/${NAME}`, SCRATCH = `${HOME}/scratch/${NAME}`, BASE = A.base || 'main'
const REPORT = { type: 'object', properties: {
  commits: { type: 'array', items: { type: 'string' }, description: 'hash and what it does' },
  done: { type: 'array', items: { type: 'string' }, description: 'each thing mended or rebuilt: the cause, the change, what was seen before and after' },
  not_done: { type: 'array', items: { type: 'string' }, description: 'what of the task is left, and why' },
  measured: { type: 'array', items: { type: 'string' }, description: 'figures with the command, the kinds of luck and the program they were held against' },
  goals: { type: 'string', description: 'what changed for the four goals of a first century: land taken in, technologies used, works built and invested in, people drawn out of the fields' },
  same_history: { type: 'boolean', description: 'does the same game come out to the last bit (alike.sh)?' },
  changes_what_is_kept: { type: 'boolean', description: 'must world::FORM be raised?' },
  weak: { type: 'array', items: { type: 'string' }, description: 'what you know to be weak or were not sure of' },
  elsewhere: { type: 'array', items: { type: 'string' }, description: 'faults met in other parts, with file and line' },
  ready: { type: 'boolean', description: 'would you merge it?' },
}, required: ['commits', 'done', 'not_done', 'measured', 'goals', 'same_history', 'changes_what_is_kept', 'weak', 'elsewhere', 'ready'] }
const PRE = `You work on Isolated State, a simulation of economic history from 1750 on a small planet, in Rust. Nothing in it is scripted: prices, works, loans, towns and deaths come out of what each family, firm, merchant, bank and council chooses. Stella designs it; the managing session decides the order of work and merges.

THE GROUND YOU STAND ON. Read BUILDERS.md first (rules, style of the code, what a build costs), then the door (lib.rs) of each crate you change, and what TREATIES.md, OPEN.md and .claude/reports say about your matter (long files: grep). isolated-state-design/ says what is meant. Stella's goals for a game over its first hundred years are: people take in the land, technologies are used as they come, works are built and invested in, people are drawn out of the fields into towns and factories. Hunger is one figure among others and no longer what everything is weighed by.
Mend causes and never add a cap, a floor or a number picked so that a run comes out well. No tuning: a given changes only where it is wrong in itself. A rule says what somebody of that time would do who knows what he can know. Where several do the same by several pieces of code, one is better. Plain faults you meet beside your task: mend small ones in commits of their own, report the others.

THE GAME THAT SHOWED IT. Stella's long game (0.17.0, 1750 to June 1854, 2.8 million people) lies taken apart in ${HOME}/scratch/hot-lands: read py/hl.py there first; tables of the whole record and three full states (1749, 1843, last) in laid/ and laid2/, worlds to take up in worlds/ and again/ with exe/iso-run.exe (0.17.0: form 48; the program of main cannot read them). To see a mend at work in that late country put your commits on a second branch as well: git worktree add -b try/${NAME} ${HOME}/copies/${NAME}-old look/hot-lands , cherry-pick, build, and run --game "${HOME}/scratch/hot-lands/save/The hot lands of Planet 1 4" --take-up ${HOME}/scratch/hot-lands/worlds/last.world --days N. A day there takes 2 to 5 seconds with few threads and 7 to 11 GB of memory: few days, one such run at a time. Only where it proves something that a small young country cannot show. Leave those tables and worlds as they are.

YOUR COPY. ${COPY} on branch piece/${NAME}. The builder makes it: git -C C:/Users/wilso/Documents/GitHub/isostate worktree add -b piece/${NAME} ${COPY} ${BASE} . Never build, write, commit or switch a branch in the main folder or in anybody else's copy. Begin every command with cd ${COPY} && and give Read, Edit and Write full paths inside it. Scratch files only in ${SCRATCH}. Nothing large on drive C, delete nothing you did not make, never push, never git stash. About ten others are at work on this computer (24 cores): CARGO_BUILD_JOBS=6, four threads for runs, several runs side by side with one thread each. Keep single commands under about a minute where that is possible, everything longer in the background. cargo check -p CRATE first; then cargo build --release -p app --bin iso-run.
HOW TO PROVE IT. The smoke test nearest to your matter while you work (iso-run check --only WORD), all of them once before you hand in (iso-run check --all, RAYON_NUM_THREADS=2, in the background). ${A.same_history ? `THE SAME GAME HAS TO COME OUT TO THE LAST BIT: ${HOME}/scratch/manager/alike.sh OLD NEW (two builds of yours: before and after), and the marks of a longer run. If a commit changes the history it does not belong into this piece.` : `Hold the new program against the one it goes into, over several kinds of luck, on planets 5 and 7 (--quick --number N --cut 120,160 --before 0 --to 1756 --luck L) and where years matter over longer ones; one run is no proof. ${HOME}/scratch/manager/lives.sh and weigh.py do that. Report by the four goals first.`} Add a smoke test only for a plain promise that can break again and that takes seconds.
Commit in small steps, one cause to a commit, messages that say why, ending with "Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>". Leave world::FORM alone and say whether what is kept changes. A treaty you add gets a name and no number. Words for the player follow design page 18 (ordinary economic words). The entries for saltpetre and explosives in facts/ are the designer's own: do not read them out, change or describe them. Write your report in plain English, whole sentences, every figure with its unit, year and what it was held against.

`
phase('Build')
const built = await agent(PRE + `YOU ARE THE BUILDER. YOUR PIECE (${NAME}): ${A.task}`, { label: `build: ${NAME}`, phase: 'Build', schema: REPORT })
if (!built || A.eyes === false) return { name: NAME, built }
phase('Second eyes')
const seen = await agent(PRE + `YOU ARE THE SECOND PAIR OF EYES. Somebody else built the piece (${NAME}); their copy and branch stand ready for you, and their report is below. Try to refute it. Read every line of the change (git diff ${BASE}...piece/${NAME}) with the task beside it. Does it do what the report says, does it mend the cause or only the figure, does it bring coin, goods or hours from nowhere, what does it do on the first day, on new land, in a start of 1900 (--from 1900), after a game is kept and taken up again, with nobody left in a town? Is anything slower? Do the figures come out for kinds of luck the builder did not use? Is the code as simple as it can be, or does it add a special rule where a general one was there? Mend what is wrong in the same copy, in commits of your own; do not build anything new. Say ready: false if it should not be merged, and why.

THE TASK WAS: ${A.task}

THE BUILDER'S REPORT: ${JSON.stringify(built)}`, { label: `eyes: ${NAME}`, phase: 'Second eyes', schema: REPORT })
return { name: NAME, built, seen }
