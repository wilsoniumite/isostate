# Prospecting and charting: how the island comes to know its ground

Written on 15 December 2026, before any code. Its stage S0, a measure only, was built the same day ("S0 measured",
below), and so was S1, the hand-over, which no rule reads ("S1 built"). No island has moved.

**The question.** On 26 November Stella asked whether the game has deposit discovery, prospecting and charting. She
also wanted "a new island which starts with a single town in one corner, which only has mapped it's surrounding area,
and watching people spread over the years". The same day she added that in 1750 some parts of the world were new
like this, while others were already known and dotted with towns, "although perhaps certain deposits weren't known
yet!". The backlog then agreed two things: deposits unknown until found are to be a rule of the game for both starts,
and they come after charting.

On 15 December, after hearing about matter's study of discovery (`matter-discovery.md`), she asked for this design
now, and set its direction. The game needs prospecting and capital, and that is where matter will be connected. So
prospecting is a rule of the game's engine (`isostate-core`), and the engine's markets, mines, towns, capital and
chance run it. Matter supplies content only, compiled once into a world (`matter-route.md`). Nothing here is a rule
inside matter's linear programme.

**How this page was made.**
- Three readers each read one thing: the game's code, the history of how deposits were found from 1750 to 2050, and
  matter.
- Three designs were then written apart. One rests on chance over lumpy ground, one on knowledge as a map, and one on
  what the player sees.
- A judge scored the three, chose one and grafted on the best of the others.

Their working files are not in the repository. This page is the result.

## In short

- **Today the island knows every deposit from 1750.** Nothing in the core is charted, known or searched for. The
  mines read the world's true deposits once a year, in one place (`mines::review`).
- **There will be two layers.**
  - The world keeps what lies in the ground. It is fixed when the world is made, and finding never changes it.
  - The island keeps what it has seen. Every pit, lease and price reads only that.
- **The island learns about its ground in four ways:**
  - by walking over it (charting), which shows what crops out at the surface;
  - by working it, since a pit proves the deposit within its reach;
  - by cutting through it, since a way's cutting bares the rock;
  - by boring, since a hole tests one point to the depth its method can reach.

  Later, seismic shows structures underground, and a public survey maps the strata.
- **The economy chooses where to bore.** A hole is sunk where three things together outweigh its cost: its chance of
  striking, what a find would be worth, and how soon the find would be needed. The chance comes from the ground
  itself. The dice only pick where in its square a hole goes down. They never decide what exists.
- **Why it will not find everything at once.** Matter's study found that searching is nearly free when priced in hours,
  and on an island of 40,000 km² a hundred random holes would find most fields. So neither the cost of holes nor chance
  can make history slow. Four causes do, and each one is in the rule:
  - **A reason to look.** A find is worth little while the deposits already known will last for decades. Its tons
    must wait their turn, and capital has a price.
  - **Reach.** A hole sees only as deep as its era's tools can go.
  - **Sight.** A method sees only what it can see: first what crops out, then strata down the dip, then structures.
  - **Being there.** Only charted ground is searched.
- **Both starts follow one rule.**
  - The settled island begins with all its land charted. Its outcrops are known; its concealed coal is not.
  - Landfall begins with only the land within a day's travel of its town charted. Charted ground then spreads with
    its people and its ways.
- **Matter supplies content and no rule.** That content is:
  - the ways of searching, with the depth each reached by year, its speed, its crew and its plant;
  - what each kind of show at the surface means, and from when;
  - at the content move, deposits as fields with their footprints, depths and tonnages.
- **The smallest pieces come first.**
  1. Measure how much of today's coal and ore is hidden (S0).
  2. Hand over the deposits' depths from the globe (S1).
  3. The mask, with charting and the hidden brush (S2).
  4. The search (S3).
  5. The market follows charting (S4).
  6. Then: searching methods by era, depth in the pit, oil and gas, and the player's layer in full.

  Each piece lands switched off, then is switched on with its reason written down.

## The choice

| design | truth to history | interest to play | fit with the code and matter | cost and risk (5 is cheap and safe) |
|---|---|---|---|---|
| Chance over lumpy ground | 5 | 4 | 4 | 2 |
| Knowledge as a map | 3 | 4 | 5 | 3 |
| From the player's side | 3 | 5 | 4 | 3 |

**Chance over lumpy ground: truth 5.** It is the only design whose brake on finding is a cause:
- a find is worth less the further off the day it is needed;
- a hole reaches only its era's depth;
- a method sees only what it can see.

Its chance per hole is the share of ground the deposit really covers. That is Menard and Sharman's area of the field
over the area searched, read from the truth and not tuned. Belief is learned from the island's own record. Its
weaknesses are cost and size: it puts discrete bodies into the world now, and it brings new arithmetic for what a
find is worth.

**Knowledge as a map: truth 3, fit 5.** It has the best structure:
- One map serves both of her wishes: landfall's spreading and the settled island's hidden coal.
- Its chance comes from the globe's 500 m nodes.
- It keeps knowledge on the 2 km squares, where the fields are.
- It lets the market follow charting, which mends a fault landfall already names.

Its brake is a trigger: bore when what you know does not pay. Nothing limits it once pulled. Holes are cheap, so a
district whose known coal grows dear would bore every square in a year or two. Its belief also reads the truth twice.
Step-outs use the true field's label, and the survey reveals the footprints of concealed fields.

**From the player's side: play 5, truth 3.** It has the best player layer:
- two kinds of ink on the map;
- belief drawn in pencil;
- rigs drawn by era;
- the brush's Hidden row;
- a good argument against fog over the 3D land.

Its weaknesses are in the rule. Its holes strike for certain on a 2 km square, which the globe's sixteen 500 m nodes
to a square contradict. Its belief has three tuned numbers, and its brake is the same trigger as the map's.

**The totals tie at 15. I chose chance over lumpy ground.** Truth to history weighs most here, because the pace is
the whole question matter's study left. The two other designs share a brake that would fail in the very way the study
warned of: once pulled, cheap holes find everything at once. Then I grafted on the others' strengths and cut its cost.

**What comes from each:**
- **From chance over lumpy ground: the rule.**
  - the two layers;
  - what a hole is worth, counted from when the find would be needed, at the price of capital;
  - the chance taken from the ground;
  - belief rebuilt each year from the record;
  - reach and sight as causes;
  - rounds of holes within a year, set by the method's speed;
  - knowledge shared by the whole island;
  - one function that is the only seam to step 5's capital.
- **From knowledge as a map:**
  - the truth kept per 500 m node rather than as discrete bodies;
  - the charting rule (settled ground, a day's travel, ways; charting never goes back);
  - the market following charting as a stage of its own;
  - knowledge on the 2 km squares;
  - the share of ground where a kind crops out as the first guess;
  - the public survey as a later act;
  - the map of discovery at the end of a run.
- **From the player's side:**
  - the whole player layer;
  - belief as one public function that the viewer calls;
  - the Hidden brush, built early;
  - no fog over the diorama;
  - the rule that belief never reads the truth.
- **My own:**
  - **A working proves the deposit within its reach.** This gives history's two modes. A seam joined to an outcrop
    was followed under cover by mining, as the Ruhr moved north. Fields cut off from every outcrop were found by
    boring, as Kent and the Free State were.
  - **Bodies wait for oil.**
  - **Stage 0's answer decides whether the search or depth in the pit comes first.**

**Decided against, with reasons:**
- **A rule that proves so many years of stock ahead.** It writes history's band in as a rule. Her rule of
  27 November forbids that, and it is also the engine the direction leaves behind.
- **Finding by date, or everything within reach found when a method arrives.** That is a schedule keyed to idea
  years. It has no dry holes, no rushes and no late giants.
- **Chance alone as the brake.** To slow anything on 40,000 km², the hit rate would have to be set far below the
  ground's own. That is a fudge.
- **Knowledge per town or per firm, secrecy, and the finder's right.** Nothing in the core would act on private
  knowledge yet. They belong with the political mode, and the rule leaves the seam: who pays for a hole and who takes
  the royalty.
- **Discrete bodies in the world now.** Coal and ore already lie in lumps on the globe (blobs about 35 km across, ore
  about 15). The truth per node gives step-outs, dry edges and bookings that grow. Bodies come with oil, where traps
  need them, and they come from matter's compile.
- **Fog of war on the diorama.** The land exists whether or not anyone has charted it. Knowledge belongs to maps, as
  it did in 1750. The look is hers to decide on pictures.
- **The public survey in the first build.** The idea of stratigraphy gives the inference down the dip first. The
  survey comes later, is measured, and can be switched off if it moves nothing.
- **"Charted" as a fact of the small squares, as the backlog worded it.** The small squares' verdict kept open
  country on hidden 2 km squares and gave small squares to built ground only. Knowledge stays where the fields are. A
  built small square takes the values of the 2 km square it lies in, as children copy their parent.

## What prospecting and charting are in this game

**What the island knows of its ground is part of its history.** Ground, in the economy, is today's deposits read in
full. With this rule, the ground is what the island has seen of it. The truth stays in the world and is only ever
read through a look. A look is one of four kinds:

- **Charting:** walking over a square. It shows the surface rock and soils, and any deposit that crops out there.
- **Working:** a pit proves the deposit under every square within its reach.
- **Cutting:** a way's course charts the squares it passes, and its cutting bares the rock to the cutting's depth.
- **Boring:** a hole tests one point of a square, down to the depth its method reaches.

Each look shows what lies within its reach and what its method can see. The truth decides the outcome every time.
What the island chooses is where it looks.

**Knowledge belongs to the whole island.** A find is known to every town, because pits are sunk by markets and not
by finders. Who holds a find, and whether it is kept quiet, are questions for the political mode later.

**Both starts are played alike; only the ground they begin on differs.** In 1750 parts of the world were new and
others long known, and the two starts are those two cases under one rule.

## The rule

### What the world keeps (the truth)

- **Today's fields, unchanged:** for each 2 km square, its stone, clay, coal and ore, from 0 to 1. On the globe the
  coal and ore are what lies within 300 m of the worn surface, less the loose cover (`flat::cell_riches`,
  `crates/isostate-globe/src/flat.rs:346`), averaged over the square's sixteen 500 m nodes and kept above 0.18
  (`crates/isostate-core/src/globeland.rs:1730-1745`).
- **New, for coal and ore, made once from the globe's nodes:**
  - which of a square's sixteen nodes hold workable deposit, by the same measure the square uses;
  - how far below the worn rock surface each node's deposit begins;
  - which nodes show it at the surface (below).

  The test island makes the same from its own seam-and-gap rule (`landcells.rs:399-406`).
- **Stone and clay** are surface materials (`landcells.rs:386-397`), and charting shows them in full.
- **The wild ring** at the map's edge has no deposits and is never charted (`globeland.rs:1749`).
- **Later, for oil and gas (S7):** fields as bodies, each with a footprint, a top and a base, a tonnage and a show,
  from matter's compile.

### What the island keeps (knowledge), saved with the game

- **Charted:** for each square, the year it was charted (0 for never) and the town it was charted from.
- **Found:** for each kind and square, the year its deposit became known (0 for not yet), how it was found (shown,
  worked, cut, bored or laid by hand), and the depth to which it is proved.
- **Holes:** one row a hole: its square and node, the kind sought, the year, the depth reached, the method, whether
  it struck, and who paid.
- **Belief is never stored.** It is rebuilt each year from the saved record and the ideas known, so it cannot drift
  from what happened. The viewer calls the same function to draw it.
- **A field,** for names and news, is a connected group of known deposit. It is named after the nearest town when it
  is first found, and two fields that meet become one. It is built from knowledge only, never from the truth.

### Charting

- **The settled start begins with every land square charted**, apart from the wild ring. This is a condition of the
  start, like its six towns: England in 1750 was walked and mapped. The rule below runs on both starts. On the settled
  island it adds nothing.
- **Each year a square becomes charted when one of three things holds:**
  1. **It is settled:** people live on its land at the United States Census's frontier density of 2 people to the
     square mile, about 3 to a 2 km square. This is a definition with a source, not a fitted number.
  2. **It is within a day's travel** of a town or of settled ground. Travel is measured on the markets' own graph,
     and a day's travel is what 30 km over open land costs. That is a day's walk, one number chosen by hand. As roads
     and railways come, the same day reaches further.
  3. **A way's course passes through it.**
- **Charting never goes back.**
- **Charting shows the square's rock and soils,** and every show on it that the era can read.
- **Landfall begins with the land within a day's travel of its town.** Its coast is drawn from the ship as an
  outline, but that land is not charted for the economy.
- **From S4 the market follows charting.** Uncharted squares leave the markets' reach (`catch`,
  `crates/isostate-core/src/land.rs:119`). Farms, pits, hamlets' founding and the frontier's free land then stand on
  charted ground only, and free land means "charted and unclaimed". `docs/rules/landfall.md` names this mend for its
  trap and its "thin film": today the first town's market reaches the whole island in 1750.

### What shows at the surface, and when it is read

**A node shows its deposit** when the deposit's layer is the one at the worn rock surface and the loose cover over
it is only a few metres thick, or where a valley cuts down to it. "A few metres" is one number, chosen once by hand:
a stream bank, a ditch or a well dug by hand bares the rock. S0 measures how much it matters, at 2, 5 and 10 m.

**Shows by kind:**
- coal at its outcrop;
- ironstone and iron ore at their outcrop;
- later: copper, lead and silver at gossans (rusty weathered caps) and in float (loose ore washed downhill); oil at
  seeps; salt at springs.

**Seen is not known.** A show is read only from the year the island knows what it means:
- Coal and ironstone are read from the start. Coal was known by its outcrop for centuries (Jevons 1866, ch. III).
- Later kinds are read from a dated idea in the content: gossans for silver and lead, porphyry copper from about
  1905, and seeps once lamp oil sells.

Such ideas arrive as ideas do, by sea or found on the island. Recognition crossed seas: Hargraves had seen gold
country in California and knew it again in New South Wales. A show read on a charted square makes its deposit known
there, proved to the depth of the show.

### A working proves its reach

**What happens.** At each review, an open working proves the squares within its reach (`mines.reach`, 2 squares)
whose deposit lies within the depth a pit of its era can work. Today that depth is 300 m; from S6 it is the shaft's
reach by year.

**Why.** Mining followed the seam under cover. The Ruhr's pits went from the valley's outcrop to the Emscher by about
1850 and to the Lippe by about 1900, 30 to 40 km in some 70 years. They were held back by how deep a shaft could go,
not by what was known. So the hidden part of a field joined to an outcrop is learned by working it.

**What is left for boring:**
- fields cut off from every outcrop (Kent, the Free State);
- parts beyond a shaft's depth (Selby);
- the edges ahead of new pits.

**What it mends.** Without it, a pit on an outcrop could never take the lease of the concealed seam beside it.

### Ways bare what they cut

A way's course charts the squares it passes. Where the way's formation is cut below the ground (`courses.rs` keeps
the course and its grading), the cutting is a free look at the rock to its depth. Any deposit whose top lies within
it becomes known, "found in a cutting".

History has several: Sudbury's nickel in 1883 and Cobalt's silver in 1903, both found in railway cuttings; William
Smith's strata read from the Somerset Coal Canal's cuttings; and Kent's coal from the Channel Tunnel's borings.

### The bore

The search runs once a year inside `mines::review`. It comes after the year's prices have said what a pit would pay
(`y.k`, `crates/isostate-core/src/mines.rs:425-468`) and before the new pits are chosen. It takes each extractive kind
in turn, on charted land with a market that no working holds.

1. **Belief: the chance that a hole here strikes the kind, to the depth it can reach.** It is built only from what the
   island knows:
   - **A base rate for the square's setting.** The setting is the square's surface rock (the core's seven kinds)
     together with whether it lies beside known deposit of the kind. The rate is learned:
     (finds + a × guess) / (holes + a).
     - The guess is the share of charted land where the kind shows: people guess that hidden deposits are as common
       as visible ones.
     - a = 1, so the guess counts as one hole's evidence. It is chosen by hand.
   - **Down the dip, after the idea of stratigraphy** (Smith's map, 1815; the idea comes by sea or is found). The
     squares down the dip of a known deposit, where its strata run under cover, make a setting of their own, learned
     the same way. This is how Kent was argued and Doncaster proved.
   - **Structures, after seismic** (S7).
   - **Dry holes.** A dry hole multiplies its square's belief by one less the learned share of a square that a
     deposit of the kind covers where it lies. So one dry hole writes off a square where deposits are whole, and not
     one where they are patchy.
   - **Never the truth:** no field label, no footprint, and nothing from the world but what has been seen.
2. **What a find would be worth.**
   - **Start from what a pit on it would pay:** the pit rule's own promise (`Year::promise`), at this year's prices,
     on the richness the island has found on average in such ground. Before any find, the outcrops' mean is used.
   - **Count that as a yearly royalty for ever,** at the price of capital ρ: 12 × promise / ρ.
   - **Then count it from the year it would be needed:** multiply by (1 + ρ)^−S. S is how many years the deposit
     already known in the square's market will last. That is the known deposit within the market's reach, counted as
     the mines count a deposit's life (the output it gives before its richness halves, `reserve` × richness), over
     what the market raised of the good last year.
   - **The price of capital ρ is read through one function.** Today it is the works' hurdle (`hurdle`, 0.12). After
     step 5 it is the market's rate. That function is the only seam to capital.
3. **What a hole costs.**
   - **Labour:** the method's hours a metre, times the depth bored, at the town's cost of an hour's work
     (`tasks::land_cost`).
   - **Plant:** the method's plant.
   - **Depth bored:** as deep as a pit of the era could work (today 300 m), or the method's reach if that is less.
     Nobody bores for coal no pit could reach.
4. **Which holes are sunk, and when.**
   - **The test:** a hole is sunk where chance × worth − cost is above nothing, best first.
   - **Within a round:** one hole a square, and none beside another hole of the same round.
   - **Rounds in a year:** as many as the method's months a hole allow. A hole's months are its depth over the
     method's metres a day. Slow boring rods give one round a year; the cable tool gives many.
   - **Learning between rounds:** belief is updated from what earlier rounds struck, as crews looked before boring
     again.
   - **Timing:** holes chosen at one review are bored over the next twelve months, and what they find is known at the
     review after, when pits may open on it.
5. **What a hole finds.**
   - **Where it goes down:** at one of its square's nodes not yet bored. The node is drawn from a stream of its own,
     keyed by (seed, kind, square, hole number) and made as `rng::idea_stream` is (`rng.rs:110`). So no other draw
     moves and nothing more is saved.
   - **A strike:** if that node holds the kind with its top within the hole's depth, the square's deposit becomes
     known, proved to that depth, with the year.
   - **A dry hole:** otherwise the node is remembered as bored to that depth. A deeper method later makes it worth
     boring again below the old depth.

So the chance a hole strikes is the ground's own: the share of a square's unbored nodes that hold the deposit within
reach. A field is learned outward from its first find, and its edges cost dry holes. Its booking grows as the
step-outs come in, with no factor written in: Hubbert's 5.8 and Root's 7.6 times a first booking are rulers to read,
not numbers in the rule.

### Who pays and who works

- **The crew.** A hole's crew comes out of the town's hands beside the sinkers (`take_crews`, `mines.rs:773`), under
  the same valve: sinkers and borers together take at most a tenth of a town's hands. They are paid at the town's
  wage.
- **The cost.** A hole is its square's owner's outlay, as a new pit's first year is. It goes in as a line below
  nothing among the rents paid to the squares (`econ::pay_cell_rents`, `econ.rs:325`, through
  `families::owner_of_cell`). Where nobody owns the ground, the common fund pays and is the adventurer, as it is for
  pits. This is the landowner as adventurer, which was Britain's law.
- **New plumbing.** A hole is not one of the land's working units, so its crew and its charge need lines of their
  own beside the sinkers'. They cannot simply pass through `pay_crews` and `royalty_cells`. The money check
  (`tests/accounts.rs`) must close.

### Why it will not find everything at once

History's slowness had four causes, and the rule holds each one as a mechanism. Chance only gives the order and the
stories.

**1. A reason to look.** A find's tons are used only after the known stock, so its worth falls by (1 + ρ)^−S. A
hole stops being worth sinking once the known stock lasts longer than S* = ln(chance × worth ÷ cost) ÷ ln(1 + ρ).
Here is my arithmetic for a hole whose cost is 2 per cent of a find's worth. That share is an assumption of this
table only: matter's hand check puts the search for a GJ of oil before 1926 at one to ten per cent of what drawing it
cost, and the rule reads the real cost.

| a hole whose chance of striking is | ρ = 0.06 | ρ = 0.12 |
|---|---|---|
| 0.8 (a step-out beside a find) | 63 years | 33 years |
| 0.2 (guided by geology) | 40 years | 20 years |
| 0.05 (a wildcat) | 16 years | 8 years |

So searching stops while the known stock lasts some decades, and starts again as the stock is drawn down. Wildcats
come only when it runs low. History's working stocks sit in this range:
- oil: 13 to 45 years' output, 1900 to 1950;
- gas: 19 to 29 years;
- coal: about 20 years proved at producing mines;
- copper: 26 to 61 years.

Nothing is fitted: this is what discounting does. It is the inventory view of reserves (Adelman; Pindyck 1978, both
cited from memory, to be read before S3 is written up). The rate of capital moves it, as it did in history. The
order of finds also comes out of it. Nobody bores under the marl while the valley's outcrop coal is cheap; boring
starts when a district's known coal tires and its price rises. That was the order of the Ruhr, Kent and Doncaster.

**2. Reach.** A hole sees only to its method's depth. A pit works only as deep as its era's shaft (S6). Oil lying at
500 to 1,500 m cannot be found in 1865 at any price.

**3. Sight.** Before stratigraphy, a hidden deposit is struck only at the chance of its share of the ground searched.
That is Menard and Sharman's finding: search before about 1935 did no better than chance. After stratigraphy, the
squares down the dip are believed. After seismic, structures are. Wildcats' success rose by era because methods
changed what a hole was aimed at, and the rule's rise comes from the ground's own share of structures that hold
something.

**4. Being there.** Only charted ground is searched. Knowledge grows with the ground searched, while demand grows
with the number of people. So landfall's fewer people search less of their land, and the two starts may come out at
different paces, for a cause.

**The check.** If S3 shows an island's hidden coal 90 per cent known within ten years of its first bore, these brakes
are not working. The first suspects are S and the worth's arithmetic. Nothing is to be added to slow it.

### What waits

- **With the political mode.**
  - Who holds a find: the landowner, the finder (as in Prussia until 1905), or the state.
  - Secrecy and the speed of news. Sutter kept his find of 1848 quiet; a governor of New South Wales asked for a find
    of the 1840s to be kept quiet; neighbours waited on each other's wells (Hendricks and Porter).
  - A public survey as a state's lever.

  The rule leaves the seam: who pays a hole and who takes the royalty.
- **The public survey as an act in the book.** England's of 1835 and the colony's year, from sources. It comes after
  S5 and is measured. It is the first thing the ablation pass switches off if it moves nothing.

## Rulers

Rulers are bands to read the island against. They are never gates and never targets (her rule of 27 November). Each
is measured on the gate's islands in both starts, comparing shapes before levels. Each source is marked as the readers
marked it: read, seen only in a search engine's summary, or from memory.

**How much was hidden at a date.**
- **Britain, 1905.** In proved coalfields: 100,914,668,167 tons. In concealed and unproved fields: 39,483,844,000
  tons. Both counts are within 4,000 ft (1,220 m), in seams of a foot or more (the Royal Commission of 1901-1905, as
  the 1911 *Encyclopaedia Britannica*, "Coal", gives it; read on Wikisource on 15 December 2026).
  - So after a century of boring, 28 per cent of the coal counted was still concealed and unproved. (Two of the
    designs said "a fifth"; that was a slip.)
  - The game's fields stop at 300 m, so this is read by depth band (S0), not as a target.
- **Coal known by its outcrop.** It was estimated by laying "on a map the line of out-crop of each seam", and the
  Survey's maps showed the outcrops (Jevons, *The Coal Question*, 1866, ch. III; read, through `matter-discovery.md`).

**Years from the first bore to most of a hidden field known: decades, never years.**
- **Kent.** Predicted in 1855-56 (Godwin-Austen, *QJGS* 12, 1856, not opened). Coal was struck at the Shakespeare
  Cliff boring in February 1890, and commercial coal came in 1912. There were more than 45 bores; at least 10
  collieries were begun and 4 produced (Dover Museum, "The Discovery of Coal in Kent"; Wikipedia, "Kent Coalfield").
- **Doncaster's concealed field.** Pits were sunk 1905 to 1913, and Brodsworth reached the Barnsley seam at 541 m in
  1907 (colliery pages, seen in a search).
- **The Free State goldfield.** First bore 1933, payable reef 1946, first gold 1951 (Müller, The Heritage Portal,
  2020).
- **Selby.** Bored in the 1960s, proved about 1972, producing from 1983. The National Coal Board bored 290 deep holes
  between July 1974 and November 1976 (HC Deb 15 November 1976, vol. 919, c. 334W).

**How fast the front moves under cover: a few hundred metres a year, held by the depth of shafts.**
- **The Ruhr.** Marl was first pierced in 1832-34. Pits reached the Emscher by about 1850 and the Lippe by about
  1900: 30 to 40 km in some 70 years. Shafts passed 30 to 100 m of cover in 1834-40, and 200 to 400 m once shafts were
  frozen from 1910 (de.wikipedia, "Bergbau im Ruhrgebiet"; *Der Anschnitt* 2000/1; through the readers).
- **Britain's limit.** The coal commissions of 1871 and 1905 took 4,000 ft as the limit.

**Working stock (known stock over a year's use): a few decades.** It must emerge from the rule and is never imposed.
- Oil: 45.6 years in 1900, 16.3 in 1920, 15.1 in 1930, 12.8 in 1950.
- Gas: 19 years in 1925, 29 in 1950.
- Coal: about 20 years proved at producing mines.
- Copper: 26 to 61 years, 1950 to 2017.

All were read and are given with their sources in `matter-discovery.md`.

**Success per hole, by era (oil and gas).**
- Before about 1935, no better than chance (Menard and Sharman, *Science* 190, 1975, pp. 337-343, as Cleveland and
  Kaufmann 1991 report them).
- New-field wildcats on the Gulf Coast in 1935-36 opened pools 7 to 11 times in 100 (Lahee, *AAPG Bulletin* 21,
  1937, seen in a summary).
- From 1940 to 1961, 10 to 13 in 100 produced, and about 2.7 in 100 were profitable in 1961 (*AAPG Bulletin*, seen in
  a summary).
- All exploratory wells in the United States succeeded 20.2 per cent of the time in 1949, 18.7 in 1960, 29.9 in 1980,
  41.3 in 2000, 64.7 in 2005 and 61.0 in 2010 (EIA *Annual Energy Review*, Table 4.6, read).
- Wildcats succeeded 14 to 17 per cent of the time in 1974-77, and in the decade to 1979 only about 2 per cent of
  new-field wildcats found a field of a million barrels (GAO EMD-80-24, p. 16 and Table 5, read).
- Prospecting beside seeps is claimed to succeed far more often (Wikipedia, "Creekology", a claim only).

**Oil found for each foot of exploratory drilling: it rose, then fell.**
- About 220 and 190 barrels a foot to 1926; about 360 in 1926-36 (seismic and East Texas); about 270 to 1946.
- About 100 in the late 1940s; 20 to 45 in the 1950s and 1960s; about 10 in the 1980s.

These come from Cleveland and Kaufmann, *Energy Journal* 12(2), 1991, Figure 1 read by eye, and GAO 1979. The largest
fields were found in the 1930s, not the 1860s.

**Bookings grow.** A field ends by giving 5.8 (Hubbert) to 7.58 (Root) times its first booking (Cleveland and
Kaufmann, p. 41).

**Rushes and step-outs: a find's neighbourhood is searched within a season.**
- All of Bonanza Creek was staked within two weeks of the find of 16 August 1896 (Wikipedia, "Klondike Gold Rush").
- Four Victorian goldfields were found within about three months of the reward of 1851 (Wikipedia, "Victorian gold
  rush").
- East Texas was outlined by two step-outs within four months in 1930-31 (Wikipedia, "East Texas Oil Field").

At the game's yearly step: a find's neighbours are bored within one to five years, if prices pull.

**Ways find things.**
- Sudbury's nickel, 1883, building the Canadian Pacific (Waterloo Earth Sciences Museum).
- Cobalt's silver, 1903, in a railway cut (Wikipedia, "Cobalt silver rush").
- Smith's strata, from the Somerset Coal Canal's cuttings (NASA Earth Observatory).
- Kent's coal, from the Channel Tunnel's borings.

Some finds on every island should come from cuttings, but a minority of them.

**Seen does not mean known.**
- Broken Hill was sketched in 1844, staked in 1883 by a man who took it for tin, and known for its silver in 1885
  (Wikipedia, "Broken Hill ore deposit").
- The Rand had gold found in 1852-56 and its rush in 1886.
- The Comstock's silver was thrown away until it was assayed in 1859.
- Bingham: mass mining was urged in 1898 and produced from 1906.
- Pryce, *Mineralogia Cornubiensis* (1778), Book III, ch. I, pp. 124-129: tracing loose ore uphill to its lode, and
  trenching.

**How fast charting spreads.**
- The Geological Survey was founded in 1835. The first one-inch mapping of England and Wales was complete by 1883, and
  six-inch maps of the coalfields began in 1860 (BGS, "Geological Survey history: England and Wales"; the dates
  checked in a search on 15 December 2026).
- The United States' frontier was drawn at 2 people to the square mile (the Superintendent of the Census, 1890;
  Turner, 1893; from memory, to be read). It moved about 15 to 25 km a year between 1790 and 1840 (from memory, to be
  read).
- Landfall's band: a front of 5 to 30 km a year, with the island mostly charted between 1800 and 1840, not in 1751
  and not in 1950.

**Toward 2050.** About half of recent gold finds and a fifth of base-metal finds were at the outcrop (Schodde, SEG
2014, through the history reader), and the cost of each find is rising (Schodde 2015, read). By 2050 an island's new
finds should be under cover and near known fields.

**The hand check that must hold.** Searching priced in hours costs 0.002 to 0.07 hours a GJ found, against 0.15
hours a GJ drawn (`matter-discovery.md`, check B). If the rule finds everything within a decade, the brakes are not
working.

**Bands the rule must not break, or must break with a written reason:**
- the standing facts (`standing.rs`: the first railway's year, railway km in 1900, people in 1900, work's shares);
- landfall's band table (a second town by 1780, hunger, the first railway between 1869 and 1907);
- coal's price path.

**Not opened, to read before the stage that leans on them:**
- Pindyck 1978 and Adelman on reserves (S3).
- Menard and Sharman 1975, Lahee 1937 and the *AAPG Bulletin* series (S7).
- The USGS's field-size reports and *World Petroleum Assessment* 2000, for a size distribution of fields and the
  share of land holding no oil (S7).
- The 1890 Census bulletin and Turner (S4).
- Godwin-Austen 1856.
- Gibson's memoir on Doncaster.

## What a player sees and does

The look is Stella's to approve on pictures before it lands. Every mark below is something the model holds. Nothing
is drawn that it does not hold.

**Landfall.**
- **A new map view, Charted.**
  - Charted squares are tinted like an old county map: darker where charted earlier, each tied to the town it was
    charted from.
  - Uncharted land is the blank paper the views already use for "none".
  - A line runs between them, dated by its tooltip: "charted 1763 from Ashby".
  - In 1750 it is a patch round the corner town. By 1850 it has filled outward along the rivers and the first
    roads. These are the pictures she loved on 26 November, now with a cause, from S2 on.
- **Pits stand only on charted ground** (S2), and from S4 so does the market.
- **Outcrops appear on the front as it is charted.**

**Settled.**
- In 1750 the Deposits view shows the outcrops and what the old pits have proved. The concealed rest is not drawn.
- Over a century, the known coal creeps down the dip from the old pits as they work.
- Then, where a district's coal grows dear, bore holes appear: dots down the dip, some crossed out dry, then a strike,
  a ring of step-outs, and new collieries a few years later.

**On the Deposits view.**
- Known deposit is drawn solid, coloured by richness, with a dot where a hole found it and a ring where a cutting did.
- Holes are small marks, sized by depth: a filled dot for a strike, a cross for a dry hole.
- Dragging the timeline back shows what that year knew, since every find and hole carries its year.
- Later, a Prospects view shows where the island believes it should bore next, in pencil with soft contours and no
  claim of truth. It calls the core's own belief function. Over decades the pencil runs down the dip from an outcrop
  and pulls back from each line of dry crosses.
- In the sandbox only, a chip "What lies there" lays the truth faintly under the known, in the hand's ink. With it
  comes the one measure only the sandbox can know: "Coal known: 62% of what lies there". A game never shows the truth.

**The square's card.** `land_word` is in `crates/isostate-core/src/inspect.rs:409`; the words go in
`data/words.toml`, with terms on the card and sentences in its tooltips:

```
Coal   fair · outcrop · 1750
Coal   rich · bored 1834 at 240 m · Ashby field
Ore    none known · 3 dry holes, deepest 120 m
Clay   rich · charted 1762
       not charted
```

The tooltips say:
- what outcrop, under cover, bored, dry and "proved to 420 m" mean;
- the methods the town knows, and how deep each reaches;
- the hours a hole took, and who paid.

One link, on the method's name, goes to Wikipedia.

**The diorama.** There is no fog of war: the land is true whether or not anyone has charted it.
- **A boring stands where and when the model holds one,** drawn by its method:
  - shear legs, a windlass and two or three figures for boring rods;
  - a wooden derrick for the cable tool;
  - a steel derrick for the rotary.
- **A dry hole** leaves a capped pipe and a small heap of spoil that greens over within five years. That is the
  viewer's rule, like the ruins' years.
- **A strike** shows as the pit sunk at the next review.

**The news.** These stories are matter-of-fact. Each has its place and a "Why" with its numbers.
- "Coal found by boring at 210 m under the marl, 9 km east of Dunheath." It is great when it is the island's first
  concealed find of its kind.
- "Seven holes round Ashby since 1850 found no coal."
- "Borers came to the country round Glenwick after the find of 1841: 14 holes in 1843." This one is told when a
  district's holes are several times their mean of the years before.
- "The coal measures traced 14 km east of Dunheath since 1838."
- "The cutting for the Glenwick line laid ironstone bare at Hale."
- "The gossan at Carrow Hill, seen since 1790, read as copper in 1902."
- On landfall: "The country to the river Esk charted from Port Hale", each time the charted share passes 25, 50 or 75
  per cent.

The chronicle's coal boom then follows by itself.

**The year's summary and the town panel** each gain one line: holes sunk, finds made, and the hours spent searching.

**The end card** gains a map of discovery: each square shaded by the year it was charted, with the finds marked by
year, like an atlas's map of exploration.

**The sandbox.**
- **The Ground brush gains a row: Known or Hidden.**
  - Known is today's behaviour, so `tests/ground.rs`'s check by Glenwick holds.
  - Hidden lays the deposit in the world only, and the island must find it by its own rule. Hide coal at 200 m by a
    coal-short town, and count the years until the news says it was found.

  It comes in S2. It is the most direct way to measure discovery, and the cleanest test that the rule never peeks.
- **A Search tool with two rows.**
  - Chart charts the clicked town's district now.
  - Bore bores the clicked square for a kind, to the deepest reach its town knows. The answer comes from the core's
    own test, with the same keyed draw the island's next hole there would use. It is free, takes no hands and changes
    knowledge only, as the brush makes no goods. The answer shows as a toast, a row on the Hand tab, and a dot or a
    cross on the map.
- **The Rules tab** gains the prospect switches. Off is today's game. The existing idea pins can hold a method back,
  for example "no seismic, ever".
- **Later, for the political mode:** fund a boring, set the law on finds, keep a find quiet or publish it, and pay for
  a public survey.

A player cannot direct a prospector by hand outside the sandbox. This rule is the economy's own.

## How the core runs it, and what matter supplies

### In the core

**A new module, `crates/isostate-core/src/prospect.rs`.** It has a `ProspectParams` block, following the pattern of
`FrontierParams`, with four switches:
- `enabled`: knowledge is read;
- `workings`: a working proves its reach;
- `search`: holes are bored;
- `market`: the market follows charting.

It is run from `mines::review`. Matter's linear programme is not touched.

**State.** These are sized in `mines::init` beside `mine_dug`:
- `charted` and `charted_from`, per square;
- `found`, `found_how` and `proved_m`, per kind and square;
- `holes`, one row a hole.

At four kinds over 10,080 squares this is small.

**The world.** It keeps, per kind and square, the mask of nodes holding the deposit, each node's depth to the
deposit's top, and the mask of nodes that show it. These are made once and kept with the world.

**The read points:**
1. **The mines' one read** (`crates/isostate-core/src/mines.rs:403-405`). With `enabled`, the field is read only
   where it is known; everywhere else it reads as nothing.
   - Everything after it is unchanged: the free deposit, the leases, the promise, the prospects, `mine_rich`,
     `mine_share`, and the warm-up's three rounds, which open only what is known.
   - `worn()` goes on reading `mine_dug` against the truth.
2. **The search,** in `review`, after `y.k` and before the prospects. Its crews and charges get lines of their own
   beside the sinkers'.
3. **The market's reach** (`land.rs:119`) is cut to charted squares under `market` (S4). So is the frontier's free
   land.
4. **The brush** (`edits.rs:140`). `Edit::Ground` gains `known`, true unless laid hidden. `Edit::Chart` and
   `Edit::Bore` are new. All three are replayed as orders.
5. **The card's `land_word`** and the live view's deposit left read what is known.

**Determinism.**
- **Off, nothing changes.** Every hook returns on its first line, so `golden_game.txt` and `golden_landfall.txt` hold
  to the bit.
- **The truth is fixed** when the world is made.
- **A hole's node** is drawn from a stateless keyed stream (constant 14 in `rng.rs`, beside the idea stream's 13).
- **Choices** are sorted with ties broken by square number, as the prospects are.
- **Belief** is a function of the saved record alone.
- **Saves** replay their orders. A save made before the switch was turned on reports that it drifted, as expected.

**The record and the viewer.** The record writes the charted years, the found years and each year's holes; its
layout version goes up. `replay.rs` and the Deposits view (`overlay.rs`) read them. Any year's knowledge is
recovered from the years, so the record needs no copy per year.

**Cost.** One path pass a year for charting, over the markets' graph from many sources, plus one belief pass over four
kinds and 10,080 squares. That is small beside the months.

**Tests that will move** when it is turned on in the game:
- both golden hashes (re-anchored, with the reason written);
- `tests/landfall.rs`'s test of the colony's first pits;
- `tests/card.rs`, `chronicle.rs`, `railways.rs`, `canals.rs` and `start_switches.rs`;
- the viewer's live tests.

`tests/ground.rs`, `tests/mines.rs` and `tests/accounts.rs` must hold.

### From the globe (S1)

- **The depth.** Beside `Stack::within` (`crates/isostate-globe/src/wear.rs:240`), the globe reads the top of the
  first layer holding the deposit within reach. That is read in `flat::cell_riches` for each of a node's sixteen
  points.
- **The show.** Whether the deposit's layer is the one at the worn surface, and how thick the loose cover is
  (`laid_m`), are read at the same points.
- **The hand-over.** Both are carried into `Area` per node (`globeland.rs:509`), and per square where the coal and
  ore are averaged (`globeland.rs:1730-1745`).
- **The test island** makes the same from its seam and gap.
- **Kept planets are made again.** The `Area` cache's format changes, so each kept planet takes about a minute to
  remake.

### From matter: content only

Until matter's compile lands, the same tables are hand data in `data/`, with the same sources. Nothing in the rule
names a method or a kind; the content does.

**The ways of searching (`[[search]]`).** For each method:
- its name, and the idea it waits on;
- its reach by year;
- its metres a day, its crew, and its plant hours for each hour of labour;
- what it sees: shows, a point's column, or structures.

`crates/isostate-matter/data/reach.toml` already holds:

| method or way | first year there | speed | reach |
|---|---|---|---|
| the spring pole | 1808 | 17.7 m in 18 months | deepest 61 m |
| the cable tool | 1859 | 16.72 m a day in 1880 (Peckham 1884) | records from 21 m in 1859 to 2,251 m in 1918 |
| the rotary | 1901 | | records to 12,262 m in 1989 |
| shafts | | | from 91 m in 1746 to 4,000 m today |

These are the deepest holes of their years, not an ordinary crew's. The reach caps a hole, and its cost by the metre
decides how deep it is worth going.

**Missing, to be read:**
- boring by rods for coal, Britain's method from 1750 to about 1870, which S3 needs;
- the diamond drill, from the 1860s and 1870s;
- seismic refraction (1924) and reflection (1928);
- later, gravity and magnetic surveys for ores.

**What shows mean (`[[recognise]]`).** Each row gives a kind of show, the kind of deposit it means, and the idea from
which it is read.

**Ideas,** as rows on the idea table, with their years by sea in `data/abroad.toml`:
- stratigraphy (Smith, 1815);
- the anticline (Hunt 1861, White 1883-85);
- refraction and reflection seismic;
- 3-D seismic (about 1990);
- tubbing and freezing for shafts.

**Deposits as fields, at the content move:**
- a footprint on the nodes;
- a top and a base;
- tonnage and grade;
- the share that can be recovered;
- the show.

They come from matter's planned lumpy endowment: most regions hold no oil, and a few hold a lot. The size
distribution needs sources first (USGS).

### Where it meets the land's design

The design study of the land's relief runs beside this one. These are the joins to agree with it:

- **What shows is decided by the worn surface and the loose cover.** The outcrop share must be computed from the same
  surface the game plays, so any change to wear or cover changes what each start knows in 1750. Today the wear bares
  coal mostly in valleys: "less of the land is near coal than the rough stripping said (2.5 per cent against 4.0)"
  (`globe.md`).
- **One depth datum serves three rules.** The top of a deposit below the worn rock surface serves the holes, the
  shafts and the deeper seams. The fixed `NEAR_M` (300 m) and `DRILL_M` (2,000 m) in `rock.rs:347-348` give way to
  reach by year (S6).
- **The dip of the strata against the relief** decides where a seam runs under cover: scarps and vales, as at the
  Permian edge in Yorkshire, or the Ruhr's valley against the marl. The down-dip setting reads it.
- **Valleys and rivers** are where prospectors walked. Later, ore carried downstream lifts belief upstream along the
  rivers, as Pryce traced loose ore uphill to its lode.
- **The ways' cuttings and tunnels** (One cost of ground) bare the rock.
- **Wet cover makes shafts dear:** Kent's greensand, Doncaster's quicksand, the Ruhr's marl. That is the land's water
  in the cost of sinking (S6).
- **The grid.** Knowledge sits where the fields are, on the 2 km squares and their 500 m nodes. If the land's design
  changes either grid, knowledge moves with the fields.

## Stages, smallest first

Each stage lands with its switches off first, with both golden hashes to the bit. It is then turned on with a written
reason and the hashes re-anchored. Each is measured on the gate's 8 seeds, and on islands 1 to 16 for the bands, in
both starts. A refutation stops the stage and is reported. It does not lead to tuning.

**S0. How much lies hidden.** This only measures; the game does not change.
- **What:** an example over the globe for the gate's planets and the test island. It reads each node's columns and
  reports:
  - the share of today's coal and ore (within 300 m) that shows, against the share concealed, by depth to its top:
    0 to 50 m, 50 to 150 m and 150 to 300 m;
  - the same with the loose cover's limit at 2, 5 and 10 m;
  - how much coal and ore lies at 300 to 1,200 m, which today's fields leave out;
  - how much of each square's nodes the deposits cover;
  - the connected bodies: their count and sizes;
  - the share of concealed coal in bodies cut off from every show.
- **Measures:** how far the settled start will move, and which stage matters next.
- **Ruler:** Britain in 1905, with 28 per cent of coal within 1,220 m concealed and unproved, read by band.
- **Refutes or redirects:**
  - Concealed above 0.7 of today's coal on most planets: the outcrop rule or the globe's cover is wrong. Take it to
    the land's design before S2.
  - Concealed under 0.05, with little at 300 to 1,200 m: boring for coal matters little before oil. Build S2 and S4,
    and hold S3 for S7.
  - Concealed under 0.05, but much at 300 to 1,200 m: S6 comes before S3.
  - One blob a kind per island: there are no lumps to find. Back to the globe's noise scales before S3.

**S0 measured, 15 December 2026.** The example `prospect_hidden` reads it:

    cargo run --profile work -p isostate-core --example prospect_hidden -- 1-8 --island 1-8 --pictures DIR
    cargo run --profile work -p isostate-core --example prospect_hidden -- gate --skip 1-8 --island none

The second line reads the gate's planets that the first does not hold. Each planet is made and worn afresh, because the
kept areas hold only the riches within 300 m and not the columns under them. That takes about a minute a planet on a
quiet machine, and took 7 to 50 minutes on the shared one.

*How it reads the ground.* The example reads each 500 m node's sixteen points as the hand-over reads them, from the
worn rock surface down. It checks that its riches within 300 m equal the hand-over's to the bit at every node, so
"today's coal" below is the game's own coal.
- A point's coal **shows** where the first layer holding coal is the layer at the worn rock surface, and the loose
  cover over it is at most the limit.
- **Depth** is from the ground, under the cover, to the top of that first layer.
- Each point weighs its share of its square's coal in the game, so the shares are of the game's coal.
- A node is **workable** where its own riches pass the square's floor: 0.18 for coal, 0.15 for ore, as the code has
  them.
- **Bodies** are workable nodes joined at their sides or corners.
- *Concealed in bodies with no show* is the share of the concealed coal within 300 m that lies in a body with no
  showing point at all.
- *Amount × m* weighs each layer's amount by its metres in the depth range, as a stand-in for tons, since the amount
  alone is a grade.
- **The ruler's two readings** are both of coal within 1,200 m, at a 5 m cover. *By point* counts all coal at points
  that do not show, as if no working proved anything. *By body* counts only bodies with no show at all, as if every
  body joined to a show had been proved by working along it.

Coal, the cover's limit in the third column, the rest at 5 m:

| land | coal squares | concealed at 2 / 5 / 10 m, % | top at 0-50 / 50-150 / 150-300 m, % | amount × m at 300-1,200 m, % | coal squares at a reach of 1,200 m | a square's nodes workable, mean % | bodies (largest, km²) | concealed in bodies with no show, % | within 1,200 m unproved: by body / by point, % |
|---|---|---|---|---|---|---|---|---|---|
| planet 1 | 478 | 39 / 38 / 37 | 68 / 9 / 23 | 67 | 478 → 1,174 | 73 | 131 (543) | 34 | 24 / 71 |
| planet 2 | 33 | 59 / 59 / 58 | 59 / 22 / 19 | 46 | 33 → 48 | 67 | 59 (26) | 46 | 14 / 31 |
| planet 3 | 199 | 92 / 91 / 89 | 22 / 27 / 51 | 72 | 199 → 349 | 72 | 41 (230) | 12 | 10 / 90 |
| planet 4 | 548 | 29 / 27 / 26 | 81 / 9 / 10 | 50 | 548 → 838 | 75 | 84 (612) | 6 | 3 / 49 |
| planet 5 | 604 | 34 / 34 / 34 | 83 / 11 / 6 | 35 | 604 → 793 | 75 | 103 (1,347) | 9 | 4 / 54 |
| planet 6 | 99 | 55 / 54 / 54 | 55 / 29 / 16 | 87 | 99 → 646 | 72 | 51 (117) | 33 | 13 / 93 |
| planet 7 | 216 | 93 / 92 / 92 | 26 / 52 / 22 | 35 | 216 → 240 | 90 | 14 (784) | 0 | 3 / 95 |
| planet 8 | 504 | 44 / 43 / 42 | 72 / 13 / 15 | 58 | 504 → 948 | 73 | 76 (559) | 20 | 9 / 63 |
| planet 11 | 164 | 46 / 46 / 45 | 61 / 12 / 28 | 79 | 164 → 560 | 63 | 113 (62) | 51 | 42 / 80 |
| planet 17 | 1,149 | 50 / 48 / 48 | 67 / 15 / 18 | 69 | 1,149 → 2,322 | 66 | 218 (324) | 9 | 6 / 77 |
| planet 33 | 725 | 47 / 46 / 46 | 64 / 14 / 23 | 70 | 725 → 1,475 | 73 | 87 (384) | 11 | 1 / 74 |
| planet 39 | 6 | 25 / 23 / 23 | 77 / 0 / 23 | 36 | 6 → 9 | 66 | 31 (6) | 75 | 6 / 20 |
| planet 4, radius 220 | 125 | 61 / 60 / 60 | 48 / 20 / 32 | 50 | 125 → 203 | 69 | 21 (70) | 2 | 11 / 82 |
| test islands 1-8 | 269 to 526 | 0 to 16 | 91 to 100 / 0 to 9 / 0 | 0 | unchanged | 99 | 1 to 4 (573 to 1,434) | 0 | 0 / 0 to 17 |

Ore, the game's iron, at 5 m:

| land | ore squares | concealed, % | top at 0-50 / 50-150 / 150-300 m, % | amount × m at 300-1,200 m, % | ore squares at 1,200 m | bodies (largest, km²) | concealed in bodies with no show, % |
|---|---|---|---|---|---|---|---|
| planet 1 | 174 | 33 | 75 / 7 / 18 | 78 | 174 → 517 | 57 (106) | 31 |
| planet 2 | 554 | 14 | 89 / 5 / 6 | 76 | 554 → 758 | 57 (630) | 9 |
| planet 3 | 559 | 26 | 81 / 6 / 13 | 84 | 559 → 1,000 | 63 (1,233) | 36 |
| planet 4 | 569 | 27 | 81 / 10 / 8 | 75 | 569 → 787 | 83 (294) | 7 |
| planet 5 | 264 | 68 | 42 / 23 / 36 | 80 | 264 → 447 | 50 (219) | 60 |
| planet 6 | 151 | 37 | 72 / 13 / 15 | 49 | 151 → 528 | 30 (150) | 36 |
| planet 7 | 1,070 | 27 | 81 / 9 / 10 | 81 | 1,070 → 1,434 | 51 (894) | 22 |
| planet 8 | 173 | 54 | 67 / 14 / 19 | 75 | 173 → 339 | 38 (134) | 47 |
| planet 11 | 163 | 71 | 54 / 37 / 9 | 73 | 163 → 360 | 61 (172) | 31 |
| planet 17 | 618 | 46 | 63 / 17 / 20 | 62 | 618 → 1,203 | 167 (96) | 25 |
| planet 33 | 315 | 37 | 73 / 11 / 16 | 75 | 315 → 840 | 65 (204) | 33 |
| planet 39 | 160 | 50 | 57 / 17 / 26 | 88 | 160 → 426 | 33 (180) | 3 |
| planet 4, radius 220 | 59 | 57 | 51 / 19 / 30 | 55 | 59 → 101 | 16 (63) | 10 |

The test island's ore has no depth in its rule (bodies in the old rocks, and ironstone as a share of the coal), so it
is not read. Its coal is a seam laid 30 to 140 m under the first surface; it shows where the land has been worn down to
the seam and the river's silt over it is thin.

**What it says.**
- **Today's coal is about half concealed.** The median planet has 46 per cent of its coal concealed at a 5 m cover; the
  range is 23 to 92 per cent. Ore is a little less hidden: median 37, range 14 to 71.
- **The cover's limit hardly matters.** From 2 m to 10 m the concealed share moves by at most 3 points for coal and 5
  for ore, on any planet. What hides coal is the beds lying on it, not loose cover. So the hand-chosen "few metres" is
  harmless, and 5 m can stand.
- **Most concealed coal lies shallow and beside a show.** On most planets three-fifths or more of today's coal has its
  top within 50 m. A median of 12 per cent of the concealed coal lies in bodies with no show at all; the rest is joined
  to an outcrop. The Ruhr's mode, a seam followed under cover from its outcrop, is the common one here. That is the
  page's own graft, "a working proves its reach" (S2's `workings`), and it will carry much of the finding. Boring
  (S3) is left the cut-off part: none on planet 7, three-quarters of planet 39's few squares.
- **There are lumps to find.** Planets hold 14 to 218 bodies of coal; most are small, a few square kilometres, and
  the largest is 6 to 1,347 km².
- **Much lies at 300 to 1,200 m on every planet.** It is 35 to 87 per cent of the coal's amount × m within 1,200 m.
  With a reach of 1,200 m, the squares the game counts as coal would grow by a tenth (planet 7) to six and a half
  times (planet 6).
- **Britain in 1905 lies between the two readings on eleven of thirteen planets.** Within 1,200 m, coal unproved by
  body has a median of 9 per cent (1 to 42), and coal concealed by point a median of 74 per cent (20 to 95). Britain's
  28 per cent, after a century of working and boring, is where a rule that proves along the seams and bores some of
  the rest should arrive. Planet 11 is above it by body (42); planet 39 is below it by point (20).
- **Two planets are concealed basins.** On planet 3 (91 per cent) and planet 7 (92 per cent, the game's planet) the
  coal lies mostly under younger beds at 50 to 300 m, with outcrops at the fields' edges. That is the Ruhr's case, a
  field running on under the marl from its outcrop. On planet 7 every concealed body touches a show, so working alone
  would trace it; Kent's case, a field cut off from every outcrop, is rarer here.
- **The test island hides almost nothing.** It has 0 to 16 per cent concealed, all of it within 150 m, and nothing
  below 300 m. On it, S2 and S3 can only be tried through the Hidden brush, which the page already plans.

**Verdict: none of the four redirects applies.**
- Concealed above 0.7 on most planets: no; on 2 of 13.
- Concealed under 0.05: no planet. Six of the eight test islands are, but they carry no game.
- One blob a kind: no planet. The fewest bodies of coal are planet 7's 14. Test island 3 has a single coal body, as
  its rule draws whole fields.

So the order stands: S1, then S2 with `workings`, then S3 before S6. The settled start would begin in 1750 knowing about
half of the coal it knows today. Most of the rest is joined to an outcrop and is open to working along it, and a
median eighth is open only to boring. Two readings temper this. Much coal lies at 300 to 1,200 m on every planet, so S6
is a large lever once S3 has run. And on planets 3 and 7 the outcrop rule leaves only a tenth of the coal known in
1750; S2 should measure what that does to coal's price there before the rule is switched on in the game.

**S1. The depth handed over.** No rule reads it yet.
- **What:** the globe hands over each node's depth to the deposit's top and its show. The core keeps the masks and
  depths, and the test island makes the same. The `Area` cache is made again.
- **Measures:** both hashes to the bit; `world.coal` and `world.ore` unchanged to the bit; the handed-over shares
  equal S0's.
- **Refutes:** any hash moves.

**S1 built, 15 December 2026.** Nothing moved: both golden hashes held to the bit, and `World::coal` and
`World::ore` are the same to the bit on planets 1 to 8, the gate's other five and test islands 1 to 8 (the example
below with `--hash`, built before and after).

*What is handed over.* The globe reads each planet cell's column once, as before, and now also gives, for each of
the nine riches, the depth below the ground to the top of the first layer holding it within reach, and whether it
shows: that layer is the one at the worn rock surface and the loose cover over it is 5 m or less
(`isostate_globe::flat::SHOW_M`, the "few metres" above, which S0 found harmless). Each node then keeps two numbers
a kind (`Flat::top_m`, `Flat::shown`):
- **its depth to the top**: the least over its sixteen points that hold any, so where under the node the deposit
  begins;
- **what shows**: the part of its riches read at points that show, so the share concealed keeps the points' detail.

The core's `Area` carries these for coal and iron, so its format (`globeland::FORMAT`) is 3. That is in a kept
planet's name, so every kept planet is made again, in about three minutes each on the shared machine. The ground is
the same, so a save of 0.5.0 still stands on its own planet.

*What the world keeps.* `prospect::Deposits`, in the land's `Landform::deposits`, holds for coal and ore over the
fine grid: each node's **grade**, its own field on its square's scale (the square's field is the mean of its dry
nodes' grades, floored and capped as before), its **depth to the top**, and the **share that shows**. A node
**holds** workable deposit where its grade passes the floor, 0.18 for coal and 0.15 for ore; it **shows** where any
of it shows. Each square's nodes give masks of both. It is not recorded or saved, since the world is made again from
its seed. The wild ring, the sea and the lakes hold none. On the test island the coal comes from its seam, as
summed into the square. Its ore has no depth in its rule, so a body in the old rocks lies at the surface, and
ironstone lies with its coal.

*What it measures.* The example reads the world as a game builds it:

    cargo run --profile work -p isostate-core --example prospect_handed -- 1-8 --island 1-8 --pictures DIR
    cargo run --profile work -p isostate-core --example prospect_handed -- gate --island none

- **The concealed shares are S0's to the rounding.** For coal and ore, on all thirteen planets, the share concealed
  at 5 m reads as S0's table does. Coal ranges from 23 per cent (planet 39) to 92 (planet 7); ore from 14 (planet
  2) to 71 (planet 11). The world's own weights and S0's agree to 0.1 of a point everywhere.
- **Every square's field is its nodes' mean,** to 6e-8, on every land.
- **The bodies are S0's** to two or three in a hundred: planet 1 has 131 bodies of coal, planet 7 has 14 (the
  largest 778 km² against S0's 784).
- **By depth to the top, the shares are not S0's.** They are by node, at its shallowest point, where S0's are by
  point. So they lean shallow: planet 1's coal reads 72 / 9 / 19 per cent at 0-50 / 50-150 / 150-300 m against
  S0's 68 / 9 / 23, and planet 7's 31 / 52 / 17 against 26 / 52 / 22. The rules to come read a node's depth, so
  this is the measure they will see.
- **The test islands hide 0 to 16 per cent** of their coal, as in S0.

**S2. The mask, charting and the hidden brush.** It is off in the game until S3, and on as an arm.
- **What:**
  - `enabled` and `workings`: known means a show read on a charted square, within a working's reach, or laid by hand.
  - Charting by its rule, with the settled start begun all charted.
  - The Deposits view draws only what is known, and there is a Charted view.
  - The card says "none known" and "not charted".
  - The brush gains its Known and Hidden row.

  There is no search yet, and the market does not follow charting yet.
- **Measures:**
  - coal and ore raised in 1800 and 1850, and coal's price, against the switch off;
  - the front of known coal under cover moved by working alone, in km a year, with and without `workings`;
  - landfall's charted share in 1775, 1800 and 1850, and where its first pits stand against charted ground;
  - at Glenwick, hidden coal laid in 1790 is not sunk by 1799, while known coal is sunk as today.
- **Refutes:**
  - The settled start's coal in 1800 falls by more than S0's concealed share predicts: the mask hides outcrop it
    should show.
  - Nothing moves on any island where S0 found much hidden: the mask is not read.
  - With `workings` on, the known coal never moves under cover where S0 found concealed coal joined to an outcrop:
    the working's look is not read.
  - Landfall sinks a pit on uncharted ground.
- **Pictures:** the Charted view on landfall every 25 years, and the Deposits view of 1750 on the settled start.

**S3. The search for coal and ore, with boring rods.**
- **What:**
  - belief: base rates by setting, the outcrop share as the guess, squares beside known deposit, and dry holes;
  - what a find is worth, counted from when it is needed, at ρ = `hurdle`;
  - the cost at the town's hour;
  - holes in rounds;
  - crews beside the sinkers, and the owner's outlay;
  - the keyed draw of a node;
  - holes in the record;
  - dots and crosses on the Deposits view, the card's "found" line, and the stories of a find and of dry holes.

  It is turned on in the game together with S2, re-anchored with its reason.
- **Measures:**
  1. the years from an island's first bore to 90 per cent of its concealed coal within reach known;
  2. the working stock, known stock over a year's output, by market and decade;
  3. dry holes for each find, by setting;
  4. the order: bores start only after a district's coal price has risen;
  5. money kept (`tests/accounts.rs`) and the run deterministic (`tests/mines.rs`);
  6. the standing facts, and landfall's first railway.
- **Rulers:** decades to most of a hidden field (Kent, Doncaster, Selby); a working stock of a few decades; 20 to 60
  per cent of bores in a concealed coalfield dry (Kent).
- **Refutes:**
  - 90 per cent known within ten years of the first bore on most islands: the worth of knowing does not bind. Look at
    S and the worth's arithmetic before anything is added.
  - No bore while known coal's price doubles, or none by 2050 on an island whose known coal has tired: belief, worth
    or cost is wrong. Or `reserve` (2e7) makes known stocks read as centuries; that is the mines' number to read from
    a source, not the search's.
  - A working stock above 150 years or below 5 on most islands.
  - Every hole strikes, or fewer than one in ten: belief cheats or is blind.
- **Pictures:** the Deposits view in 1850 and 1900 on two islands, one in each start.

**S4. The market follows charting.** This is landfall's own mend, and it may be built beside S3 by another hand; S3
is turned on first.
- **What:** with `market`, the market's reach, farm bids, pits, founding and free land stand on charted ground, and
  free land means charted and unclaimed. Ways' cuttings bare their rock.
- **Measures:**
  - landfall's charted share in 1775, 1800, 1850 and 1900, and its front in km a year;
  - its band table: people, a second town by 1780, the wage against the settled island's, hunger, the first railway;
  - the hands working within 98 km of the first town in 1750, today nine in ten;
  - the largest yearly rise of a town's wage before 1900 (the trap);
  - finds made in cuttings;
  - the settled start unchanged within noise.
- **Rulers:** a front of 5 to 30 km a year; the island mostly charted between 1800 and 1840; `landfall.md`'s bands.
- **Refutes:**
  - The colony starves, or has more than one hungry year after 1760.
  - The whole island is charted within 15 years, or under half of it by 1900.
  - A town's wage more than doubles in a year before 1900: the trap is back.
  - No find is ever made in a cutting on islands where ways cross deposits.
- **Where it meets other work:** step 2's people, where the worked land grows out of the first town by a cost, and
  the frontier rule.

**S5. Methods by era, reach and recognition.**
- **What:**
  - the `[[search]]` and `[[recognise]]` tables, with rods, the diamond drill, the cable tool and the rotary;
  - reach by year, and rounds set by each method's speed;
  - towns bore with the methods they know, which come by sea or are found;
  - the idea of stratigraphy, which brings the down-dip setting;
  - recognition ideas for gossans and later kinds.
- **Measures:**
  - the depth of finds by decade, against the era's reach;
  - recognition lags: shows charted long before they are read;
  - whether the settled start (its own ideas) and landfall (ideas by sea) come out at different paces, and for what
    cause.
- **Refutes:**
  - A find beyond its method's reach: a fault.
  - Stratigraphy makes finding faster than the worth of knowing allows: then the guess's weight is the suspect, not a
    number to tune.

**S6. Depth in the pit.** This goes with the pit machines' work and the land's design.
- **What:**
  - A pit on deep deposit pays for its sinking by depth and by its era's shaft, with tubbing and freezing as ideas.
  - The fixed 300 m gives way to the shaft's reach by year, from the shafts in `reach.toml`.
  - The world's fields go down to 2050's deepest shaft, with each square's depth.
- **Measures:** the front's speed under cover, and the years from proof to first coal.
- **Rulers:** the Ruhr, a few hundred metres a year; proof to output in 2 to 22 years (Doncaster to Kent).
- **Refutes:** finds sit unworked for ever because no depth pays; or deep finds are worked in the year they are found.

**S7. Oil and gas.** This waits for oil rows in the core at step 5's content move, and for matter's lumpy fields.
- **What:**
  - fields as bodies, with footprints, sizes, depths and seeps;
  - the cable tool, the rotary, and refraction and reflection seismic, which sees structures over the ground it
    sweeps.
- **Measures:**
  - success per hole by era: flat at the ground's own share before seismic, then rising;
  - oil found a foot: rising, then falling;
  - bookings that grow;
  - a working stock of 13 to 45 years;
  - the story of oil's price from 1870 to 1891.
- **Refutes:**
  - Success after seismic is no better than before: structures carry no information, a fault of the globe or matter.
  - An island's oil is all found within a decade of its first well, at the cable tool's reach.

**S8. The player's layer in full.**
- **What:**
  - the Prospects view in pencil, and the sandbox's "What lies there";
  - rigs and spoil in the diorama;
  - Chart and Bore in the tray;
  - the card's full lines and tooltips;
  - the stories of a rush, a field traced and a cutting;
  - the town panel's line, and the end card's map of discovery.
- **Measures:**
  - pictures for her yes at each step;
  - frame time unchanged, because the view never waits;
  - a session with a hand's Bore replays to the bit;
  - a hand's bore at the island's square and year gives the island's answer.
- **Refutes:** her verdict that the pencil reads as noise, or the stories as "claudish".

**Later:**
- the public survey as an act in the book;
- with the political mode, who holds a find, secrecy and the speed of news;
- at step 5, ρ swapped for the market's rate through one function.

**Order against the core's plan.**
- S0 to S3 need neither step 5 nor the small squares. They touch the mines' one read, the globe's hand-over, the brush
  and the record.
- S4 meets step 2's people and the frontier.
- S6 meets the pit machines and the land's design.
- S7 waits for oil at the content move.

That makes about fifteen pieces: one each for S0 and S1, two each for S2 and S3 (the core and the view), and one or
two for each stage after.

## Open

- **The look.** I would draw uncharted land only on the maps, because the land is real, and not fade it in the
  diorama. That is hers to decide, on pictures.
- **Boring by rods for coal is not in matter's `reach.toml`, nor is the diamond drill.** S3's pace leans on them.
  Until they are read, their rows are marked as estimated, with their reasons.
- **`reserve` (2e7) is a hand number of the mines.** If it makes every known outcrop field last centuries, nobody
  bores before 2050, and the fault is that number, not the search's.
- **"A working proves its reach" is my own graft.** S2 measures the front with and without it. If working alone moves
  the settled start's front faster than the Ruhr's, S6 moves up.
- **S0 decides the order:** the search before depth in the pit, or after it, or held until oil. Measured on 15
  December: none of the four redirects applies, so the search comes first ("S0 measured").
- **Three things rest on memory or choice.** A day's travel (30 km) is chosen by hand. The Census density is a
  definition to be read. Discounting is cited from memory and is to be read before S3 is written up.
- **The joins with the land's design** are to be agreed with that study: what shows, the one depth, the dip, the
  cover's water, and the grid.
- **Two departures from the backlog's words of 26 November.**
  - Charting lives on the 2 km squares, not the small squares, as the small squares' verdict kept open country.
  - The mask comes before the market follows charting, though charting itself is computed from S2. The reason is
    that the mask is the cheapest test of whether any of this moves the economy. The settled start, where charting
    adds nothing, should not wait on landfall's piece.
