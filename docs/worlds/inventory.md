# What the core ties to our own history

8 December 2026, read from the code at `f6df60c` (the survey was made by a
helper and spot-checked: the five named ideas in `sim.rs`, the works' table of
60,000, the byte calendar from 1645, `TRUNK_FROM` 1909 and `FREIGHT_FROM`
1750 are where it says). Paths are under `crates/isostate-core/src/`.

What exists in the world is mostly data already: the goods, the recipes, the
ideas and their thresholds, the fuels of heat (`[heat]`), the needs' shares,
the machines for tasks. What is not falls into five kinds, ordered here by how
badly each blocks a steampunk world (S) and a thousand-year agrarian world (F).

## 1. Rules that begin in a year (S high, F high)

Each is a parameter, but each is a year of our calendar, not a number of years
from the start nor an idea found.

| gate | default | what begins |
|---|---|---|
| `state.book_from` (`purse.rs`) | 1900 | the schools and pension acts |
| `book::SHARE` (`university.rs`) | a table, 1900 to 2050 | the share that goes to university, by year; a constant in code |
| `city.from` (`city.rs`) | 1900 | people follow jobs, the larger towns more productive, dear room |
| `ground.from` (`ground.rs`) | 1900 | room counted by what is built |
| `engel.lean_from` | 1900, over 70 years | tastes move by the calendar |
| `machines.ramp_from` | 1901 | the ceiling on machines' quality rises 0.1 a year to 9: growth by the calendar, standing in for machinery the content lacks |
| `haulage.rs` | 1901 | the station's charge and the wear of roads |
| `lorry.rs` | 1901 | made roads are kept |
| `pace.rs` | 1901 | plant comes over a year |
| `highways::TRUNK_FROM` | 1909 | the state's trunk roads |
| `longrun.freight_from` | 1900 | freight follows prices |
| `landfall::FREIGHT_FROM` | 1750, a literal | the same on the landfall start: a fixed year, not the start's |
| `immigration.abroad_from` | 1820 | the living abroad grows 1 per cent a year (landfall only) |

The data hold years too: every `found_after` in `data/tasks.toml` (1901 to
2030), every year in `data/abroad.toml`, and `begins`, `found_after` and
`target` in the content.

The better form already stands in one place: `lorry.from_motor` begins the
keeping of made roads and the trunk roads when the motor vehicle is found, not
in a year (`lorry.rs`, `highways.rs`). Step 4 of the order toward a stable core
(knowledge and the clock: dates become causes) is this row by row.

## 2. Names the code needs (S low, F high)

The run stops if any of these is missing from the content:

- the ideas `steam_pumping`, `wagonway`, `railway`, `improved_husbandry`,
  `farm_machinery`, and a `forestry` sector (`sim.rs`, where the state is
  made); *the sector mended 11 December: a sector whose card's field is
  "forest", whatever its name;*
- the works of 1750, from `tools`, `cloth`, `iron`, `charcoal`, `bricks` and
  `services`, with 1750's recipes in code (0.55 iron a tool, 2.3 charcoal an
  iron) (`sim.rs`);
- `machinery` and `rails` as the land's capital (`econ.rs`, `accounts.rs`,
  `gauges.rs`, `machines.rs`);
- `stone` as what roads and railways are made of, with `rails` and `timber`
  (`rail.rs`, `railways.rs`, `roads.rs`, `highways.rs`, `crossings.rs`,
  `courses.rs`);
- the news's shares (`observer.rs`, `SHARE_GROUPS`): methods by name and the
  needs `warmth`, `clothing`, `shelter` and `implements`, unwrapped; nine goods
  by name; `record.rs` writes the groups into the record; *mended 10 December
  (sectors from the content, part 1): a group's names the content does not
  have are skipped, and a group left with fewer than two members is dropped
  (`tree::port_groups`), in the news and in the record alike; mended 11
  December (part 2): the groups and their lines of news are the content's
  (`[[news.group]]`, `[[news.crossing]]` in `data/content.toml`);*
- seven named fields of riches on the map (`world.rs`), and the record refuses
  any sector name but the seven (`record.rs`); *the record's refusal mended 10
  December: each sector's card says its display class (`class`) and whether it
  works a deposit (`digs`), the record writes both beside the sector, and the
  viewer reads them; the fields of riches are still seven; mended 11
  December (part 2): the record writes each sector's `field` too, and the
  viewer reads a record of any count of sectors, its land uses numbered from
  them. The fields of riches are the world's and stay seven, and a content
  whose sector works a field the world does not make is refused when a game
  is made (`world::fields_made`), where the run stopped on a panic;*
- `services` for the people (`peopling.rs`); *mended 10 December: a content
  with no such good has no services to leave out.*

So another world keeps today's sixteen goods, some sixteen methods, five ideas
and seven sectors as stubs, and may change only their labels.

Names that change behaviour without stopping the run: the converter and the
steel rail mill cost 0.3 of their plant (`content.rs`); machines' quality
comes from the steel made (`machines.rs`); the nitrogen works and breeding;
the canal is found on coal and stone dug (`canals.rs`); the steel frame and
the tramway (`ground.rs`); the motor vehicle (`lorry.rs`, `far.rs`); care and
managed woodland; the weather strikes farm, pasture and forestry
(`harvest.rs`); grain is the measure of carting's cost (`far.rs`). *Mended 11
December (sectors from the content, part 2): every rule asks a sector's card
and not its name. The weather, husbandry, farm machinery, nitrogen and
breeding read its `field` (tilled ground, grazing, the woods); the quarry's
machinery and the families' trades read `digs` and `mine`; the words a reader
sees (a square of it, a district of it served by a line, the trade a district
is known for) are three words on its card, `square`, `district` and `trade`;
and the woods are found by their field, where the run stopped without a
sector named `forestry`. A method's and a sector's outputs are a list on the
card (`outputs`), each with its yield, read through one revenue
(`docs/designs/core-interfaces.md`, interface 1); a content with two outputs
on a card is refused until step 5's market. `far.rs` still finds the farm by
its name.*

Nothing in the logic takes the fuel to be coal; only the news's words do.

## 3. Places and counts (S low, F high)

- Seven sectors exactly: the land's use codes (`land.rs`) put industry at 9, so
  an eighth sector would be read as industry. Sectors 5 and 6 (the iron and coal
  mines, by place) keep towns off (`land.rs`, `towns.rs`). *Mended 10 December:
  works, town ground and derelict ground are numbered on from the last sector
  (`land::Uses`, kept in `State::uses`), and a sector whose card says `mine`
  keeps towns off (`land::mine_use`). The viewer still draws the game's
  numbering and refuses a record that numbers its uses otherwise. Mended 11
  December (part 2): the viewer reads the record's own uses, each sector's
  drawn by its class, and finds works and town ground by the record's
  numbers; a game of eight sectors runs and is read.*
- Need 0 is food (famine, dearth and births read it) and need 4 implements
  (`econ.rs`).
- The families' six trades are an enum (`families.rs`); the tasks rule names
  the seven sectors (`tasks.rs`); which sectors are mines is written twice
  (`mines.rs`, `record.rs`). *The second mended 10 December: both read the
  card's `digs`.*

## 4. Data bound to code (S high, F medium)

- `--content FILE` skips the machines' content and the tasks' table, so the
  tasks rule is empty without a word (`cli.rs`, `content.rs`).
- The tree's built-in stages 1 to 6 are laid over a content given by file
  unless `tree.stage=0` or `tree.file` is set, so electricity, oil and the motor
  vehicle leak into a world of one's own.
- `tree.stage=1` takes away electricity and oil, and with them care,
  medicine, managed woodland, offices and the steel frame.
- *Mended 8 December, on main from 10 December:* `data/tasks.toml` and `data/abroad.toml`
  were compiled in with no parameter; they now have `tasks.file` and
  `abroad.file` (README.md here).

## 5. Long runs (S medium, F high)

- The works' table holds 60,000 (`F_max`), and a slot is never given back
  (`firms.rs`): a thousand years will fill it, and then no works is founded.
- The record keeps the year a square joined its town as a byte from 1645 in
  steps of two years (`record.rs`, `BUILT_YEAR0`): it saturates at 2155, and
  years before 1646 are clamped.
- The viewer plays games that end between 1900 and 2050 (`save.rs`); the
  command line asks only that the end is after the start.
- Towns grow denser by the calendar: 14 a year (`land.rs`) and 6 a year from
  the start (`towns.rs`), frozen only at `ground.from`.
- Money grows 1.75 per cent a year (`money.rs`), some forty million times
  over a thousand years. A still world wants it at nothing.
- Every idea is found in the end: thresholds are what has been made since the
  start, which only grows. A world without new ideas leaves them out, or sets
  `found_after` past its end.
- The books of account keep about 33 MB a century and a half
  (`accounts.rs`): a quarter of a gigabyte over a thousand years.

## The start year

It is only `[meta].start_year` in the content; there is no flag. Everything
inside reckons from it, so the code stands; what does not is every gate of
part 1, `FREIGHT_FROM`, `BUILT_YEAR0`, the university's table and the years in
the data. A world that counts from the year 3000 would begin every rule after
1900 at its first month.

## The cheapest generalisations

In order of the most removed for the least code:

1. **One year a world turns modern**, or better each gate keyed to an idea as
   `lorry.from_motor` is: removes part 1 and most of the start year's trouble.
   This is step 4's work.
2. **Roles the content declares** in place of names in code: the land's
   capital, what a track is laid with, what a road is made of, which need is
   food and which implements, the five ideas as optional, the works of the first
   year as data, and the news's groups skipping names that are not there. About
   forty places in fifteen files.
3. **Land uses from the count of sectors**, and the sectors' own flag for a mine
   in place of places 5 and 6.
4. **Files for the tables** (done here for tasks and abroad), and `--content`
   given the tasks and the machines as the game's content is.
5. **Long runs**: dead works' slots used again, years in the record counted from
   the start in two bytes, and the game's last year from the content. Then a
   still world sets money's growth, the towns' thickening and the machines' ramp
   to nothing.
6. **The university's table and the growth abroad as data.**
