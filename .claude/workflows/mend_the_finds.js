export const meta = {
  name: 'mend-the-finds',
  description: 'One mender for each part checks and mends what a fleet of readers found; a second reader goes over each branch',
  whenToUse: 'After the workflow fleet. Two agents for each share. args: { shares: [names], lists: folder with share-NAME.json (the confirmed finds of each part, the worst first), copies: how the folder of a copy begins (the name of the share follows), branch: how a branch begins, base: the commit that all copies begin from, count: how many finds there are, more: what else everybody has to know, such as how a mend of something that is seen is photographed }. The copies and branches are made beforehand.',
  phases: [
    { title: 'Mend', detail: 'one mender for each part, in a copy of his own, one commit for each fault' },
    { title: 'Second reader', detail: 'reads every commit, tries to refute it, and mends what is wrong' },
  ],
}
const A = args || {}
if (!A.shares || !A.lists || !A.copies || !A.branch || !A.base) throw new Error('args: shares, lists, copies, branch and base are wanted')
const COPY = s => `${A.copies}${s}`
const DONE = { type: 'object', required: ['faults', 'form_changed', 'left_open', 'builds', 'tests'], properties: {
  faults: { type: 'array', items: { type: 'object', required: ['id', 'what', 'commit', 'note'], properties: {
    id: { type: 'integer' }, what: { type: 'string', enum: ['mended', 'same as another', 'not a fault', 'left for the manager'] },
    commit: { type: 'string' }, note: { type: 'string', description: 'one or two plain sentences: what was changed, or why not; and what it may do to a country' } } } },
  form_changed: { type: 'string', description: 'which kept structures changed, or: none' },
  left_open: { type: 'string', description: 'what the manager has to know or decide, above all clashes with files of other shares' },
  builds: { type: 'boolean' }, tests: { type: 'string', description: 'which smoke tests or unit tests were run and what they said' } } }
const RULES = s => `You work on the game Isolated State, a Rust program (a country lived day by day from 1750 to 2050). Your copy is ${COPY(s)}, branch ${A.branch}${s}. Your shell begins elsewhere every time: use the full path of your copy, and never write, build, commit or switch a branch outside it. Never push. Read BUILDERS.md ("The rules") first, then treaties/general.md and the treaties file of your part.
${A.shares.length - 1} others are at work on other parts at the same time, and one computer serves all: CARGO_BUILD_JOBS=3 for every cargo command, RAYON_NUM_THREADS=2 for every run, no run longer than a few minutes, and no long lives. Stop only programs that you started yourself. Scratch files go to ${A.lists}/${s}/, never on drive C.
RULES OF THE HOUSE. Mend the cause where it begins, with the smallest change that is right; no caps, floors or numbers picked so that something comes out well; no new switches; no tuning; no sum in pounds of 1750 in a rule. If two paths do the same thing, let them go through one place rather than mending both. Take out what the mend makes needless. Keep to the files of your share where you can; where a mend needs a line in another part's file keep it tiny and name it in left_open. Do not raise world::FORM and do not run tools/number_treaties.py (it raises it); say in form_changed if the shape of anything kept changes, and avoid it where there is a way without. The entries on saltpetre and explosives in facts/ are not to be read closely, changed or discussed. Comments say what is so and why, in the plain voice of the code round it, short. Commits: one for each fault (or for a few that are one thing), message in plain words saying what went wrong and what is so now, ending with a line "Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>" after an empty line.${A.more ? '\n' + A.more : ''}`
const out = await pipeline(A.shares,
  s => agent(`${RULES(s)}

YOUR WORK. The file ${A.lists}/share-${s}.json lists faults that readers found in your part, the worst first: what goes wrong, the steps, why nobody meant it, what a second reader said, and the mend that he would make. Not one of ${A.count || 'them'} was refuted, which is suspicious, so TRUST NONE OF THEM: before you mend one walk its steps yourself in the code of your copy. If it is no fault, or it is meant, say so and leave it. Some are the same thing seen twice.
Mend them from the worst to the least, all that are real and that can be mended without a new design. Leave for the manager whatever would need a new system, a choice of taste, or a large change for a small harm, and say in a sentence what you would do. Where a small unit test shows the fault cheaply, add it; no tests of prices, hunger or how a country goes.
Compile often with cargo check --release. At the end build iso-run (cargo build --release -p app --bin iso-run) and run the smoke tests of your part (iso-run check --only WORD; iso-run check --help lists them), and one short life: iso-run run --quick --number 5 --cut 60,80 --before 0 --to 1753 --shelf ${A.lists}/${s}/shelf. Say honestly what was not tried. Everything is committed when you hand in, and the copy is clean.`,
    { label: `mend: ${s}`, phase: 'Mend', schema: DONE, effort: 'xhigh' }),
  (r, s) => agent(`${RULES(s)}

YOU ARE THE SECOND READER of the branch ${A.branch}${s}. A mender has gone through ${A.lists}/share-${s}.json and mended faults, one commit each. ${r ? `What he handed in: ${JSON.stringify(r)}` : 'He was cut off before he could hand in: see what is committed and what lies there uncommitted, and finish or take back what is half done.'}
Read every commit (git log -p ${A.base}..HEAD) as somebody who wants to find it wrong. For each: was it really a fault, or was it meant? Is the mend right on every path, also for a country taken up from a kept game, for the first day, for the player's hand, for new land? Does it count something twice now, leave something behind, pay from nothing, break a treaty, or move the fault elsewhere? Does it do more than it says? Two mends that are each right can be wrong together: read them side by side. Mend what is wrong in a commit of your own, or take a commit back with git revert if the fault was none. Then build iso-run, run the smoke tests of this part and the short life again. Hand in the whole list anew as it stands after you (each id once), and in left_open what you changed and what still worries you.`,
    { label: `second: ${s}`, phase: 'Second reader', schema: DONE, effort: 'xhigh' })
    .then(v => ({ share: s, first: r, second: v })))
return out.filter(Boolean).map(x => ({ share: x.share, handed_in: x.second || x.first, second_read: !!x.second }))
