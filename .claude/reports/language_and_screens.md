# The language pass, and the screens that came with it

26 December 2026. Branch `claude/game-language-pass-204bd4`, `main` (0.16.2) merged in. Built with Stella, who asked for it to be released.

## For whoever merges

* **`world::FORM` has to go up.** What is kept has changed: the record has two more kept measures (`unmet`, `demand`) and one made of
  others (`balance`). FORM stands at 47 here, the same number as on `main`, and a save of 0.16.2 would be misread. `merge-1` has 48.
* `Doing::Changing`, `El::Change` and `El::Shade` are new in `ui`; `TreeBox` has a field `change`; `Tool` has `at`; `Act::ChangeHere`.
* **Treaties without a number yet:** *What a good usually costs* (`Record::steady_prices`: the middle of all years, inflation taken out,
  one for the whole region; goods are ranked by it and nothing in the economy goes by it). *What demand is* (used here, and asked for in vain
  by those who would have used it; no merchants, no filling of stores; a service counts as used when it is sold).
* Whoever writes a card from now on: a sum is one row and its lines are in its tooltip, so its last line has to be what the others come to.
  What is wrong with a thing goes into `cards::ALERTS`.

## What changed

* **Goods.** Supply, demand, balance and price, over twelve months. Before, they were the last month times twelve, so every harvest good was
  short for eleven months and drew the graph in the twelfth. Ranked and drawn by the steady price. Producers and buyers on a good's card count the
  same twelve months.
* **Graphs with several lines** reach to twice the 95% height of their highest line. What goes beyond has an arrow and its number. A single line
  is never cut. (`plot::held_down`, with tests.)
* **Services were missing in "used".** Families spent 34,560 pounds a year on theatre and the record knew of about a thirteenth of it. `demand` counts
  them; `used` itself is as it was, and whoever goes by it for services should know.
* **Cards** of works, firms, banks, groups, towns and goods: alerts, headline numbers, inputs beside outputs, shaded rows, sums in tooltips.
* **Money:** "What people are paid for" is gone. It counted all coin that changed hands and so gave another rent and other wages than the list above it.
* **Ctrl-click** on cards, in a town's goods, in the idea tree and on the map.
* **Words:** some six hundred phrases. Labour, transport, profit, supply, demand, shortage, expensive, average, zero, "you". `£61.3M` and no "a year"
  where a number stands alone (`Words::alone`).
* **For testing:** `iso-run view --script` has `tree` (all that a page and its tooltips say, with the key of each phrase), `put`, `edit`, `ctrl`.

## How it was tried

* All 52 smoke tests pass, on the branch with 0.16.2 merged in. The one for earlier days first failed and was right: demand was not put back on the
  board. It is now (`then.rs`), and the test reads the headline number of the town card where it read a line.
* The history is the same to the last bit as that of `main` in five countries: planets 7 and 5 from 1750 with two kinds of luck each, and planet 7
  from 1900. The start of 1990 was still running when this was written.
* Unit tests of `ui`, `record` and `market` pass, four of them new.
* Every page and a card of each kind were walked through in a country of 1800 and in three of 1752, and `check` finds nothing cut or lying on something else.
* Ctrl-click was driven like a hand would: money to a firm and an idea to a town stand on the page of edits afterwards, and the form for a good opens with that good.

## What is known to be weak

* The encyclopedia (goods, recipes, ideas, minerals) and many long tooltips still have the old voice. Stella wants another pass later.
* A town's demand and its imports are not joined: a town that lives on imports shows a shortfall, as it should, but nothing on the card says who fills it.
  The tooltip of the balance would be the place.
* On the works card equipment is listed plant by plant, also when several are alike.
* The Mac key was not tried on a Mac.

## For the notes and the page of what is new

* *The goods page speaks economics now.* Supply, demand and balance, each in its own unit, sorted by what is really short.
* *One mad price no longer flattens the graph.*
* *Hold Ctrl.* Everything you can change lights up. Click it.
* *Cards got shorter.* The rest is one hover away.
* For the page in the game, if they please: "The word profit has been discovered. It had been left over all along." and "Hold Ctrl and the world
  shows you where it can be poked."
