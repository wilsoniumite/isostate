# A region of any size

A question answered, with nothing built. Written on 21 December 2026 by Claude (piece `globe-ux`).

Stella, 21 December 2026, after playing 0.9.0: "I get that the chosen region needs some land, but how about this: if you click more in the sea, we make the region bigger until the amount of land (in absolute terms) matches 50% of a standard sized regions land amount? In truth I'd want to go further, and allow oddly shaped regions so I could have two coasts with a vast ocean between, and from a computation perspective it shouldn't be that much heavier? my best idea to do that is just give players more freedom, they can draw any rectangle they want, but will get fat warnings if there is too much or too little land (absolute)."

## In short

- **She is right about the cost.** The same land with four times the sea should cost a year between nothing and two fifths more, by the parts timed in [speed.md](speed.md). People and works are most of a year, and the sea has none. This is an estimate, not a timing.
- **The simulation already takes any width and height.** The frozen regions of the tests have sizes of their own. What is fixed is one check, one pair of constants, and three numbers scaled by area.
- **What stops at a size is the roads' courses:** 256 squares (512 km) along a side.
- **First step:** a region that grows, in its own shape, when the click is mostly sea, up to one and a half times each side. That takes a click with 22% land where 50% is asked today, and it passes no limit.
- **Then the rectangle.** The hard part of it is what the towns, the people and the warnings are counted by: land, and no longer area.

## Today

A region is 120 by 168 squares of 2 km, 240 km east to west by 336 km north to south. A click asks for its middle. If less than half of the region is land, or less than 2% is sea, it moves to the nearest middle that will do (`globeland::chosen_by`, `REGION_LAND`, `REGION_SEA`). So a click in the sea never gives a sea: it gives the nearest coast.

The least land a region can have today is therefore 10,080 squares, 40,000 km².

## What assumes one size

| What | Where | What it takes |
|---|---|---|
| The size itself | `flat::AREA_W`, `AREA_H`; `globeland::GLOBE_W`, `GLOBE_H`; `flat::Frame::CORE_GLOBE` | A size in `GlobeParams` beside `lat` and `lon`, written only when it is not the standard one |
| The check | `globeland::check` refuses any other `W` and `H` unless the region is frozen | Compare with the size asked for |
| The place | `chosen_by`, `lat_limit`, `lay_flat`, the small map's outline | Take the size as an argument |
| Kept regions | The file holds its own `w` and `h`. Its name holds only the place (`cache_path`) | Put the size in the name when it is not the standard one, so that every region kept today is still found |
| The planet's key | `planet.rs` and the globe's `flat.rs` are both hashed (`maker.rs`) | A change to either makes every kept planet again, once. Do all the changes there in one landing |
| Saves | A save has its parameters, `W` and `H` among them | Nothing for old saves. A new field that is absent means the standard size |
| Towns and people | `AREA_OVER_OLD` sets twelve towns, 270,000 people and room for 96 towns, by the area | Count by the land's squares. This is the piece that needs thought: see below |
| Roads' courses | `courses.rs` keeps a place in 16 bits at 1/256 of a square | Good to 256 squares. Past that, 32 bits, or 1/128 of a square: a change of the saves' layout |
| Lakes | `crossings.rs` numbers them in 8 bits | Regions of planets 1 to 8 hold 5 to 53. Safe with more sea; a region of several times the land needs 16 bits |
| Walks along paths | Stop at 100,000 steps in seven files | Longest path today: a few thousand. Safe |
| The globe's page | `region_frame`, `key_grounds_of`, the outline, the card's words | Read the size from the region. The outline already does |
| The scene | It reads the land's own `W` and `H`. The camera's reach and the ground's memory were not checked at other sizes | Play one large region and look |
| The goldens | They play the standard region | They do not move, if the standard size stays the default to the bit. Add one wide region to the tests |

## The shape of the planet

The game's planet is small: 350 km to its middle, 2,200 km round. A region is laid flat by true distances from its middle, so it stretches towards its corners.

| Region, east to west by north to south | Squares | Stretched at the corners |
|---|---|---|
| 240 by 336 km, today's | 20,160 | 6% |
| 360 by 504 km | 45,360 | 14% |
| 720 by 336 km | 60,480 | 25% |
| 1,100 by 336 km, half way round | 92,400 | 65% |

Two coasts with an ocean between fit in 720 km. Beyond that the far shores are visibly the wrong shape, and distances along them are wrong in the books too. So the longest side needs a limit from the planet's radius, about twice the radius, and 512 km until the courses are widened. A larger planet has room for more.

## What a year would cost

Take the least land allowed today, 10,080 squares with as many of sea, and give it four times the sea: 50,400 squares, 2.5 times as many.

The parts of a year that read squares are `land` and `routes` in speed.md's table. The rest follows the works, the people and the towns, which stay the same.

| Planet 7 | A year | `land` and `routes` | If both grew with every square |
|---|---|---|---|
| 1846-50 | 4.8 s | 1.45 s | 7.0 s, 45% more |
| 1946-50 | 4.9 s | 1.27 s | 6.8 s, 39% more |
| 1996-2000 | 6.3 s | 1.45 s | 8.5 s, 35% more |

That is the most it could be. The land market bids on land, and roads, canals and railways are laid on land. What does cross the sea is each town's search for the way to every square (`transport::distances`), and the table of distances it fills. I expect a tenth to a quarter more, and I have not measured it.

What the sum leaves out: two countries with a sea between them trade by ship, so more goods may be asked for and more ports built than in one country of the same land. That is the game she is asking for, and its cost is the trade's.

The other half is dearer. More **land** costs more than its share: twice the area, land and all, made the settled year three times as long ([land.md](../rules/land.md), "The region's size"). So the warning that matters for speed is about too much land.

## The first step: the region grows

When a click has too little land, the region keeps its place and its shape and grows, a tenth of a side at a time, until it holds enough land. Only if one and a half times each side is still too little does it move, as today.

- **The size.** At most 180 by 252 squares. That is under the 256 of the courses and stretches 14% at the corners.
- **Enough land.** Her rule is half of a standard region's land. "A standard sized regions land amount" has no one value, so I read it as the least a region has today, 10,080 squares, and half of that is 5,040. I would begin at 10,080 instead: every region played since 20 December 2026 has had at least that much. Go down to 5,040 when a small country has been played to 2050 and lives.
- **What it opens.** With 10,080 squares of land asked for, a click with 22% land round it stays where it was put. With 5,040, 11%.
- **What it needs.** The size in `GlobeParams`, the check, the place, the kept name, the towns and people counted by land, and the card saying the size it grew to. A few days' work, most of it looking.

The manager's guess was the same step, and I agree with it. It is worth more than its size: every piece of it is needed by the rectangle.

## Then the rectangle

1. **Drag on the globe or the flat map** to draw it, with the standard region still one click away. The card shows its sides, its land in squares and in standard regions, and its cost.
2. **Warnings, not refusals,** by land counted in squares:
   - under 5,040: "Little land: few towns, and goods may be missing";
   - over 15,000: "Much land: late years may run slowly", with the seconds expected;
   - no sea at all: "No coast: no trade by ship". Refused only at landfall, whose first town needs a harbour.

   The two numbers are picked by hand. The second should come from timed histories.
3. **Refusals** only for what cannot be laid: a side past the limit, or a corner over a pole.
4. **The half-settled start on two coasts.** It settles one half of the region. With an ocean in the middle that could mean one coast old and the other empty, which is a very good game, but it has to be made to happen. Today's rule has not been tried on such a map.
5. **The courses in 32 bits,** for sides over 512 km. This is the one piece that changes the saves.

## What I would measure first

Play a wide region of the same land before building any of the page: the size set by hand in one scratch branch, planet 7, half settled, to 1900 and to 2000, with `examples/year_parts.rs` beside the standard region. It settles the cost, shows whether towns on two coasts trade, and costs one evening of the machine.
