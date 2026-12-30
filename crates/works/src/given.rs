//! What is given to makers and founders and does not come out: how far they look, how much
//! they keep, how quickly they change a plan. The player can change any of it.
//!
//! How patient people are, how long they work in a year, the first wage, what the wrong hand is good for, how far a mine works round
//! its shaft and the share of whoever holds the ground above it are said once for everybody, in `cost`.

pub use cost::{BLUNT, FIRST_WAGE, MINE_REACH, PUT_OFF, WAITING, WRONG_HAND, YEAR_HOURS};

base::givens! { pub GIVENS:
    /// The part of the bill of a run by which anybody lets it go up for the sake of something small without which it cannot be done.
    TRIFLE = 0.02, "share", Chosen, "a guess: nobody sends his men home for want of thread that is one part in fifty of what a shoe costs him";
    /// Of what its plant cost, less wear, the part that somebody who lets a works have goods on trust counts on.
    PLANT_SEEN = 0.5, "share", Chosen, "a guess: benches and tools fetch about half when they have to go";
    /// How far makers differ in how full they keep their shelves.
    HABIT_SPREAD = 0.3, "share", Chosen, "a guess";

    /// How much readier an engineer or a chemist is to found something than somebody with the same coin who works for others.
    STUDIED_SEES = 3.0, "ratio", Chosen, "a guess: as somebody who has a business already";

    /// Hours to clear a square metre of an old works of what stands and lies on it.
    CLEARS_OUT = 0.5, "hours", Chosen, "a guess: machines are taken apart and carted off, and the floors swept";

    /// From so many hands on a place has a name and a building of its own on the map.
    SEEN_FROM = 20.0, "hands", Chosen, "design page 10, after Stella, 19 Dec 2026. The least that historians count as a factory is 16 (J. Atack, F. Bateman and R. Margo 2008, pp. 185-187, after Sokoloff)";

    /// If one kind of making takes all of a thing but for this share, the thing has no market of its own:
    /// whoever makes it has nobody to sell it to but the works next door.
    FEW_OTHERS = 0.1, "share", Chosen, "a guess: a cartload now and then to somebody else keeps no market";

    /// Of the posts of a works in the country, those that have to stand empty before somebody thinks of building
    /// for its hands. Fewer are the usual coming and going.
    EMPTY_POSTS = 0.25, "share", Chosen, "a guess: one post in four";
    /// And how many hands that has to be. Fewer find a bed in the village.
    SOME_HANDS = 4.0, "hands", Chosen, "a guess: one household or two";

    /// As long as bed and board come to so much of his wage a journeyman without a family lives with his master; and in the measure in which it is less, fewer of them do.
    BOARDS_FROM = 0.33, "share", Read, "K. van der Beek and M. Justman, Market forces shaping human capital in eighteenth century London, 2013, table 1 and pages 12 and 13 of the file: 5 shillings a week for bed and board, where journeymen were paid 15 on the mean of 178 trades (R. Campbell, The London Tradesman, 1747). That fewer live in as wages rise is a guess";
    /// Years for which a shop hires its rooms.
    ROOMS_FOR_YEARS = 3.0, "years", Chosen, "a guess: longer than a family, whose bed is moved in a day and not its oven";
    /// Boys who are bound to one master at a time.
    BOYS_A_SHOP = 1.0, "boys", Chosen, "a guess: a journeyman and a boy were usual; guilds often let a master have no more than two";
    /// Weeks of sales that a maker likes to have on the shelf.
    COVER = 3.0, "weeks", Chosen, "a guess: two to six weeks of finished goods were usual";
    /// Weeks in which a shelf that is too full or too empty is put right. Slowly, because
    /// a maker who mends a gap at once orders twice for the same want.
    CATCH_UP = 6.0, "weeks", Chosen, "a guess: longer than the stock lasts, so that it does not swing";
    /// How much more than was asked for last is made of what cannot be kept.
    SPARE = 0.06, "share", Unchecked, "unsold bread and empty seats, from memory: five to ten in a hundred";
    /// How much the last market weighs in what a maker takes to be the usual sales.
    NOTICE = 0.25, "share", Chosen, "a guess: about a month of markets is remembered";
    /// How much more a maker thinks would have been sold when the shelf was sold out.
    HOPE_MORE = 0.2, "share", Chosen, "a guess";
    /// How much of the way to a new plan a maker goes in a week.
    TURN = 0.3, "share a week", Chosen, "a guess: hands and orders already placed hold it back";
    /// How far runs differ in cost within one works: where the price is this near to the
    /// cost of a run, some of the runs pay and some do not. Hands are hired for a year and
    /// part of what goes in is on the shelf, so the best runs cost much less than the books
    /// say and the worst much more.
    EITHER_WAY = 0.15, "share", Chosen, "a guess; without it a works would stop and start whole from week to week";
    /// Less than this is left of what was brought to market, and it was sold out.
    SOLD_OUT = 0.03, "share", Chosen, "a guess: the last loaf is crumbs";
    /// What haggling gives at most for something that is only to fill the shelf.
    HAGGLES = 0.05, "share", Chosen, "a guess: as in building";
    /// Weeks without the fuel that a grate was built for, after which its owner thinks of another.
    GRATE_WEEKS = 4.0, "weeks", Chosen, "a guess: a month before cold ovens";
    /// What another grate costs, of all that the plant has cost.
    GRATE = 0.03, "share", Chosen, "a guess: the bars, the doors and the flue of an oven or a boiler beside its walls, pans and shafts";
    /// Hours it takes to go to market for one good. With the waiting for the money laid out
    /// it decides how seldom, and how much at a time, something small is bought.
    TO_MARKET = 1.0, "hours", Unchecked, "from memory";
    /// Of its machines so much can be worn out before new ones are sent for.
    WORN_FROM = 0.1, "share", Chosen, "a guess: nobody goes to market for one bobbin";
    /// Of its machines so much can be worn out before the work goes slower for it.
    WORN_TO = 0.5, "share", Chosen, "machines of all ages are half worn on the mean, and all of them run";
    /// How much more than its part of the free coin one purchase may take, since the rest of
    /// the week brings coin as well.
    SPENDS = 1.5, "times", Chosen, "a guess";
    /// It sends up what is over when that is this much of what it keeps. Of what is over so
    /// much goes to the lenders while there are any.
    OVER_FROM = 0.1, "share", Chosen, "a guess: small change stays";
    TO_LENDERS = 0.5, "share", Chosen, "a guess: owners want to see something too";
    /// Under this part of what it should keep its firm helps, up to that part, and with no
    /// more than so much of the firm's own coin.
    HELPED_FROM = 0.25, "share", Chosen, "a guess, from when eight weeks were kept and two of them were left";
    HELPED_TO = 0.6, "share", Chosen, "a guess";
    HELPS_WITH = 0.5, "share", Chosen, "a guess: the other works may need it next";

    /// How long somebody is hired for. The agreement is renewed while the work lasts.
    HIRED_FOR = 365.0, "days", Unchecked, "the yearly hiring of the time, from memory";
    /// A works goes hiring when it lacks this share of its hands.
    HIRE_FROM = 0.04, "share", Chosen, "a guess";
    /// It lets hands go when it has had this share too many for so many weeks, and then so
    /// much of the surplus at a time.
    LET_GO_FROM = 0.06, "share", Chosen, "a guess";
    LET_GO_AFTER = 4.0, "weeks", Chosen, "a guess: finding hands again costs something";
    LET_GO = 0.4, "share", Chosen, "a guess";
    /// Weeks for which whoever has a new hall waits for the mill or the engine that he ordered before he puts something else beside it.
    ENGINE_IN_VAIN = 8.0, "weeks", Chosen, "a guess: a season in which nobody has one for sale and nobody has begun one for him";
    /// How much of the way to the wage of the place a wage goes when it is talked over,
    /// every quarter; and how far apart the two are before anybody speaks of it.
    WAGE_FOLLOWS = 0.5, "share", Chosen, "a guess; up and down alike, which design page 10 leaves open";
    WAGE_TALKED_OF = 0.03, "share", Chosen, "a guess: a halfpenny a day";

    /// How far one works can run ahead of its trade in what it has learnt.
    AHEAD = 0.25, "skill", Chosen, "a guess. A new trade learns as a whole: looms doubled their speed in some twenty years of a whole trade's work (Allen 2017, pp. 8-9)";
    /// How far works of one trade differ in how well they are run: added to skill, two in three within
    /// this much of the middle.
    KNACKS = 0.27, "skill", Unchecked, "from memory of C. Syverson 2004: in one American trade the plant that is better than nine in ten gets 1.9 times as much out of the same as the one that nine in ten are better than. French cotton mills after 1806 lay wider still";
    /// Of the machines that a plant is to have, those that are put up for a trial.
    TRIES_FIRST = 0.2, "share", ReadBefore, "farmers in Iowa first tried hybrid seed on 15 to 30 in 100 of their corn (Ryan and Gross 1943, in comparison/reading/ideas.md)";
    /// Years of full work in which two thirds of what is still to be learnt are learnt.
    LEARN_YEARS = 4.0, "years", Unchecked, "learning curves of cotton mills and shipyards, from memory: most of the gain in the first five years";
    /// Hands for each engineer with whom a works has half of what study can do for it.
    HANDS_AN_ENGINEER = 100.0, "hands", Chosen, "a guess; British industry had some two or three people in research to a thousand hands in the 1930s, and the best of the new trades ten times as many (from memory)";
    /// A new works begins with this share of the skill its town has.
    NEW_HANDS = 0.7, "share", Chosen, "a guess";
    /// A machine that takes so much of the work of a trade from its hands is news in a works
    /// that people know.
    MACHINE_NEWS = 0.25, "share", Chosen, "a guess: one in four goes home";
    /// How much a plant wears that stands idle, beside one in full use.
    IDLE_WEAR = 0.3, "share", Unchecked, "rust and rain, from memory";
    /// Weeks a mending takes once everything for it is there.
    MEND_WEEKS = 6.0, "weeks", Chosen, "a guess";

    /// Under this share of what it could make, a works is said to run slack; and over the
    /// other it is busy enough to think of more.
    SLACK = 0.35, "share", Chosen, "a guess";
    BUSY = 0.8, "share", Chosen, "a guess: close to what is usual in good years";
    /// Whoever makes this share of what is sold in a town sells alone there, and the law on
    /// rivals means them.
    ALONE = 0.6, "share", Chosen, "a guess: later laws spoke of a third to a half of a whole country's market";
    /// Of a trade of small ones, this much stands idle before some give up; of what is more
    /// than people like to have to spare, so much goes in a year.
    IDLE_MANY = 0.4, "share", Chosen, "a guess";
    IDLE_FEW = 0.2, "share", Chosen, "a guess: a shop has quiet days in a good year too";
    IDLE_GO = 0.4, "share a year", Chosen, "a guess: owners hold on for some years";
    /// Of a trade of small ones, so many places are given up in a year for reasons of their own: a death without
    /// an heir, a marriage, a better wage elsewhere. In good years too.
    GIVES_UP = 0.05, "share a year", ReadBefore, "comparison/reading/markets.md: 7 in 100 firms closed in America in 1952, 2 to 4 in 100 shop houses stopped being shops in Preston in the 1860s (Lawson); the page takes 4 to 7";
    /// And so many of those who own a part of a small trade hand it on to somebody else.
    HANDS_ON = 0.09, "share a year", ReadBefore, "comparison/reading/markets.md: 12 to 14 in 100 shopkeepers left each year in Preston, less those whose shop went with them; 9 in 100 firms were sold in America in 1952";
    /// A works with ground of its own ends so in one year out of a hundred: its owner has died, and nobody wants
    /// to go on with it.
    GIVES_UP_LARGE = 0.01, "share a year", ReadBefore, "comparison/reading/markets.md: of firms with 20 to 99 hands 1.7 in 100 ended in 2000 and 0.9 with 100 to 499, for all reasons together (Census, bds2023_fz)";
    /// A new plant, or one that is lit again, begins with sales of this share of what it
    /// could make.
    FIRST_SALES = 0.4, "share", Chosen, "a guess: a founder has talked to buyers before the roof is on";
    /// Days for which a founder's list lies open to whoever would join.
    LIST_OPEN = 10.0, "days", Chosen, "everybody thinks it over within a week, each on a day of their own (people), and the coin takes a day or two";
    /// With this share of what was asked for a founder goes ahead when the list closes.
    PROMISED = 0.8, "share", Chosen, "a guess: the rest is borrowed";
    /// Weeks of runs that did not pay after which a plant is left to stand cold.
    POOR_WEEKS = 40.0, "weeks", Chosen, "design page 10 says a long time";
    /// Weeks without a run after which a plant is given up though its price would pay, and the part of a full week under which nobody would call it a run.
    STANDS_STILL = 60.0, "weeks", Chosen, "a year and what a harvest may come late: whoever works up fruit has eight weeks in fifty-two";
    NO_RUN = 0.01, "share", Chosen, "a guess: half an hour a week";
    /// The part of what it could do under which a plant that makes a loss is given up, and the years that its owner gives it before that.
    HARDLY_TURNS = 0.1, "share", Chosen, "a guess: half a day a week";
    GIVEN_TIME = 2.0, "years", Chosen, "a guess: the first year is always bad";
    /// Years from its first day after which a plant that was stopped half built is given up, if it is still not worth what it lacks.
    HALF_BUILT = 3.0, "years", Chosen, "a guess: frost has been in the walls for two winters";
    /// Years after which the bench of a small shop that stands cold is cleared.
    SMALL_CLEARED = 2.0, "years", Chosen, "a guess: it stands in a hired room, and the rent falls due";
    /// How far the price has to be over the cost of a run before a cold plant is lit again.
    LIGHT_AGAIN = 1.08, "times", Chosen, "a guess: the fire, the hands and the first bad weeks have to come back";
    /// A cold plant with less than this left in it is not lit before it is mended.
    LIT_WITH = 0.3, "share", Chosen, "a guess";
    /// A step of its own is dropped when what it makes can be bought for this much of what
    /// a run costs.
    CHEAPER_BOUGHT = 0.95, "times", Chosen, "a guess: nobody lets a hearth go cold for a farthing";
    /// Years a plant stands cold before it is a ruin, and before its ground is given up.
    RUIN_YEARS = 8.0, "years", Unchecked, "a roof without a tenant, from memory";
    CLEARED_YEARS = 25.0, "years", Chosen, "a guess";
    /// What is asked for a cold works, a year later beside now.
    ASKED_FALLS = 0.6, "times a year", Chosen, "a guess: somebody buys it cheaply in the end";

    /// How full a founder reckons a plant will be when it runs well.
    USE = 0.85, "share", Unchecked, "usual use of capacity in good years, from memory";
    /// Nobody reckons further ahead than this.
    HORIZON = 30.0, "years", Chosen, "a guess: a working life";
    /// The share of a plant that a founder counts on borrowing.
    LENT = 0.5, "share", Unchecked, "design page 11: the owner puts up what a lender would lose by selling in a hurry";
    /// Weeks of what a plant lays out that a founder sets aside for its first stock.
    FIRST_STOCK = 8.0, "weeks", Chosen, "a guess, from when a works kept eight weeks in its purse. By the sum in `works::stores` it keeps two or three, so on the first day of a country this is too much, and what is over goes up to the owners in the first month (open/first-day.md)";
    /// A machine or a part that nobody sells yet needs a maker first, and before that
    /// somebody who sees the order.
    ORDER_SEEN = 3.0, "months", Chosen, "a guess: a founder looks about, finds coin and calls the builders";
    /// A founder thinks about what is lacking for the plant when it is this much of the bill.
    WORTH_ASKING = 0.01, "share", Chosen, "a guess: builders find a few nails somewhere";
    /// How often somebody looks about for something to found, for each thousand people.
    LOOKS = 2.0, "a year for a thousand people", Unchecked, "one new firm a year for some two hundred to a thousand people, and not every look ends in one; from memory";
    /// How many goods, ways of making and other places one founder looks at.
    GOODS_SEEN = 4.0, "goods", Chosen, "design page 10: a few";
    WAYS_SEEN = 3.0, "recipes", Chosen, "design page 10: a few";
    PLACES_SEEN = 2.0, "places", Chosen, "design page 10: a few";
    /// How many of the nearest towns a maker thinks of as buyers.
    BUYERS_SEEN = 6.0, "towns", Chosen, "a guess: all that lie round about, and theirs again on one side (TOY.md)";
    /// Of the things that go into what he means to make, so many a founder thinks of making for himself where it does not pay
    /// to buy them: those that cost him most.
    MAKES_ITSELF = 2.0, "things", Chosen, "Stella, 24 Dec 2026: 'the one or two things that cost him most'";
    /// How often a founder does not take the prices of today as given, and reckons with what a thing would cost if somebody made it in
    /// earnest.
    SEES_FAR = 0.02, "share of looks", Chosen, "a guess, and meant to be rare: some handful a year in a region, for finding such gaps is what a player is to do";
    /// How often a founder also looks at something that nobody makes yet.
    CURIOUS = 0.25, "share of looks", Chosen, "a guess";
    /// How much less people buy when a thing gets dearer: 1 keeps the spending even.
    BENDS = 1.0, "in a hundred for one in a hundred", Chosen, "what a founder supposes; the buyers decide themselves";
    /// The same for what comes from kitchens, fields and far off, when it gets cheaper.
    OTHERS_BEND = 3.0, "in a hundred for one in a hundred", Chosen, "a guess: hand work gives way soon";
    /// Share of the works that could use a new good in what they make which a founder thinks will do
    /// so at first.
    NEW_SHARE = 0.05, "share", Chosen, "a guess: a few try it because it is new";
    /// Years over which homes and works come round to something that pays for them and that they
    /// have never had. A founder waits so long for all of them, and for half on the mean.
    FILLS = 5.0, "years", Unchecked, "from memory: the first telephone exchanges and lighting stations had most of the subscribers they were built for within three to seven years";
    /// Of what is over in a firm so much is shared out every quarter.
    SHARED_OUT = 0.5, "share", Chosen, "a guess: owners like an even income better than a large one";
    /// Of a good year's surplus, so much stays in the firm for its plans.
    SAVES = 0.5, "share", Unchecked, "British firms of the nineteenth century, from memory: half and more was ploughed back";
    /// What a tip weighs, and how steeply loose rock lies on it. No hole is reckoned shallower
    /// than a man is deep.
    HEAPED = 1.7, "tonnes a cubic metre", Unchecked, "broken rock, from memory: 1.5 to 1.9";
    TIP_RISES = 0.65, "metres a metre", Unchecked, "loose rock lies at some 33 degrees, from memory";
    LEAST_DEEP = 2.0, "metres", Chosen, "a man deep, so that he can throw it out";
    /// A bed that lies no deeper than this can be seen where a stream or a cart has cut into it.
    AT_THE_TOP = 5.0, "metres", Chosen, "a guess: the bank of a brook";
    /// Years until a hole in which nobody digs any more is filled with rubbish and ashes, and its fence is gone.
    FILLED_YEARS = 10.0, "years", Chosen, "a guess: towns filled theirs within a decade or two, for the ground or for want of a tip";
    /// The part of all that a tonne costs from which on the ground under a pit is worth a look round for another place.
    GROUND_TELLS = 0.1, "share", Chosen, "a guess: below it nobody would notice";
    /// Cubic metres of hole from which the villages' own pits are fenced, and count as ground
    /// that is good for nothing else.
    FENCED_FROM = 1000.0, "cubic metres", Chosen, "a guess: as large as a house, too large to be ploughed round";
    /// Metres of river that one works can lead to its wheels.
    LEAT = 800.0, "metres", Unchecked, "mill leats, from memory: some hundreds of metres";
    /// How far from its town a company looks for a valley to dam.
    VALLEY_WITHIN = 25_000.0, "metres", Chosen, "a guess: as far as the first lines at high tension went without a thought";
    /// What a wheel or turbine makes of the water.
    WHEEL = 0.6, "share", Unchecked, "breast and overshot wheels, from memory: 0.5 to 0.7";
    /// How far from the middle of its town a founder looks for a plot.
    PLOT_WITHIN = 3000.0, "metres", Chosen, "a guess: as far as hands walk to work";

    /// How often a works looks up its way to the market again.
    ROAD_DAYS = 180.0, "days", Chosen, "a guess: carters know of a new road by the next season; one that is gone they miss on the same day";

    /// Hours of work whose fruits one person lives on in a year, for the first guess of what
    /// is made.
    FIRST_BUDGET = 1000.0, "hours a year", Unchecked, "facts/people/wants.toml: 1,100 for a grown person's share";
    /// Hours of a carter and his horse for a tonne and a kilometre, before there is a rate.
    FIRST_CART = 1.0, "hours a tonne and kilometre", WorkedOut, "TOY.md: a tonne costs a carter some 22 hours over 22 kilometres";
    /// How much longer the road from town to town is than the flight of a crow.
    WINDS = 1.25, "ratio", Unchecked, "usual for country roads; `towns` goes by the same";
    /// How sharply the makers of an old country choose between two ways: at 7 of one that costs a tenth
    /// more there is half as much. No two of them reckon alike, and no two have the same mill-stream or
    /// the same corn at the door.
    SHARPLY = 7.0, "power", Chosen, "a guess";
    /// Under this part beside the cheapest a way is no way of the country.
    HARDLY = 0.05, "share", Chosen, "a guess";
    /// The holes that are seen on the first day are those of so many years.
    OLD_HOLES = 8.0, "years", Chosen, "a guess: small pits are filled again from the next one";
    /// Years for which people had dug on the first day what somebody always pays for.
    OLD_SINCE = 300.0, "years", Chosen, "a guess: ore was found at Freiberg in 1168 and at Schneeberg in 1470, and most mining towns of old Europe grew between the two. It says only how much of an old hole is still open";
    /// Years for which a pit of the first day has been dug, at the pace of that day.
    OLD_PACE = 16.0, "years", Chosen, "a guess: pits had stood for thirty years on the mean, and dug less when they were young";
    /// Of the ore within reach of an old mine, at most so much was gone on the first day.
    OLD_TAKEN = 0.3, "share", Chosen, "a guess: what was nearly spent had been given up";
    /// How large a trade is laid out beside what the first guess asks for.
    FIRST_FULL = 1.1, "times", Chosen, "a little room, so that the first years do not begin in want";

    // ---------------------------------------------------------------- papers
    /// Hours of a lawyer or an accountant that a firm wants in a year for each works with ground of
    /// its own, and for each partner among its owners.
    PAPERS_A_WORKS = 12.0, "hours a year", Chosen, "a guess: a lease, the hirings and the yearly account";
    PAPERS_AN_OWNER = 2.0, "hours a year", Chosen, "a guess: his part has to be written out and proved";
}
