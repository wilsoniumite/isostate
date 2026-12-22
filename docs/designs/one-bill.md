# One bill for everything built

Written on 22 December 2026 by Claude (Opus 5.6). The first of the core systems of 0.11 ([ROADMAP.md](../ROADMAP.md#now-the-core-systems-011)). **This is the first cut:** what a bill looks like, the one place that prices it, and the first piece are settled below, and a builder can start on them. The design in plain words, the other pieces and what each deletes follow on this page.

Stella, 22 December 2026: "What a works is built of is one thing, but like a viaduct should also be using matter's inputs [...] A bridge should be using matter's inputs. The cost of a train or the railway should be using matter's inputs if possible. So many things should be using matter's inputs in a kind of generalized format."

## The idea

**A wall is made as a loaf is made: from goods, heat and hours. The only difference is that it stays where it is made.**

So a thing built has a recipe like any good. Its parts may be other things built: a railway is cuttings, viaducts and track, a viaduct is arches on piers, a pier is brickwork, brickwork is bricks, lime, sand and a mason's hours. A cutting is so many cubic metres dug, and a cubic metre dug is a navvy's hour and a horse's hay, or a tenth of the hour and a millionth of a steam shovel.

- **Matter writes the recipes,** one list, every known way of making each thing, by its size.
- **The game prices them** in one function, at a town's own prices, and takes the cheapest way the town knows.
- **One builder** buys the goods and hires the hours, month by month, for whoever pays.

## For the builders

### The file: `data/matter/built.toml`

Written by the export beside `content.toml` (`cargo run -p isostate-matter -- compile`), never by hand.

```toml
[[built]]
key  = "dig"
unit = "m3"
name = "a cubic metre of earth dug, carried 500 m and placed"

[[built.way]]
way   = "by hand, barrow and cart"
work  = "earthworks and tunnels"          # matter's kind of work: whose hours they are
hours = [1.18]                            # hands' hours for one unit
goods = { grain = [0.0974], grass = [0.237] }   # the horse's feed, in the game's own units

[[built.way]]
way   = "by steam shovel"
needs = ["make_steam_shovel"]             # ideas of the game the town must know
work  = "earthworks and tunnels"
hours = [0.15]
heat  = [0.0009]                          # in the game's unit of heat, bought as the cheapest fuel
goods = { steam_shovel = [0.00000125] }   # its wear: one shovel over all it digs in its life

[[built]]
key  = "brickwork"
unit = "t"
name = "a tonne of brickwork laid"

[[built.way]]
way   = "in lime mortar"
work  = "structures"
life  = 100
hours = [18.7]
goods = { bricks = [27.6], lime = [1.47], min_quartz = [7.73] }

[[built]]
key  = "pier"
unit = "m"
name = "the piers under a metre of line"
size = [10, 20, 30, 50, 70, 100, 150]     # metres tall

[[built.way]]
way   = "solid, of brick"
parts = [ { of = "brickwork", amount = [17.2, 48.5, 97.3, 262, 540, 1230, 3350] } ]

[[built]]
key  = "viaduct"
unit = "m"
name = "a metre of double railway on a viaduct"
size = [10, 20, 30, 50, 70, 100, 150]     # metres tall

[[built.way]]
way   = "on arches of 20 m"
parts = [ { of = "arch", size = [20], amount = [1] },
          { of = "pier", size = [10, 20, 30, 50, 70, 100, 150], amount = [1] } ]
```

The numbers above are my arithmetic on matter's own rules (`templates.rs`, `draught.toml`, the compiled card of brickwork), rounded. The shovel's life, 20,000 hours at 40 cubic metres an hour, and its heat are guesses. The export writes the true ones.

1. **One size.** A thing has at most one measure: a pier its height, a tunnel its cover, an arch its span. What differs otherwise is another thing (`tunnel_rock`, `tunnel_clay`) or a part.
2. **A list has one number for each size, or one number for all.** A list that is shorter than `size` stops where that way stops: past it, it cannot be done so.
3. **Between two sizes** every amount goes straight in the logarithm of both, as matter's `templates::on_grid` does. Under the first size, the first size's amount.
4. **Parts stand before wholes** in the file, so one pass prices everything. A part names the thing, its size and how many of it.
5. **Goods are the game's goods** in the game's units, folded by `compile::Folder` as a method's inputs are. Two kinds of good are folded and never named: what stands where it is made (`mat_brickwork_*`, `mat_ashlar`, `mat_*concrete`, `floor`, `envelope`), and a horse's work, which becomes grain, hay and care by `draught.toml`'s yearly keep (0.57 kg of grain, 1.38 kg of hay and 0.06 h for each megajoule).
6. **A machine is a good among the goods:** the share of it worn out by one unit of the work. No other machine hours are written. This is the link that makes a cheaper digger a cheaper cutting.
7. **`life`** is years until it must be made again. A way with no `life` of its own lasts as its parts last. A cutting lasts for good.
8. **`needs`** are ideas by the game's names. A key of matter's that is no idea of the game yet (`tbm`, `tunnel_shield`) leaves its way out, and the export prints which.
9. **No year, no price and no choice is in the file.**

### The reader: `crates/isostate-core/src/bill.rs`

`Content` gains `built`, read where `tree.rs` lays the matter world. Nothing else in the game may hold an amount, a wage share or a price for something built.

```rust
/// One thing asked for: which, of what size, how many.
pub struct Ask { pub thing: usize, pub size: f64, pub amount: f64 }

/// What it takes: goods by place, heat, hours by matter's kind of work; and what wears out of it in a year.
pub struct Bill { pub goods: Vec<f64>, pub heat: f64, pub hours: Vec<f64>, pub wear: Wear }

/// A town as a builder meets it: a good's price there (infinite where it cannot be had), heat's, an hour's,
/// and what is known.
pub struct Town<'a> { pub price: &'a dyn Fn(usize) -> f64, pub heat: f64, pub wage: f64, pub knows: &'a dyn Fn(usize) -> bool }

pub fn price(b: &Built, town: &Town, thing: usize, size: f64) -> (f64, usize);  // the least money for one, and the way
pub fn bill(b: &Built, town: &Town, asks: &[Ask]) -> Bill;                      // walked down by the ways `price` takes
pub fn money(bill: &Bill, town: &Town) -> f64;                                  // equal to the sum of the prices, to the last bit
```

- The way is chosen at each level by itself, parts first: brick piers may carry iron girders.
- `knows` is the firms' own test (`State::know` over 0.02). A way that needs a good nobody sells there costs infinity and is not taken.
- The caller gives the prices: for a line, each good's price delivered to it (`ways::reckoned_price` over `ways::reach`), the year's mean.
- `wear` is each part's own goods and hours over its life.

### The builder

`ways::Project` is the one builder: goods still to buy (`need`, `order`), hours still to do (`works`, `works_left`), the gang (`ways::take_gangs`, `pay_gang`), the cash and who put it in. The branch `rail-true` gave it the hours and the gang. A bill's goods go into the first and its hours into the second. Heat is bought as coal, wood or charcoal, whichever is cheapest that month.

### Piece 1: the railway's earth, viaducts and tunnels

Its first half needs only main. Its second half stands on `rail-true` (the survey before the money, the gangs), which goes in first. Two builders can do the halves at once, since the form above is exact.

**Matter's half.** `crates/isostate-matter/src/built.rs` writes `dig`, the materials laid (brick, ashlar, concrete, iron, steel, timber), `arch`, `girder`, `pier`, `viaduct` (by height), `lining` and `tunnel` (rock, by cover), out of the rows that `templates.rs` already has. New in matter: the steam shovel's and the excavator's own bodies over their lives, and the horse as rule 5 says.
*Tests:* the file is what the export writes (`export::differ`); every part, good and idea exists; each thing has a way that needs nothing, or says why not; walked at matter's own prices, a viaduct and a tunnel cost what `templates::card` says; the ten works of `data/works.toml` keep their place against history (`tests/card.rs`).

**The game's half.** `bill.rs`, and the railway asks it.
- The finder keeps its shape. Its five numbers (`finder::BuildStep`: `soil`, `deck`, `viaduct`, `tunnel`, `cover`) are read off `bill::price` once a year at the line's home town, over the wage: earth from `dig`, the viaduct's two from its price at 20 and 60 m, the tunnel's two from its price at 50 and 500 m of cover.
- The survey (`rail_course::survey`) adds up what a course asks for, sample by sample, by the whole metre of height. `bill::bill` turns the asks into goods and hours, and the project gets both.
- **Goes in the same commit:** `EARTH_HM`, `DECK_HM`, `VIADUCT_HM`, `TUNNEL_HM`, `COVER_HM`. Their sources move to matter's `works.toml` as rulers, where four of the five already are.

*Tests:* `money` equals the prices; dear bricks turn a viaduct to stone; a town that does not know the steam shovel digs by hand; with the shovel, cheaper iron makes a cheaper cubic metre. Then the quick set and ten years from each start, as the first rule says.

*What it shows:* a line's viaduct in the window with its bill: so many tonnes of brick, so many of lime, so many hands for so many months.
