# Ground of one's own

How families live from land they hold, beside the farm that hires. Pages 8, 9, 10, 14 and 15 ask
for it; this says how it is built. Decided on 23 December 2026. What is a guess carries a †.

## Who holds what, and where it is written

- **The land's book** goes on saying `Party::Farms(town)` for every field: *the farmers who sell in
  this town*, great and small. A line for each family in each tract would be millions of lines.
- **Each tract** has one number more, in `fields`: the share of its farmed ground that families
  hold (`Farm::own`). The rest belongs to the great farm, which hires. A common that is open by law
  is for families to nine tenths†.
- **Each town** has a list of who holds the families' part (`Held`): group, hectares, how many of them
  are its own, cows on the common, and how well it has kept its ground. A group is some hundred
  families, so this is some forty rows a town.
- **The books** have the rent: one lease for each group, from it to the farms' purse, for the
  hectares that are not its own. That purse pays landlords and part owners as before. Whoever cleared
  a piece owns it and pays nobody.

## The year on it

`fields` grows everything for both sides with the same soil, course, weather and beasts. Only what
has to be done and what comes in is divided, by `own`.

- **Hours.** A family's hours are used where the next one brings most: hire, bench, own ground, rest.
  `fields` posts for each group how many hours its ground asks for in the coming weeks and what each
  further one bears (`Board::holdings`). The group (`people`) gives as many as bear more than rest,
  and stands on the hiring day with those same hours, at what they bear at home. So nobody works for
  less than their own field brings, and a dear harvest wage still draws them.
- **Neighbours** help each other: hours of all families of a town go to what is most pressing. Who has
  given less than his ground asked for gets as much less of what it bears (`Held::care`).
- **Teams** are the great farm's. What they eat and wear for families is a debt, paid in corn at the
  threshing.
- **The harvest** goes into the family's own store. Wheat and rye are ground at home by hand. It eats
  from there first and buys only what is lacking. What is more than it needs until the next harvest it
  brings to market, a part each week; more if it owes rent.
- **Hay, straw and the beasts' corn** stay in the family's ricks and are never entered, like grass.

## What moves ground from one to the other

On the tract's own day, once a year: what could each side pay for this ground?

    family more than great farm = hand hours × (wage × (1 + watching) − what the family's hour brings elsewhere)
                                  − what its teams and machines cost it more

The great farm pays somebody to watch hired hands (an eighth of the wage†). A small farm has a team
or a machine for a few days only, and pays half as much more† for each hour of it. So families hold on when hands are idle, on hills,
with cows and gardens; the great farm grows on plains, when wages are good elsewhere, and above all
when machines do most of the work. `own` goes a sixth† of the way each year. A family that cannot keep
all it holds with its own hands gives up the rest. One with hands to spare asks for some. That is how
a family farm becomes a great one and back: the ground passes to the side that hires, not the name.

## What happens at

- **A death:** the part of those who died goes to the generation thirty years younger, as coin and
  shares do (`Call::Ground`). The young have none until then, or ask for ground that is free.
- **A move:** those who go leave their ground to those of the group who stay. When a tract changes
  market, its families' part goes along with its people.
- **A bad year:** they eat, then sell less; hire out more, since their field asks for fewer hours;
  the rent is let down to what the ground leaves; then they sell ground of their own to whoever in
  the town has coin, and rent it back. Ground for which nobody works goes back to the farm.
- **An enclosure:** the cows' right ends. Landlords have seven tenths of the common (as before); the
  rest becomes the families' own, by the cows they had there.
- **Free land:** a group with idle hands and too little ground asks for wild ground its people have
  heard of: near their own fields or, while their town has none left worth the way, in another town's
  country (`moving`). `Call::Claim`; `fields` picks the tract that would feed them best, not the one
  that would sell best. The clearing is theirs to do, in slack weeks. Nobody has a market out there
  at first: they live from it, sell what bears the way, and when some hundreds live there `towns`
  founds a post.

## The first day

By reason: the same comparison, with an hour elsewhere worth what a labourer earns times the chance
of a place. So plains near towns are great farms and hills are not. Among families by age, since
ground comes with marriage and with the death of parents (from 20 to 40). Smiths and weavers of
the villages have a garden, a twentieth of a hectare a head†. Cows on the common belong to all who live
beside it. Part of what is held is owned: what does not belong to landlords, by `LET_SHARE`.
Stated without a reason: that chance of a place, 0.7†.

## What it costs

A tract's day: one blend of thirteen numbers, some two hundredths of a millisecond in all threads
together for a thousand tracts. A town's day: one pass over forty rows. Goods are entered once a week for each
group, milk each day. No tract is ever multiplied by a group.

## What it leaves out

All families of a group hold alike: rich and poor smallholders of one age are not told apart. Families do not hire each other
and do not own teams. Both would be a kind of `Group` more, not another design.
