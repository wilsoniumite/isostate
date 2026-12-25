//! What is given about banks and about those who save and borrow. The rates themselves are
//! not given: they come out of these, of what a bank holds, and of what it has lost.

pub use cost::SAVERS_ASK;

base::givens! { pub GIVENS:
    // Beginning
    /// People to one bank on the first day. Everywhere else an attorney brings lenders and borrowers
    /// together.
    FIRST_BANKS = 500000.0, "people to a bank", ReadBefore, "comparison/reading/banks.md: 12 country banks were at work outside London in 1750 (Hodgson 2021), for some six million people, from memory; 119 in 1784, 280 in 1793 and 707 in 1812";
    /// The year by which there were as many as there would be.
    BANKS_BY = 1812.0, "year", ReadBefore, "comparison/reading/banks.md: 707 country banks in 1812 (Hodgson 2021), the last of the four years that are noted there";
    /// The same in that year, and in every later one. Between the two it falls by the same part every year.
    LATER_BANKS = 15000.0, "people to a bank", ReadBefore, "comparison/reading/banks.md: 707 country banks in 1812 (Hodgson 2021), for some ten and a half million people, from memory. On the way there it gives 73,000 in 1784 and 44,000 in 1793, where it was 60,000 and 30,000. Later there were fewer houses with more doors, about as near to everybody";
    /// What the owners of such a bank have in it on the first day.
    FIRST_OWN = 10000.0, "pounds", ReadBefore, "comparison/reading/banks.md: a usual country bank's own money, 10,000 or less, about 1800 (Gent, p. 256, from Pressnell)";
    /// How long people are given to make up their minds about putting coin into a bank.
    ASKS_DAYS = 60.0, "days", Chosen, "a guess: subscriptions for a country bank or a turnpike lay open for a month or two";
    /// With this share of what was asked for a bank opens. With less everybody gets theirs back.
    OPENS_WITH = 0.5, "share", Chosen, "a guess: every pound is of use to a bank, but half a banker keeps no clerk";
    /// When a bank has less than this of what its partners put in, it looks for more.
    LOST_MUCH = 0.5, "share", Chosen, "a guess: with more than half left a house hopes to earn it back";
    /// Of what a bank owes, the part that is notes, for somebody who has never seen one.
    IN_NOTES = 0.36, "share", ReadBefore, "comparison/reading/banks.md: over half at Lincoln in 1808 to 1815, never more than 22 in a hundred at Bristol (Gent); the middle of the two";
    /// What an attorney takes for finding a lender and writing the papers.
    PAPERS = 0.0025, "of a loan", Unchecked, "from memory: the act of 1713 that capped interest allowed five shillings for a hundred pounds";

    // Risk
    /// Of a safe loan, the part that could be lost in a bad year. So much of it a bank
    /// lends from its owners' own coin.
    AT_RISK_SAFE = 0.1, "share", Chosen, "a guess; country banks held about a tenth";
    /// Of a venture loan, the same.
    AT_RISK_VENTURE = 0.35, "share", Chosen, "a guess: about what a plant loses when it is sold in a hurry";
    /// Of what a bank owns, the most that it lends to one and the same borrower. More than one country
    /// bank fell with one good customer.
    ONE_NAME = 0.25, "share", Unchecked, "from memory: the Basel rule on large exposures, a quarter of a bank's own capital; the American act of 1864 had a tenth. comparison/reading/banks.md: Bristol Old Bank lost 0.79 in a hundred a year, and 0.49 without one bad firm (Gent, pp. 233-234)";
    /// What a bank asks more for a loan in a town [`NEAR_KM`] away, where it sends somebody with coin for a part of a large plan.
    /// Twice as far is twice as much.
    RIDES_THERE = 0.005, "a year", Chosen, "a guess: some days on horseback for a loan of some hundreds, and nobody of its own to look at the walls";

    /// Of what a bank owns, what it has to lose in one month before the town hears of it.
    TOLD_FROM = 0.1, "share", Chosen, "a guess: a tenth is talked about at the market";

    // The till
    /// How much of all that can be asked for on demand, savings and notes, usually comes or goes in a week,
    /// before a bank knows its town.
    UNREST = 0.02, "share a week", ReadBefore, "comparison/reading/banks.md: it makes 14 in a hundred a year, and Hoare's reserve and its reckoned danger of running dry imply 12 to 16 (Temin and Voth 2006, a sum)";
    /// What it costs to be a pound short for a year when savers stand at the counter: coin
    /// called back in haste, and trust.
    SHORT_COSTS = 0.5, "pounds a year", Chosen, "a guess: several times any rate that is paid for a loan";
    /// How far ahead a bank fills the purse of a plant it has promised to.
    AHEAD = 91.0, "days", Chosen, "a quarter's building";

    // What a thing fetches in a hurry. It depends on who else could use it.
    /// Lost on goods that anybody buys as they are: corn, iron, coal, cloth by the bale.
    HASTE_STUFF = 0.36, "share", ReadBefore, "comparison/reading/banks.md: goods of metal works brought 64 in a hundred of their book value (Kermani and Ma 2023, tables II and III)";
    /// Lost on what is finished and stands in a shop.
    HASTE_WARES = 0.27, "share", ReadBefore, "the same: grocers' goods brought 72, clothes shops' 74, cars 88";
    /// Lost on what only some trade can work up: yarn, dough, hides in the pit.
    HASTE_HALF_MADE = 0.53, "share", ReadBefore, "the same: textile works' goods brought 52, food works' 42";
    /// More trades than this have a use for a thing that anybody deals in.
    SEVERAL = 3.0, "ways of making", Chosen, "a guess: iron and lime are bought by all sorts of people, and yarn by weavers";
    /// Lost on land.
    HASTE_GROUND = 0.4, "share", ReadBefore, "comparison/reading/banks.md: half to two thirds of an estate was lent in Prussia, half of a farm in America, two thirds at most by English trustees (Wandschneider; Rose 2013; Trustee Act 1925)";
    /// Lost on houses.
    HASTE_HOUSES = 0.3, "share", ReadBefore, "comparison/reading/banks.md: foreclosed houses in Massachusetts sold 27 below others (Campbell, Giglio and Pathak 2011, in the abstract)";
    /// Lost on machines, vehicles and engines, which can be carried off to anybody who has a use for them.
    HASTE_MACHINES = 0.45, "share", ReadBefore, "comparison/reading/banks.md: carriers' plant brought 49 to 62 in a hundred, power works' 50 (Kermani and Ma 2023)";
    /// Lost on walls, furnaces, shafts and all else that stays where it was built: whoever buys it has to
    /// want it there.
    HASTE_FIXED = 0.76, "share", ReadBefore, "the same: chemical works' plant brought 24, fitted-out shops' 4 to 20";
    /// Lost on a way: rails, locks and stones can be taken up, and the line cannot.
    HASTE_WAY = 0.6, "share", ReadBefore, "comparison/reading/banks.md: lenders gave 23 to 27 in a hundred on British railways and 37 to 56 on three canals (Odlyzko; Forging Modernity)";
    /// Lost where a works, a shop or a house of merchants goes on as it stands under somebody else.
    HASTE_GOING = 0.3, "share", ReadBefore, "comparison/reading/banks.md: lenders got back 81 on bank loans that failed, 60 where a firm had nothing else (Moody's, 1987 to 2008); the page takes a fifth to two fifths off the debt";
    /// What is left of a worn-out plant, as a share of a new one.
    SCRAP = 0.1, "share", Chosen, "a guess: iron, bricks and the level ground";
    /// How many years of taxes a town or the state can owe.
    TAX_YEARS = 4.0, "years", Unchecked, "from memory: towns of the 1880s owed two to five years of rates";
    /// Of the rent of houses, what goes back into the walls. With [`GROUND_AT`] it comes to the twenty
    /// years of rent for which houses sold; each of the two by itself is off, and they cancel.
    KEEP_UP = 0.25, "share", ReadBefore, "comparison/reading/banks.md: repairs really took 43 in a hundred, but buyers were content with 2.9 after them (Clark 2001, table 3 and p. 15)";
    /// Of the tolls of a road, what goes back into it and to those who take them.
    KEEP_UP_ROAD = 0.6, "share", ReadBefore, "comparison/reading/banks.md: 62 to 85 in a hundred of what turnpikes took in from 1820 to 1845 (Bogart 2016, tables 3 and 4)";
    /// The rate at which land is bought by its rent.
    GROUND_AT = 0.037, "a year", ReadBefore, "comparison/reading/banks.md: English land returned 3.9 in the 1750s and 3.5 from 1750 to 1839 (Clark 2001, table 3)";
    /// Of what a harvest is sold for, the part that is left for whoever has the land.
    RENT_OF_HARVEST = 0.35, "share", Unchecked, "from memory: English rents of the eighteenth century were a third of what a farm sold, and the tithe a tenth";
    /// For how many years a lender who has got a barn full of something would go on selling it.
    TAKES_YEARS = 1.0, "years", Chosen, "a guess: a grain merchant lent until the next harvest";
    /// How long it takes to wind up a bank or a firm. What is still owed to it then is sold.
    WINDS_UP = 6.0, "years", ReadBefore, "comparison/reading/banks.md: 4 to 7 years, and over 8 in one of nine, for American national banks from 1863 to 1941 (Correia, Luck and Verner, table B.21)";
    /// How long a house that is sound and has only run out of coin keeps its creditors waiting, in the hope of
    /// opening again.
    HOPES = 2.0, "years", ReadBefore, "comparison/reading/banks.md: of 63 English banks bankrupt in 1825-26, 23 had paid again by 1828 and 31 were still trying (Pressnell, in Olmstead-Rumsey 2019, p. 20)";
    /// Of what is owed, what has to lie in the till of a house that is shut before it is shared out: less is
    /// not worth the clerk's walk.
    SHARED_FROM = 0.02, "share", Chosen, "a guess: dividends of a sixpence in the pound were usual and of less were not";
    /// Months of what they live on that are left to people who are called on for the debts of what they owned.
    LEFT_TO_LIVE = 3.0, "months", Chosen, "a guess: bed, tools and bread were never taken, and nobody waits for a debtor who starves";
    /// How long it takes to sell what was pledged from a shelf.
    SELLING_DAYS = 14.0, "days", Chosen, "a guess: two market days";

    // The clerks
    /// Clerks' hours for one person's savings in a year.
    HOURS_A_SAVER = 0.25, "hours a year", Chosen, "a guess: a few lines in a ledger";
    /// Clerks' hours for a safe loan in a year.
    HOURS_SAFE = 30.0, "hours a year", WorkedOut, "comparison/reading/banks.md: a country bank spent 0.6 in a hundred of its bills in 1786-91 and 2.35 later, London banks under 0.85 on pledges (Gent, sums); six hours came to 0.06, and five times that is still at the low end";
    /// Clerks' hours for a venture loan in a year.
    HOURS_VENTURE = 150.0, "hours a year", WorkedOut, "the same page: five times the thirty hours of before come to 1.6 in a hundred of a loan of 100 pounds, where London banks spent 1.4 on bills and all of finance some 2 (Philippon 2015)";
    /// The loan for which a bank reckons what it asks. The clerk has as much to do with a small one, so on that it earns
    /// less, and there is a smallest that it still writes.
    LOAN_USUAL = 100.0, "pounds", Chosen, "a guess: bills and mortgages of country banks ran from some tens to some hundreds of pounds";
    /// For how long a bank hires a clerk.
    JOB_DAYS = 180.0, "days", Chosen, "half a year, spread by chance so that no two leave on one day";

    // To other towns
    /// What coin sent to another town's bank costs in letters, guards and worry.
    SENDING = 0.01, "a year", Chosen, "a guess";
    /// Kilometres at which a banker knows another half as well as one next door.
    NEAR_KM = 60.0, "km", Chosen, "two days with a cart";
}
