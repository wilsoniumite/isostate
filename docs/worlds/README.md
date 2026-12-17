# Other worlds

Begun 8 December 2026. Stella's aim: stretch the simulation with worlds that
are not ours, a steampunk world and a Tolkien-style agrarian one to begin
with, run them, and see where the simulation breaks or runs hard against one
of its limits. What that teaches about the core goes into the core soon,
before the branches drift apart; the worlds themselves stay here to play with.

Ideas make most of our history's change over time, and the ground most of its
change over place. The two first worlds test those two from opposite ends:

- **Steampunk** is our history of ideas rewritten: coal and steam are never
  displaced, and machines of brass and steam come early. It asks whether
  another history of ideas can be written as data.
- **The agrarian world** is a history of ideas emptied: few or none, maybe
  lost ones, so change over time must come from people, war and catastrophe.
  Its base is ours before 1750, peasants and fields, with pockets of the
  fantastic held in check, and the seams between the two are where its stories
  are.

## What a world is

A folder `data/worlds/NAME/` with a `params.toml` laid over the game's rules
(`--params`), and the files that names. Run from the repository's root:

```bash
isostate-core sweep --seeds gate --rules game --families 6 --end-year 2050 \
    --params data/worlds/steampunk/params.toml --out runs/worlds/steampunk --compare runs/game
```

`--compare` sets it beside a sweep of the game on the same regions. The worlds
are read like any change to the rules: by measuring the regions, not by reading
the code.

A world may say, in its `params.toml`:

| parameter | what it does |
|---|---|
| `tree.leave_out` | goods, sectors, methods and ideas of the tree's stages 1 and on, by name, left out as if of a stage never laid: whatever names a good left out is dropped without complaint, and the works that make it go with it. `["electricity", "electricals", "oil", "fertiliser"]` is a world where power never came. |
| `tree.world` | a file in the form of `data/content.toml` laid over the tree once it is laid, by the same rules: an entry the tree has by name changes only the keys it writes, a new name is added (a name left out too). A world's differences and nothing else. |
| `tasks.file` | the machines for tasks, a file in the form of `data/tasks.toml` read in place of the one built in |
| `abroad.file` | the years abroad knows each idea, a file in the form of `data/abroad.toml` read in place of the one built in; read only while ideas come by sea |
| `tree.file` | (older) the tree's stages 1 and on, read whole in place of those built in |
| anything else | any parameter of the game, as in any `--params` file |

All four new ones are left out of a run's `params.json` while empty, so a run
without them is the run it was. A file named is read as the run begins; a
mistyped name to leave out, or a file that is not there, is refused by name,
and so is a setting that would do nothing: `tree.leave_out` or `tree.world`
with `tree.stage` at 0, and `tasks.file` on a content with no table of tasks.
`tests/worlds.rs` holds all of it, and reads every world kept here whole, so a
world that the game's content has outgrown fails there first.

What a world cannot yet change is in [inventory.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/worlds/inventory.md): the
rules that begin in a year of our calendar, the names the code needs, seven
sectors exactly, and the limits of a long run.

## A different machine on the same land

A `[[improvement]]` in the file named by `tree.world` replaces
the complete line of that name. It keeps its place in the list.
An unfamiliar name adds a line. To try a different implement on the
game's farms, use the existing name `"farm machinery"`. Giving the
implement a new name would leave both machines asking for supplies.

For example, here is a trial with a fixed four per cent gain and a
small order of machinery for each unit of output. Both numbers are
for testing the reader.

```toml
[[improvement]]
name = "farm machinery"
known_by = "farm_machinery"
lift = { farm = 0.04 }
buys = { machinery = 0.0003 }
adds = true
```

With no `rides` the gain stays at four per cent even when other
machines improve. The town must know the idea. Its farmers order
machinery when the extra crop pays for it. The gain comes from
what stands on the farms, so a short delivery matters.

Write the line in full, including its sectors, the idea and any
goods it buys. Goods and ideas can come from the same world file.
The reader checks those names after laying the tree, refuses repeated
names and checks that no sector needs more than four places for
machines and improvements. A missing good or idea in an explicit line
is an error. A line inherited from the game can still fall away when
a world leaves its good out. See [the land's machines](../rules/machines.md).

## The worlds

- [steampunk.md](steampunk.md): coal and steam forever, with the steam wagon,
  the line shaft, clockwork automata and the difference and analytical engines.
- [still.md](still.md): the region of 1750 with nothing that comes by ideas or
  the calendar; the agrarian world's base.
- [matter.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/worlds/matter.md): today's goods, sectors and methods as the matter
  model writes them for 1750, compiled into the core's keys.
- The agrarian world: not begun.
- [joint](../rules/joint.md), "The trial": the game with the gasworks' coke un-netted and mutton from the
  pasture, played under the rule for goods made together (`joint.enabled`), which it turns on.

[long-runs.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/worlds/long-runs.md) holds the thousand-year runs, and
[for-the-core.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/worlds/for-the-core.md) what the worlds ask of the core.

## What the worlds have found

Each finding says what was run, and the numbers.

**A world without the twentieth century's ideas dies out by the calendar** (8
December). `--set tree.stage=1`, the tree as it was in 1900, played to 2050 on
the gate's eight regions beside the game. Schooling still rises to 12.4 years
and births still fall to 1.76 children a woman, as in the game, since the
schools acts begin in 1900 by the calendar (`state.book_from`) and the years of
school cut births. But life at birth stays at 48 against the game's 73.5,
since medicine is three ideas this tree does not have. Deaths run at 27.8 a
thousand against births of 11.4, the people halve about every forty years, and
the region holds 152 thousand in 2050 against the game's 527 thousand, lower
on all eight. It is the demographic transition's half that comes by the
calendar without the half that comes by ideas: the first of the gates in
inventory.md's part 1 a world has run into. With the acts held back past the
end (`state.book_from=2100`) schooling stays near 6 years, children a woman at
2.9, and the people hold at about 600 thousand from 1950 to 2050, births and
deaths near level: the gate is the cause. [steampunk.md](steampunk.md),
probe 1.

**A world whose ideas run out comes to rest** (8 December). The game with
electricity, electrical goods, oil and fertiliser left out is the game to 1950,
then stops growing: the chained real wage is 16.4 times 1750's in 2000 and
16.3 in 2050, where the game's goes on to 22.6, and there are a third fewer
works. Nothing breaks. [steampunk.md](steampunk.md), probe 2.

**The steam world runs whole as data, and is richer than ours** (8 December).
No line of code is the steam world's: three files and a `params.toml`. The books
balance, no price binds, and the chained real wage is 18.2 times 1750's in 1950
against the game's 12.1, higher on all eight regions: the difference and
analytical engines and clockwork automata take the clerks' and the works'
tasks some seventy years before the game's electric machines do. The traction engine
and the steam wagon, at the wages of the 1870s, take almost nothing.
[steampunk.md](steampunk.md), probe 3.

**A thousand years break nothing, and empty the game's region** (8 December).
The game and the steam world from 1750 to 2750, regions 7 and 22: no run fails,
and the works' table and the books hold. From 2050 the people fall 0.6 per cent
a year for seven hundred years, to a sixtieth of their peak, with children a
woman, schooling and life at birth unmoving: the rules have no restoring force
on the people once births are below replacement. [long-runs.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/worlds/long-runs.md).

**A still world stands still for a thousand years, and fills the works' table**
(8 December). The still world on four regions to 2750: the people grow ever
more slowly, from 135 to between 158 and 230 thousand, with four children a
woman and life at birth near 33; the real wage and the share in towns barely
move. But its works die and are founded for ever, and their places are never
given back: up to 23,200 of 60,000 in a thousand years, full in some 2,600.
[long-runs.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/worlds/long-runs.md), [still.md](still.md).
