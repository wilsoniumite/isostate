# Who moves: a new town's people, traced

Not built: a trace and what it would take. The tool is
`crates/isostate-core/examples/town_lump.rs` (it changes no rule):

```bash
cargo run --profile work -p isostate-core --example town_lump -- 7 half 1900 [watch=NAME,...]
```

Each year it splits every town's change of people into what came with
cells that changed market (`peopling::move_with_cells`), what the migration
rule moved (`people::migration`, read from `st.migration_flow`), and the rest
(births, deaths, ships); it lists each founding with the town at 1, 2, 5 and
10 years, and follows named towns month by month.

## The town of 123,000 (21 December 2026)

On main as it stood at d27d1e04 (the butterfly's history, planet 7, the
half start, untouched): **Ormbourne is founded in 1817 on a district of 156
cells holding 109,580 people**, 6.7% of the region, and in its first played
year migration brings 11,335 more (10.3%) and births 3,771: 124,686 in
January 1819. The people are written once a year, so month by month they
stand still while the wage and the living move:

| Month | People (market area) | Townsfolk | Wage | Living, year so far |
|---|---|---|---|---|
| 1818-01 | 109,580 | 6,575 | 2.43 | 5.33 |
| 1818-06 | 109,580 | 6,575 | 4.59 | 7.01 |
| 1818-12 | 109,580 | 6,575 | 3.42 | 7.30 |
| 1819-01 | 124,686 | 19,208 | 2.45 | 5.52 |
| 1819-12 | 124,686 | 19,208 | 2.93 | 5.19 |
| 1820-01 | 122,549 | 25,401 | 2.93 | 4.66 |

So 88% of the 124,686 are a count: the people of the cells that now
trade through Ormbourne, who did not move. The town on its own ground (the
townsfolk, `st.urban_pop`) was 6,575 at its founding and 19,208 a year on.
The rest is the migration rule.

## Three causes, all general

On today's main, planet 7's half start to 1900: 30 foundings (table below)
and 257 town-years in which a town gained more than a tenth of its people.

1. **The founding relabels a district** (`peopling::found_towns`, then
   `move_with_cells`, peopling.rs 657 to 756). Each founding year 0.7% to
   5.3% of the region changes market (median 1.7%). The district's people
   are the new town's from the day; the News says so in its own words
   ("Kelthorpe grows up among them"). Nobody moves.
2. **Later relabels, sometimes huge.** `move_with_cells` runs every year and
   nothing but the 95% a town keeps bounds it: `donor_max` and `donor_rest`
   bind only at a founding. A catchment is the cheapest path to a market
   (`land::update_transport`, `tr::catchments`), so a quay, a canal or a
   berth's charge can hand a whole coast over. Elmdelf, founded 1808 with
   27,555, took 2,902 cells and 152,470 people from Melness in 1812, the year
   it built a quay and three canals opened; Granness took 148,128 in 1879,
   Woodbank 74,293 in 1865. Of the 257 big gains, 38 were led by cells
   (835,000 people in all).
3. **Migration at its cap, year after year.** In 219 of the 257, migration
   led: a young town takes in about a tenth of its people a year, for five to
   ten years (Garthorpe +12% to +13% each year 1761 to 1765; Brackhurst
   +13.5%, +15.6%, +11% from 1818). The weight is the living's gain,
   `max(0, y_j / y_i − 1)` (people.rs 88), and a young farm or coal district
   lives at 7.5 to 8.8 to its senders' 5 to 6.5, so the flow is cut only by
   `limit_arrivals` at `arrivals_max` = 0.1 (peopling.rs 252). 1.55 million
   people moved this way in those town-years.

People who move are housed by nothing: before 1900 a town's ground grows to
fit its people (`towns.rs`, a free cell taken whenever the room is
outgrown), the labour market clears at the wage (there is no count of
people without work), and the watched new towns hardly went hungry
(Elmdelf, Brackhurst and Ormbourne in their first years: a worst dearth of
0.07, in Elmdelf's December 1811, and nothing else).

## Foundings on today's main, planet 7, half start

People of the market area (townsfolk) in January after the founding year
(the district itself), and after 2, 5 and 10 years; the share of the region
that changed market in the founding year.

| Founded | Town | Kind | Changed market | 1 | 2 | 5 | 10 |
|---|---|---|---|---|---|---|---|
| 1750 | Kelthorpe | stone | 3.0% | 24,226 (1,454) | 28,855 | 41,978 | 41,726 (4,579) |
| 1758 | Garthorpe | coal | 2.7% | 27,991 (1,679) | 32,510 | 47,333 | 79,590 (4,792) |
| 1766 | Greybrook | stone | 3.7% | 40,700 (2,442) | 46,287 | 66,358 | 61,202 (7,338) |
| 1769 | Dunworth | farm | 3.7% | 41,836 (2,510) | 49,198 | 71,472 | 81,972 (4,911) |
| 1777 | Cardale | farm | 1.5% | 16,756 (1,005) | 20,619 | 31,159 | 35,838 (2,375) |
| 1784 | Stratborough | coal | 2.5% | 31,253 (1,875) | 35,540 | 51,143 | 56,583 (5,632) |
| 1785 | Skelford | stone | 1.6% | 19,927 (1,196) | 21,902 | 24,575 | 20,644 (2,350) |
| 1788 | Salby | farm | 1.7% | 21,837 (1,310) | 25,897 | 36,974 | 34,354 (2,798) |
| 1794 | Marbury | farm | 1.5% | 20,110 (1,207) | 31,790 | 29,357 | 24,135 (1,908) |
| 1806 | Ormstow | farm | 1.9% | 28,128 (1,688) | 36,462 | 48,621 | 80,346 (4,812) |
| 1808 | Elmdelf | coal | 1.8% | 27,555 (1,653) | 31,609 | 201,083 | 296,958 (16,657) |
| 1814 | Colddelf | farm | 3.0% | 50,032 (3,002) | 58,829 | 81,868 | 139,612 (8,412) |
| 1817 | Brackhurst | farm | 4.2% | 39,877 (2,393) | 45,269 | 60,058 | 58,026 (4,999) |
| 1822 | Fenby | farm | 1.2% | 21,043 (1,263) | 23,967 | 34,371 | 42,424 (5,827) |
| 1825 | Glenton | farm | 2.9% | 52,078 (3,125) | 74,027 | 103,020 | 82,350 (7,980) |
| 1828 | Brightford | farm | 1.6% | 20,650 (1,239) | 28,557 | 46,903 | 75,095 (8,852) |
| 1833 | Skelbank | coal | 2.2% | 30,776 (1,847) | 34,963 | 47,030 | 41,157 (6,822) |
| 1838 | Kenfield | farm | 1.4% | 22,599 (1,356) | 25,803 | 30,607 | 26,406 (6,217) |
| 1843 | Oakbury | coal | 1.9% | 34,334 (2,060) | 38,848 | 61,927 | 91,818 (7,445) |
| 1851 | Bramheath | coal | 1.5% | 29,832 (1,790) | 33,917 | 113,378 | 164,369 (9,723) |
| 1852 | Larkborough | farm | 1.1% | 22,151 (1,329) | 25,370 | 49,204 | 52,346 (6,534) |
| 1858 | Granness | farm | 0.7% | 13,487 (809) | 15,371 | 33,648 | 30,447 (4,182) |
| 1862 | Woodbank | coal | 1.9% | 29,671 (1,780) | 33,843 | 135,802 | 165,375 (10,271) |
| 1866 | Ulfield | farm | 1.1% | 27,016 (1,621) | 29,162 | 39,360 | 63,090 (5,122) |
| 1879 | Tarnfield | farm | 5.3% | 21,165 (1,270) | 21,066 | 30,853 | 27,536 (4,726) |
| 1882 | Ivelford | coal | 1.4% | 44,654 (2,667) | 54,339 | 96,890 | 133,182 (14,276) |
| 1888 | Walstead | farm | 1.2% | 40,593 (2,436) | 45,949 | 51,379 | 42,649 (8,074) |
| 1890 | Torgate | farm | 1.8% | 59,599 (3,576) | 67,225 | 78,865 | 89,812 (8,322) |
| 1891 | Goldbrook | coal | 1.5% | 40,241 (2,414) | 45,792 | 101,711 | |
| 1896 | Kelstow | farm | 1.4% | 46,874 (2,812) | 48,386 | | |

**The ruler** (Wikipedia's pages read on 21 December 2026): Middlesbrough,
founded as a coal port, grew "from 40 people in 1829 to 7,600 by 1851";
San Francisco is given as about 1,000 in 1848 and 25,000 by December 1849,
Chicago as 4,470 in 1840 and 29,963 in 1850 (these two read from a summary
of the page, not its text: check before quoting). The fastest real towns
grew from next to nothing by thousands a year, on their own ground. The
game's townsfolk do much the same (Ormbourne 6,575 to 25,401 in two years
is San Francisco's pace, in a stone town); the market area's +10% a year
for a decade has no ruler, since nobody counts a town's whole countryside
as its people.

## What the panel should say

The inspector already names both counts ("people in its market area" and
"people in the town", the viewer's `measure.rs` 1806). What misleads is the prose that
reads the market area as a town: the News at a founding ("Kelthorpe
founded … its 24,226 people"), the chronicle's town redrawn, and our own
pages (butterfly.md: "Ormbourne holds 123,000 people"). Each should say the
market area's people, or give the townsfolk.

## What limits moving, by its cause (not built)

The relabels are words. The migration is a rule, and its only bound is a
cap. What holds a move in the world, and what the game would need to count
each:

- **A roof first.** A family that moves needs a house; houses take
  builders' hands, timber or brick and ground. The game counts town ground
  (`towns.rs`) and builders' hands for works, but a town's room grows to
  fit its people for free before 1900. Needs: room counted as built before
  1900 too (ground.md's room, which starts in 1900), built by hands and
  materials from the market, with movers housed only in room that stands,
  or crowded into it at a cost in lives (`crowding_term` exists).
- **Work there first.** Migrants follow jobs, not the mean living. Before
  1900 the pull is the town's living over the sender's; after 1900
  `city::pull` reads jobs and new hands. Needs: the pull read from the hands
  works and farms took on (vacancies), so a district whose farms are full
  draws nobody however cheap its bread.
- **Kin and news.** A family moves where others went before, so a flow
  grows from a trickle. Needs: last year's flows on each pair kept (the
  record keeps the largest, `record::year_moves`), and the weight on a pair
  rising with the movers it had.
- **The move costs.** Weeks of pay for the road and the time out of work.
  Needs: the cost of the path between the towns in wages (`town_cost` is
  there), paid out of the movers' purse, so the poorest move least and a
  small gain does not pay.
- **Land for farmers.** Most of the movers into a farm district must farm.
  Needs: the district's free land (`frontier::district_free` exists) to
  bound the farmers it can take, the rest going to its town.

With these the cap (`arrivals_max`) could go. Each is a cause the game half
has already.
