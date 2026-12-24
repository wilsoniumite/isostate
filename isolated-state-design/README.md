# Isolated State: the design

These pages describe a game as it is meant to be. They say what it does, how its world works, what it looks like and what the player can do. They hold no code and describe none.

An earlier version of the game exists. It is left out of these pages on purpose, so that a new design is not led by the old one. [Page 20](20-what-we-learned.md) says what was learned from it. Please do not go looking for the rest. Much that was made for it, its drawn assets above all, can be used again, and that is weighed afterwards.

## How to read them

In order, once, before designing anything. Pages 1 and 2 govern all the others. Three areas matter most, and Stella, whose game it is, named them on 22 December 2026: **matter** (pages 6 and 7), **the making of the planet** (3 and 4) and **the interface** (18 and 19).

A fact stands on one page, and the others point to it. Where two pages disagree, the lower number is right. If the disagreement matters, say so.

## The marks

| Mark | Meaning |
|---|---|
| "Quotation marks" (Stella, 21 Dec) | Her own words, with their date in 2026. Many were spoken, and they are left as she said them. They say what she wants and why. They are hunches to be tested and no laws: how a thing is done may always be questioned, and a test that goes against one is told to her (Stella, 24 Dec: "It's always really important to not let that happen, and to really question me") |
| No mark | Settled over the course of the project, mostly in pages written by Claude, an AI model, and in versions that Stella played. She has not weighed every sentence |
| † | An idea of Claude's, added while writing this set. Nobody has agreed to it yet. It may be struck out |
| **Open** | Not decided. The builder may propose |

The lists called "Signs that it works" are Claude's throughout.

## The pages

| | | |
|---|---|---|
| 0 | [The systems](00-the-systems.md) | The list of what the game is made of. Whatever is new gets its place here first (draft, under review) |
| 1 | [The game](01-the-game.md) | What it is, what one does in it, what comes in the first release and what after |
| 2 | [Principles](02-principles.md) | The rules every other page obeys |
| | **The world** | |
| 3 | [The planet](03-the-planet.md) | How a planet is made and watched, its ores, its settings, picking a region |
| 4 | [Climate and water](04-climate-and-water.md) | Sky, seasons, rivers, snow and ice, and water put to work |
| 5 | [The living land](05-the-living-land.md) | Soils, crops, herds, woods, fish and wild animals |
| | **What is made** | |
| 6 | [Matter](06-matter.md) | From the elements to the goods, and what a thing costs |
| 7 | [The goods](07-the-goods.md) | The lists |
| 8 | [Building](08-building.md) | One bill for everything built, the ground, and ways over it |
| | **Who makes it** | |
| 9 | [People](09-people.md) | Groups, ages, wants, schooling, moving |
| 10 | [Work and prices](10-work-and-prices.md) | Works, wages, prices, trade |
| 11 | [Money and banks](11-money-and-banks.md) | Purses, patience, lending, failure |
| 12 | [Government](12-government.md) | Laws, taxes, what a state builds |
| 13 | [Ideas](13-ideas.md) | When and where a thing becomes known |
| 14 | [Towns and land](14-towns-and-land.md) | How towns begin, grow and empty; rent; the frontier; finding ores |
| 15 | [Three hundred years](15-three-hundred-years.md) | The eras, and the starts |
| 22 | [Who hears whom](22-who-hears-whom.md) | How ideas, prices, finds, fear and hope get from one to another |
| 23 | [How people judge](23-how-people-judge.md) | The tools that all who decide can share, and what each brings along |
| | **What one sees** | |
| 16 | [The look](16-the-look.md) | The diorama, light, seasons, motion, sound |
| 17 | [The assets](17-the-assets.md) | The lists |
| | [Pictures](pictures/README.md) | Fourteen pictures of the earlier version, for its look alone |
| 18 | [The screens](18-the-screens.md) | From the start page to the last tooltip |
| 19 | [The map views](19-the-map-views.md) | Layers, slices, graphs, leaderboards |
| | **For whoever designs it** | |
| 20 | [What we learned](20-what-we-learned.md) | What was tried, and what it taught |
| 21 | [What it must carry](21-what-it-must-carry.md) | Sizes, promises, what is likely to change |

## If you are asked for an architecture†

Her question is this: "we're writing in Rust and we want to make this game according to these design docs. How would we architect it?" (Stella, 22 Dec). Answer it "as if we hadn't made any code". The language is Rust. The engine and the other tools are yours to choose; say why you choose them.

These pages set no requirements on the architecture. Where a sentence seems to, take the need behind it and meet it in your own way.

Stella reads the answer herself, so write it in plain words, and explain a term of programming the first time it is used. No code yet. A useful answer holds:

1. **The parts.** For each: what it knows, what it does not know, and what it promises the others.
2. **What passes between them,** and when. Follow one ordinary month in one town, from the first thing that happens to the last.
3. **Five things walked through the parts,** step by step:
   - a loaf of bread, from the field to the table;
   - a railway tunnel, from the first thought of it to the first train;
   - a bank that fails, and everybody who loses by it;
   - an idea, from the first town that has it to the last machine it makes needless;
   - a player who goes back to 1860, closes a mine, and compares the two histories in 1900.
4. **How the economy divides up the land,** if it divides it at all: in a grid of squares, in pieces of other shapes, or in some other way, and what each would cost (page 21, "Open").
5. **Where new things go.** Take the table "What will be added or changed" on page 21, row by row.
6. **An order to build in,** so that something can be seen and played early, and every step after it too.
7. **What is wrong with these pages:** what contradicts itself, what is missing, what is more complicated than it needs to be, and what you would leave out.

Say what you are sure of, what you are guessing, and which two or three choices would be hardest to change later.
