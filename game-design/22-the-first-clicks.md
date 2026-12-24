# 22. The first clicks

*Written on 24 December 2026, after Stella had clicked the [sketch](sketch/the-marlows.html). The lines in quotes are hers, and they decide. The rest is Claude's proposal. Where this page differs from an earlier one, this one is right.*

You pressed January once and stopped. That is the most useful thing the sketch could have told us.

> "I love actually the way the sandbox looks and just looking at the towns, and that's what really makes me want to interact with it."

**So the land is the game's first pull, and the loop is what you do once you are looking.** I had it the other way round. No more sketches beside it: the next trial happens in the sandbox itself, on its own towns and hills, or it tells us nothing.

Four things follow.

## 1. Every book is open from the first minute

> "Lots of information at my fingertips really excites me when I get going."

You want to look at everything you might one day have, and pick what to hunt for. I had hidden half of it, so that nobody could read the future. That was wrong. You know about railways anyway.

| Book | What you can leaf through in January 1750 |
|---|---|
| **Gifts** | All fourteen gold cards ([16](16-what-only-you-can-see.md)), with rule and lock. Press the lock, and the known places light up. Yours glows |
| **Skills** | All five trees with all forty cards, for each of the family. What she has, what she can reach next, what she would need |
| **New ways** | The whole tree of technologies to 2050, every box with its name, picture, what it eats and what it waits for |
| **Laws** | All twenty-four questions with every answer ([19](19-laws-and-towns.md)) |
| **Habits** | Your own, and those of the three houses |

On each of them you can set a **pin:** *I want this.* It then lies on the desk, with the next step to it. A pin is a wish and costs nothing.

One thing stays shut: none of them says what a thing would bring *you, there.* That is still the game.

## 2. The row of notices

> "It acts as the tutorial, right?"

Yes, and I think you are right that this is its real job. It is a row of small round pictures along the top of the land. Rest on one, and it says one sentence. Click it, and you are where you can do something about it. **Right click, and it is gone. Ctrl and right click, and that kind never comes again.** (A page in the settings brings kinds back.) Nothing opens by itself and nothing covers the land.

| Kind | Looks like | For example |
|---|---|---|
| **Somebody asks** | A face | *Clayford asks for its coal at last year's price.* *Tobias would like to move to Skell.* It stays until its day, and says what not answering means |
| **Something is going wrong** | Red edge | *The nail works has lost money for two years.* *In January you will owe £82 and have £60.* *The pit has four years left* |
| **Something lies unused** | Grey edge | *Nobody is learning at Skell.* *Edmund may pick a card.* *There is £140 in the box.* *Tobias carries no habit.* *This spring is yours, and you have nailed up no law* |
| **Something happened** | No edge | *The Vances have put stakes at Carr.* Goes by itself after a season |

**The grey ones are the tutorial.** In January 1750 five of them wait, in this order, and each goes when it is done:

1. *Judith can use coal that nobody else can.* Click: her card, and its lock lights three black hills.
2. *You have not looked at the trade yet.* Click: the trade of the towns round Garing.
3. *There is £140 in the box.* Click: the box, and what others have paid for with theirs.
4. *Ruth is fourteen and learns nothing.* Click: the map with whoever would teach her.
5. *You have no wish yet.* Click: the five books.

After the first January comes a sixth: *The tool works did well. Always?*

**One rule keeps it honest: a notice says what is wrong or unused, never what would be good.** "You have a gift and no furnace that needs it" is allowed. "A furnace at Garing would pay" is not, or the row plays the game and you click it away. If more than seven lie there, the grey ones fold into one.

**A works that loses money.** The notice leads to its card, and there you see its last five years and why: iron went up, or the Vances sell cheaper. You may **close it before it closes itself.** Then you sell what stands, keep the ground, and the town takes it less badly, because people heard it from you in January and not from a locked gate in June. Or you wait, because you think it will turn.

## 3. Laying a line

> "Just like clicking points on the map and watching the viaducts appear and seeing the cost estimate for like that stretch of rail."

At the table you thought that a click on two towns would do, and I wrote down just that. But you were not looking at the land then. This is better.

- **Click where it starts.** From there a line follows the pointer over the land and finds its own way round the hill.
- **Every click sets a peg.** The stretch behind it stands there as a pale model: cutting, bank, bridge, viaduct, tunnel. On it stands its cost, and dear stretches are drawn thicker. Pull a peg, and the arches grow or vanish.
- **Click on the last town, and you are done.** Two clicks are enough if you don't care. Ten if you love it.
- **Then who pays,** as for everything.

No signals, no sidings, no timetables. Straight and dear, or winding and cheap, is the whole decision, and it is a real one: a train needs coal for every metre it climbs, for a hundred years.

**How many trains?** I would let you set one thing on a line of yours: how often it runs, in four steps. Too few, and carts still wait at the station. Too many, and they run empty. It starts out right, and a grey notice tells you when it no longer is. Later you come back, as in OpenTTD: a second track, better engines, a straighter piece where the first one was cheap.

**The best news of the night:** the sandbox can nearly do this. The code that finds a line already takes a whole row of points, and knows cuttings, viaducts and tunnels with their cost (`sketch` in `crates/building/src/hand.rs`). Only the button passes on no more than two.

## 4. Watching it work

> "And then you build the road, which costs a chunk, and then the profitability of both of your industries like improves. Because you're just shipping is less of a cost on both ends, right?"

Right, and one has to *see* it. On the card of every works stands what it paid for carriage, year by year. In the January after the road, light runs along it from end to end, and at both ends stands what was: *Garing paid £38 less to its carters. Skell £21.* The road itself may never earn a penny. On its own card stands what it has saved everybody of yours since it was built, beside what it cost.

And because the towns are what you like looking at: a line that carries much gets a busier station, and then houses behind it. That comes out of the sandbox by itself.

## What this changes in the plan

"The sandbox with a purse" ([15](15-what-you-played.md)) stays the first thing to try. I would now put three things into it from the start: **your own line with pegs, the row of notices, and the five open books,** even if most cards in them do nothing yet.

## Open

- **The row was a "maybe".** You have also said that event pop-ups wear out. The difference is that nothing here stops you, and that you can shut up any kind for good. If it still nags, the grey ones go after the first ten years.
- **Whether hunting survives open books.** Somebody may look up the best gift and the best way once and for all. The locks should prevent it, because each map has others.
- **Trains per day** may be one knob too many. Try the line without it first.
