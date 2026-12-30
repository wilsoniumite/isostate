# No carter in town

30 December 2026, late. It began with a question about hunger: why does the largest town of the first country have bread for three weeks at Christmas 1836, with wheat at 2.95 pounds a million kilocalories, while it costs 0.68 in Streetford, 66 kilometres away, where barns and larders are full?

## What the tool said

`iso-run gaps`, all goods, the year 1836, 0.18.31. A quarter of all that would have paid to be carried from town to town, and was not, stood there for want of a carter. The carriers of Halmouth, the largest town, said that a load would wait **264 days**. Their fare by road was 1.3 times what it cost them; by sea it was **12,770 times**. And **seven of the seventeen towns had no carrier at all in the whole year**, among them Crosshurst with 92,000 people and Streetford with 90,000 and the cheapest wheat in the country.

## The cause

A merchant who sends a lot is told how long it will wait, and the day on which it arrives is fixed at once (`trade/sending.rs`). It does arrive on that day. The hours that it takes stand in the book of the carrier until his carts have done them (`carrier.rs day`), and there whoever paid for a better place goes first. As long as well paid loads come in as fast as the carts can take them, the cheap ones are never done, though all of them were delivered long ago.

So a phantom grew in the books: 580,000 hours of loads at the two cheapest places in Halmouth, 703,000 in Streetford, where the carrier had ten hands left. For its sake

* nobody was taken on at the two cheapest fares, for years;
* merchants heard of a wait of months, and above fourteen days none sends anything (`CLEARS_DAYS`);
* the fare went up week after week while loads waited, by sea without any end;
* most likely, carriers hired hands and laid in feed for loads that were not there, until they had no coin left. A town whose carrier had come to an end kept the book, 156,000 days long, and nobody ever brought him anything again.

## What was done

Whoever was promised to be on his way within fourteen days has left the book by then, from every place (`carrier.rs day`): a fourteenth part of each queue a day comes first, and the rest of the day's work goes from the best place down as before.

## What came of it

| | 0.18.31 | with it |
|---|---|---|
| goods from town to town, tonnes a month, 1836 | 36,961 | 44,429 |
| wait in Halmouth, days, 1836 | 264 | 22 |
| **towns that have a carter, 1840** | **10 of 18** | **18 of 18** |
| goods from town to town, tonnes a month, 1840 | 49,768 | **62,563** |
| worth that stands still for want of a carter, pounds a week, 1840 | 5,796 | 1,374 |

Three histories of four years from 1836: made in an hour -0.8 in 100, people in works +1.4, people in towns +1.0, hungry 30,000 → 25,000 in all twelve years together. No clear gain within four years for the country as a whole. The carriers of the seven towns needed most of the first year to find hands and horses again.

## What is left

* The fare by sea is still 3,700 times its cost in Halmouth on the mean of 1836: too few ships (a ship costs 1,239 pounds there and 155 in Stillness), and nothing holds it (`by_hand` has no end on the water).
* By road the fare is held at what men with handcarts would ask, "who are to be had everywhere". Nobody ever carries anything in a handcart. Either they should, or the fare should not stop there.
* Prices lie as far apart as before (wheat 4.7 times between the dearest and the cheapest town, before 5.8).
