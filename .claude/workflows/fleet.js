export const meta = {
  name: 'fleet',
  description: 'A fleet of readers looks for faults in Isolated State that are plainly wrong, and a second reader tries to refute every find',
  whenToUse: 'Before long lives or a version: faults that can be found by reading alone. About 110 agents: only when Stella has asked for it. args: { root: a frozen copy of the project that nobody changes meanwhile, only: a word, to send out only the readers whose name has it in it }',
  phases: [
    { title: 'Read', detail: 'one reader for each part of the code, and one for each kind of fault across all of it' },
    { title: 'Refute', detail: 'a second reader tries to refute what each of them found' },
  ],
}
const A = args || {}
const ROOT = A.root || 'D:/WS/isostate-work/copies/fleet'
const FIND = {
  type: 'object', required: ['faults', 'read_whole', 'not_read'],
  properties: {
    faults: { type: 'array', maxItems: 7, items: {
      type: 'object', required: ['title', 'file', 'line', 'steps', 'why_nobody_meant_it', 'harm', 'how_often', 'mend', 'touches_history', 'sure'],
      properties: {
        title: { type: 'string', description: 'one plain sentence: what goes wrong' },
        file: { type: 'string', description: 'path from the root of the copy' }, line: { type: 'integer' },
        steps: { type: 'string', description: 'the exact state and steps that lead to it, each with file:line, up to the wrong result' },
        why_nobody_meant_it: { type: 'string', description: 'the comment, treaty, design page or sibling code that it contradicts' },
        harm: { type: 'string', enum: ['large', 'middling', 'small'] },
        how_often: { type: 'string', description: 'in an ordinary game: daily, yearly, once in a game, only when...' },
        mend: { type: 'string', description: 'the smallest change that mends it' },
        touches_history: { type: 'boolean', description: 'whether a country would live otherwise with the mend; false for screens and tools' },
        sure: { type: 'string', enum: ['certain', 'likely'] },
      } } },
    read_whole: { type: 'array', items: { type: 'string' } },
    not_read: { type: 'string', description: 'what of the share was not read or only skimmed' },
  },
}
const JUDGE = {
  type: 'object', required: ['verdicts'],
  properties: { verdicts: { type: 'array', items: {
    type: 'object', required: ['n', 'verdict', 'why', 'harm', 'mend'],
    properties: { n: { type: 'integer' }, verdict: { type: 'string', enum: ['confirmed', 'refuted', 'unsure'] }, why: { type: 'string', description: 'with file:line' },
      harm: { type: 'string', enum: ['large', 'middling', 'small'] }, mend: { type: 'string', description: 'the mend you would make, corrected where the finder was wrong, and what else it would touch' } },
  } } },
}
const COMMON = `The game Isolated State is a Rust program in ${ROOT} (a frozen copy; crates/PART/src). It lives a country day by day from 1750 to 2050: nine parts decide (people, works, fields, trade, building, towns, banks, state, knowing), each reads last night's board, puts acts and calls on a tray, and hears the next day what came of it. ARCHITECTURE.md explains it, treaties/ says what parts have agreed, each crate's lib.rs says what it promises.
READ ONLY. Change nothing, build nothing, run no game and no tests: the computer is needed for something else. Searching and reading is all you need.`
const WANTED = `WHAT IS WANTED: faults that are clearly, distinctly WRONG, where everybody who sees the steps says "that was never meant". The model for it, found today by reading: a rule lit the fires of an idle works again, and forgot to take away its mark "cold" and its "for sale"; so the works ran, and meanwhile founders bought it, landlords turned it into flats and it was cleared away as a ruin. Hundreds were hit, and every test passed.
Kinds that this project has had before: a state that one path sets and another path forgets to clear; two paths for one thing that do not do the same; something finished, sold, closed, moved or merged that stays in somebody's list for ever, or an id that is used after its owner was joined to another; a figure by the week, month or year, by the head or for all, in coin or in worth, taken for another; pounds a year set against pounds once; a sign or a comparison the wrong way round; the first or the last taken where the largest was meant; "greater than nought" asked of something that fades and never gets to nought; a message that nobody hears, or that is heard twice; a day of the year, a round or a turn that never comes for some; a memory that is wiped or not wiped when its owner changes; a figure on a screen that says something else than its label.
NOT WANTED, leave them out altogether: guesses and numbers that might be better, rules that are crude but meant, things that are slow, style, missing features, doubts, "might", anything you cannot follow step by step to a wrong result that can happen in a real game. Whatever a comment owns up to, and whatever stands in open/ or OPEN.md already, is known (search there before you report; report it only if you found the cause and they say it is not known). No finding at all is a good answer. Three certain ones are worth more than seven likely ones. Follow each to its end before you write it down: read who calls it, who clears it, whether something later puts it right.`
const S = (name, crate, files) => ({ name, share: `crates/${crate}/src: ${files}` })
const PLACES = [
  S('people: making and shops', 'people', 'making.rs, shop.rs, own.rs, hours.rs, using.rs, stands.rs, trust.rs'),
  S('people: buying and eating', 'people', 'shelf.rs, buying.rs, purse.rs, stores.rs, kit.rs, taking.rs, putting_by.rs, usual.rs, season.rs'),
  S('people: groups and lives', 'people', 'town.rs, group.rs, memory.rs, passing.rs, life.rs, living.rs, cohorts.rs, watch.rs'),
  S('people: moving, dying, marrying', 'people', 'lib.rs, along.rs, moving.rs, journeys.rs, couples.rs, dying.rs, sickness.rs, cures.rs, near.rs, frontier.rs, news.rs'),
  S('people: work, schools, coin', 'people', 'learning.rs, studies.rs, working.rs, placed.rs, stakes.rs, roofs.rs, rooms.rs, servants.rs, patrons.rs, farms.rs, mortgages.rs, lends.rs, telling.rs, about.rs, lying.rs, opening.rs'),
  S('works: the week and the market', 'works', 'week.rs, market_day.rs, month.rs, stores.rs, sums.rs, machine.rs, trust.rs, study.rs, memory.rs, agree.rs'),
  S('works: the year, ending, owners', 'works', 'doors.rs (how a works stands, and one door for each thing that can happen to it), year.rs, ending.rs, firm.rs, masters.rs, mend.rs, refit.rs, premises.rs, roofs.rs, rooms.rs, long_gone.rs, ventures.rs'),
  S('works: founding and beginning', 'works', 'found.rs, prospect.rs, demand.rs, begin.rs, hear.rs, came.rs, taking.rs, folly.rs'),
  S('works: pits, water, the first day', 'works', 'lib.rs, open.rs, mine.rs, commons.rs, water.rs, dug_of_old.rs, overview.rs, road.rs, edit.rs, page.rs, card.rs, unmade.rs, names.rs'),
  S('fields: who holds and what is sown', 'fields', 'held.rs, choose.rs, breaks.rs, estates.rs, owners.rs, takes.rs, taking.rs'),
  S('fields: the week and the harvest', 'fields', 'week.rs, town.rs, grow.rs, gather.rs, seed.rs, lib.rs, hands.rs, sell.rs, sells.rs, prices.rs, account.rs'),
  S('fields: beasts, tools, ground, water', 'fields', 'teams.rs, tools.rs, yards.rs, breed.rs, feed.rs, dairy.rs, range.rs, winter.rs, soil.rs, rivers.rs, digs.rs, forest.rs, over_sea.rs, ice.rs, afield.rs, season.rs, sky.rs'),
  S('fields: lying of the land and first day', 'fields', 'lay.rs, open.rs, show.rs, ground.rs, plot.rs, places.rs, almanac.rs'),
  S('trade: carriers and roads', 'trade', 'carrier.rs, legs.rs, fares.rs, flows.rs, sending.rs, manger.rs, ice.rs, thieves.rs, check.rs'),
  S('trade: houses and shelves', 'trade', 'lib.rs, founding.rs, house.rs, common.rs, purses.rs, sack.rs, looking.rs, gaps.rs, rivals.rs, stores.rs, stalls.rs, shops.rs, seasons.rs, mouths.rs, beside.rs, card.rs'),
  S('building: projects from order to end', 'building', 'project.rs, begin.rs, hearing.rs, ending.rs, review.rs, stages.rs, buying.rs, bill.rs, account.rs, unforeseen.rs, since.rs, lib.rs, posting.rs'),
  S('building: companies and lines', 'building', 'promote.rs, company.rs, links.rs, traffic.rs, joins.rs, roads.rs, stretch.rs, trams.rs, buses.rs, hand.rs, old.rs'),
  S('building: menders, ground, parishes', 'building', 'menders.rs, ground.rs, nets.rs, walls.rs, parish.rs, ruins.rs, water.rs, wells.rs, cards.rs, prices.rs, usual.rs'),
  S('towns: houses, rooms, rents', 'towns', 'streets.rs, purses.rs, rooms.rs, homes.rs, sale.rs, lofts.rs, cottages.rs, premises.rs, wear.rs, pays.rs, worth.rs, today.rs, tally.rs, ground.rs'),
  S('towns: places that come and go', 'towns', 'lib.rs, life.rs, ages.rs, markets.rs, villages.rs, founders.rs, halves.rs, round.rs, memory.rs, place.rs, plan.rs, layout.rs, farmsteads.rs, feeds.rs, first.rs, carting.rs, edit.rs, card.rs, name.rs, sample.rs'),
  S('banks', 'banks', 'all files'),
  S('state: coin, taxes, laws', 'state', 'lib.rs, treasury.rs, sums.rs, laws.rs, relief.rs, order.rs, firms.rs, slips.rs, deeds.rs, passed.rs, told.rs, later.rs, cards.rs, would.rs'),
  S('state: halls, councils, services', 'state', 'build.rs, hall.rs, chores.rs, council.rs, visits.rs, services.rs, roads.rs, usual.rs'),
  S('knowing and judging', 'knowing', 'all files, and all of crates/judging/src'),
  S('world: the order of a day', 'world', 'day.rs, lib.rs, acts.rs, market_day.rs, orders.rs, paid.rs, joined.rs, over.rs, ear.rs, parts.rs, purses.rs, hands.rs, check.rs, differ.rs, leavings.rs; and all of crates/market/src'),
  S('world: matter, prices, keeping', 'world', 'weighed.rs, wares.rs, edits.rs, kept.rs, counts.rs, cards.rs, eve.rs, fair.rs, drawn.rs, almanac.rs, laid_out.rs; and all of crates/first_day/src'),
  S('books', 'books', 'all files'),
  S('land', 'land', 'all files'),
  S('ways', 'ways', 'all files, act.rs, lib.rs, net.rs, reach.rs, trip.rs, fares.rs, lanes.rs, sweep.rs and pack.rs above all'),
  S('cost: runs, bills, prices', 'cost', 'lib.rs, town.rs, whole.rs, packed.rs, run.rs, line.rs, page.rs, more.rs, sum.rs, year.rs, hands.rs, hiring.rs, taking.rs, roll.rs'),
  S('cost: the rest, and the board', 'cost', 'bill.rs, trust.rs, dams.rs, power.rs, ground.rs, acres.rs, feed.rs, along.rs, flood.rs, beds.rs, ahead.rs, food.rs, drinks.rs, kept.rs, saving.rs, worth.rs, sending.rs, masters.rs; and all of crates/board/src'),
  S('record and game', 'record', 'all files, and all of crates/game/src'),
  S('matter and facts', 'matter', 'all files, and load.rs, catalogue.rs, standing.rs of crates/facts/src; and look through facts/goods, facts/builds and facts/ways.toml for entries that contradict themselves by an order of magnitude'),
  S('screens and views: do the figures say what is so', 'screens', 'pages/*.rs, figures.rs, doing.rs, running.rs, area.rs, naming.rs, tool.rs, twins.rs, through.rs, leaving.rs; and all of crates/views/src. A label, unit or tooltip (words/en) that says something else than the code counts, a tool that does not do what it says'),
  S('scene: is what is drawn what stands there', 'scene', 'things/*.rs, lib.rs, stage.rs, fields/*.rs, pick.rs, wild.rs, woods.rs, slice.rs, labels.rs, heard.rs. Something that stands and is not drawn, is drawn and gone, stands in the wrong place, turned or sized wrongly, picked as something else'),
].map(p => ({ ...p, prompt: `YOUR SHARE: ${p.share}\nRead every file of your share whole, and whatever else in the program you need to follow a thing to its end.` }))
const K = (name, prompt) => ({ name, prompt: `YOUR KIND OF FAULT, across the whole economy (people, works, fields, trade, building, towns, banks, state, knowing, world, books, land, ways, cost): ${prompt}\nOthers read each part by itself; you go across. List the places by searching, then read each one whole.` })
const KINDS = [
  K('states half changed', 'every enum or flag that says what state something is in (WorksState, ProjectState, the states of links, houses, sites, banks, firms, towns, markets, holdings, loans, "gone", "shut", "homes", "for_sale", "cold", "closed", "asked", "saving" and their like). For each: every place that sets it, everything that has to change with it, and the paths on which one of these is forgotten.'),
  K('what is left behind', 'when something ends or goes over to another (a works, firm, family group, house, market, town, line, project, bank, farm holding, loan, trading house): who holds its id, a list or a map with it, a claim on it, a promise to it, a purse, a store, a post, a load on the road. Find what is never taken out, what is used after the end, what is paid to nobody, and what is joined to another and counted twice or lost.'),
  K('units and times', 'figures that are taken for something else: a day, week, month, quarter or year; a head, a home, a group or a town; pounds once and pounds a year; coin and what coin buys; price of a measure and of a run or a load; tonnes, kilograms and measures; share and percentage; runs and measures; square metres and hectares; kilometres and metres. Follow the numbers over the borders between crates, above all through the lines of the board and through Call and BookAct.'),
  K('calls and answers', 'every variant of board::Call and every tag of a BookAct: who sends it, who hears it, whether the sender goes on rightly when the answer is no, part of it, late or never, whether two hear it and both act, whether a thing asked for one night can be asked for again before the answer has come, and what the sender remembers of it for ever.'),
  K('turns, days and rounds', 'everything that happens only on some days: look.turn, is_turn_of, weekday, market days, month ends, "every N days", counters of weeks in a row (poor, still, vain and their like), waiting until a day, things that ripen or fall due. Find what never comes for some, comes twice, is counted at another pace than its comment says, is not reset, or depends on something else having happened on the same day.'),
  K('two ways to one thing', 'the same event reached by two or more paths: founding, buying, reopening, closing, growing, joining, splitting, inheriting, failing, moving to another town, being done by the player (edits, the hand tools), being there on the first day, being taken up from a kept game. Hold the paths side by side, line by line, and find what one does and the other forgets.'),
  K('nought, crumbs and never', 'comparisons with nought or with a fixed small number of something that fades, is rounded, divided or summed; max/min/clamp that turn a missing value into a real one; unwrap_or(0.0), unwrap_or(1.0), unwrap_or(INFINITY) and unwrap_or_default where the missing value then decides something wrongly; divisions by what may be nought; NaN; the empty list whose fold gives nought or infinity; and circles by which something that stands still keeps itself still and nothing ever looks at it again.'),
  K('kept and taken up', 'what is not kept, or not rebuilt, when a country is saved and taken up again (serde skip, caches, crates/world/src/kept.rs, base/src/leaves.rs, crates/game): it is known that a country taken up again lives a little otherwise than one that went on, and nobody knows why. Find the cause or causes. Look also for iteration over hash maps, parallel sums whose order changes the result, and anything that depends on the number of threads.'),
]
// Since the second fleet. Their finds are counted apart, for the first fleet had nobody like them.
const T = (name, prompt) => ({ name: `one thing: ${name}`, prompt: `YOU FOLLOW ONE THING THROUGH ITS WHOLE LIFE, through every part of the program that touches it, and not one folder: ${prompt}\nBegin where it comes about, and read each function that it passes through, in the order in which it happens, to the day on which it is no more. At each border between two parts ask whether what one hands over is what the other takes it for. Say in "read_whole" which way it went.` })
const THINGS = [
  T('a family', 'a group of families (people/group.rs): laid out on the first day or come by sea, its children, its work for hire and at home, its rooms, its purse and stores, its hunger and sickness, its moving to another town, its joining with another group, its dying out.'),
  T('a loaf', 'bread: seed corn, the field, the harvest, the barn, sale or keeping, the cart, the mill, the baker or the hearth, the larder, the table; and what of it is eaten by mice, by horses, by the still and by the poor house.'),
  T('a pound', 'one pound of coin: from the purses of the first day or a mint, through wages, rents, taxes, dues, loans, notes, savings, shares, dowries or legacies, poor relief, and into whatever purse it comes to rest in. Who takes and who gives in each booking, and is it the right purse on both sides?'),
  T('a house', 'a house in a town and one in a village: thought of, paid for, staked out, built, let, lived in, sold, worn, mended, turned into something else, emptied, fallen, cleared; and its rent, its debt, its owner when he dies, and what of it is drawn.'),
  T('a works', 'a works: hoped for, founded with partners and a loan, built, lit, its hands, its stores and sales, its machines, its wear, its rivals, its bad years, closed, sold or refitted, and the ground given back; through works/doors.rs, building, banks, towns and the books.'),
  T('a tonne of coal', 'coal in a bed: found, dug, raised, heaped, sold, sent by cart, canal, ship and rail, lying at a merchant\'s, burnt in a hearth, an engine, a kiln and an oven, its ash and its smoke; and what of the matter of it stands in which ledger at each step.'),
  T('an idea', 'an idea of the facts (facts/ideas): who can think of it, first known, heard of in the next town, learnt, weighed by somebody who could use it, taken up, seen by others, what it changes (effects), what opens with it, and what it puts out of use.'),
  T('a loan', 'a loan from a bank, one from a neighbour and a bond of the state: asked for, weighed, priced, paid out, its interest and its parts, its pledge, a payment missed, marked down, written back, sold, joined with another when its debtor or its bank goes over to somebody, paid off, lost.'),
  T('a tool and a beast', 'a spade, a loom and a plough horse: made or bred, bought by a farm, a builder, a works or a home, used by the hour, worn, shod or fed, reckoned into what work costs, replaced, left behind when its owner ends.'),
]
const ALSO = [
  S('planet: the making of a world', 'planet', 'all files. Faults in what a player gets: rivers that run uphill, climates on the wrong side, stone and ore where the text says there is none'),
  S('drawn: what moves', 'drawn', 'lib.rs and every file that places or moves something by the hour or the day (vehicles, people, smoke, trains, ships, hands at work), and not the shapes of things themselves'),
  S('ui, draw and kit', 'ui', 'all files, and all of crates/kit/src; and of crates/draw/src what decides which thing is drawn, when it is thrown away and when it is uploaded'),
  S('what the tools print', 'app', 'alone/*.rs: a table or figure of iso-run that says something else than its heading, since others decide by it'),
].map(p => ({ ...p, prompt: `YOUR SHARE: ${p.share}\nRead every file of your share whole if it is not too long, the most used first, and whatever else in the program you need to follow a thing to its end.` }))
const all = [...PLACES, ...KINDS, ...THINGS, ...ALSO].filter(s => !A.only || s.name.includes(A.only))
const OLD = new Set([...PLACES, ...KINDS].map(s => s.name))
log(`${all.length} readers: ${PLACES.length} by place and ${KINDS.length} by kind of fault, as on 31 December; ${THINGS.length} who follow one thing and ${ALSO.length} in parts nobody read`)
const out = await pipeline(all,
  s => agent(`${COMMON}\n\n${WANTED}\n\n${s.prompt}\n\nIn "steps" write each step with file:line. Paths from the root of the copy. Plain English, whole sentences.`, { label: `read: ${s.name}`, phase: 'Read', schema: FIND, effort: 'high' }),
  (r, s) => {
    if (!r) return { share: s.name, died: true, faults: [] }
    if (!r.faults.length) return { share: s.name, not_read: r.not_read, faults: [] }
    const list = r.faults.map((f, n) => ({ n, ...f }))
    return agent(`${COMMON}\n\nAnother reader says that these are faults, clearly and distinctly wrong, that can happen in a real game. TRY TO REFUTE EACH ONE. Read the code yourself and do not trust his line of steps: is the state he begins from ever reached? Does something later in the day, the month or the year put it right? Is it meant, by a comment, a treaty (treaties/), a design page (isolated-state-design/), or a test (crates/app/src/alone/smoke.rs)? Is it known already in open/ or OPEN.md? Is the unit really what he thinks? Say "confirmed" only if you walked the whole way yourself and the wrong result stands; "refuted" if any step fails or it is meant; "unsure" if it hangs on something that only a run can tell, and say what to count. Judge the harm anew: large if it changes how a country goes or what a player relies on, small if hardly anybody would ever notice. One verdict for each n.\n\n${JSON.stringify(list)}`, { label: `refute: ${s.name}`, phase: 'Refute', schema: JUDGE, effort: 'high' })
      .then(v => ({ share: s.name, not_read: r.not_read, faults: list.map(f => ({ ...f, judged: (v && v.verdicts.find(x => x.n === f.n)) || { verdict: 'not judged' } })) }),
        e => ({ share: s.name, not_read: r.not_read, faults: list.map(f => ({ ...f, judged: { verdict: 'not judged', why: String(e && e.message) } })) }))
  })
const kept = out.filter(Boolean)
const flat = kept.flatMap(k => k.faults.map(f => ({ share: k.share, ...f })))
const by = v => flat.filter(f => f.judged.verdict === v)
const same = l => l.filter(f => OLD.has(f.share)).length
log(`${flat.length} found: ${by('confirmed').length} confirmed (${same(by('confirmed'))} by the readers of the first fleet, who had 218), ${by('unsure').length} unsure, ${by('refuted').length} refuted, ${by('not judged').length} not judged`)
return { confirmed: by('confirmed'), unsure: by('unsure'), not_judged: by('not judged'), refuted: by('refuted').map(f => ({ share: f.share, title: f.title, file: f.file, line: f.line, why: f.judged.why })), not_read: kept.map(k => ({ share: k.share, died: k.died, not_read: k.not_read })) }