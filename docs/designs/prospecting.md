# Prospecting and charting: how the region comes to know its ground

Written on 15 December 2026. [goods.md](goods.md), piece 4, and [screens.md](screens.md), sections 3 and 4, lean on it.

On 26 November Stella asked whether the game has deposit discovery, prospecting and charting. She also wanted "a new island which starts with a single town in one corner, which only has mapped it's surrounding area, and watching people spread over the years". The same day she added that in 1750 some parts of the world were new like this, while others were already known and dotted with towns, "although perhaps certain deposits weren't known yet!". On 15 December she asked for this design and set its direction: prospecting is a rule of the game's engine (`isostate-core`), run by its markets, mines, towns, capital and chance. Matter supplies content only.

## What was decided

- **Two layers.** The world keeps what lies in the ground, fixed when the world is made. The region keeps what it has seen. Every pit, lease and price reads only what is seen. Belief never reads the truth.
- **Four ways to learn the ground.** Charting (walking over a square shows what crops out), working (a pit proves the deposit within its reach), cutting (a way's cutting bares the rock to its depth), and boring (a hole tests one point to the depth its method reaches). Later, seismic and a public survey.
- **The economy chooses where to bore.** A hole is sunk where its chance of striking times what a find would be worth, less its cost, is above nothing. The chance comes from the ground. The dice only pick where in its square a hole goes down.
- **Knowledge belongs to the whole region.** Who holds a find waits for the political mode.
- **Both starts follow one rule.** The settled start begins with all land charted: its outcrops are known, its concealed coal is not. Landfall begins with the land within a day's travel of its town.
- **No fog over the diorama.** The land is true whether or not anyone has charted it. Knowledge is drawn on the maps.

Rejected: proving so many years of stock ahead (history's band written in as a rule); finding by date (no dry holes, rushes or late giants); chance alone as the brake (a hit rate set far below the ground's own).

## Why it will not find everything at once

Searching is cheap when priced in hours, and a few hundred random holes would find most fields in a region. So neither the cost of holes nor chance can make history slow. Four causes do, and each is in the rule:

1. **A reason to look.** A find's tons are used only after the known stock. Its worth is a pit's yearly promise as a royalty for ever, 12 × promise / ρ, discounted by (1 + ρ)^−S, where S is how many years the known deposit in the market will last and ρ the price of capital. A hole stops paying once the known stock lasts longer than S* = ln(chance × worth ÷ cost) ÷ ln(1 + ρ). My arithmetic for a hole costing 2 per cent of a find's worth: at ρ = 0.12, 33 years for a step-out (chance 0.8), 20 for a guided hole (0.2), 8 for a wildcat (0.05). Nothing is fitted: this is what discounting does (the inventory view of reserves: Adelman; Pindyck 1978, both cited from memory, to be read before the search is built).
2. **Reach.** A hole sees only to its method's depth.
3. **Sight.** Before stratigraphy a hidden deposit is struck only at its share of the ground searched. After it, the squares down the dip of a known deposit are believed; after seismic, structures.
4. **Being there.** Only charted ground is searched.

The check: if a region's hidden coal is 90 per cent known within ten years of its first bore, the brakes are not working. Look first at S and the worth's arithmetic. Nothing is added to slow it.

## The rule

### What the world keeps

For each kind, per 500 m node: its grade, its depth to the top, and the share that shows. Later, for oil and gas, fields as bodies with footprint, top, base, tonnage and show.

### What shows at the surface, and when it is read

A node shows its deposit when the deposit's layer is the one at the worn rock surface and the loose cover over it is a few metres at most (`isostate_globe::flat::SHOW_M`, 5 m, one number chosen by hand). Seen is not known: a show is read only from the year the region knows what it means. Coal and ironstone are read from the start (coal was mapped by its outcrop for centuries: Jevons, *The Coal Question*, 1866, ch. III). Gossans, porphyry copper and oil seeps wait for dated ideas.

### Charting

A square becomes charted when people live on it at the frontier density of 2 to the square mile (the United States Census, 1890; from memory, to be read), when it lies within a day's travel of a town (what 30 km over open land costs on the markets' graph, chosen by hand), or when a way passes through it. Charting never goes back. Later farms, pits and free land stand on charted ground only, the mend `docs/rules/landfall.md` names for its trap.

### A working proves its reach

At each review an open working proves the squares within its reach (`MineParams::reach`, 2 squares) whose deposit lies within the depth a pit of its era can work. Mining followed the seam under cover: the Ruhr's pits went from the valley's outcrop to the Lippe in some 70 years, held back by the depth of shafts. Boring is left the fields cut off from every outcrop (Kent, the Free State) and those beyond a shaft's depth (Selby). This graft is Claude's.

### The bore

Once a year in `mines::review`, after prices say what a pit would pay and before new pits are chosen.

- **Belief**, from what the region knows only: a base rate for the square's setting (its surface rock, and whether it lies beside known deposit), learned as (finds + guess) / (holes + 1), where the guess is the share of charted land where the kind shows. A dry hole multiplies its square's belief by one less the learned share of a square a deposit covers.
- **Cost:** the method's hours a metre times the depth, at the town's hour, and its plant. Nobody bores deeper than a pit could work.
- **Rounds:** as many in a year as the method's speed allows, one hole a square, belief updated between rounds.
- **The draw:** the node a hole goes down at comes from a keyed stream (seed, kind, square, hole number), like `rng::idea_stream`, so no other draw moves.
- **Who pays:** the square's owner, or the common fund where nobody owns it. The crew comes from the town's hands beside the sinkers. Money must close.

## What is built

### S1. The depth handed over

The globe reads each node's column once. For each of its nine riches, `isostate_globe::flat::Flat` carries the depth to the top of the first layer within reach (`top_m`) and the part that shows (`shown`), read through `wear::Stack::first`. `globeland::build` hands coal and iron of these into `prospect::Deposits` (`crates/isostate-core/src/prospect.rs`), kept in `Landform::deposits`: for each node its grade, depth to the top and share shown, with masks per square. A node holds workable deposit above the square's floor (`COAL_FLOOR` 0.18, `ORE_FLOOR` 0.15). The test island makes the same from its seam (`landcells::make_world_in`). `tests/prospect.rs` checks that every square's field is its dry nodes' mean and that depths and shows hold together.

### A survey by post (on in the game)

The region reads the deposits through a simpler rule than the bore above, in `crates/isostate-core/src/market_news.rs` (`docs/rules/market-news.md`), on under `market_news.enabled`:

- At the start, a square's coal or ore is known where a lease already stands or a node shows it (`market_news::start`). Everything else is hidden from the mines: `mines::review` reads a field only where `MarketNews::proved` says so.
- Each month each active town tests one untested land square in its catchment, chosen by `(1 + hits) / (2 + tests) / (1 + cartage / 10)` for the square's main rock, counting its own tests and those the post brought. A test strikes where a node holds the kind within the town's reach: rods by hand to 183 m, and, once the town knows them, deep boring to 548 m and the cable tool to 2,251 m (since 21 December 2026, `docs/rules/market-news.md`).
- A deposit laid by the sandbox's brush is known at once (`MarketNews::laid`).

It costs no work, has no reason to look (every town tests a square a month whatever its known stock), uses the catchment for charted ground, and its reach is the boring the town knows, not its cost. Claude's view: one square a town a month is a fixed rate of the kind the road's test refuses. The bore's rule replaces the choosing of squares; the belief and the post's sharing can stay.

### What is not built

Charting, the reach of a working, cuttings, the bore's worth and cost, methods by era, depth in the pit (`NEAR_M` 300 m and `DRILL_M` 2,000 m in `isostate-globe/src/rock.rs` are still fixed), and any view of what is known. The Deposits view (`isostate-viewer/src/overlay.rs`) draws the world's fields whether known or not.

## What is left, and where it is carried

- **Ores from the planet** ([goods.md](goods.md), piece 4), built 18 December 2026: `prospect::Deposits` holds a list of grounds from matter's crust, each with its grade, depth to the top and share shown node by node, and the survey and the mines read it for every mine.
- **The slice** ([screens.md](screens.md), section 4). The hand-over carries a short column of layers for each node, and each mine keeps the depth it works at. The slice draws seams that are known and an outline for what nobody has found.
- **The Deposits layer** ([screens.md](screens.md), section 3, layer 6): known deposit solid by richness, a dot where a hole found it, a cross for a dry hole, any year's knowledge recovered from the years of finds. In the sandbox only, "What lies there" lays the truth faintly under the known.
- **The bore, charting, workings and cuttings,** each landing switched on with its reason; then oil and gas as bodies.
- **Methods by era.** `crates/isostate-matter/data/reach.toml` holds the reach of shafts, pits and wells by year, and the spring pole, cable tool and rotary with their sources. Missing: boring by rods for coal (Britain's method to about 1870, which the bore needs), the diamond drill, refraction and reflection seismic.

## What must stay true

- Measured on 15 December on thirteen planets: about half of the coal within 300 m is concealed (median 46 per cent, range 23 to 92), the cover's limit from 2 to 10 m moves that by 3 points at most, most concealed coal is joined to an outcrop (a median 12 per cent lies in bodies with no show), and much lies at 300 to 1,200 m. So working along the seam carries much of the finding, and depth in the pit is a large lever. The example that measured it is in the tag `v0.6.0`.
- `reserve` (2e7, `MineParams`) is a hand number of the mines. If it makes known fields last centuries, nobody bores, and the fault is that number.

## Rulers

Bands to read the region against, never gates or targets.

**How much was hidden.** Britain, 1905: 100,914,668,167 tons in proved coalfields and 39,483,844,000 in concealed and unproved ones, within 4,000 ft (1,220 m), seams of a foot or more (the Royal Commission of 1901-1905, as the 1911 *Encyclopaedia Britannica*, "Coal", gives it; read on Wikisource, 15 December 2026). So 28 per cent was still concealed after a century of boring.

**Decades from the first bore to most of a hidden field.**
- Kent: predicted 1855-56 (Godwin-Austen, *QJGS* 12, 1856, not opened); struck at Shakespeare Cliff in February 1890; commercial coal 1912; more than 45 bores, 4 collieries produced (Dover Museum, "The Discovery of Coal in Kent"; Wikipedia, "Kent Coalfield").
- Doncaster: pits sunk 1905-1913, Brodsworth at the Barnsley seam at 541 m in 1907 (colliery pages, seen in a search).
- Free State goldfield: first bore 1933, payable reef 1946, first gold 1951 (Müller, The Heritage Portal, 2020).
- Selby: proved about 1972, producing from 1983; 290 deep holes July 1974 to November 1976 (HC Deb 15 November 1976, vol. 919, c. 334W).

**The front under cover.** The Ruhr: marl first pierced 1832-34, the Emscher by about 1850, the Lippe by about 1900; shafts through 30 to 100 m of cover in 1834-40, 200 to 400 m once frozen from 1910 (de.wikipedia, "Bergbau im Ruhrgebiet"; *Der Anschnitt* 2000/1). The coal commissions of 1871 and 1905 took 4,000 ft as the limit.

**Working stock** (known stock over a year's use): oil 45.6 years in 1900, 16.3 in 1920, 15.1 in 1930, 12.8 in 1950; gas 19 in 1925, 29 in 1950; coal about 20 proved at producing mines; copper 26 to 61, 1950 to 2017 (with sources in `matter-discovery.md`, in the tag `v0.6.0`).

**Success per hole (oil and gas).** No better than chance before about 1935 (Menard and Sharman, *Science* 190, 1975, pp. 337-343, as Cleveland and Kaufmann 1991 report them). Gulf Coast new-field wildcats 1935-36: 7 to 11 in 100 (Lahee, *AAPG Bulletin* 21, 1937, seen in a summary). 1940-1961: 10 to 13 in 100 produced, about 2.7 profitable in 1961 (*AAPG Bulletin*, seen in a summary). United States exploratory wells: 20.2 per cent in 1949, 18.7 in 1960, 29.9 in 1980, 41.3 in 2000, 64.7 in 2005, 61.0 in 2010 (EIA *Annual Energy Review*, Table 4.6, read). Wildcats 14 to 17 per cent in 1974-77; about 2 per cent of new-field wildcats found a million barrels in the decade to 1979 (GAO EMD-80-24, p. 16 and Table 5, read).

**Oil found a foot drilled, rising then falling.** About 220 and 190 barrels to 1926, 360 in 1926-36, 270 to 1946, 100 in the late 1940s, 20 to 45 in the 1950s and 1960s, 10 in the 1980s (Cleveland and Kaufmann, *Energy Journal* 12(2), 1991, Figure 1 read by eye; GAO 1979). **Bookings grow**: a field ends at 5.8 (Hubbert) to 7.58 (Root) times its first booking (Cleveland and Kaufmann, p. 41).

**Rushes.** Bonanza Creek staked within two weeks of 16 August 1896 (Wikipedia, "Klondike Gold Rush"); four Victorian goldfields within about three months of the reward of 1851 (Wikipedia, "Victorian gold rush"); East Texas outlined by two step-outs in four months, 1930-31 (Wikipedia, "East Texas Oil Field").

**Ways find things.** Sudbury's nickel, 1883 (Waterloo Earth Sciences Museum); Cobalt's silver, 1903, in a railway cut (Wikipedia, "Cobalt silver rush"); Smith's strata from the Somerset Coal Canal's cuttings (NASA Earth Observatory). A minority of finds.

**Seen is not known.** Broken Hill sketched 1844, staked 1883 as tin, known for silver 1885 (Wikipedia, "Broken Hill ore deposit"); the Rand's gold found 1852-56, its rush 1886; Pryce, *Mineralogia Cornubiensis* (1778), Book III, ch. I, pp. 124-129, on tracing loose ore uphill.

**Charting.** The Geological Survey founded 1835; one-inch mapping of England and Wales complete by 1883 (BGS, "Geological Survey history: England and Wales"). The American frontier moved about 15 to 25 km a year, 1790-1840 (from memory, to be read). Landfall's band: a front of 5 to 30 km a year.

**Toward 2050.** About half of recent gold finds and a fifth of base-metal finds were at the outcrop (Schodde, SEG 2014), and each find costs more (Schodde 2015, read).

To read before the bore: Pindyck 1978, Adelman, the 1890 Census bulletin and Turner.
