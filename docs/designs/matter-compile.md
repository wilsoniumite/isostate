# The compile: what matter writes into the game's content, and what stays by hand

The compile turns matter's rows, plant bills and know-how into content the core can play. This page says what it writes today, part by part, what stays by hand, and where the 300 goods the game plays actually came from. The road for it is [goods.md](goods.md): piece 1 (one command writing everything in `data/matter/`), piece 2 (names from matter's keys) and piece 3 (the compile refuses what is false). Where this page and goods.md disagree, goods.md is right.

## What the core reads

All built into the binary with `include_str!`:

| file | what it holds | read by |
|---|---|---|
| `data/content.toml` | the tree: the old 30 goods, their methods and ideas, stages 0 to 6, the needs and heat | `content::DEFAULT_CONTENT_TOML`, laid by `tree::lay_all` |
| `data/matter/content.toml` | the Matter world: 300 goods, 8 land sectors and 307 methods, laid over the tree by name | `tree::content`, when the game's rules are played |
| `data/matter/tasks.toml`, `data/matter/market_tasks.toml` | the classes of task for every method, in place of `data/tasks.toml` | the same |
| `data/matter/groups.toml` | the goods' groups on the Markets screen | `goods_groups::lay_matter` |
| `data/abroad.toml`, `data/abroad_history.toml`, `data/ports.toml`, `data/book.toml` | years abroad, ports, the book | `abroad.rs`, `ports.rs`, `purse.rs` |

The Matter world is laid only when the run is at the game's stage with `tree.causes` on and no `tree.file`, `tree.world` or `tree.leave_out` (the `matter` flag in `tree::content`). Otherwise the content is the tree's own 30 goods, which is what `params::test_params` and most core tests play.

## Where the 300 goods came from

Three sources, as goods.md says. Only the first is a command in the repository.

1. **30 goods from the compile.** The first 30 lines of `[meta] goods` in `data/matter/content.toml` re-key the tree's goods by name, with prices "by the cards' recursion" and weights from `unit_t`. They were written by the compile and then mended by hand: the farm bills split meat and milk from grain, so grain is cereal alone ([data/matter/README.md](../../data/matter/README.md), "Farm bills"). The grain line in `data/worlds/matter/content.toml`, which the compile writes, no longer matches the game's.
2. **6 goods from a trial beside it:** lump coke, firebrick, wrought iron (`bar_iron`), crushed limestone, calcium carbonate and laundry soap (`hard_soap`). Each is a file in `crates/isostate-matter/data/trades/` given to the compile with `--trades` (below, "Trials the compile can write").
3. **264 goods from an export.** Every good named `m` and a number, the hay meadow and the methods named `craft_` and a number. `data/matter/markets.csv` records each one's matter key, row, method, matter units in a load, need and opening assumptions. The first recipe was the catalogue's cheapest available process in a sampled decade (`examples/catalogue.rs`); inputs with no market were folded into their buyers. The export's scripts were never in git; only the task shares have one, `python tools/market_tasks.py` (`--check` compares).

So no command wrote `data/matter/content.toml` until 18 December 2026. Now `cargo run -p isostate-matter -- compile` (`src/export.rs`) writes every file of `data/matter/`: the compile's part as below, with the foundry's trades, plant trials and fixed bills named in `crates/isostate-matter/data/choices.toml`, then every further good from matter, named by matter's key, with its weight, plant bill and price from matter at the game's wage. The export refuses what is false (goods.md, piece 3); [goods-choices.md](goods-choices.md) lists every number chosen. The rest of this page describes the compile's part.

## What the compile writes today

```text
cargo run --profile work -p isostate-matter --example compile -- --out data/worlds/matter
```

The crate has no `compile` command yet; this example (`examples/compile.rs`), run from the repository's root, reads:

- `data/content.toml` and `data/tasks.toml`, the tree it re-keys (`compile::read_game`; `machines_content` is copied there so the cards start from what a run plays);
- `crates/isostate-matter/data/hand.toml`, the hand file (`compile::read_hand`);
- `crates/isostate-matter/data/diet.toml`, the staple diet (`compile::read_diet`);
- `crates/isostate-matter/data/opening.toml`, opening sales a head, measured by `crates/isostate-core/examples/opening_sales.rs` on a provisional world (the two share `compile/fingerprint.rs`, so a table measured on another world is refused).

It writes four files into `--out` (`compile::compile_with_opening`): `params.toml`, `content.toml` (the overlay of 30 goods, 7 sectors and 51 methods), `tasks.toml` (one kind for each method) and `sidecar.toml`. The world is a pure function of these inputs. `tests/compile.rs` holds that the same inputs give the same bytes twice, and, run with `--ignored`, that `data/worlds/matter/` is what the compile writes now.

Nothing the game plays reads `data/worlds/matter/`. It is a comparison world: `cargo run -p isostate-core --release -- run --params data/worlds/matter/params.toml` plays it.

## Part by part

What the compile writes for each part of the content, and what it takes by hand.

### Goods

- `weight` is the good's `unit_t` over grain's 0.0181 t ([units.md](units.md)), to two figures. A good with `no_mass` keeps the tree's weight.
- `price` is the base price, by `compile::recursion`: each method's full cost at its card, with the wage, the margin and the charge for plant, run to a fixed point over the cards. The rule is `--prices compiled` (the large-works limit at the method's first skill), `usual` (at its usual size) or `today` (the tree's own prices, by name). A delivered `import_price` in the hand file fixes a good's price without supplying it.
- `stock0` is twice the measured opening sales a head, so a town opens with two months on its shelves.
- Labels, colours and decay are the tree's, by name.

### Land sectors

`compile::land_card` writes each sector's `alpha` as the site's share of cost at matter's rents, and `A` from matter's hours at the face, set against the medians the hand file's `[measured.*]` parts give for the game's own 1750. Where the hand file gives `delivered_h_t` (only timber), that value starts the price. The forest's standing stock is written as `forest_capacity` in `params.toml`.

### Food

Grain in the old tree is all food, so the compile costs a unit of grain as a basket: `diet.toml` gives what Britain ate by period, in calories a head a day by food, with its sources, and `[basket.staple]` the foods of 1750 as matter's rows. The farm's card is the whole basket's (`[good.grain]` in the hand file, `diet = "staple"`).

The game no longer plays this. In `data/matter/content.toml` meat (`m1698`), milk (`m1699`) and preserved meat (`m1705`) have their own markets, the farm grows cereal alone from the wheat card, and hay comes from the meadow. The core names those three goods in `preview_meals.rs`.

### Methods

`compile::method_card` takes the row the hand file names in `[method.NAME]` and folds into it every input that is not one of the world's goods, by the row the hand file names or else the cheapest by matter's cost recursion (`Folder`). The card is written for a new works of its usual size at the skill it is found with, so that the core's size and skill factors give back matter's numbers there:

- labour in worker-months: matter's hours over 208, times `A0 / 1.8` (`compile::labour_at_usual_size`);
- inputs: matter's times `A0^0.35 / 1.1`, unless the method has `fixed_inputs`, when they are written as they stand and the core does not bend them;
- heat as a named fuel where the hand file says `heat_as`, else in units of the tree's heat;
- `capital` from matter's plant bill, in loads a unit of monthly capacity.

Seven methods are kept whole by hand (`keep`): services, the brewhouse, the steam brewery, the emporium, oil from coal, the offices and the care homes. Matter has no fermentation, no shop or office work and no coal-to-oil row.

### Tasks

`tasks.toml` gives each method a kind of its own, with shares from matter's hours by class at 1750 (`tasks::split`). Kept methods keep their kind's shares. The classes, their spread and every machine for tasks are copied from `data/tasks.toml` as text.

### What the compile does not write

Ideas and their thresholds, the needs and their shares, how much of each need a good serves, prices abroad and words all stay as the tree has them. For the 264 export goods these were written by the export: opening prices, plant sizes, household service values and discovery thresholds are first estimates (data/matter/README.md says so).

## What stays by hand

The hand file, `crates/isostate-matter/data/hand.toml`, is the one place for choices the compile cannot read from matter. Every number in it is chosen. Its parts:

`[chosen]` (the few values the rules need, each with its reason), `[good.NAME]` (matter's counterpart of each of the tree's 30 goods), `[method.NAME]` (matter's row for each of the 51 methods, or `keep` and why), `[sector.NAME]` and `[measured.NAME]` (the game's own 1750, with the command that measured it). Its header explains each key.

Also by hand today: the needs, services, care and beer; the five classes of task and how far machines go in each; the words. For the 264 export goods every choice is by hand and none is written down; goods.md piece 1 asks that they go into one file with their reasons.

## The two outputs

### An overlay in today's keys

`content.toml` is laid over the tree by name through `tree.world`, in keys the core reads. Its traps, which a builder of piece 1 meets again:

- A world's entries are laid at stages 1 to `tree.stage`; an entry that says `stage = 0` is skipped without a word. The overlay writes no stage.
- `tree.leave_out` takes names of stages 1 and on only. Stage 0's goods and methods stay.
- A world that gives `tasks.file` gives the whole table. A method no kind names has no classes, and no machine ever touches it, without a word.

### A sidecar of what those keys cannot hold

`sidecar.toml`, beside the overlay, is read by nothing in a run. Each line names an entry, what matter says of it, and the core piece whose key would take it (`compile.rs`, the part that writes `sidecar.toml`). Today's file has about 150 lines, most of them deposits (64), heat bands (28) and plants' life and least size (22).

Some keys it waits for have since come to the core: a method's and a sector's `outputs`, and an idea's parents (`needs`), both in `tree.rs`. An idea's source and a method's heat band still have none. Deposits as content is [goods.md](goods.md), piece 4.

## Trials the compile can write

Flags of the example add or change a part and write a world to compare, each in its own folder with its own opening sales (`opening_sales`, then `--opening FILE`). `isostate-core run --params DIR/params.toml` plays one; `report` plays only the game's own rules.

### Adding a trade

`--trades FILE` adds a `[[trade]]`: a new good with its maker, cut out of the works that used to make it inside. `--fold GOOD` or `--keep-folded` makes the comparison world where buyers still do the step themselves. The six trade goods of the game came this way. `separate_from` takes one good out of an old market (wrought iron out of `iron`), sold by the same weight.

### Learning a further method

A `[[technique]]` adds a method to an existing trade (the spinning mule to cloth). It is found by `experience`, the good made in so many years of the warm-up's rate, or by `loads`, a cumulative amount at which the yearly chance reaches half its maximum. Set exactly one. `needs` lists parents. If nothing was made in the warm-up, `experience` gives a threshold of 10¹⁸, never reached; `loads` avoids that.

### A trade that starts with an invention

A `[[trade]]` with `needs` starts unknown and is found once its last parent is known. Laundry soap (`trades/hard_soap.toml`) is the example; it adds one row to matter's menu (`soap::add`), and its pan and sources are in `crates/isostate-matter/data/soap.toml`. `wares = { value = 1.3, shop_when_known = true }` lets households buy it once it is known ([rules/tree.md](../rules/tree.md)). For how much soap a household wants, one source was read: a household budget of 1852 allowed three pence a week for soap for five people, 2.18% of the total with rent (Dubber 1997, page 168 of the PDF at https://radar.brookes.ac.uk/radar/file/e6330d00-0efd-0710-c9fe-92f7f2b2900e/1/dubber1997making.pdf).

### Keeping the ingredients fixed

`--fixed-inputs METHOD` writes the bill's quantities as they stand, and the core's rule for a works takes them at any size and skill ([rules/works.md](../rules/works.md)). Heat, labour and plant keep their usual rules. The compile refuses it for a bill split by value, with dropped inputs, with `heat_as`, for a kept method or one with no material input.

### Trying a different bill for the same works

`--plant-bill FILE` gives a `[[plant_bill]]`: the kilograms of each material in the building and its equipment, and the kilograms of product a year. The loads a unit of monthly capacity are each material's mass over its load, times twelve loads of product over the annual capacity. Each method takes one bill; base prices are worked again. The bills in `crates/isostate-matter/data/plant_trials/` put a lower cost on the first buildings: `clay_shaft`, `brick_clamp`, `dry_stack`, `stone_mill`, `field_kiln`, `hand_breaking`, `spinning`. Each file names its sources in its comments (the Elba reconstruction, Benvenuti and others 2016, for the shaft; Boulnois's handbook for the hammers).

### The first cast iron

On the dearer bills of later works a region's first works could not be built (a smithy needs bricks, a bloomery a rolling mill's equipment). In the trials the shaft, clamp, dry stack, stone mill and field kiln together let a region make its first cast iron with no inherited iron, ore or lime. `tests/compile.rs`, `the_first_cast_can_buy_its_stack_and_kilns_without_castings_or_machinery`, holds that they need no castings or machinery.

### Repairing a shaft between firings

`renewal_kg_per_kg` on a plant bill is the material worn away a kilogram of product, bought with the ore. It needs `--fixed-inputs` for the method, so that skill cannot wear away less clay than anyone estimated. `plant_trials/renewed_shaft.toml` is the example.

## What must stay true

- The compile is a pure function of its files: the same inputs give the same bytes, and the world in the repository is what it writes.
- A card is written for one size and one skill. The core's factors bend materials too, so mass holds there and at no other size, unless `fixed_inputs`.
- A threshold made of the warm-up's rate is never reached for a good nobody made in the warm-up. A busy new trade can then wait a century for nothing.
- Matter's rows take air and water free. A check that a good weighs no more than its inputs must count them ([units.md](units.md)).
- The core finds goods by name: about 33 calls of `Content::gi` in 13 files stop a run if the name is missing (stone, rails, timber most often), and `preview_meals.rs` names three row numbers. Piece 2's names must keep these.

## Where things are

`crates/isostate-matter/src/compile.rs` and `src/compile/`; its examples and `tests/compile.rs`; its `data/` folder. The game's world in `data/matter/`, the compiled one in `data/worlds/matter/`. [goods.md](goods.md), the road; [units.md](units.md); [matter.md](matter.md); [core-interfaces.md](core-interfaces.md).
