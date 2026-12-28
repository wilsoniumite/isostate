# Ground of one's own

How families live from land they hold, beside the farm that hires (pages 8, 9, 10, 14, 15). Numbers come from
`comparison/reading/holdings.md` or are guesses (†).

## Who holds what, and where it is written

- **The land's book** says `Party::Farms(town)` for every field: *the farmers who sell in this town*,
  great and small.
- **Each tract** has one number, `Farm::own`: the part of its fields and grass that families hold. The
  rest belongs to the great farm, which hires. A common has rights: four fifths by holdings, one fifth is
  waste, open to all who live beside it.
- **Each town** has a list (`Held`): for each group its hectares, how many are its own, its part of the
  beasts, how well it keeps its ground, what it still has to clear.
- **The books** have one lease for each group, to the farms' purse. That purse pays landlords and those
  who own the great farm: households of business and property. Its hands have their wage and no part of it.

## The year on it

`fields` grows everything once, with one soil, plan and weather. Only what has to be done and what comes
in is divided by `own`.

- **Hours.** `fields` tells each group how many hours its ground wants this week and what an hour bears
  (`Board::holdings`). `people` gives as many as bear more than rest, the hours between meals first, and
  offers the others for hire at what they bear at home. On a morning when more is ripe idle hands go too.
- **Neighbours** help each other. Who gave less than his ground asked gets as much less of what it bears.
- **Teams** are the great farm's. What they cost, wear and all, is owed and paid in corn at the threshing.
  So is bought dung and lime. Marl they dig themselves.
- **The harvest** goes into the family's own store. Wheat and rye are ground at home. They eat from
  there first, buy what is lacking, and sell a part each week of what will be left over at the next
  harvest. Whoever lives from a field sows his bread first.
- **Hay, straw, the beasts' corn** never leave the yard. The beasts get corn of what is over when the house has its bread and
  seed until there is new corn, as much as they need until then and are worth, horses and cows first. What those lack they have from the great
  farm's barn and owe for it; the pig lives on what is over, or goes to the butcher.

## Who gets the ground

On the tract's own day, once a year: what could each side pay for it?

    families more = hours × (wage × (1 + watching ⅛†) − what their hour brings elsewhere × (1 + ½))
                    − ½† of what teams and machines cost

A small farm needs half as many hours again and has a team for a few days only. So ground goes to families
while hands are idle, on hills and with cows; to the great farm on plains, where wages are good elsewhere,
and when machines do the work. A sixth† of the leases end each year, and only leases: what a family owns
stays its own until it sells it. And no family lets the field go that it has its bread from. Whoever
cannot keep his ground, family or great farm, lets some go; a family with idle hands asks for some.

## Who breaks new ground

Beside their fields families and the great farm both do, each for himself. On the day of the tract each asks what a further hectare would
leave, at what an hour costs him. For the farm that is the wage. A family breaks it in hours that it has over, at what those are worth to it,
and works it afterwards with half as many hours again as the farm, at what they would bring elsewhere.
He plans what he can do within the year: the farm as far as its coin reaches beyond the harvest's wages, the families as far as
they have idle hours, and no more ground than those would keep afterwards. What he has comes first: whoever did not come to all that his
fields asked for has so much less for new ones. Ground stays what it was until it has been
worked, in the hours of a day that are left over. Then it is his who broke it, and no landlord has a part of what families broke. What is not done
within the year is forgotten and thought of anew. Nobody waits for anybody else's list of work.

## What happens at

- **A death:** that part goes to the generation thirty years younger (`Call::Ground`), and the house on it.
- **A move:** those who go leave it to those of the group who stay. When a tract changes market its
  families' part goes with it, and stays with the same families.
- **A bad year:** they hire out more; the rent is let down; the hungry sell ground of their own to households
  with coin and rent it back; who is two quarters behind sells a field (`fields/estates.rs`), to a neighbour
  who then works it or to somebody in town whose tenant he becomes; who owes for three quarters and has nothing to sell loses a part.
- **An enclosure:** landlords have seven tenths of the common, the families the rest for their cows.
- **Free land:** a group with idle hands, or with hours at a bench that bring less than a field would, and food for half a
  year asks for wild ground (`Call::Claim`); whoever has not half a farm goes at once. A craftsman without work, or hungry, becomes a farmer
  within weeks. Young people who set up a farm take their part of the bread in the house along. A few heifers are no living:
  the hours that they do not need go to the plough.
  `fields` picks where an hour feeds them best, near rather than far. A hectare of forest takes 420 hours
  now and 450 for the stumps nine years on, one of grass 130. It is theirs from the day on which they stake it out, a field when they
  have given it those hours (`fields/breaks.rs`), and while there is enough of
  it nobody pays more rent than that work is worth. They put up a cabin there with their own hands, out of logs, turf,
  clay or loose stones, whichever lies there (`people/roofs.rs`), and nobody goes out so late in the year that it
  would not stand by the frost. In time there is a post.

## Farms that need hands, and hands that need work

Mended: the farm spent its coin on hedges in spring; the hungry asked the more
for an hour the dearer bread was; rye fed nobody without a mill; a farm with full ricks and an empty purse
could not pay. It pays in corn (`fields/hands.rs`, `Board::in_corn`). Not mended: when nobody is hired
the idle still come down only over months from the wage they remember.

## The first day

The same comparison for each tract, with a chance of 0.7† of a place elsewhere. Of the people on the land 35
in a hundred live from a farm (`LivesOn::Land` with no trade), the others from hire. Ground comes between
twenty and forty: some five hectares to a home of the first kind, one or a garden to the second.
`LET_SHARE` of it is let.

On new land each family holds what it broke in the summer before, all of it its own, as much as feeds it and as two people can clear
in a winter or two; the crops are those of every claim (`held::eats_first`), and its cabin stands there.

## What it costs

A tract: thirteen numbers blended. A town: a pass over its list. Goods are entered once a week, milk each
day. Whoever claims wild ground looks once over all tracts: one group on a day, or none.

## What it leaves out

Families of one group hold alike, do not hire each other and own no teams. A farm hand who comes to enough
ground is still called one.
