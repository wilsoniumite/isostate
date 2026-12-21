# The twin: the region left alone

Written 21 December 2026 by the managing session (Claude). The design for
the road's **What if** ([ROADMAP.md](../ROADMAP.md): after an edit both
histories go on, as two lines on every graph), on which map-views.md,
saves.md, politics.md and reckoning.md lean. Its first piece, the butterfly,
is a ruler in the core's examples (`examples/butterfly.rs`); what it showed
is at the foot of this page. The rest is not built.

## What is done now

The player changes something (a law on the Laws tab, a rule of the book, an
edit by hand) and plays on. Every chart draws one line: what happened. Take
back keeps one copy of the region from just before the last edit and returns
to it, forgetting what came after. A law's tooltip shows who pays and who
gets in the year's accounts.

## Why that is not great

The sandbox's own question is "what did my change do?", and one line cannot
answer it. The wage rises after a rent dividend, but it was rising anyway.
The accounts show the first round, an owner's pounds going to a worker, and
not the thing the research this game carries is about: what a statute does
to the wage itself once the market has answered. A player who wants to know
has to save, play the region twice and hold the numbers in their head.

## The idea

When asked, the game plays the same region from just before the player's
first edit, left alone, and draws it dashed on every chart. The gap between
the solid line and the dashed one is what the edits did.

That is only true as far as the region is steady. If a coin moved from one
purse to another sends the region somewhere else in fifty years, the gap
between the two lines is weather, not the law. So the first piece is a
measure of that, and the twin says on its card how much to trust it.

## The pieces

**1. The butterfly (a ruler, in the core's examples).** A region is played to
a year; from that moment two copies go on, one untouched and one with the
smallest edit there is. By decade: how far apart are their people, the wage,
what the wage buys, grain's price, the works standing, and how many prices in
how many towns differ by more than a twentieth and a fifth. Beside it, the
same with a real change (a rent dividend of a quarter). A market that is
stable in the sense a sandbox needs keeps the first small beside the second.
This is a number for "stable", and a bar the market's rework is held to.
Two controls say whether the tool itself is sound: a copy with no edit, and
a copy saved and opened, must stay the same to the byte.

**2. The pin.** At a game's first edit, the region as it stood just before is
kept on disk beside the saves. It costs no memory and one file.

**3. The twin.** A chip, **Left alone**, on the Edit page and in every
chart's legend. Pressed, the pin is opened and played on a thread of its own
until it stands at the game's month; from then it keeps pace, month for
month. It keeps the same yearly record the game keeps. The view never waits
for it: its line ends where it has got to, and can be watched catching up.
Pressed again, it is dropped.

**4. The charts.** Every chart of the region draws the twin's line dashed, in
the same ink, with "left alone" in the legend. Towns' charts follow where the
record holds them.

**5. The reading.** A card on the Edit page: "Since March 1791 · 38 years",
and rows of a term and two numbers and their difference: people, what a wage
buys, rent a head, work's share, what is made a head, grain's price. Under
it, from the butterfly, one muted line: how far two regions left alone had
drifted from each other by then.

**6. Saves.** A save of a game with edits names its pin and holds the twin's
record so far, which is small. Where the pin is gone the twin's line stops
and says why. The twin is no part of the game's result: a save opens as the
same game with or without it.

## What it is not

- Not an undo. Take back stays as it is.
- Not a second game to play in: nothing can be edited there.
- Not history's line. History stays a ruler in the examples.

## What it costs

- While the twin keeps pace the game plays two regions: twice the work, on
  other processors where there are any. So it is asked for, never on by
  itself.
- One more region in memory while it runs. To be measured.
- One file on disk a game with edits.

## What I weighed and left

- **A twin always running from the first edit.** It would halve the speed of
  every edited game on a small machine for a line most looks do not need.
- **Comparing with any saved game** (another planet, another start, the same
  start played another way). It is the same drawing with another source, and
  worth having after this: the dashed line from a file and not a thread.
- **A band and not a line:** several twins with a coin moved in each, and the
  spread between them drawn. It is the honest picture where the butterfly is
  large, and it costs a region each. First measure the butterfly; if the
  market's rework makes it small, a line is enough.
- **A map of the difference** (where did my law raise the wage?). Wanted, and
  later: it is a new map view and the look of maps is Stella's to see first.

## Order of work

1. The butterfly, on main as it stands and on the market's rework.
2. The pin and the twin behind the chip, the region's charts dashed.
3. The card.
4. Saves.
5. Another game's line from a file; the map of the difference.

## What the butterfly showed

Measured on 21 December 2026 by its builder (`examples/butterfly.rs`;
[rules/butterfly.md](../rules/butterfly.md) has the whole of it). The half
start from 1800; the smallest edit, the largest town's households' purse
times 1 + 2⁻⁵² (the edits cannot move one coin between purses), beside the
rent dividend at a quarter by head. A copy in memory and a copy saved and
opened play the same game to the byte to 1900.

People / what the wage buys, the ten years' means ending there, against the
region left alone:

| | 10 years | 25 years | 50 years | 100 years |
|---|---|---|---|---|
| Planet 7, full: butterfly | 0.0% / 0.0% | +0.2% / +2.3% | −0.1% / −0.5% | −0.2% / +18.0% |
| Planet 7, full: law | +0.4% / +0.4% | +1.4% / −0.1% | +1.1% / −3.5% | +2.4% / +10.6% |
| Planet 2, full: butterfly | +0.1% / −0.2% | +0.8% / +0.8% | +0.1% / 0.0% | +1.3% / +15.1% |
| Planet 2, full: law | +0.5% / −0.1% | +1.7% / +0.3% | +4.5% / −3.0% | +6.9% / −1.5% |
| Planet 2, thin: butterfly | 0.0% / +0.2% | +0.1% / −0.4% | −1.5% / +1.5% | −2.0% / +0.5% |
| Planet 2, thin: law | +0.5% / −0.5% | +1.6% / −0.9% | −0.2% / +2.3% | −0.4% / −7.5% |

The people hold and a law's effect on them stands out at the full default;
what the wage buys holds for about fifty years and then parts as far as a
law moves it; the map (which works stand on which square, prices town by
town) is three-quarters another region by 1900. So the twin's line is worth
drawing for the region's totals and its first decades, the card should say
how far the butterfly had drifted by then, and past fifty years the honest
picture is the band. A copy is about 400 MB in memory and 65 to 73 MB on
disk; a clone takes a fifth of a second and an open under one second on a
quiet machine.
