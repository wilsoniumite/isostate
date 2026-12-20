# Incomes from work and property, and one rule for every need

## Today

All the households of a town share one purse. Five budgets are cut from it at fixed shares of the average (0.375 to 2.05), the same in 1750 and in 2050, and they steer food alone. Landlords are always 1% of a town's people. Meat and milk are named in the code (`preview_meals.rs`). Tastes begin to lean toward services in 1900, because the calendar says so.

This is where the game's own question lives: who earns from a machine, and who lives on wages. So the groups have to be real.

## Groups by what they live on

Each town keeps a handful of groups. A group is the people who live on the same thing:

| Group | Lives on |
|---|---|
| Hands on the land | wages of farms, woods and mines |
| Hands in shops and works | wages by the kind of work they do |
| Clerks, masters, teachers | wages for judging and clerking |
| Keepers of shops and works | what is left when the bills are paid |
| Owners of land and shares | rents, royalties, dividends |
| The old, and those without work | savings, family, the parish, pensions |

Each has a number of people (from their ages and the work there is), an income that is really paid to it, and wealth: money, land, shares in works. People move between groups as work comes and goes, and take their share of the wealth along. The five fifths on the screen are then read off the groups, where today the groups are read off the fifths.

The core has most of the pieces: people by single years of age, who works, hours by class of work (`tasks.rs`), pay by class as a reading that steers nothing yet (`pay.rs`), and who paid into each works (`owners.rs`).

## One rule for every need

A household has needs: food, warmth, room, clothes, light, drink, getting about, company, care. The first of each matters most, and some have an end: nobody eats three dinners. A good serves one or more needs by so much, and matter can say how much: calories, warmth, hours of light, kilometres.

**A household spends its next shilling where it does most good.** That gives, with no further rule:
- bread first, then meat when the price falls;
- coal in place of wood, and gas in place of candles;
- a smaller share for food as people grow richer, and more for things without an end, whatever the year;
- going without, when there is nothing to buy.

The kitchens built on 16 December already work this way for food, with a cupboard for each food. This makes the same rule serve every need, and it deletes the special case for meat and milk, the limit on drink, the landlords' own diet, and the lean of 1900.

Some liking for variety belongs in it: a family with two cheap foods eats both. One number for each need, in the data, with its source.

Rest is a need too, and the same rule spends a household's hours: [hours.md](hours.md).

## Saving

People save for old age, for a bad harvest and for their children, and more when interest is high. What they lend is what works borrow ([rate.md](rate.md), piece R2). Build the two together.

## Pieces

1. **Purses by group.** Wages, rents and profits go to those who earned them. Landlords become the people who own land. `families.rs` and its shares leave the core here.
2. **One rule for every need,** tried on a bench of single households before it enters the game: poor, middling and rich, in a good year and a dear one.
3. **The yearly table** of need and good by town and group, and the People screen ([screens.md](screens.md)).
4. **Saving,** with the rate (rate.md, R2).

## Built

On 18 December 2026, on the branch `one-budget` ([rules/wants.md](../rules/wants.md)):
- Piece 1 in part: two groups by what they live on, the hands and the owners, each with its own purse and the owners counted among the people. The five fifths went. Not yet: groups of hands by class (they earn one wage a town), the old and those without work as a group, owners counted by what they own, and `families.rs` out of the core.
- Piece 2: one rule for every need, on a bench of single households (`tests/wants.rs`). The special case for meat and milk, the drink limit, the landlords' diet and the lean of 1900 went. Food's number for variety is fitted to Allen and others (2009); the others are still picked by hand.

On 18 December 2026, on the branch `earners`, piece 1 went further: each purse gets what its group earned or owns. The works' pool is the owners' alone, so the hands hold no shares and have none of the works' dividends; the merchants' dividends are the owners', who keep the shops; and the month's new money goes to the hands and the owners as far as each holds money, where it went to the hands by head ([rules/money.md](../rules/money.md), "Who the new money reaches"). The hands' income was 1.17 to 1.29 times their pay from 1750 to 1850 (planets 1 to 3, both densities); it is now 1.02 to 1.05: pay, pensions and their part of the new money. The common fund's dividend stays by head, being the rent paid out by head under the commons. Still not built: groups of hands by class, the old and those without work as a group, owners counted by what they own, and the lorries' till, which the hands still put into and are paid out of as owner-drivers ([rules/tasks.md](../rules/tasks.md)).

On 19 December 2026, on the branch `families-out`, the great families left the core: `families.rs`, their purses, works, land, news, records and random stream, and the hired managers of their works. No game the viewer began had any, so a game without them is the same game to the bit. Every works is held by shares now ([rules/owners.md](../rules/owners.md)), and the land's rent goes to the landlords or the fund.

## Done when

No budget is a fixed share of anything, no good is named in the code of the wants, and the screen shows a town's weavers switching from wool to cotton in the year cotton got cheap.

## Rulers

How much of a labourer's budget went on food around 1790 and around 1900; the share of income that goes to wages; how unequal incomes are. Open each source before writing its number down.
