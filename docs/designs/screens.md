# The screens: layout, goods, map layers, people

![The game laid out again](img/layout-sketch.jpg)
![The ground cut away](img/cutaway-sketch.jpg)

Stella liked these on 17 December 2026 ("I actually really liked all your layout tests. I mean, there'll probably be some smaller things down the line that I'll want to change"). The first picture's little cutaway was mine; the second follows what she asked for: "I want that cutaway to be actually on the map so that, like, I can look at what's underneath the map itself by slicing through it as a line that kind of goes through, I don't know, the current center camera point and moves as I WASD around."

Screens come before the tuning of rules, because they show what is wrong with the rules.

## Rules for every screen

- A term and a number, a bar, a graph, a link. No sentences on a panel. Explanations live in tooltips ([words.md](words.md)).
- A quantity is in tonnes, or in the thing's own count (head, pieces), a year. A price is in pounds for that unit. People are whole. Shares are per cent.
- A number shows its graph when the pointer rests on it.
- One good can be chosen. The panel and the map both follow it.
- Nothing is told twice in two places.

## 1. The layout

- **Left rail:** Goods, People, Towns, Ideas, Money, News; at the foot Edit and Rules. Beside it one panel with a trail at its head, for example Region, Bramham, coal. A click on a town, a works or a good opens it in that panel. It replaces the three cards that pile up on the right today (the click card, the goods card and the Making panel).
- **Top right:** the date and the speeds, with Run on.
- **Right:** the map's layers.
- **Bottom:** the timeline.
- **The tray of tools goes.** An edit sits on the thing it changes: people, money and a university on the town's page; close on the works' page; found a town and build on open ground; the ground's brush on the Deposits layer. One Edit menu keeps what changes the whole region, for testing. Ctrl+Z takes back.

The viewer has no table, no sorting and no search, and every card is placed by hand in pixels. So a small kit comes first: a table with bars in its cells that can be sorted and holds 300 rows, stacked and side-by-side bars, a search field, a colour for each good, and a layout that places the rail, the panel and the column.

## 2. The goods screen

A leaderboard of what is made and what is used, with a graph above it, for the region or one town, over 10 years, 50 years or all of them. A row opens to show where it is made, who uses it, who trades it, and its price. Everything is in the books already, every year since 1750 (`accounts.rs`: made, eight kinds of use, sent, received, asked, price, stock, by town and good; makers and hands by method; trade by partner). What a works makes and uses inside its own walls is the hatched part of the bar ([works.md](works.md)).

It replaces the Markets panel's Goods half, the goods card, and the paragraph about trade on a town's card (`traffic::trade_lines`).

Measure the books' memory before leaning on them: about 2 MB for every year played, by a sum on paper.

## 3. The map as layers

Its own page now: [map-views.md](map-views.md). A view becomes a stack of seven kinds of layer (base, colour, contours, borders, flows, symbols, labels) that read one table of measures. A graph of the place under the pointer grows on the timeline, and the map plays, counts change since a year, and compares two years by a swipe. The page lists the views for 1.0, what each reads, the little the core must start to keep, and nine pieces in order.

## 4. The slice

A plane through the middle of the view, facing the camera. The land on the near side is not drawn, and the cut face shows the rock's layers, seams at their depth and thickness, shafts and workings, and outlines for ore nobody has found. It moves with the camera. Depth is drawn taller by a stated factor, as heights are.

The planet knows every layer's top and thickness under every point. The region is handed only the depth to the top of coal and iron. So the hand-over must carry a short column of layers for each 500 m node, and each mine must keep the depth it works at. Until the rest of [goods.md](goods.md) is in, only coal and iron can be shown.

## 5. People

What each group earns and spends by need, what it eats, and what it has switched to. It waits for [incomes.md](incomes.md), and needs a yearly table of need and good by town and group (under 1 MB a year).

## Order

Layout; kit and goods screen; the map's views in the order of [map-views.md](map-views.md); people when incomes are real; the slice when the columns are handed over.
