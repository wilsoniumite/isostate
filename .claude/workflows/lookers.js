export const meta = {
  name: 'lookers',
  description: 'Lookers with cameras go over Isolated State, by pictures and by films, for what is plainly wrong to see; somebody else takes each picture anew and tries to refute it',
  whenToUse: 'Before long lives or a version, beside the fleet of readers. Some 36 agents and much of the graphics card: only when Stella has asked for it. args: { root: a frozen copy of the project with its program built, exe: path of iso-run, countries: [{ name, folder, what }] kept games that are copied before use, out: folder for pictures, lanes: how many look at once (default 6), only: a word }',
  phases: [
    { title: 'Look', detail: 'each has one way of looking and goes through it in several countries' },
    { title: 'Look again', detail: 'somebody else takes the same pictures and tries to refute' },
  ],
}
const A = args || {}
if (!A.root || !A.exe || !A.countries || !A.out) throw new Error('args: root, exe, countries and out are wanted')
const LANES = A.lanes || 6
const SEEN = { type: 'object', required: ['plain', 'taste', 'looked_at', 'pictures', 'not_looked_at'], properties: {
  plain: { type: 'array', maxItems: 15, items: { type: 'object', required: ['title', 'picture', 'command', 'what_one_sees', 'where_in_the_code', 'seen', 'countries'], properties: {
    title: { type: 'string', description: 'one plain sentence: what is wrong to see' },
    picture: { type: 'string', description: 'absolute path of the whole picture that shows it best; for movement the strip, and the whole pictures before and after' },
    command: { type: 'string', description: 'the whole command that takes it again, with its script in full' },
    what_one_sees: { type: 'string', description: 'what stands where in the picture (in dots from the left and the top), and what should be there' },
    where_in_the_code: { type: 'string', description: 'file:line from the root of the copy, and the cause if you found it; "not found" is a good answer' },
    seen: { type: 'string', enum: ['at once', 'when one looks', 'by nobody'] },
    countries: { type: 'string', description: 'in which countries, years, sizes of window you saw it, and in which not' },
  } } },
  taste: { type: 'array', maxItems: 8, items: { type: 'object', required: ['title', 'picture', 'idea'], properties: { title: { type: 'string' }, picture: { type: 'string' }, idea: { type: 'string', description: 'what you would do about it, in a sentence' } } } },
  looked_at: { type: 'string', description: 'which views, places, pages and films, in which countries' },
  pictures: { type: 'integer', description: 'how many pictures you looked at yourself, whole, not as thumbnails' },
  not_looked_at: { type: 'string' },
} }
const JUDGED = { type: 'object', required: ['verdicts'], properties: { verdicts: { type: 'array', items: { type: 'object', required: ['n', 'verdict', 'why', 'seen', 'mend'], properties: {
  n: { type: 'integer' }, verdict: { type: 'string', enum: ['confirmed', 'refuted', 'a matter of taste', 'unsure'] }, why: { type: 'string' },
  seen: { type: 'string', enum: ['at once', 'when one looks', 'by nobody'] }, mend: { type: 'string', description: 'the cause with file:line, and the smallest change that mends it' },
  picture: { type: 'string', description: 'absolute path of your own picture of it' } } } } } }
const slug = s => s.replace(/[^a-z0-9]+/gi, '-').replace(/^-|-$/g, '').toLowerCase()
const pre = (name) => `The game Isolated State is a Rust program: a country lives from 1750 to 2050 and is watched as a diorama seen from above, with pages, maps and tooltips. You are one of its LOOKERS. ${A.root} is a frozen copy of the project: read in it, change nothing there and build nothing. ${A.exe} takes pictures without a window: \`iso-run view --help\` says everything (read all of it first); walks to begin from lie in ${A.root}/crates/app/looks/. You look at pictures with your Read tool. What the pages promise stands in ${A.root}/isolated-state-design/ and words/en.

COUNTRIES, kept games. COPY THE FOLDER of one into your own folder before you use it with --game, for a walk that lives on writes into it:
${A.countries.map(c => `- ${c.name}: ${c.folder} (${c.what})`).join('\n')}
Also --town PEOPLE,YEAR lays a town of that size and year in place of one that is there. What you find in one country look for in a second, before you call it a fault.

YOUR FOLDER, for everything you write: ${A.out}/${slug(name)}/ . Work with RAYON_NUM_THREADS=4 and ONE program at a time: others look beside you and all share one graphics card. Put as many shots as you can into one --script, since opening a game takes longer than a picture. Anything over a minute goes into the background. Delete the single pictures of a film once its strips are kept (ten seconds are 300 pictures), and your copies of the countries at the end; keep every picture that a find names.

HOW TO SEE MOVEMENT. The script step \`roll NAME\` keeps thirty pictures a second just as the window would show them; wheel, drag, hold, glide, live and "key space" move the eye and the calendar meanwhile. Take a \`shot\` of the place before each \`roll\`, or the first pictures show land that is not there yet. Then \`python ${A.root}/tools/jumps.py FOLDER/NAME\` names the dots that jump and those that flicker, and writes the worst places as strips of five pictures. Look at the strips, and then at the WHOLE pictures they were cut from: what is meant to jump is in there too. There and back: shot a place, go away, come back, shot it again and hold the two against each other, with the calendar standing still.

WHAT IS WANTED. Two lists, never mixed. PLAINLY WRONG: anybody who sees the picture would agree at once, without being told why. MATTERS OF TASTE: ugly, crowded, dull, hard to read, not as one would expect. Look at whole pictures at full size and zoom into parts by taking a closer one; never judge by a sheet of thumbnails, for small faults are what this is about. Whatever looks odd is taken again from another side and at another hour before it is called a fault. A map that looks odd may point at a fault in the figures: say so if you think it does. Do not look in open/, OPEN.md or .claude/reports for what is known: whether you find it by yourself says how well we look. No fault at all is a good answer, and a long list of doubtful ones a bad one. Look at a great many pictures: a hundred are not too many.
Plain English, whole sentences.`
const MAPS = n => `THE MAP VIEWS. \`iso-run view --maps\` lists them all. Yours are number ${n * 18 + 1} to ${n * 18 + 18} of that list. Each from three heights (a town at about 3 km, a county at 30 km, the whole region), in at least two countries; those that want a good, an idea, a town or a group with three different ones, a common and a rare. Look for colours that say nothing (all one colour, or a key whose steps nothing in the picture has), a key that does not fit the picture, figures on one another or cut off, borders and seams, water or empty land coloured as if people lived there, a view that stays on when it should go or is not gone altogether after \`map none\`, and what happens when one view follows another without a pause. Hover over places and hold what the tooltip says against the colour.`
const LOOKS = [
  ['maps, first quarter', MAPS(0)], ['maps, second quarter', MAPS(1)], ['maps, third quarter', MAPS(2)], ['maps, last quarter', MAPS(3)],
  ['in and out over towns', 'IN AND OUT, over a large town, a small one and a village. The wheel by degrees and in one go, from a street to the whole region and back. Film it. What pops, flickers, comes late, vanishes, changes its colour or size or place from one height to the next? The same place has to look the same before and after.'],
  ['in and out over land and sea', 'IN AND OUT, over open fields, woods, mountains, a coast, a river mouth and a lake. The wheel by degrees and in one go, from close to the ground to the whole region and back. Film it. What pops, flickers, comes late, vanishes, changes its colour or size or place from one height to the next? The same place has to look the same before and after.'],
  ['across mountains and rivers', 'ACROSS THE LAND, inland: keys held, the land dragged, turned and tipped, low and high, over mountains, rivers, lakes, woods and the seams between fields. Film it. Holes, edges, stripes, water that runs up or lies askew, trees and houses that come in rows or all at once, shadows that crawl, ground that shakes.'],
  ['across the sea and the edge', 'ACROSS THE LAND, along coasts, over the sea, in harbours and at the very edge of the region: keys held, the land dragged, turned and tipped, low and high, against the light and with it. Film it. What the edge of the world looks like, shores, waves, ships, bridges and quays, sky and haze.'],
  ['time runs over a town', 'TIME RUNS, over a town: days and months at each speed of the game. Film it, and take the same view every few days through a year (--through). Streets by day and evening, carts, people, smoke, trains, trams, ships, markets, houses that are built, burnt or taken down, snow on roofs, lamps. What jumps, hangs, goes backwards, drives through something, stands still while time runs, or comes and goes?'],
  ['time runs over fields', 'TIME RUNS, over fields, woods, a river and a coast: days and months at each speed of the game. Film it, and take the same view every few days through a year (--through). Ploughing, growing, harvest, stacks, beasts, leaves, snow, ice, floods, carts between villages. What jumps, hangs, comes at the wrong season, goes backwards, or comes and goes?'],
  ['what stands where it cannot, in towns', 'WHAT STANDS WHERE IT CANNOT, in towns and villages, from street level (20 to 150 metres, tipped low). Go through whole streets, quarter by quarter, in towns of every size and time. Houses in water, in a street or in each other, doors without ground, ways through houses, works half in a river, things that float or are buried, wrong sizes beside one another, carts beside their road, rails that end in a wall.'],
  ['what stands where it cannot, in the country', 'WHAT STANDS WHERE IT CANNOT, out in the country, from close to the ground (20 to 200 metres, tipped low). Follow roads, rails, canals and rivers for long stretches: bridges that miss their banks, tunnels and cuttings, mills without water, pits and quarries, farmsteads, fences, hedges and woods across a road, wires without poles, things that float or are buried, one thing inside another, traffic beside its way.'],
  ['pages, the first half', 'THE PAGES: goods, towns, people, ideas, money, government, news, edits, and the cards of a town, a works, a firm, a family, a bank, a house and a field. Every tab, list and tooltip, with the game running and standing still. Texts cut off or on one another, words that do not fit their figure, figures that contradict each other on one page or between two pages, signs, units and plurals, "nan", "-0", empty boxes, panels that jump when a figure changes, a tooltip that hides what it explains, lists that lose their place. At text sizes 1, 1.5 and 2, on light and dark paper, in windows from 1280 by 720 to 3840 by 2160.'],
  ['pages, the second half', 'THE PAGES: rules, story, chronicle, making, graphs, figures, compare, notes, find, matter, settings, credits, whats_new, games, and the cards of a good, a recipe, an idea, a law, a trade, a way, a project, a street, a bed of ore and a river. Every tab, list and tooltip, with the game running and standing still. Texts cut off or on one another, words that do not fit their figure, figures that contradict each other on one page or between two pages, signs, units and plurals, "nan", "-0", empty boxes, graphs with wrong axes or lines that leave them, panels that jump when a figure changes, lists that lose their place. At text sizes 1, 1.5 and 2, on light and dark paper, in windows from 1280 by 720 to 3840 by 2160.'],
  ['evening, night and the cut', 'LIGHT: every hour of a day in summer and in winter, evening and night with lamps, shadows at low sun, the sharp middle (--focus), snow and rain, and the land cut open (--cut) with its beds of ore and its pits; in a town, a village, at a works, on a coast, in mountains. Light without a lamp, lamps without light, shadows that come loose from what throws them, black or burnt-out places, the sides of the cut that do not fit the land above.'],
  ['before a game', 'BEFORE A GAME: the first page, the planets that come with the game and new ones, their globe turned and seen from near and far, choosing and drawing a region, the page of beginnings with all its choices, and then the first ten minutes as somebody who has never seen it. Be that person: where are you lost, what is said twice or never, what looks broken, what moves when it should not? Here --page start with a --shelf of your own, in your folder.'],
  ['by lot, one', 'BY LOT. Nobody gave you a place, so draw them: with a small script of your own and the seed 1, sixty views over all countries, and for each a place on land, a height between 30 metres and 300 kilometres (as many low as high), a turn, a tip, an hour, a season, and in one of three a map view. Take all, look at each of them whole, and follow up what is odd. Then ten films by lot, of the wheel, a key held, or days running.'],
  ['by lot, two', 'BY LOT. Nobody gave you a place, so draw them: with a small script of your own and the seed 2, sixty views over all countries, and for each a place within 3 kilometres of a town, a village or a works, a height between 20 metres and 5 kilometres, a turn, a tip, an hour and a season. Take all, look at each of them whole, and follow up what is odd. Then twelve pages or cards by lot, each with four tooltips, held against the land behind them: does the card say what one sees?'],
].map(l => ({ name: l[0], what: l[1] })).filter(l => !A.only || l.name.includes(A.only))
const out = new Array(LOOKS.length)
let next = 0
log(`${LOOKS.length} lookers, ${LANES} at once`)
const lane = async () => {
  while (next < LOOKS.length) {
    const n = next++, l = LOOKS[n]
    let seen = null, judged = null
    try { seen = await agent(`${pre(l.name)}\n\nYOUR WAY OF LOOKING: ${l.what}`, { label: `look: ${l.name}`, phase: 'Look', schema: SEEN, effort: 'high' }) } catch (e) { log(`${l.name}: ${e && e.message}`) }
    if (seen && seen.plain.length) {
      const list = seen.plain.map((f, k) => ({ n: k, ...f }))
      try { judged = await agent(`${pre(`again ${l.name}`)}\n\nANOTHER LOOKER says that these are plainly wrong to see. TRY TO REFUTE EACH. Look at the picture named, then take it anew with the command, and once more from another side, at another hour or in another country. Is it there? Is it what he says it is, or a thing that is meant (the design pages, a comment in the code)? Would anybody who sees it agree at once that it is wrong, or is it a matter of taste? For those that stand look for the cause in the code and write the smallest mend. Here you MAY look in ${A.root}/OPEN.md, open/ and .claude/reports: say in "why" if it is known already, and confirm it all the same. One verdict for each n.\n\n${JSON.stringify(list)}`, { label: `again: ${l.name}`, phase: 'Look again', schema: JUDGED, effort: 'high' }) } catch (e) { log(`${l.name}, again: ${e && e.message}`) }
    }
    out[n] = { name: l.name, ...(seen || { died: true, plain: [], taste: [] }), plain: (seen ? seen.plain : []).map((f, k) => ({ ...f, judged: (judged && judged.verdicts.find(v => v.n === k)) || { verdict: 'not judged' } })) }
  }
}
await parallel(Array.from({ length: LANES }, () => lane))
const flat = out.filter(Boolean).flatMap(o => o.plain.map(f => ({ looker: o.name, ...f })))
const by = v => flat.filter(f => f.judged.verdict === v)
log(`${flat.length} seen: ${by('confirmed').length} confirmed, ${by('a matter of taste').length} matters of taste, ${by('refuted').length} refuted, ${by('unsure').length} unsure, ${by('not judged').length} not judged`)
return { confirmed: by('confirmed'), unsure: by('unsure'), not_judged: by('not judged'), refuted: by('refuted').map(f => ({ looker: f.looker, title: f.title, why: f.judged.why })),
  taste: [...by('a matter of taste').map(f => ({ looker: f.looker, title: f.title, picture: f.picture, idea: f.judged.mend })), ...out.filter(Boolean).flatMap(o => o.taste.map(t => ({ looker: o.name, ...t })))],
  looked: out.filter(Boolean).map(o => ({ looker: o.name, died: o.died, pictures: o.pictures, looked_at: o.looked_at, not_looked_at: o.not_looked_at })) }
