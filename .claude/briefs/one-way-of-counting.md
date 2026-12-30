# One way of counting, on every map, graph and table (Stella, 30 December 2026)

Stella: "we should have a very, very consolidated and consistent view of how we handle ... displaying data. So that could be a map view, that could be a graph in like a tooltip, that could be a graph for a good"; "every single way you can think about a sort of metric for a good, you'd want to be able to see that on the map or in a graph or in a table, and you'd want to be able to sort by it". She named: works and traffic on the map by tonnes or by value; the goods page sorted by supply and demand in tonnes or in pounds, and its graph as well. "Maybe that comes later, but you can look at it now."

## What is there

* `record/src/list/*.rs` is one list of some 250 measures, each with its unit, the places it is known for, and how it adds up. That is the right heart, and nothing new has to be stored for what follows.
* Goods have two of the three ways of counting there: `made` and `made_value`, `used` and `used_value`, `sold` and `sold_value`, `sent` and `sent_value`. Tonnes are the amount times `Good::weight_t`.
* Maps take their measure from that list (`views/src/list.rs`), and each has a panel of switches (`screens/src/pages/maps.rs finer`). `ALSO` there names the sister measures of each map, but only to find a map for a figure: nobody can switch to them.
* Tables do not. Goods, towns, firms, works, banks: each has its own columns, its own numbers and its own sorting, written by hand. The goods page shows supply in each good's own unit, sorts by its worth at the usual price, and draws its graph at the usual price: three ways in one page, and no word on it.

## What it should become

1. **One question asked the same way everywhere: "Count by": amount, tonnes, pounds.** (For works also hands.) The same buttons in the same place. Chosen once it holds on every page, map and graph, until it is changed; what cannot be counted that way (a price, an hour, electricity in tonnes) keeps its own unit and says so.
   Pounds are what it went for in its place in that month. Where a good's own price went mad a graph over a century is no use: there the usual price stays, as a fourth choice, "at usual prices".
2. **A number is a measure and a place, and nothing else.** Whatever shows one knows its measure, so that each has the same three things without anybody writing them: its graph over time (in the tooltip already), "show on the map", and "sort by this" where it stands in a table.
3. **A table is a list of places and a list of measures.** One table in `screens`, fed from the record's list; goods, towns, works, firms and banks are five settings of it, and the player may put in another column. The five tables written by hand go.
4. The span of time (10 years, 50, all) stays as it is and is already one for all.
5. Breakdowns (public pay by jobs or by laws) are the same thing once more: a measure that is the sum of others. The state's books have the reasons; whether they are kept by trade has to be looked up. Last, and only if it is cheap.

## Order

* a. "Count by" for the maps of works (hands, tonnes, pounds) and of traffic (tonnes, pounds). Small.
* b. The same for the goods page: columns, sorting, graph, and the card of a good. Small to middling.
* c. The one table, with goods and works first. Middling; takes out more than it puts in.
* d. Every number: "show on the map". Middling.
* e. Breakdowns.

a and b are done (0.18.19: `views::Count`, `views/src/gate.rs`, `goods.rs COUNTS`), but the choice does not yet hold from one page to the next, the card of a good still counts in its own measure only, and "at usual prices" is what "amount" ranks by. They could be done by themselves; c and d belong with the big review of the architecture, since they are the same thought as "shared questions, not shared structure".

Trial: in Stella's country of April 1920 (`D:/WS/isostate-work/scratch/gov-1920`) the largest works by tonnes are to be the same on the map as in Money, Works, by freight.
