# Seasons that change all at once, and time that is told at the speed it runs

1 January 2027, from what Stella sees when she plays: "the snow is coming and leaving, but it's only being loaded in square chunks and then offloaded in square chunks", at three seconds a year; and a forest "wouldn't just get more detailed, it would physically change shape". Two pieces, the first one large.

## 1. What changes with the calendar does not belong into the patches

**Why it is so.** A patch wears its month: inks, leaves, snow and drought are worked out for it (`scene/stage/dress.rs`), written into every corner of its ground and every piece on it (`draw/making.rs`, `GroundPoint::weather`), and sent to the card. When the month changes every patch in view has to be made again, some 54 of 285 in a second. A year takes 180, 60, 20 or 8 seconds, or about 3 at the fastest. So at the fastest the patches are never done, and each shows another month.

**What should be.** What changes with the weather is one small map of the whole region, and the shader reads it: snow, drought, ice, leaves. It is made once for a month (a few thousand tracts, no patch is touched), two of them lie on the card, and every dot of the picture goes evenly from the one to the next. Then the whole land changes at once, in every patch, near and far alike, at any speed, and costs less than now. The map can carry the height of the land in its snow line, so the edge of the snow follows the hills and no square is left. What a patch keeps is what stands there: which field, which tree, which house.
Crops are the hard part: a field's ink hangs on its crop and its month. Look whether the twelve inks of a crop can lie in a table on the card and the field carry only which crop it is; that would take the calendar out of the patches altogether. If that is too much for one piece, let fields go on being dressed by patch at the slow speeds only, see 2.
Stooks, hands at work, blossom and whatever else stands or goes by the month stay pieces.

## 2. Each speed tells what can be told at that speed

By the pace that is really kept (`Standing::seconds_a_year`) and not by the button, with a slow change over from one to the next:

| A year takes | Night and day | Seasons | People, carts |
|---|---|---|---|
| about an hour: a new slowest speed, one day in some ten seconds | the true ones: the sun goes with the calendar | true | go about their day |
| 180 and 60 s (Slow, Steady) | told by the clock on the wall, a day of some minutes, as light only and without an hour beside it | true | as now |
| 20 s (Quick) | none, afternoon | snow, leaves and grass, softly; fields keep their summer | as now |
| 8 s and faster | none | none: the land stands in early summer, and only snow that lies all year is white | as now |

Stella's own likeness: Hearts of Iron leaves out the day at its fastest speed. Whoever holds a season or an hour by hand keeps it at any speed. A toggle in the settings for each of the two, on.
The date says the day.

## 3. A wood is the same wood from near and far

From afar woods are laid by a chance of 1,700 m and from near by one of 650 m (`scene/ground/zones.rs`, `from_afar`), so they are two different woods that fade into each other. The builder of pop-in saw it and left it, since still pictures from 15 km would change. They may change. The far one has to be the near one, seen coarsely: the share of it that is wood in each cell. The same for dark ground under trees, fields and sand. Look first what `piece/look-far` and `piece/look-woods` have done of this.

## What to hold it against

Films (`roll` in `view --script`) at all speeds and with the wheel, as in `.claude/reports/pop_in.md`, with its measure of dots that jump: while the calendar runs no square may be told from its neighbour. Time for a picture and memory no worse than before. Worst of all cases first: 1750, small, fastest.
