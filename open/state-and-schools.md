# State, councils and schools

Laws, taxes, relief, halls, lessons and the learned trades (`state`, `knowing`).

* **Halls and the government get no clerks beside a full chest** | `state/hall.rs`, `took_on` | broken | planet 5 of 1960: 5,300 of 7,400 clerks' hours left after three weeks | law_and_offices; look-state: no_clerks_beside_a_full_chest
* **From 1766 on two in three months of school fall to families whose purse holds only bread and rent, and lessons thin out** | `people/buying.rs`, `keeps_back` | broken | `iso-run schooling`, planet 7, to 1774 | schooling
* **A dame teaches for some months and leaves for what might pay ten times as much, so lessons come and go** | `people/making.rs`, `choose` | broken | 330 to 2,000 months sold in May 1750 | schooling
* **A school act teaches at once and builds for years, since nobody sells timber, glass, lime and doors** | `state/build.rs` | broken | act of 1921 set in 1750 | schooling; look-state, one_stuck_building_stops_a_town
* **Doctors, nurses and engineers die out: 854 doctors in 1780, one since the 1840s, and never an engineer** | `people/learning.rs`, `ways`, `draws` | broken | Stella's game | schooling; read-features, A6
* **Councils tax the great farm by what its ground should leave, which is more than it takes in** | `state/council.rs`, `base_of` | broken | 1751: 300 to 700 pounds of 300 a month | own_ground; look-state, council_base_larger_than_the_country
* **A hall that alone buys a good bids up to four times what it goes for, with no end** | `state/hall.rs`, `to_market`; `market::steps` | broken | linen for a hospital at 33,000 pounds a tonne, 1871 | first_morning; schooling
* **Hardly anybody of 1750 has the seven years of school that a university asks for; one student has finished** | `people/learning.rs`, `draws` | broken | `iso-run schooling` | later_life; read-features, A6
* **No riots, no council that buys corn, no price of bread set by law** | `state/laws.rs` | not there yet | read in the code; the parish makes up the loaf, and that is all | bread_moves
* **Where no council stands nobody is fed, since rate and relief go through its purse** | `state/relief.rs`, `goes_round` | not there yet | read in the code | feeds_itself
* **Begging brings nobody a penny: it is only told** | `state/relief.rs` | not there yet | read in the code | feeds_itself
* **No law asks anybody to wash smoke, so no power station does** | `facts/laws.toml`; idea `flue_gas_washing` | not there yet | read in the facts, 28 Dec | every_need
* **Nobody values reading for itself: 16 in 100 read in 1750 without a law, where half of England's men did** | `people/learning.rs`, `school_to` | not there yet | 19 in 100 in 1774 | schooling; look-state, schooling_without_school_places
* **High school is asked for nearly always in vain, since a tutor has to be a teacher by trade; who sits in that of an act nobody knows** | `people/learning.rs`, `in_high` | not there yet | `iso-run schooling` | schooling
* **No council lays gas or water by itself: relief and wages take all that the rate brings** | `state/build.rs`; `building/nets.rs` | not there yet | a hundred years on planet 7; not seen since the state lends | water_and_wires; look-state, one_stuck_building_stops_a_town
* **Few river walls rise, for want of coin: four in eight years on planet 3, none in twelve since the first day has its plan** | `building/walls.rs`, `see_floods` | not there yet | 24 December | water_and_wires
* **No town has begun a quay by itself; Eelbridge did when no other way was open, and paid for years** | `building/parish.rs`, `build_a_quay`; `state/build.rs` | not there yet | planet 5 from 1800, givens set for it | great_works
* **No town has built a lake by itself; three of thirteen wanted one that paid, and saved for the school first** | `state/build.rs`:94 | not there yet | from 1950, 24 December; the rules ran by hand | water_rest
* **Works pay the poor rate for their ground and not for what stands on it** | `state/relief.rs`, `today` | small | read in the code | feeds_itself
* **The landlord comes first: a quarter of what parish and kin gave one group went to him** | `state/relief.rs`, `soon_gone` | small | seen on one group in the winter of 1751 | bread_moves
* **The head of `firms.rs` says a bought firm is run as before, but works hold it to cost and a fair return** | `state/firms.rs`:10, `works/month.rs`:185 | small | read in the code: only the comment is wrong | none
* **A town that has lost its teachers for want of coin hires them back slowly: it is paid for those it has and a tenth more** | `state/hall.rs`, `done_for_law` | small | planet 5, end of 1960: 20 places for 100 children, before 37 | law_and_offices
* **Councils and banks keep coin by rules of their own, beside the one sum that everybody else goes by** | `state/given.rs`, `IN_HAND`; `banks/till.rs` | small | read in the code, 28 Dec | one_store; look-state: councils_sit_on_coin
* **Whoever buys land or a house pays for the deed; whoever inherits, marries or lends on a pledge pays nobody** | `state/deeds.rs`, `hear` | small | read in the code, 28 Dec | law_and_offices
* **What a university costs is known in every town on the same day** | `people/studies.rs`, `nearest` | small | read in the code, 28 Dec | who_hears
* **A hall counts people who have left or cut their hours until the next market day of their trade** | `state/hall.rs`:282 | small | read in the code | none
* **Councils count the cars in the stores themselves; `About::owns` has the figure** | `state/council.rs`, `cars` | small | read in the code | water_rest
* **The law that keeps driving for people misses a lorry without a driver in a pit and such a tractor** | `facts/laws.toml`, `named_tasks` | small | read in the facts | begins_together
* **No council lays out a playing field for itself** | `state/council.rs`; `scene/things/play.rs` | wish | one pitch in eight towns of 2015 | drawn_rest
* **Churches and courts are weighed without those who serve there: a parson is 2,400 hours a year and the crew 1,200** | `state/build.rs`, `think`; `later.rs` | broken | read in the code, 31 Dec | what-became-of-the-finds, state
* **Typewriters save the council's own clerks work and not those of a house's crew** | `state/chores.rs`, `crew` | broken | read in the code, 31 Dec | what-became-of-the-finds, state
