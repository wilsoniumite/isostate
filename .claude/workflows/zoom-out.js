export const meta = {
  name: 'zoom-out',
  description: 'Step back from the work on Isolated State: is every piece of the first release really there, features or tuning, and does the way of working work?',
  whenToUse: 'Before a stage of ROADMAP.md is called done, and at no other time: seven readers go through everything. After a compaction the manager looks for himself (HANDOVER.md). args: { note: what has happened since the last one, exe: path of a built iso-run, runs: folder with what common runs of it printed (planet 7 to 1754 with --books --towns --limits, the same with --cut 120,160, matter with --all --who, and a shelf with the planets), made once beforehand }',
  phases: [{ title: 'Look', detail: 'six readers go through the game part by part, one through the way of working' }],
}

const note = (args && args.note) || 'nothing said'
const exe = (args && args.exe) || 'target/release/iso-run.exe'
const runs = args && args.runs ? ` Look first into ${args.runs}: the common runs are there already, with a shelf of made planets; run only what they do not show, one run at a time.` : ''

const PIECES = { type: 'object', properties: {
  pieces: { type: 'array', items: { type: 'object', properties: {
    piece: { type: 'string', description: 'a feature a player or an economist would name' },
    page: { type: 'string', description: 'the design page that asks for it' },
    state: { type: 'string', enum: ['full', 'thin', 'stand_in', 'broken', 'missing', 'later'], description: 'full: a real implementation somebody could be proud of, whatever its numbers; thin: real, with something the page calls for left out; stand_in: something simpler holds its place; broken: written, and does not do its work when run; missing: not there; later: the pages themselves put it after the first release' },
    seen: { type: 'string', description: 'how you know: the function you read, and what you saw when it ran' },
    needs: { type: 'string', description: 'what would make it full; empty if it is' },
    economy: { type: 'boolean', description: 'does the economy itself change when it is filled in?' },
    size: { type: 'string', enum: ['none', 'hours', 'a day', 'days', 'weeks'] },
  }, required: ['piece', 'page', 'state', 'seen', 'needs', 'economy', 'size'] } },
  proud_of: { type: 'array', items: { type: 'string' } },
  largest_gap: { type: 'string' },
  ready_to_tune: { type: 'boolean', description: 'could numbers in this part be fitted now without the work being thrown away later?' },
  why: { type: 'string' },
}, required: ['pieces', 'proud_of', 'largest_gap', 'ready_to_tune', 'why'] }

const HEALTH = { type: 'object', properties: {
  goes_well: { type: 'array', items: { type: 'string' } },
  goes_badly: { type: 'array', items: { type: 'object', properties: { what: { type: 'string' }, evidence: { type: 'string' }, change: { type: 'string' } }, required: ['what', 'evidence', 'change'] } },
  figures: { type: 'array', items: { type: 'string' } },
}, required: ['goes_well', 'goes_badly', 'figures'] }

const PRE = `This is a zoom-out on Isolated State, a simulation of 300 years of economic history on a small planet, shown as a diorama (Rust, 32 crates). The designer, Stella, asked for it: "check if we have all of the bits and pieces in place. Is matter nice and complete? Do I have a world generated with all the ores at all the different depths? Do works cover the full span of possible recipes and so on? Do we have pops? Do we have banks? [...] what I want to make sure is that you are sort of proud of the thing, that you think that these are full implementations that we're now trying to work on fixes for." If big features are missing, tuning is wasted.
Since the last zoom-out: ${note}
Read ROADMAP.md (its four goals first), ARCHITECTURE.md, open/FIRST.md, the pages of open/ and of treaties/ on your part, then isolated-state-design/01-the-game.md ("What the first complete release holds") and the pages of your part line by line. For each thing those pages ask of the first release, find it in the code, read it far enough to judge it, and see it work: ${exe} runs without a window (--help; matter, planet, look, run, view, market, figures, edits, follow if it is there). Set RAYON_NUM_THREADS=4.${runs} Use --quick --number 7, few years, and --shelf with a folder in your scratchpad. Do not build and change nothing: others are at work in copies of their own. Reports, comments and names are not evidence. A bad outcome is not a missing feature: people may starve because a number is off, and pops are still full. A feature that never acts in a run is broken however well it reads: ask ${exe} never --help first, which lists what a country that has lived could have had for twenty years and never had, and call nothing full that stands on that list without saying why. Be fair both ways, and say what you could not see.

YOUR PART
`
const PARTS = [
  ['matter, planet and ores', 'Pages 3, 4, 6, 7. The chain from elements to goods and all three levels of recipes; every good of page 7 and how many ways it has; machines that take over work; the planet, its ages, every ore of page 3 at its depths, grades and forms, found where its history put it (count beds by ore and depth on two or three planets, and what a region holds); settings; climate, seasons, rivers, ice, water put to work. The entries for saltpetre and explosives are the designer\'s own: count what hangs on them, and do not describe or change them.'],
  ['people and what they want', 'Page 9, with 10 (hours, wages), 13 (skill), 15 (starts). Groups by town, living, trade and generation; ages and sexes; births, deaths, growing old; wants and budgets; making at home; learning, school, trades; hours offered; moving, settlers; inheritance; savings; hunger; the six households of page 9.'],
  ['works, markets, trade and money', 'Pages 10, 11, 6. Do works, farms, homes, carriers and builders between them cover the full span of recipes? Take every recipe in the catalogue and say by whom it could ever be run (a founder, a row of small works, a mine, a farm, a kitchen, a builder, a council, nobody), and count. Founding, growing, renewing, closing; mines getting deeper; firms and owners; one roof or several; prices; stocks; merchants, carriers; money, banks, failure; stakes.'],
  ['land, farms, towns, building and ways', 'Pages 5, 8, 14, 4. Tracts and their splitting; crops, herds, woods, fish, soils; frontier; owners and rent; towns that begin, grow, specialise and end; houses and rooms; finding ores; projects of every kind; roads, canals, railways, trams, ports, power lines, pipes; reservoirs, drains, irrigation; upkeep and ruin. TOY.md says why towns are few.'],
  ['government, ideas and three hundred years', 'Pages 12, 13, 15. Laws and what each answer really changes; taxes, treasury, councils, schools, care, relief; ideas, their spread and what each opens or alters; and above all time: is everything of 1800, 1850, 1900, 1950, 2000 and 2050 in the tables of page 15 there to be had? Follow a dozen things from the late years (electricity, lorries, motorways, antibiotics, containers, chips, robots, AI models) from idea to works to buyer to effect.'],
  ['what the player has', 'Pages 16 to 19, 1, 21. The picture, screens, map views, graphs, cards, stories and news, editing, going back, two histories, undo, saves, Surprise me, sound, planets kept and named; and which drawn assets and sounds are still stand-ins. Open pages with view --page.'],
]
phase('Look')
const looked = await parallel([
  ...PARTS.map(([label, task]) => () => agent(PRE + task, { label, phase: 'Look', effort: 'xhigh', schema: PIECES }).then(r => r && ({ label, ...r }))),
  () => agent(`You look at how the work on Isolated State is done, not at the game. Since the last zoom-out: ${note}\nRead HANDOVER.md, BUILDERS.md, TREATIES.md, OPEN.md, open/FIRST.md, ROADMAP.md, the git log of all branches (git log --all --stat), the worktrees (git worktree list) and the running builders' branches. Judge: do builders get in each other's way (files touched on two branches; try git merge-tree to see what would clash)? Do they repeat work, contradict one another or the treaties? How long do builds and runs take, how large are the target folders, is the disc or the memory short, are the processors overloaded (look, do not load them further)? Is anything done that belongs to a later stage of ROADMAP.md, tuning above all? Are pages of ours growing that nobody reads? What should be changed in how work is cut up, and what stopped? Change nothing, build nothing, stop nobody.`, { label: 'the way of working', phase: 'Look', effort: 'high', schema: HEALTH }).then(r => r && ({ label: 'the way of working', ...r })),
])
return looked.filter(Boolean)
