# The chronicle

The editor of the news: it says why each item is news, marks the few of each decade a history would keep, and tells stories of towns and districts. It only watches. Nothing in the economy reads it.

## How it works

The code is `chronicle.rs`; the hooks elsewhere are a line or two each, marked `chronicle:`. The switch is `chronicle.enabled`, on under the game's rules (`ChronicleParams::game()`).

1. **Provenance.** `chronicle::why(P, test, series, value, threshold, baseline, note)` gives an event its `why`: the test that fired, the series, the value, the line it passed, what it was set against, and a sentence. The observer, the harvest, hunger (`famine_provenance`), large closures, emigration, settlers and every story below use it. Numbers are rounded to six figures. Inventions, railways, new towns and the families' items have none: they happened, no test fired.
1. **Hunger's carting.** Once the year's books close (`sim::end_year`), each hunger item of the year gains a sentence from them (`people::famine_carting`): what carting added to the cost of what the hungry towns bought from other towns, the carting paid on it over its worth where it left, against the same share in the towns that ate their fill. Both sums are those a town's card reads in its row "came in" (`accounts::carted_in`). Where the hungry towns' share is the greater the item says "against"; where it is not, it says "no more than", so the item never lays the hunger on carting where carting is not what differs. It has no number of its own (since 21 December 2026).
2. **The player's own news** went with the great families on 19 December 2026 ([incomes.md](../designs/incomes.md), piece 1): the openings of a family's branches, its great moments and its successions.
3. **Three mends to the observer.** Every town gets its size milestones, a later one lighter (`city_milestones`: 0.55 and up for the first, 0.45 and up after). Doublings are measured from the mean of the first `BASE_YEARS` (`baseline`). A rival's "first of its kind" is its first ever (`first_of_kind`, from `ChronicleState::kinds`).
4. **The year's end.** `chronicle::yearly`, after the observer in `sim::run_year`: note each town's people, coal, wage, prices and moves; tell the stories; mark the decades (`rank`).
5. **Stories** (kind `region`, one of a kind a year, the hardest hit leading):

| story | weight | when |
|---|---|---|
| Coal boom around X | 0.72 | a district raises `boom_growth` times its coal of `boom_years` before and `boom_share` of the island's |
| X in decline | 0.68 | `decline_fall` below a peak at least `decline_years` old |
| X overtakes Y | 0.8 first, 0.7 second | `overtake_margin` clear for `overtake_years` running |
| X works close around Y | 0.66 | at least `closures_min` shut, `closures_share` of those that stood |
| fastest-growing town of a decade | 0.62 | outgrew the island by `fastest_margin` |
| N new towns in a decade (kind `town`) | 0.65 | `new_towns_min` founded |

### Ranking

`chronicle::rank` marks `Event::kept`. Decades are the calendar's. Within one the heaviest go first: at most `per_decade` in all, `per_kind` of a kind (`inventions` for discoveries, `turning_points` for crossings), none under `floor`. The heaviest of the player's own items at `floor` or more has a place whatever else happened. A finished decade with fewer than `AT_LEAST` takes the best left above `FILL_FLOOR`. A dated slump gains its depth, a fifth at most; an alarm gives way to the verdict that dates it. `chronicle::class` makes railway plans and openings one kind, canals the same, and a harvest and its dearth. The whole list is ranked again each year and once more in `sim::finish`, so a live game ends with a recorded run's marks.

## Its numbers

All picked by hand, set against how the news read (`ChronicleParams`, under `chronicle.`):

| name | value | name | value |
|---|---|---|---|
| `per_decade` | 4 | `boom_years`, `boom_growth`, `boom_share` | 5, 1.5, 0.15 |
| `per_kind` | 1 | `decline_years`, `decline_fall` | 8, 0.1 |
| `inventions`, `turning_points` | 2, 2 | `overtake_years`, `overtake_margin` | 3, 0.05 |
| `floor` | 0.6 | `fastest_margin` | 0.1 |
| `own_great`, `own_small`, `own_summary` | 0.7, 0.5, 0.45 | `closures_min`, `closures_share` | 5, 0.1 |
| `AT_LEAST`, `FILL_FLOOR`, `BASE_YEARS` | 2, 0.45, 5 | `new_towns_min`, `min_people`, `quiet_years` | 3, 5,000, 15 |
| `REDRAWN_SHARE` | 0.1 | town too young for a story | 5 years |

## What must stay true

- Off, it leaves no trace: no `why` or `kept` in `events.json`, no `chronicle` in `params.json`, `State::chron` empty (`tests/chronicle.rs`, `switched_off_it_leaves_no_trace`).
- A live game's marks at the end are the recorded run's; a run from 1755 has a short first decade.
- Nothing about a town is compared across a redrawing of its district: a founding, or `REDRAWN_SHARE` of its people moving with their cells. Its peak starts again, and a town that comes first because a rival's district was cut is told as being first, not as overtaking.
- A mechanism that files two kinds about one event names them as one in `class`, or both take places.

## What is wrong with it

- No test holds that the economy is the same with it off; only that the news carries none of its marks. A hook that let a rule read `kept` or `why` would go unseen.
- It keeps every town's prices for every good for every year (`ChronicleState::prices`), with 300 goods a large and growing table, for the coal and closures stories.
- The coal story finds coal by name, and the hunger's reason writes 0.82 where `people::FAMINE_LINE` is meant.
- Events have no stable id: `rekept` names an event by its place in the list. "Saves that keep the world" ([ROADMAP.md](../ROADMAP.md), section 1) must keep that order.
- The stories' wording goes with "The words" (ROADMAP, section 3) and the News screen (ROADMAP, Window).
