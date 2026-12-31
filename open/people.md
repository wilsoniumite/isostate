# People and homes

What families earn, eat, buy, learn at the bench, fall ill of; who marries and who moves (`people`).

* **Half of all the hungry lack coin even for bread at the price of bringing it** | `people/shelf.rs` | broken | `iso-run dearth`, last lines of each year, 19 grounds | bread_moves
* **Homes would have eight to fourteen weeks of corn and have two or three** | `people/stores.rs` | broken | `iso-run stores`, planet 7, 24 Dec; not looked at since | one_store
* **A coat fetches 1.6 to 2 times what it costs, and an hour with bought cloth and a needle 4 to 7 times the common wage, though hands stand idle** | `people/making.rs`, `clear`; `works/market_day.rs`; cause not found | broken | planet 7, 1754 to 1756: benches hold 1.6 weeks of coats where 3 are wanted, and linen is short | cloth
* **A want soon met takes more of a purse the dearer it is: with only tea on sale one group meant to drink half of its coin** | `people/purse.rs`, `units`; `facts/people/wants.toml`, drink | broken | planet 7, June 1750 | households
* **The year of work shortens from the first month, 2,668 to 2,577 hours in five years; in life it grew until 1800** | `people/hours.rs`; `people/given.rs`, `TOIL` | broken | small region of planet 7 | households
* **Grown people smoke 8 kilograms of tobacco a year, five times what England did: it is the cheapest pleasure** | `facts/goods/food.toml`, `tobacco` | broken | `iso-run lives` | lives
* **34 to 42 are born a year to 1,000 people, where England had 34: the young marry twice as readily as about 1700** | `people/couples.rs`, `means` | broken | `iso-run lives` | lives; fifty_judge
* **Whoever moves to another town brings nothing to eat; only those who go with their land bring the larder** | `people/passing.rs`:104 | broken | 72 of 81 hungry at Winterham | few_markets; look-towns, new_markets_starve
* **Landlords burn a tonne of lamp oil a head: light is the want that goes on longest, and they save nothing** | `people/purse.rs`, `stops` | broken | 22 of 61 pounds a head, planet 7, 24 December | leaves_its_plan
* **A family is one lot: a carter's wife who spins goes where he goes, and a farmer's daughter in service is of the town only while she lives in** | `people/near.rs` | hard ground | from the report | towns_hold
* **From fleece to coat there are four markets a week apart, so benches wait for stuff** | `people/making.rs` | hard ground | half of their hours in March 1750; lent to other work since | leaves_its_plan; at_the_bench
* **There is no clothier who brings yarn and fetches cloth: hours at home between meals, by trade, are no ware** | `people/working.rs` | not there yet | from the report | own_masters
* **Nobody dies of work by the place: a clay pit kills as many as a deep coal mine** | `facts/people/trades.toml`, `killed`; `people/dying.rs` | not there yet | read in the code | lives
* **Coal that a works burns from its own firm's pit smokes over nobody: only what is bought counts** | `people/lib.rs`, `smoke_of` | not there yet | read in the code | lives
* **The hungry who come by road go straight into labourers' homes: no poorhouse takes them, and no parish has a say** | `people/moving.rs`, `in_need` | not there yet | read in the code | lives
* **Wards for the newborn, serum and midwives have never been seen to lower deaths** | `facts/ideas/health.toml`; `people/cures.rs` | not there yet | no run had the goods they work through | lives
* **Peat and brown coal burn on an open fire only: no stove takes them** | `facts/goods/house.toml`, `room_stove`, `tiled_stove` | not there yet | read in the facts | households
* **What became of a group's children is told by the trade they left home with; where they are now is written nowhere** | `people/group.rs`, `sent_out` | not there yet | read in the code | told_truly
* **Nobody counts which fever killed whom, so all are told together with their names** | `board/pages.rs`, `DIES_OF`; `people/sickness.rs` | not there yet | read in the code | first_evening
* **Hands at a bench are never asked whether a machine would pay them; the card always says too dear** | `people/taking.rs` | not there yet | read in the code | taking_up
* **How much a dear week hurts goes by the part of the purse that a want takes, and corn is only 13 to 20 in 100 here** | `people/stores.rs`, `hurts` | guess | `iso-run stores`, 24 Dec | one_store
* **Women crowd into trades that ask for little strength, and nobody has looked how far that alone presses their pay** | `people/group.rs`, `hers`; `people/given.rs`, `KEPT_DOWN` | guess | not looked at over years | households
* **Eight benches to a group is a bound that decides 2,700 times in a year** | `people/making.rs`, `BENCHES` | guess | first year of small planet 7; about seven are held after three years | leaves_its_plan
* **People sit down in turn to slaughter, silk and lamp oil, find no buyers for months and get up again** | `people/making.rs`, `choose` | small | `iso-run unmade --benches 20`: 20,000 to 80,000 hours a week | at_the_bench
* **Landlords and dealers sit idle: a group of 300 used 200 of 4,500 hours a week** | `people/making.rs`, `look_round` | small | `iso-run follow --who G40 --thinks bench`, planet 7 | at_the_bench
* **A third of all hours at benches is sewing** | `people/making.rs` | small | `iso-run unmade --benches 20`, planet 5 | at_the_bench
* **Whoever pays three tenths more for a year remembers nothing of it: short is less than three quarters** | `judging/keeps.rs`, `Short::week` (`ENOUGH`) | small | read in the code, 28 Dec | one_store
* **A house or a mill that could be sold does not count as something kept for bad times** | `judging/keeps.rs`, `divides` | small | read in the code, 28 Dec | one_store
* **What to keep back is answered three ways: the sum, two weeks of bread and rent, and half of a house's own coin** | `people/given.rs` `KEEPS_BACK_WEEKS`, `trade/given.rs` `OWN_PART` | small | read in the code, 28 Dec | one_store
* **A shop goes whole to one heir and nothing to his brothers; whose child somebody is goes by age alone, so nearly all get it for nothing** | `people/shop.rs`, `hands_on` | small | 120 of 135 shops, planet 5, four years | own_masters
* **Few journeymen live in: bed and board is a tenth of a wage where it was a third** | `works/given.rs`, `BOARDS_FROM` | small | a trade is paid three times common work here; comparison/reading/spending.md | own_masters
* **Homes of 1900 hardly buy telegrams: 0.01 a head in a year, where Britain sent two** | `facts/goods/service.toml`, `telegrams` | small | `iso-run hears`, planet 5 or 7, 1900 | who_hears
* **A group is ten years of birth, so a husband five years older stands in his wife's group or has none** | `people/couples.rs` | small | read in the code; right for a town, rough for one group | lives
* **Where people have nothing at all, hunger kills far more of them than its fevers, which in Ireland took half** | `people/dying.rs`; `HUNGER_WEAKENS` | small | `iso-run lives`, small region | lives
* **Who sails takes coin along; his shares and houses stay with the others of his group** | `people/moving.rs`, `in_need` | small | read in the code | lives
* **People whose land goes to another market leave their kin on the old town's list** | `people/along.rs`; `people/town.rs`, `take_from` | small | read in the code | lives, few_markets
* **The way to work and to school is reckoned from the size of a town and not from its map** | `people/about.rs`, `of` | small | read in the code | true_bills
* **Rich and poor have the same hours on the way and differ only in what they ride** | `people/about.rs`, `of` | small | read in the code | true_bills
* **The stores that a hungry town is said to have for so many weeks count the seed corn in** | `people/sickness.rs`, `why_hungry` | small | read in the code | first_evening
* **Settlers from over the sea may go: "I kind of want to remove settlers generally" (Stella, 24 December). First see whether empty land fills by its own children; then nobody sails away either** | `people/passing.rs`, `people/roofs.rs` | wish | 35 births, 29 deaths in 1,000 | lives
* **Rents and shares are counted as income in the new town, though they stay behind** | `people/moving.rs` | broken | read in the code, 31 Dec | what-became-of-the-finds, people
* **Three places guess age from the ten years in a group's name, though the ages are known now (`GroupNow::ages`)** | `cost/masters.rs`, `fields/held.rs`, pensions | broken | read in the code, 31 Dec | what-became-of-the-finds, state, people
