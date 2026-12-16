# Designs

Designs that have been worked out and argued over but not yet built, or only
partly. Each says at its head what it is for and where it stands.

- `production-tree.md`: the game's deeper production tree for 1750 to 1900, in
  stages, with how each chain is expected to carry on toward 2050. Made on
  11 November 2026 from three independent designs (history first, map first,
  engine first), then checked by a critic and revised. `production-tree-draft.toml`
  is the overlay it proposes over `data/content.toml`, every number filled in;
  `production-tree-critique.md` is the critic's report with the unit sums.
  It is a reckoning at fixed prices, not yet a run: the numbers will move when
  the stages are built and swept.
- `rules-pass.md`: the pass over all the game's rules together, made on
  12 November 2026 from the traces and tables of sensitivity of that day: a
  scorecard of twenty aims for 1750 to 1900, each with its tolerance and where
  it is stated; fourteen changes, from hands that exist to who counts as
  living in a town; and eleven stages to build them in, five before the
  production tree lands and six after, each read against a null pair of
  histories that differ only by chance. A critic ran four of the changes as
  trials and its verdict, in section 10, is to build it changed in six
  places; section 10 wins where it differs from the sections before. Its
  section 5 records each stage as it is built: by 13 November stages 1 to 4
  (the card, hands, money and the shelves; their pages are
  `docs/rules/scorecard.md`, `hands.md`, `money.md` and `shelves.md`).
- `architecture.md`: a review of the code's structure, made on 12 November 2026
  from five surveys of the three crates: what is in good shape and should be
  left alone, what slows or endangers the work, a verdict on four guesses made
  beforehand, and nine small changes in the order to make them (before the rules
  pass, beside the new island, after both), with those not worth making. Its
  answer is that no large refactor is due. It changes no code; its critic's
  corrections are marked where they stand, and the critic's order of work is
  its last section. By 13 November A1 (a golden test under the game's rules),
  A2's mends, A3's tests and A4 (with the towns' second pass) had landed, and
  B1 came with the new island's first stage.
- `ways.md`: the roads, streets and highways, from who builds them and why,
  made on 25 November 2026: today's ways measured on eight islands to 2050,
  the principle (traffic makes ways, every costly thing is a work with a
  builder and a year, land decides shape), what a way carries, who builds
  each kind of way by era, the streets inside towns written to be built from,
  the motor age, the hand, and seven stages. Its first stage, town streets,
  is built the same night.
- `water-ground.md`: the water and the ground as one, made on 4 December 2026
  as a probe: today's joins of river, lake and sea, the trench and the road
  worry (every height asked set against the ground drawn) seen and measured;
  who asks the ground and who shapes the water, in the core and the viewer;
  three whole designs weighed and the core's one function chosen; six stages
  with hours, how roads and the globe fit, and the risks. Its first stage is
  built and on in the viewer (`ISOSTATE_ONE_GROUND=0` draws the ground as it
  was): one water, banks, beds, falls and the far thread, with frame times.
- `words.md`: the rules for the words on the screen, agreed with Stella on
  26 November 2026: three registers (a label, a tooltip, the news), how long a
  label and a tooltip's sentences may be, the three kinds of link, the words
  the game uses and those it keeps out. The glossary they point to is
  `data/words.toml`, and a test of the viewer holds its terms and the firm's
  card to the rules (`words.rs`).
- `experimental.md`: the experimental rules, one choice on the start page
  since 11 December 2026 that plays the newest switches before they are the
  game's: which switches are in the set and why, those left out, how to add
  or take out one, and what the gate's eight areas showed under them.
- `births-compare.md`: what births compare a wage to, a study of 4 December
  2026: two rules played beside the older one (the young's living against the
  living they grew up in; a child's cost in wages), on two readings of the bare
  living, every number with its source before any island, with five
  corrections and what the islands showed. The first, on the still people's
  reading, became the game's the same evening (`docs/rules/births.md`).
- `matter.md` and its five pages (`matter-principles.md`, `matter-crust.md`,
  `matter-inventions.md`, `matter-core.md`, `matter-verdict.md`): matter from
  the world, a proof of concept of 10 and 11 December 2026 in
  `crates/isostate-matter`, which the game does not use: every element,
  minerals and ores with their compositions, chemistry as rules, templates
  from physics, the crust from the globe, inventions by hand, the run from 1750
  to 2050, other worlds and the edges that explode. The verdict answers her
  three questions and recommends the card of structures and physical units
  next.
- `core-interfaces.md`: four interfaces the stable core must have, from the
  matter proof of concept, written on 11 December 2026 on the designer's yes
  of that day: methods that can have several outputs, a market that prices co-products
  and rations a full site, a price abroad for goods that can be traded and
  never for land (as the route changed it the same day), and demand by need. For each: what the core does today, with file and line; why
  that is not enough (copper and sulphur, wool and mutton, the refinery's
  split); the interface; the step of the order toward a stable core that
  builds it and what that piece must show; and what it costs if left until
  after step 5. A page only: nothing is built from it yet.
- `units.md`: the goods' units, matter's M2 of 11 December 2026: what a unit
  of each good weighs (`unit_t` in `data/content.toml`, read by nothing in
  play), how each was chosen (grain a month's bread, 18.1 kg; the rest their
  carting weight times that), matter's hours at those units, the island's make
  a head beside Britain's for coal, iron, steel, cloth and grain in 1760, 1800,
  1850 and 1900 with every source, and the answer to step 4's steel question.
- `matter-route.md`: matter as the core, written on 11 December 2026 on the
  designer's question of that day: what could stop it (nothing does; two
  close calls, the market for joint products and labour the same at every
  date, both mended), and the route in: matter compiles each world's content
  once and the core prices and times it; each method's labour by class of
  task, hauling from physics; the content move with step 5's; matter's new
  families of goods after 1.0. A page only: nothing is built from it yet.
- `matter-compile.md`: the compile, part by part, written on 11 December 2026:
  for goods, the seven land sectors, heat by band, needs, methods, ideas,
  prices abroad, tasks and words, what the core reads today, what matter
  holds, how the compile writes it, what today's keys cannot carry and the
  core change it waits for; the two outputs (an overlay in today's keys that
  plays in January, and a sidecar of what they cannot hold); today's 30 goods
  and 51 methods against matter; the hard names, silent skips and hand fits;
  sizes at 300 goods and 1,200 methods; and the compiler at about 25 pieces.
  A page only: nothing is built from it yet.
- The first wave of matter's route, written on 11 December 2026, all in
  `crates/isostate-matter` and read by nothing in the game:
  `matter-tasks-rule.md` (the game's tasks rule copied as pure functions,
  the rate passed in), `matter-machines.md` (machinery as a template, and
  every machine that takes tasks priced as a bill of matter's goods in
  history's year), `matter-rulers.md` (history's rulers for matter, each line
  read from a source or marked, and the command that sets matter beside
  them), `matter-card.md` (timber's wall, and the railway's ten works of 1835
  to 1875 as a ruler) and `matter-market.md` (the bench's textbook market,
  measured on hours and quantities from the game's starts; the old rule kept).
- The hand hours of matter's route, written on 11 December 2026, in
  `crates/isostate-matter` behind `p.era.hand` and read by nothing in the
  game: `matter-haul.md` (each row's hauling by hand from the tonnes it moves
  and breaks, its rates from Rankine, Gillespie, Bald, Galloway, Holland,
  Percy and Peele) and `matter-tasks.md` (each row's tending, clerking and
  judging read from its process, presence set by hand, every row at work
  given its five classes; with both, coal at 1750 takes 19.4 hours a tonne
  by hand against 2.2 written).
- The rest of matter's route, written from 11 to 15 December 2026, all in
  `crates/isostate-matter` and read by nothing in the game. Behind the era's
  switches (`matter-era.md`: the switches, the year's menu and a step's
  prices): `matter-plant-bills.md` and `matter-plant.md` (plant as goods with
  a life), `matter-carting.md` (carting from the pit, pipelines, the journey
  back), `matter-depth.md` (how deep each era digs, and wells drilled as they
  were) and `matter-labour.md` (machines taking tasks by the game's copied
  rule), and `matter-farm-size.md` (a farm's tillage by the size of its
  holding: by horses, its own steam set or a contractor's). With no switch: `matter-cover.md` (a tunnel's cost at its cover),
  `matter-dedup.md` (the menu's wider dedup key), `matter-draught.md` (work
  has a place: draught in the field and on the road, power at a shaft) and
  `matter-solver.md` (the linear programme's check). The source checks:
  `matter-sources.md` (the read marks) and `matter-open-data.md` (the tables
  against open data). `matter-mended.md` is the round's overview: every switch
  on together read against history's rulers, each switch turned off in turn,
  the ten works and the bridge with every mend on, the defaults proposed, and
  the faults that remain as pieces of their own. `matter-energy-count.md`
  counts matter's energy as history counts it: every fuel at its heating value.
  `matter-warmth.md` (behind `p.era.warmth`) warms a home and cooks on hearths
  of their own, each from its year in Britain, reads warmth's level from the
  winter, and proposes what the core should take of it.
  `matter-deposits.md` reads the deposits from their sources, oil and gas first.
  `matter-fuels-1860.md` mends coal's fall at 1860: liquid fuel burnt only
  through the atomising burner (1870), gas wells only with the gas main (1884),
  and the oil well's care and drilling as the Tenth Census counts them.
  `matter-coal-price.md` measures each switch's part in coal's hours at the pit
  and at the furnace (the hand pass is the whole of it), mends hewing's corf,
  and sets coal by decade beside Britain's and America's.
  `matter-coal-prep.md` (behind `p.era.coalprep`) gives coal its own
  preparation: burnt as it comes from the pit, screened for a home's hearth and
  washed for the coke oven by the ways of their time, from sources; and keeps
  0.96 of the coal in the old wash, not 0.85.
  `matter-discovery.md` reads how much oil and gas was found for each foot drilled,
  1859 to 2000, sets matter's region against what America knew of, and checks by
  hand whether a rule of discovery would move the energy mix (priced, no).
- `prospecting.md`: how the island comes to know its ground, written 15 December
  2026 before any code: what the world holds against what the island has seen;
  charting, workings, cuttings and boring; the search chosen by the economy and
  slowed by causes (a reason to look, reach, sight, being there); matter as
  content only; stages S0 to S4, each landing switched off.
- `ground-look.md`: the ground's look across every biome, parked on
  14 December 2026 at Stella's word: a ground lab's four rules for painting the
  ground from a place's climate (on branch `night/ground-lab`), its pictures on
  the showcase and on a game's island, her words, the direction it points to,
  and what must settle before it is taken up. Nothing in it is agreed.
- `goods-ui.md`: goods for 300, made on 15 December 2026 from three readers
  and three designs: every good in one goods group by what it is and every
  group in one of nine sections, the spine every place that names goods reads;
  the Markets panel's Goods half as a list of groups with Price, Output and
  Unmet, each figure what it is in the books; a card for each group, the
  Making chart by group, and the later pieces in order. Piece 1, the key and
  the list, landed with it.
- `pit-machines.md`: the colliery's work by task and each task's machines from 1750 to 2050, read from sources on 15 December 2026 before any code: the colliery's own shares, the face's ladder read again on the face's output a man-shift, two new uses (the pit's haulage and its minding), the check that the rule's form cannot carry the pit's history with the face alone, and a table of every number the build writes.
