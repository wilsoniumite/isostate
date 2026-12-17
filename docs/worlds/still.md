# A still world

Begun 8 December 2026 (README.md here says what a world is). The region of
1750 with nothing that comes by ideas or by the calendar: peasants, fields,
markets and carts, the people's births and deaths, and the families. It is the
base the agrarian world is to be built on, and a test of whether the
simulation, with nothing pushing it, stands still.

## The file

`data/worlds/still/params.toml`, laid over the game's rules, and since 11 December 2026 an empty book of
acts beside it, `data/worlds/still/book.toml`, which its params name as `state.book_file`.

- `discovery_rate = 0`: no idea and no method is ever found.
- `tasks.enabled = false`: no machines for tasks (the hoist is found on
  machinery made, not by the hazard, so the hazard alone would not stop it).
- `money.growth = 0`: money does not grow its 1.75 per cent a year.
- `urban_density_growth = 0` and `towns.d_old_growth = 0`: the towns do not
  thicken by the year.
- Ten gates of the calendar set to the year 100000: the schools and pension
  acts (`state.book_from`), the city's rules (`city.from`), room counted by what
  is built (`ground.from`), tastes that move (`engel.lean_from`), the machines'
  ramp (`machines.ramp_from`), the station's charge and the roads' wear
  (`haulage.handling_from`, `wear_from`), roads kept (`lorry.keep_from`), plant
  over a year (`pace.from`) and the trunk roads (`highways.trunk_from`).
- **The book of acts holds under either book.** Under the default book its acts wait for
  `state.book_from`. Under history's book (`state.book = "history"`, docs/rules/state.md), which reads
  neither that year nor `lorry.keep_from` nor `highways.trunk_from`, the world's own book is read in
  place of history's: it has no line for either start, so no act is met, the book founds no
  university, and made roads are never kept by an act. Trunk roads have no year under history's book:
  the treasury puts one in hand wherever it pays. The world is played under the default book, as the
  game's rules have it.

One rule of the calendar is left: carting's cost in coin rides on the cost of
living from 1900 (`longrun.freight_from`). In a world whose money does not grow
that changes little, and it is the better rule for a long one: held at the coin
of 1750 while prices fall, carting would grow dearer for a thousand years. The
university's table needs the schools acts and adds nothing: schooling stays at
two years throughout.

## What was run

Regions 7, 22, 6 and 11, 1750 to 2750, under the game's rules with six
families ([long-runs.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/worlds/long-runs.md), "The still world").

The people hold: they grow a little and ever more slowly, from 135 thousand to
between 158 and 230 thousand in a thousand years, with four children a woman,
life at birth near 33, births and deaths near 31 a thousand, the real wage
near 1.2 times 1750's, food half of what is spent and three in ten in towns.
Nothing new is ever built. It runs into the works' table first: a still region
founds and loses works for ever, and fills the table's 60,000 places in some
2,600 years.

## For the agrarian world

What this base has, and what it lacks, for a Tolkien-style world:

- It has a stationary peasantry and its markets, what looks like a check on
  the people by food and the wage (not yet tried), and towns that grow in
  number as the land fills.
- It has no change over time. Over a thousand years each century is the one
  before with a few more people. What changes a world like this is war,
  plague and lost knowledge. The core has bad harvests and the dearths they
  bring, and none of the rest yet.
- Its families are lords only in name: they own works and land and pass them
  on, but they rule nothing.
