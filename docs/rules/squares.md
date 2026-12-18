# Squares: where in its cell each built thing stands

The books say how much of a 2 km cell is works, pits and town; this keeps where each stands, in squares of 125 m.

It only watches. The code is `squares.rs`, on in the game (`squares.enabled`). `squares::open` runs as the run opens (`sim::start_from`) and `close_year` at each year's end, after every rule that changes the books (`sim::end_year`). The book is `State::sq`.

## How it works

Every cell with something built has a `Table` of 16 by 16 squares, square `k = qy * 16 + qx`. Each square has one `Tenant` (a works; a town's house blocks, park or open ground; a pit; derelict ground), the year taken, a `face` (bearing to the nearest way, 256ths of a turn, 0 east) and a `floor`. A new table reads each square's ground once (`new_table`): water, wetness, `ground_cost`, distance to water. A way takes no square.

`allot`, once a year, reckons differences and never lays out afresh:

1. **Targets.** A works wants `works::land_held` times 256 squares (`works_targets`), shared out on its cell by largest remainders, holders first (`share_out`). It keeps what it holds while its ground is `keep` of it (`keep_squares`). A pit wants `mine_surface` times 256, within what the works leave (`pit_targets`).
2. **Given back.** A tenant over its target gives back the squares it took last. A closed works leaves derelict ground where the books call the cell derelict, nothing otherwise.
3. **Taken** (`grow`). Works wanting most first, then pits. A first square goes in the smallest free piece that fits, kept apart from other works; later ones beside its own (`beside_score`). Hemmed in, a works takes an annex, the nearest free square. Town ground gives way, a park at cost 1, houses at 3 (`displace`).
4. **Town ground.** On a town cell (`town_ground`, `urban`) every square no works or pit holds is the town's. Park and house blocks are `ground::park_of` and `ground::built_share` of its *dry* squares, never fewer blocks than the floor let needs (`town_split`). Over, the newest go back to open ground; under, they take the best open squares by `score`.
5. A cell with nothing built gives up its table.

The opening dates squares by `f_born`, `town_built`, `mine_opened`.

**Where a square goes** (`score`). The cell's ways (`frame`) are the kept courses near it ([courses.md](courses.md)), or else half-links to each roaded neighbour's meeting place. The town's middle is its first cell's meeting place. A hash of the place breaks ties.

### Floor in the blocks

A works of the street (`works::in_blocks`: shops, offices, care, builders) on a town's cell holds no square (`floored`). Its ground becomes eighths of house-block floor (`Table::floor`: use in the high four bits, `FLOOR_USES`, eighths in the low four). `let_floor` gives offices, care and builders whole blocks first, then shops two eighths (`SHOP_EIGHTHS`) of the best blocks for a shop.

## Its numbers

| name | value | what it does | where it comes from |
|---|---|---|---|
| `SIDE`, `METRES` | 16, 125 m | squares a side, a square's width | picked by hand |
| `keep` | 0.7 | a works keeps its squares while its ground is this share | picked by hand |
| `score`, a square from the way | shop 0.3, houses 0.25, works 0.2, pit 0.05 | pull to the way | picked by hand |
| `score`, from the middle | shop 0.15, houses 0.12 toward; works, pits 0.06 away | to 24 squares | picked by hand |
| mill | 0.35 a square, to 16 | toward water | picked by hand |
| `ground_cost` | `(grade / 0.083)²` to 25; +0.6 flood plain, +2.5 marsh | houses ×1.5, pits ×0.5 | picked by hand |
| `FRONTAGE`, `YARD_REACH` | 1, 3 squares | houses and shops on a course first | picked by hand |

## In the record

`tell` writes each year's changes, by `Change::at` (cell × 256 + square). `record::squares_snapshot` keeps them as `sq_log`/`sq_first` (bytes: `encode_year`), with the holdings' log `sq_hold`/`sq_hold_first` (`encode_holds`). `live::live_squares` hands a live game the same list, or the whole book if it missed a year. The header gives `layout` 3; readers take `LOG_READS` (2, 3).

The viewer reads `sq_log` into `Squares` (`replay.rs`), each year when first asked (`cell`, `year`); a live game adds years (`take_year`). It draws them only in the debug plan (`ISOSTATE_PLAN_SQUARES`, `plan.rs`) and ignores `sq_hold`. The one reader in the core is `rail_course::rail_town`, which prices only house blocks and parks as town ground.

## What must stay true

- **The economy is the same on or off**: months, news, and the record but its squares' logs (`tests/squares.rs`, `nothing_moves_with_the_switch`).
- **No chance.** Placing reads a hash, never the run's streams.
- **`squares::check`, every year:** works and pits hold their ground within a square; town ground is the cell less them; blocks and park match their counts; one tenant a square; only annexed holdings in pieces; derelict ground only on derelict cells; a square that keeps its tenant keeps its year, and a works its first square.
- **The replay and a live game hold the same squares** (`tests/squares.rs`), because both take one list.
- **Houses and parks go on dry ground.** The books count a coastal cell whole; on all squares, towns built in the sea.
- **Saves keep the squares** with the rest of the state (`state_file.rs`; `tests/squares.rs`).

## What is wrong with it

- **Slabs.** A method with no ground in the content takes 2,000 m² a hand (`works::by_method`), so a large town's middle becomes a slab of works.
- **Annexes.** Crowded cells split works; none crosses its cell's edge.
- **Stars.** Without courses, blocks follow the eight half-links.
- **Parks in specks** on the poorest squares, not one piece.
- **Works and pits may stand under water.**
- **Old cells are solid**: house blocks fill all dry ground, with no lanes or yards.
- **Once a year**, and no year of rebuilding.
- `works_want` matches "mill" in the method's name, so the Matter content's `millwright` is drawn to water.

What replaces it on [ROADMAP.md](../ROADMAP.md): **W7 and W8**, a works' site drawn from its steps ([works.md](../designs/works.md)), and **the look of the later centuries**.
