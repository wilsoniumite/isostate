//! What is given about banks and about those who save and borrow. The rates themselves are
//! not given: they come out of these, of what a bank holds, and of what it has lost.

base::givens! { pub GIVENS:
    // Patience
    /// What people ask for coin they can have back on any day: the patience of savers.
    SAVERS_ASK = 0.03, "a year", Unchecked, "design page 11: safe loans in Britain paid three to five in a hundred from 1750 to 1900, and a saver gets less than a lender";
    /// How unlike the people who run banks are. The middle of what they ask for their own coin
    /// is what everybody asks, `cost::WAITING`.
    UNLIKE = 0.25, "spread by ratio", Chosen, "a guess: two in three within a quarter of the middle";

    // Beginning
    /// Coin of its own that a bank of the old country begins with, for each person of the
    /// town and of the land that sells there.
    OWN_A_HEAD = 0.5, "pounds a head", Chosen, "a guess: England had some three pounds of coin a head in 1750, and a part of it lay with attorneys, goldsmiths and corn factors";
    /// The fewest people a new town's bank is reckoned for.
    FEWEST = 200.0, "people", Chosen, "design page 14: a few hundred people are enough for a market";
    /// How long people are given to make up their minds about putting coin into a bank.
    ASKS_DAYS = 60.0, "days", Chosen, "a guess: subscriptions for a country bank or a turnpike lay open for a month or two";

    // Risk
    /// Of a safe loan, the part that could be lost in a bad year. So much of it a bank
    /// lends from its owners' own coin.
    AT_RISK_SAFE = 0.1, "share", Chosen, "a guess; country banks held about a tenth";
    /// Of a venture loan, the same.
    AT_RISK_VENTURE = 0.35, "share", Chosen, "a guess: about what a plant loses when it is sold in a hurry";
    /// What a bank expects to lose on safe loans in a year, before it has learnt better.
    LOSES_SAFE = 0.004, "a year", Unchecked, "from memory of losses on bills and mortgages: well under one in a hundred";
    /// What a bank expects to lose on venture loans in a year, before it has learnt better.
    LOSES_VENTURE = 0.02, "a year", Unchecked, "from memory: one to three in a hundred on loans to firms";
    /// How many years of its own books a banker goes by.
    LEARNS_YEARS = 10.0, "years", Chosen, "a guess: long enough to have seen a bad year";

    /// Of what a bank owns, what it has to lose in one month before the town hears of it.
    TOLD_FROM = 0.1, "share", Chosen, "a guess: a tenth is talked about at the market";

    // The till
    /// How much of all savings usually comes or goes in a week, before a bank knows its town.
    UNREST = 0.02, "share a week", Chosen, "a guess";
    /// What it costs to be a pound short for a year when savers stand at the counter: coin
    /// called back in haste, and trust.
    SHORT_COSTS = 0.5, "pounds a year", Chosen, "a guess: several times any rate that is paid for a loan";
    /// How far ahead a bank fills the purse of a plant it has promised to.
    AHEAD = 91.0, "days", Chosen, "a quarter's building";

    // What a pledge fetches in a hurry
    /// Lost on goods sold in a hurry.
    HASTE_GOODS = 0.3, "share", Unchecked, "from memory: grain was lent on to about two thirds of its price";
    /// Lost on land sold in a hurry.
    HASTE_GROUND = 0.25, "share", Unchecked, "from memory: land was lent on to two thirds or three quarters";
    /// Lost on houses sold in a hurry.
    HASTE_HOUSES = 0.3, "share", Unchecked, "from memory: two thirds to four fifths of a house";
    /// Lost on a plant or a railway sold in a hurry.
    HASTE_PLANT = 0.35, "share", Chosen, "a guess: what a lender would lose by selling the thing in a hurry (design page 11)";
    /// What is left of a worn-out plant, as a share of a new one.
    SCRAP = 0.1, "share", Chosen, "a guess: iron, bricks and the level ground";
    /// How many years of taxes a town or the state can owe.
    TAX_YEARS = 4.0, "years", Unchecked, "from memory: towns of the 1880s owed two to five years of rates";
    /// Of rents and tolls, what goes back into the walls and the road.
    KEEP_UP = 0.25, "share", Unchecked, "from memory: repairs took a fifth to a third of house rents and of tolls";
    /// The rate at which land is bought by its rent.
    GROUND_AT = 0.045, "a year", Unchecked, "from memory: English land sold for twenty to thirty years' rent";
    /// Of what a harvest is sold for, the part that is left for whoever has the land.
    RENT_OF_HARVEST = 0.35, "share", Unchecked, "from memory: English rents of the eighteenth century were a third of what a farm sold, and the tithe a tenth";
    /// For how many years a lender who has got a barn full of something would go on selling it.
    TAKES_YEARS = 1.0, "years", Chosen, "a guess: a grain merchant lent until the next harvest";
    /// How long it takes to sell what was pledged from a shelf.
    SELLING_DAYS = 14.0, "days", Chosen, "a guess: two market days";

    // The clerks
    /// Clerks' hours for one person's savings in a year.
    HOURS_A_SAVER = 0.25, "hours a year", Chosen, "a guess: a few lines in a ledger";
    /// Clerks' hours for a safe loan in a year.
    HOURS_SAFE = 6.0, "hours a year", Chosen, "a guess: the shelf is looked at every other month";
    /// Clerks' hours for a venture loan in a year.
    HOURS_VENTURE = 30.0, "hours a year", Chosen, "a guess: papers, a visit each quarter";
    /// A usual loan, for a bank that has none yet to go by.
    LOAN_USUAL = 100.0, "pounds", Chosen, "a guess; its own loans take over as soon as there are any";
    /// For how long a bank hires a clerk.
    JOB_DAYS = 180.0, "days", Chosen, "half a year, spread by chance so that no two leave on one day";

    // To other towns
    /// What coin sent to another town's bank costs in letters, guards and worry.
    SENDING = 0.01, "a year", Chosen, "a guess";
    /// Kilometres at which a banker knows another half as well as one next door.
    NEAR_KM = 60.0, "km", Chosen, "two days with a cart";
}
