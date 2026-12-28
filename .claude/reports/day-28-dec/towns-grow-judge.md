# Why towns do not grow: the judge (wf_188dbfef-8e3, 28 December 2026)

He tested the three investigators in towns-grow.md again. Where the two differ, this page is right.

## Ranking

### 1. Nobody who has coin for a house asks where it would bring most. One street, one lane or one field is asked on its own day, and whoever is drawn for it looks at that one place only (towns/src/streets.rs turn, farm_lane). The houses' second cause (often, purse) and the first cause of the two others (WHERE) are this one cause.

**proven**

WHERE again, lucks 5 and 6, end of 1757: 10.0 > 23.3 in 100 in the streets, 32,900 > 76,500 people. But nine tenths of that is a side door. The same test, only where the street still has front for the houses (WHEREP, luck 5, end of 1756): 10.3 > 11.3, where WHERE gives 21.5.

My own test without a side door (HERE): the builder compares all streets of his town with that lane, pays for plots, waits for goods and orders until his coin ends. Luck 1, end of 1756: 10.1 > 13.6.

With the next cause: lucks 1 and 5, end of 1756: 10.2 > 16.8, 32,900 > 54,200 people (t 28).

Finished rows were set into random streets without asking for front or paying for ground. So the 22 to 26 in 100 of the investigators must not be taken as what a mend brings.

The cause itself holds. In the first months of 1752 a house in the largest town paid about twice its outlay for every one of the 413 who looked, while lanes and fields took most orders.

### 2. The town has no ground. A new street goes off only from a full one, along a line that starts at that street, and in the middle nothing is free. Nobody lays out the field beside the town (streets.rs onward, layout.rs branch). The houses side had it as a side test (ground, +17%); the other two passed over it.

**proven**

Largest town of planet 5, luck 1, 150 days of 1752: 426 builders looked and every one would have gained. 283 found neither plot nor line after trying 9.5 streets on the mean.

EDGE lets him buy a strip through the nearest open field at what plots are worth, or at the field's worth if that is more. On top of HERE, luck 1, end of 1756: 13.6 > 16.4. On top of HERE the two together are lucks 1 and 5: 10.2 > 16.8.

The same looks at land, water, slope, yards and streets are made as for any street, and whoever holds the field is paid.

Much of the want comes from the next cause. A turf house has one room on 324 m2 and 11 m of front, a timber town house seven rooms on 120 m2 and 7 m.

### 3. Proper houses wait for doors, glass, lime and nails, so turf houses are nearly all that gets finished.

**proven**

Goods at cost in the streets (goods,in_streets), lucks 5 and 6, end of 1756: 10.0 > 12.1 (t 6.7); they had +25 to +34% of heads.

On top of the first two causes, lucks 1 and 5, end of 1756: 10.2 > 28.7, 32,900 > 93,100 people.

In my honest lives 25,322 of the 26,350 houses finished in the streets by January 1758 are turf houses (luck 6). With goods at cost some 18,000 of 41,800 are not.

The goods come from nowhere, so the figure is what the want costs and no gain that a mend is sure to bring.

Two mends at the builder's end change nothing. Bidding at once what the whole wait will cost (BID, luck 1, end of 1756): 10.1 > 10.1. Choosing the house that brings most on the ground (GAIN, luck 1): 15.4 beside 15.1, and 98 in 100 are still turf houses. So the cause sits with those who make the goods.

### 4. Whoever has a house of his own never looks for a room where his work is (people/src/rooms.rs look_in, roofs.rs tenants).

**proven**

OWNERS,LETS, lucks 5 and 6: end of 1755 9.9 > 10.9 (t 15), end of 1756 10.0 > 11.4 (t 3.6). Luck 5 at the end of 1757: 9.8 > 11.9.

On top of the first two causes, with HOME, luck 1, end of 1756: 16.4 > 17.8.

I read the patch. No room comes from nowhere, and the cottage is let once he has moved. It is small but there each time. The greater hunger that they saw did not come back: 1,435 > 336 and 172 > 105 on the mean.

### 5. If rooms let at cost a quarter to a third of the country would live in the streets, most of them without work there (ROOMS).

**refuted**

Not run again by itself. With all honest mends (luck 6, end of 1757) 2.6 in 100 of the people on the land sleep in the streets, and 13.1 in 100 of all people have their work in a town beside 17.1 in 100 who sleep there.

It is the upper bound of the first cause, as its finder says, and no second cause. That farmhands fill the towns came of rooms without ground.

### 6. Whoever is free to choose goes where the rooms are; nothing pulls towards a town (people/src/near.rs in_town).

**likely**

No test of its own, by them or by me. In my longest lives the towns slow down: 17.7 in 1757 (three lucks), 20.6 in 1761 and 21.1 in 1764 (lucks 1 and 2).

I read the rule and it is as they say. It does not hold towns back today, since rooms do. It decides where growth ends, once a room in the street lets for its cost.

### 7. A place at work that nobody could walk to costs nothing (WALK).

**not decided**

Not run again. Theirs: 9.6 > 10.2 over four lucks (t 2.8), and nothing on top of WHERE.

Plainly wrong in the code, too small to tell from luck.

### 8. People leave the land because farming is said to bring half of what it brings (YEAR). Named by the investigators as no cause for towns.

**likely**

Not run again. Theirs, end of 1757, four lucks: off the land 37.5 > 46.4 in 100 (t 12), towns 9.6 > 9.5.

It works against the goal. Part of what looks like people leaving the fields is false news, and mending the news will send people back. The comment in people/src/working.rs promises hired work and harvest together, while the code takes the greater of the two.

### 9. Free ground keeps people in the fields (my own suspicion, FULL: nobody may take new ground).

**not decided**

Off the land, end of 1756: luck 5 41.6 > 38.8, luck 1 36.9 > 38.6. Towns 10.2 > 9.9.

The two lucks point opposite ways. Five years are too short for it.

## Everything together

All that could be set right without a side door, at once: HERE, EDGE, OWNERS, LETS and HOME (HOME: nobody moves into a house of his from which he could not go to his work). Goods at cost are not in it. Lives begin from the kept world of January 1752 on 1e6d2783e unless said otherwise.

**In 100 people, in the streets, without > with**

| Ground | Lucks | End of | Share | Heads |
|---|---|---|---|---|
| Planet 5 | 1, 2, 6 | 1757 | 10.1 > 17.7 (t 16) | 33,400 > 58,200 |
| Planet 5, the purse asks and not the street | 5 | 1757 | 9.8 > 15.7 | 32,000 > 51,500 |
| Planet 5 | 1, 2 | 1764 | 9.9 > 21.1 | 36,700 > 77,800 |
| Planet 7 | 1, 5 | 1757 | 10.4 > 16.3 (t 11) | 21,800 > 34,000 |
| Planet 5, newest main (213d45692), lived from 1750 | 1 | 1756 | 9.4 > 21.2 | 30,700 > 68,800 |

So planet 5 has four lucks, one of them in another form of the rule, and planet 7 has two and not four.

**Guards**
- People are the same within 0.2 in 100, and deaths are 1 to 2 in 100 fewer.
- Hunger shows no clear change over the lucks. On the newest main 1,170 were hungry in 1755 instead of 70.
- Hands in works are fewer at first: 5,159 > 4,871 and 4,210 > 3,809 at the end of 1757, and 7,023 > 5,504 on the newest main. By 1764 they are more, 8,324 > 10,703.
- **People who live off the land do not become fewer:** 38.2 > 40.4 on planet 5, 42.0 > 41.3 on planet 7.

**With goods at cost in the streets as well** (from nowhere, with only the first two mends): 10.2 > 28.7 at the end of 1756, lucks 1 and 5.

**From 1900 to the end of 1901, purse form, luck 1**
- Planet 7: people in the streets 53.8 > 54.1 at the end of 1901, hungry 444 > 1,482, deaths of 1901 10,206 > 10,837.
- Planet 5: 38.5 > 38.9 at the end of 1900. The life with the mends stopped on 31 March 1901 because the books of a works and of a site did not balance, by 0.0016 and 0.0002 pounds. The life without them went through. I have not found why.
- Hardly any house is finished in 1900 with or without the mends.

**Time.** In the form in which streets ask, a year takes half again to three times as long, and the first year of 1900 was not done after 18 minutes, where the plain program needs under three. In the purse form a year from 1752 to 1756 takes about as long as before, and 1900 took 262 seconds beside 163.

## Still missing

- Nobody leaves the fields because of any of this. Towns double, and as many live off the land as before, on planet 5 rather more. The new townspeople come out of village lanes. What would draw hands from the land (pay, work, more food from each farmer) is not found, and Stella's fourth goal is only half served by rooms.
- Why nobody makes enough doors, glass, lime and nails, though doors fetch about two and a half times their cost and glass two to three times. In the list of the houses investigator founders mostly decline doors because others make enough, while those others stand idle for want of glass. I only read that list.
- A town of turf houses is no town as in life: 96 in 100 of the houses finished in the streets in my lives are such huts. The share of people in towns can reach 20 without the goal being met. Rooms in proper houses and people who have their work in a town should be counted beside it.
- Where towns stop. My two longest lives slow down at about 21 in 100. That work in the town is the next limit is likely and not shown. England's 21 in 100 about 1750 is from memory; comparison/ has only the note beside IN_TOWNS.
- Nothing was lived beyond 1764, so whether the later turn back to the land (62 to 64 in 100 by 1777) also empties the larger towns is open.
- Why hands in works are fewer in the first five years, and why the books failed in the life from 1900 on planet 5.
- Shop rents still run away (up to 123 pounds a year for a front room where families pay about one) and go into the price of ground in the middle of towns. I did not try what mending that does for building there.
- Whether the clean patch, with no switch on, gives the same history as main: not checked with tools/alike.sh. Single trials rest on one or two lucks of planet 5: HERE alone, WHEREP, BID, GAIN and the purse form without the owners have one each.

## Brief

**The goal it serves:** people are drawn out of the fields into towns, and of that the first half: a town has ground and rooms for whoever has a reason to live there.
**Yours:** in towns/src the files streets.rs, lib.rs, ground.rs, layout.rs, today.rs and cottages.rs, and in people/src roofs.rs and rooms.rs.
**Must not change:** no house, ground or coin comes from nowhere, nobody is told to prefer a town, and no share of rooms is kept for it. A lane is still built where a room there brings more.
**It worked if** at the end of 1757 some 15 to 19 in 100 people sleep in the streets where today's program has 10, on planets 5 and 7 and under four kinds of luck, with as many people alive, no more dead and a year that takes no longer than now.
**Leave out:** who makes doors, glass, lime and nails, the rents of shops, what farming is said to bring, and the founding of markets. Others have these.

Lane B. Begin from the patch right-together.patch in D:/WS/isostate-work/scratch/towns-grow-judge/patches. It goes on main at 213d45692 and is switched on by the variable TRY with the words HERE,EDGE,OWNERS,LETS,HOME, and with PURSES for the form that you should build. It is a trial and not finished code: take the rules from it and write them properly, without switches.

What is known. Today every street, every lane and every field is asked once a year whether somebody would build there, and whoever is drawn looks at that one place. Lanes and fields are ten times as many as streets, so they get the houses, though a room in the street lets for half as much again. In the largest town of planet 5 every builder who looked in the first months of 1752 would have got about twice his outlay back, and two in three of them found neither a plot nor a line for a new street. With the rules below towns came to 17.7 in 100 on planet 5 and 16.3 on planet 7 by the end of 1757, beside 10.1 and 10.4, and to 21 by 1764. Nothing came from nowhere in those lives.

Build three things in this order, a commit each, and weigh each by itself.

First, the purse asks and not the street. A master mason, a publican or a widow with some pounds to lay out thought once a year about where he could let best within his reach (from memory). So whoever has coin beyond his living has one day a year of his own. He weighs the streets of his town, a lane that he knows and the fields where hands walk far to their work, by one sum: what a house brings there for what it costs, with ground, front and waiting in it. He orders in the best place and goes on to the next, until his coin ends, one more house would not pay, or the joiner could not serve him. What he has ordered on the same day counts in both of these. One new street is enough for one man and one year. The street keeps its yearly day for wear and for pulling down what is old. The questions of the street, the lane and the field in streets.rs (turn and farm_lane) become this one, and what a works builds for its own hands stays its own. Do not go through every street of a city for every purse: work out once a day for each town which streets have front left and which places are best. In the trial, where each asker looked at every street, a year took up to three times as long, and in 1900 it hardly moved.

Second, a field beside the town becomes a street. Whoever held such a field laid it out and sold or let it by the plot, and small masters built two or three houses each on it (from memory; look it up). Today only a full street sends out another, along a line that begins at that street, and in the middle of a town there is no room for one. When no street has a plot or a line, look for the nearest open ground on which a street can lie, with the same looks at water, slope, yards and other streets as now, and pay whoever holds it what plots are worth there, or what it is worth as a field if that is more. In the trial the builder buys the whole strip. Better is that the holder lays it open and sells plot by plot, so that a small purse can build too; lay_open in ground.rs turns a field into plots that stay the holder's. That form has not been tried, so weigh it against the other.

Third, people live where their work is, whatever they own. A clothier whose work had come to be in the town took a room there and let his cottage. Today a household with a house of its own never looks for a room, and a family moves into an empty house of its own even where it could not get to work from it. Whoever has had his work in the town for a season looks there like a tenant, by the part of his household that works there. Once he has moved, as many of his houses out there are let. Nobody moves into a house from which he cannot go to his work. By itself this brings one to two in 100.

How to see it. Live planet 5 and planet 7 with the cut 120,160 and four kinds of luck from 1750 to the end of 1757, two of them to the end of 1764, against the program you began from, and print tools/goals.py. The branch look/towns-grow-judge holds three tools for this, which only read: iso-run run with --rooms says each year what stands, is ordered, finished and given up in streets and lanes; iso-run rows says what each row waits for; iso-run off-land with --now and --rooms says who sleeps in the streets and where he works. They have not been through the smoke tests. Give three figures beside the share in towns: people who have their work in a town, rooms in the streets that are not in turf houses, and seconds a year. Live 1900 for two years on both planets. The trial stopped on planet 5 on 31 March 1901 because the books of a works and a site did not balance by a hair, and on planet 7 more people were hungry in 1901: find out whether your rule does that. Watch the hands in works, which were fewer in the first five years and more by 1764.

What not to do. Do not measure yourself against the trial WHERE, which gave 21 to 23 in 100: it set finished houses into streets that had no ground for them, and nine tenths of its gain were that. Do not let builders bid more for doors, and do not let them choose the house that brings most for its ground: both were tried and changed nothing. Do not forbid turf houses in streets; that was tried on 25 December and nobody built after the first year. They go when doors and glass are made, and with these at cost the same rules brought the towns to nearly 29 in 100. Do not promise that people leave the fields: in no trial did fewer live off the land. If the share in towns rises and that does not, the piece has done its part.

## Patches

- D:/WS/isostate-work/scratch/towns-grow-judge/patches/right-together.patch (the honest mends alone; goes on main 213d45692 and on 1e6d2783e; TRY=HERE,EDGE,OWNERS,LETS,HOME and, for the purse form, PURSES)
- D:/WS/isostate-work/scratch/towns-grow-judge/patches/trials-judge.patch (all switches of the three investigators and mine: HERE, EDGE, PURSES, WHEREP, BID, GAIN, FULL, HOME; goes on branch look/towns-grow-judge, commit 325c808dc; set TRY and ISO_TRY to the same words)
