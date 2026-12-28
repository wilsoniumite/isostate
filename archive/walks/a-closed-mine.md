# A walk: a player goes back to 1860, closes a mine, and compares the two histories in 1900

This is how it goes in the code as drafted. It was read, not run.

**The same game, the same history?** Almost everywhere yes. I followed the save, the threads and the looking back, and found one exception, which stands at the end.

1. **Back to 1860.** Prices, people and graphs of 1860 are there at once, because the record is always at hand. The land follows about a second later. It is the state kept at the end of 1860, seen as of the chosen day ([game/past](../../crates/game/src/past.rs)). So the figures on a card are December's. The present stands still meanwhile. **Here it goes wrong:** the card of a piece of land in any past year says "Asking …" for ever, because [fields](../../crates/fields/src/show.rs) has not worked out its tables in a world that is only looked at.

2. **The click.** A ray goes from the eye to the ground and finds the mine, or its yard ([scene/pick](../../crates/scene/src/pick.rs)). The panel shows what the board and the record know, and [works](../../crates/works/src/card.rs) adds the sum its founder made.

3. **Close.** The button stands at the foot of the card ([screens/editing](../../crates/screens/src/pages/editing.rs)). It gives two orders: live on from this day, and close the mine on the next ([screens/doing](../../crates/screens/src/doing.rs)). **Here it goes wrong:** "in 1 year" is counted from the present and not from 1860. If the game had reached 1950, the mine would close in 1951. **Here it goes wrong:** a second change made before the new history is ready begins a third one, without the first change in it.

4. **A second history.** The first is kept with all its years. The new one takes the state kept at the end of 1859, and the days up to the chosen one are lived again ([game/cellar](../../crates/game/src/cellar.rs), [game/life](../../crates/game/src/life.rs)). Until it is ready the player goes on seeing the old one. **Here it goes wrong:** the timeline shows no fork until the player asks for a comparison.

5. **The next morning.** The world shows the change to every part, and `works` takes it ([world/edits](../../crates/world/src/edits.rs), [works/year](../../crates/works/src/year.rs)). The fires go out, all jobs end with the wages due that day, the walls are offered for sale, and the News says "Closed by the player". If the mine was not there on that day, nothing happens and nobody says so.

6. **Who feels it.** Each household reads in its books once a week which jobs it has, and looks for others ([people/purse](../../crates/people/src/purse.rs)). What is on the shelf is sold off. Iron gets dearer at the next markets, and founders see it. The mine's coin goes half to its lenders and half to its firm. **Here it goes wrong:** the rest of its loan is then paid by nobody. The mine's purse is empty, the firm shares out the coin to its owners, and the bank gives it longer and longer ([works/month](../../crates/works/src/month.rs)).

7. **Within a year or two.** **Here it goes wrong:** the mine opens again by itself. For `works` a mine closed by you is like any other that stands cold. On its next yearly day it asks whether a run would pay. The pit that made iron cheap will nearly always say yes, all the more since iron got dearer. Somebody may also buy it the next day. If something was being built there, it opens as soon as that is finished. So the question of this walk, what the region would be without this pit, is not answered yet.

8. **Forty years.** The new history is lived to 1900, and its state is kept every year. Both histories lie beside each other on the disc and share the years before 1860.

9. **Compare.** The game looks for the region without the change. It finds it among the kept years of the first history, so 1899 is there in seconds. Five more histories, in each of which one coin was moved in 1860, have to be lived from there ([game/beside](../../crates/game/src/beside.rs)). They get a quarter of the computer while the game runs, and nearly all of it while it rests. **Here it breaks:** when the game stands still in 1900, the screens never take the other history in. They look for it only when the played one has a new month ([screens/running](../../crates/screens/src/running.rs)). The card says "The other history is catching up" until the player lets time run.

10. **The card and the graph.** The played line is solid, the other dashed, and the shade lies round the dashed one ([screens/timeline](../../crates/screens/src/pages/timeline.rs)). **Here it goes wrong:** the card takes the last figure of each history, whatever its year ([screens/compare](../../crates/screens/src/pages/compare.rs)). While the coin histories have come to 1866, their spread of 1866 is set against figures of 1900, and chance passes for certainty. **Here it goes wrong:** a town, works or household founded after 1860 is found in the other history by its number. There the number belongs to somebody else, so the dashed line and the shade are a stranger's.

11. **The map of the difference.** Here towns, tracts and ways are matched by their lasting names, as they should be ([views/change](../../crates/views/src/change.rs)). **Here it goes wrong:** if the other history is some years behind, the map sets 1900 against its last year and does not say so.

12. **Undo.** Taking back the change drops the second history, and the player stands again in the first, in 1860, where the change was made ([game/orders](../../crates/game/src/orders.rs)). **Here it goes wrong:** the question before it says that forty years will be lived again. In truth none are, and the forty years of the second history are thrown away.

13. **Saving and loading.** At every rest, and on leaving, the state of that very day is kept for each history that is being lived, with its record ([game/line](../../crates/game/src/line.rs), [world/kept](../../crates/world/src/kept.rs)). A loaded game stands in the month and on the day it was left, and compared histories go on as well.

**Does the same game give the same history?**

- **When it is loaded:** yes for this walk. Every part keeps all it decides by, and what is made again after reading comes out the same. **Here it goes wrong:** if the player ever changes what a recipe needs, the running game goes on reckoning the clerks' work with the old weights, and a loaded one uses the new ones ([cost/packed](../../crates/cost/src/packed.rs)). From that day the two part.
- **On another number of threads:** yes. Work is cut into pieces of fixed size and put together in a fixed order, and luck is asked for by name.
- **When it was looked at on the way:** yes. Looking back reads worlds of their own, and a card changes nothing.

**Before any of this,** `works`, `building` and `banks` will not compile: they use two calls ("stop this project", "this was given up") in an older form than the board has now.

**My largest doubt** beyond these is time. Five coin histories of forty years are two hundred years to live. That is ten minutes or more at rest, and until then nobody can tell chance from cause.
