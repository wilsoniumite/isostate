//! What is given in the reckoning of costs and does not come out of the region.
//!
//! Some of it everybody else asks for here, so that one question has one answer: how patient
//! people are ([`WAITING`], [`PUBLIC_WAITS`]), how long they worked in a year of 1750
//! ([`YEAR_HOURS`]) and on a day of it that was worked ([`WORKED_DAY`]; what became of both since is
//! asked of [`crate::year`]), what an hour of it was first
//! paid ([`FIRST_WAGE`]), what a year of learning adds to that ([`LEARNING`]) and what whoever
//! holds the ground gets of its ore ([`crate::royalty`]). What `matter` has to know as well
//! stands in `facts`, and is only handed on here.
//!
//! What an engine gives and eats is no given: it stands with the engine, among the goods.

pub use facts::{LEARNING, YEAR_HOURS};

base::givens! { pub GIVENS:
    /// What waiting is reckoned at in a cost that nobody in particular is asking about.
    /// Everybody who decides uses their own patience instead.
    WAITING = 0.10, "a year", Chosen, "Stella, 19 Dec 2026";
    /// What a public body reckons a year of waiting at. It pledges its taxes, so it pays
    /// less than whoever risks his own, and it builds of what lasts.
    PUBLIC_WAITS = 0.05, "a year", Unchecked, "from memory: towns borrowed at three to five in a hundred";

    /// The part of what somebody has beyond his drawer that he puts into one venture that earns without end.
    INTO_ONE = 0.3, "share", Chosen, "a guess: one bad mill should ruin nobody";
    /// Hours that go to joining in what somebody begins: to town, to hear the articles read, to pay and to sign.
    JOINS = 10.0, "hours", Chosen, "a day at the attorney's. Looked for on 31 December 2026 and nothing found that says how long it took; a deed of some fifteen sheets of 72 words is written fair in about three hours";
    /// Hours of a lawyer or an accountant that a firm wants in a year for each home that has a part in it.
    PART_PAPERS = 2.0, "hours a year", Chosen, "a guess: his part has to be written out and proved";
    /// How much more whoever hires alone offers in each week in which he had the coin and nobody came.
    KEENER = 0.04, "a week", Chosen, "a guess";
    /// What somebody gives over what hands come for who has more of them before him than he needs, to have the better ones.
    FOR_THE_CHOICE = 0.05, "share", Chosen, "a guess, what works and builders gave over the usual to save haggling";
    /// Of an hour of the wrong hand, so much is as good as one of the right hand.
    WRONG_HAND = 0.5, "share", Unchecked, "facts/people/trades.toml has 0.3 to 0.8 for work beside the best";

    // Banks, as whoever has something there sees them
    /// Of what a bank owns, the part that one month has to take before anybody comes for his
    /// savings because of it. When it takes all of it everybody comes.
    FEARS_FROM = 0.5, "share", Chosen, "a guess: another such month, and savers lose";
    /// How many come in a week where others stand at the counter already and wait in vain.
    QUEUES = 0.03, "share a week", ReadBefore, "comparison/reading/banks.md: 6 to 7 in a hundred accounts were closed in 19 days of a run in 1854, 12 in a month in 1857 (O Grada and White 2003, pp. 219-227)";
    /// What people ask for coin they can have back on any day: the patience of savers.
    SAVERS_ASK = 0.03, "a year", Unchecked, "comparison/reading/banks.md: savings banks paid 3 to 4 before 1861, the Post Office 2.5 after, London bankers nothing on current accounts; three lies in the middle and nothing read is good enough to move it";
    /// The share of a plant that whoever founds one, or digs a pond, counts on borrowing.
    LENT = 0.5, "share", Unchecked, "design page 11: the owner puts up what a lender would lose by selling in a hurry";
    /// For less than this nobody writes a deed.
    LEAST_LOAN = 5.0, "pounds of 1750", Chosen, "a guess: two months of a labourer's pay";
    /// Of what a bank owns, the most that it lends to one and the same borrower. More than one country
    /// bank fell with one good customer.
    ONE_NAME = 0.25, "share", Unchecked, "from memory: the Basel rule on large exposures, a quarter of a bank's own capital; the American act of 1864 had a tenth. comparison/reading/banks.md: Bristol Old Bank lost 0.79 in a hundred a year, and 0.49 without one bad firm (Gent, pp. 233-234)";
    /// What a bank asks more for a loan in a town [`NEAR_KM`] away, where it sends somebody with coin for a part of a large plan.
    /// Twice as far is twice as much.
    RIDES_THERE = 0.005, "a year", Chosen, "a guess: some days on horseback for a loan of some hundreds, and nobody of its own to look at the walls";
    /// Kilometres at which a banker knows another half as well as one next door.
    NEAR_KM = 60.0, "km", Chosen, "two days with a cart";
    /// What a lender expects to lose on safe loans in a year, before he has learnt better.
    LOSES_SAFE = 0.004, "a year", ReadBefore, "comparison/reading/banks.md: between London bankers who lent on pledges, about 0.2 in a hundred, and those who bought bills, 0.6 (Gent, pp. 143 and 147)";
    /// And on loans for something that has yet to be built and to earn.
    LOSES_VENTURE = 0.01, "a year", ReadBefore, "comparison/reading/banks.md: lenders wrote off 0.5 to 1.1 in a hundred a year in ordinary times and 1.5 to 2.7 in the worst (Gent, pp. 233-234; Banking Profits, p. 84). Whole loan books; new works alone may lose more";

    /// Days between two times that somebody works out what a coin is worth to him, and looks whether there are too many in the drawer.
    RECKONS_DAYS = 30.0, "days", Chosen, "a household looks at its purse about once a month";
    /// Hours that it takes to go to the bank, stand in line and come home with the coin, out of the time in which they earn.
    TO_THE_BANK = 1.0, "hours", Chosen, "a guess: the bank stands in the town where they come to market, so the way is made already";
    /// The least that a bank opens a book for, for one home, before savings banks.
    SAVES_LEAST = 10.0, "pounds of 1750", Unchecked, "from memory: what banks of the 18th century took at interest";

    // Goods on trust
    /// How long whoever sells to a trade waits for his money, in the middle. Each house has a custom of its own.
    TRUST_DAYS = 120.0, "days", Read, "P. Earle, The Making of the English Middle Class (1989), on London 1660 to 1730: wholesalers normally gave retailers three, four or six months";
    /// Of all that a house has in stock, coin and claims, the part that it lets stand out with its customers.
    STANDS_OUT = 0.47, "share", Read, "the same book: of the assets of manufacturers nearly 47 in 100 were trade credit, of textile wholesalers over half";
    /// How long whoever sells a live beast waits for his money.
    BEASTS_WAIT = 30.0, "days", Chosen, "a guess: from one fair to the next; a grazier needs his money to stock his land (P. Earle 1989, p. 135)";
    /// What somebody new is let have, beside a customer whom one has known for ever.
    FIRST_TRUST = 0.2, "share", Chosen, "a guess: about three weeks' goods where others have four months'";
    /// How many promises somebody has to keep until he is believed half as much as anybody ever is.
    NEW_FACE = 4.0, "promises", Chosen, "a guess: a year of bills of three or four months";
    /// How much of what passes between two others anybody hears about.
    TALKED_OF = 0.5, "share", Chosen, "a guess: half of it is told at the market";
    /// Of a pound that was let stand out, what is never paid, as people say who sell so.
    BAD_DEBTS = 0.02, "share", Unchecked, "from memory of merchants' books of the time: one to three in a hundred";
    /// Years of his own trade that weigh as much as what everybody says.
    LEARNT_IN = 1.0, "years", Chosen, "a guess";
    /// How far whoever signed a promise has to be believed before a stranger takes it in place of coin.
    KNOWN_HOUSE = 0.6, "share", Chosen, "a guess: somewhat better than half";

    // Shafts
    /// Of what the shafts and roads of a mine are lined with, and of the hands that build it all, the
    /// part that goes into the shafts.
    SHAFT_SHARE = 0.43, "share", WorkedOut, "the shaft mine of the facts: two shafts of 100 m at 130 hours a metre (SINK in matter) are 26,000 of its 60,200 hours";
    /// Of what a rope can bear, the part that its own weight may take up. With more there is
    /// little left to lift, and it wears out before it has earned what it cost.
    ROPE_BEARS = 0.5, "share", Unchecked, "from memory: round ropes of hemp were given up near 500 to 600 m, and beyond that a rope was made to taper; the strengths in the facts have a margin off already";

    // What nobody mends
    /// How long a roof keeps the rain out when nobody goes up after a storm, beside one that is
    /// looked after.
    UNMENDED = 0.35, "share", Unchecked, "from memory of farms left empty: thatch lets water in after some eight years, tiles after twenty";
    /// Years that a house stands once its roof lets the rain in.
    OPEN_YEARS = 12.0, "years", Unchecked, "from memory of the same: rafters rot and fall within ten to fifteen years, and the tops of the walls after them";

    // People
    /// Food grown for each head in a year, with drink, seed for the garden and feed for the
    /// working beasts.
    EATS = 1.5, "million kcal", Unchecked, "three quarters of a million is a body's least, facts/people/wants.toml; the rest is beer, horses and loss";
    /// Years that a beast works for which its good names none (`lasts_years`).
    BEAST_WORKS = 6.0, "years", Unchecked, "facts/living/herds.toml: an ox draws for six years and is then sold fat";
    /// For how long somebody who builds is content to wait for a load. What he could not have by then is not to
    /// be had for him ([`crate::is_to_be_had`]).
    SEASON_MONTHS = 3.0, "months", Chosen, "a quarter of a year: walls begun in March want their roof before the leaves fall";
    /// An hour of common work where nobody in the whole region was ever hired. It says how
    /// much a pound is worth on the first day, and nothing after that.
    FIRST_WAGE = 0.0054, "pounds an hour", ReadBefore, "a building labourer in England in 1750, 12.89 pence a day (G. Clark, English prices and wages 1209-1914, Lindert's sheet of 2006); the day of ten hours is assumed. A farm labourer had 11 pence (R. C. Allen 2005, table 11)";
    /// Of what a new line saves on a load, the part that stays with the merchant who sends it and does not
    /// go to whoever sells or buys, over the years in which he thinks of it.
    MERCHANTS_KEEP = 0.25, "share", Chosen, "a guess: all of it at first, and little when others have carts on the same road";
    /// Hours of a day that is really worked, before anybody has agreed on a shorter one, and what
    /// somebody can keep at in a day, the house and the children counted. The mean day of the year is
    /// shorter, since there are days on which nobody works.
    WORKED_DAY = 10.5, "hours", Unchecked, "from memory: about eleven in summer and nine in winter, meals left out";
    /// How much longer a day in the fields is at midsummer than on the mean, for as much sun as stands over a place where the day has no end then. It is less the nearer the equator.
    DAYLIGHT = 0.18, "share", Unchecked, "from memory: eleven hours in summer and nine in winter at 52 degrees, where this comes to a tenth";
    /// Days beside the Sundays that the church keeps in a year.
    CHURCH_DAYS = 27.0, "days a year", Unchecked, "from memory: the act of 1552 names 27 holy days, and bids people rest on them";
    /// What an hour on the way is worth to whoever sits in a seat, beside an hour's pay. Trade,
    /// building, people and towns all ask for it here ([`crate::travel_hour`]).
    HOUR_RIDING = 0.45, "share", ReadBefore, "0.46 of what is taken home, used for the railways of 1865 and 1912 and taken over from British transport studies of today (Leunig 2005, tables 10 and 13, in comparison/reading/ways.md)";
    /// The same on foot: nobody can sew or sleep meanwhile, and the shoes wear.
    HOUR_WALKING = 0.9, "share", ReadBefore, "0.92 in the same tables";
    /// Beyond this nobody goes to market and home again.
    FAR_KM = 60.0, "km", Chosen, "TOY.md: two days with a cart";
    /// How fast somebody goes who has to use his feet.
    WALKS_KMH = 4.8, "km an hour", ReadBefore, "0.92 miles in 18 minutes, 4.9 km an hour (National Travel Survey 2015, as in facts/ways.toml), a little less for a road that is not paved";
    /// How fast anything on wheels gets on between houses, corners, carts and children counted.
    STREET_KMH = 20.0, "km an hour", Unchecked, "from memory: motors in the middle of London have made 8 to 12 miles an hour from the first counts to the last; the streets of a market town are shorter and emptier";
    /// The part of all working days on which a vehicle and its crew are really under way. The
    /// rest goes on waiting for a load, a tide or a smith.
    UNDER_WAY = 0.6, "share", Chosen, "facts/ways.toml names lying idle as one reason why freights of 1830 were above bare cost";
    /// Hours a day that a carrier's own family puts in for what is left over. So no town is
    /// ever quite without a cart.
    FAMILY_HOURS = 16.0, "hours a day", Chosen, "two people";
    /// Added to a carrier's cost for the office, for loss, and as the owner's own.
    CARRIER_KEEPS = 0.12, "share", Chosen, "a guess";
    /// Rooms that a student has. Most share one.
    STUDENTS_ROOM = 0.6, "rooms", Chosen, "a guess";
    /// What a student lives on beside the least a body can live on. The law gives as much where it
    /// pays for everything, and a family sends it where the law does not.
    STUDENT_LIVES = 1.3, "ratio", Chosen, "a guess: plainly, and warm";
    /// Hands that one overseer can mind, and overseers that one manager can.
    SPAN = 12.0, "hands", Unchecked, "from memory: foremen of the nineteenth century had ten to twenty";
    /// Clerk's hours for each load that comes in or goes out.
    LOT = 0.1, "hours a load", Chosen, "six minutes to weigh it, write it down and send the bill";
    /// What goes into the books as one load.
    LOAD_T = 1.0, "tonnes", Chosen, "a cart";
    /// Clerk's hours a year for each hand on the books.
    PAYROLL = 12.0, "hours a year", Chosen, "a quarter of an hour a week";
    /// Hours that beginners take for an hour's work, beside those who know it as well as
    /// anybody can.
    NOVICE = 2.5, "times", Chosen, "between the first and the hundredth ship of a yard in wartime, from memory";
    /// Material that beginners spoil.
    SPOILT = 0.15, "share", Chosen, "a guess";

    /// Hours to pick up a tonne and lay it down. Nothing costs less than that.
    PICK_UP = 0.1, "hours a tonne", WorkedOut, "a tonne lifted by a little over a metre, by the winch and ladder of matter";

    /// How far round its shaft or cut a mine works.
    MINE_REACH = 1500.0, "metres", Unchecked, "from memory: a mile was far to walk below ground";
    /// What the holder of the ground gets of the price at the pit, for an ore that has no custom
    /// of its own (`royalty` in facts/nature/ores.toml). Ask [`crate::royalty`].
    ROYALTY = 0.06, "share", ReadBefore, "ironstone of Cleveland in the 1920s, 0.059 of the sale (Hansard, 30 June 1925 and 31 May 1938): the middle of what was read, from 0.02 for coal, copper and limestone to 0.17 for American iron ore";

    // Work and size
    /// Of the heat a furnace of size 1 takes, the part that leaves through its walls. A
    /// larger one has less wall for what it holds.
    THROUGH_WALLS = 0.35, "share", Unchecked, "from memory of heat balances of kilns: a third, more in small ones";
    /// Days that stocks and finished goods lie about before they are paid for.
    LIES = 30.0, "days", Chosen, "design page 10: a works keeps cash for some weeks";
    /// Room for one pair of hands on a line that is being built.
    ROOM = 15.0, "metres of line", Chosen, "gangs on the early railways stood closer in the cuttings and wider elsewhere";
    /// Hours a pair of hands works in a month on a building site.
    MONTH = 230.0, "hours", WorkedOut, "ten hours on six days, less wet ones";

    // Off the land, where no farm sells the thing yet
    /// A crop that weighs more than this is dug or lifted, and not picked.
    HEAVY_T_HA = 6.0, "t/ha", Chosen, "between corn and roots";
    /// Dry feed in a tonne of roots.
    ROOTS_DRY = 0.23, "share", Unchecked, "potatoes";
    /// What spoils quicker than this is no winter feed.
    SPOILS_SOON = 0.02, "a day", Chosen, "half gone in five weeks";
    /// Days until a steer goes well under the yoke, and hours that it takes. Farms and carriers both do it.
    YOKE_DAYS = 120.0, "days", Unchecked, "from memory: begun in autumn, beside an old ox, and at the plough in spring";
    YOKE_HOURS = 60.0, "hours", Unchecked, "from memory: an hour on most days for some weeks, and then with the others";
    /// Rent of pasture and woodland beside ploughland.
    ROUGH = 0.3, "share", Unchecked, "from memory of rentals: a third, and less on hills";
    /// Dry fodder that a hectare of pasture gives in a year.
    PASTURE = 3.0, "tonnes a hectare", Unchecked, "from memory, without any fertiliser";
    /// What a young beast eats beside a grown one, over the years it grows.
    YOUNG = 0.5, "share", Unchecked, "from memory";
    /// Hours to fell a tree, trim it and drag it to the road.
    FELL = 2.5, "hours a cubic metre", Unchecked, "from memory, with axe and horse";
    /// Hours to kill a beast in the yard and cut it up.
    KILL = 25.0, "hours a tonne", Unchecked, "from memory: a man and a boy did an ox in half a day";
    /// A month in which this is reached is one in which things grow.
    GROWS_C = 10.0, "°C", Unchecked, "growing season of the temperate crops; as in planet";
    /// How much further than the edge of its market a town's people would go to dig.
    DIGS_TO = 1.5, "times", Chosen, "no market area is round";

    // Carriage
    /// Of what is counted by the tonne nobody sends for less than this. Of what is counted by the piece, for less than one.
    SACK_T = 0.05, "tonnes", Chosen, "a sack that one man lifts";
    /// Room on a cart for each tonne it can pull. What is bulkier pays for the room.
    CART_M3 = 3.0, "m3 a tonne", Unchecked, "a farm wagon of three tonnes holds about nine cubic metres, from memory";
    /// What it costs to walk a beast along a road, beside carrying its weight.
    ON_FOOT = 0.1, "share", Unchecked, "a drover takes some fifty head fifteen miles a day, from memory";

    // Earthwork. Carrying, spreading and ramming are the numbers of `land`, which finds the
    // easiest level with them.
    /// Hours to bring in or take away a tonne that is over.
    OVER_HOURS = 1.5, "h/t", Unchecked, "a cart, a mile and back";
    /// Explosives for a cubic metre of hard rock.
    POWDER = 0.0004, "t/m3", Unchecked, "150 to 300 grams a tonne in quarries, as in facts/goods/stone.toml, and less in the open";
    /// How much longer hard rock takes where there is no powder: fire, water and wedges.
    BY_WEDGE = 3.0, "times", Chosen, "a guess; Hannibal and the Romans did it";
    PILE_HOURS = 2.0, "h/m", Unchecked, "a gang with a drop weight";
    /// Timber in a metre of pile.
    PILE_M3 = 0.07, "m3/m", WorkedOut, "a foot across";
    DRAIN_HOURS = 0.05, "h/m2", Unchecked, "five hundred hours a hectare";
    /// How thick a retaining wall is, over its whole height, beside that height.
    WALL_THICK = 0.33, "ratio", Unchecked, "the old rule of thumb: a third";

    // Wild ground. `people` reckons with it when they think of going, `fields` when it is done.
    /// Hours to fell the trees of a hectare, burn them where they lie and fence it. Corn is sown
    /// among the stumps.
    CLEAR_FOREST = 420.0, "h/ha", Read, "some 17 days an acre: Strickland's and Danhof's prices, Upper Canada and the United States, 1820 to 1860 (comparison/reading/holdings.md)";
    /// Hours to grub the stumps out when they have rotted.
    CLEAR_STUMPS = 450.0, "h/ha", Read, "what Primack's 32 days an acre leave over (the same page)";
    /// Years until then.
    STUMPS_ROT = 9.0, "years", Read, "seven to twelve (the same page)";
    /// Hours to break and fence a hectare of open grass, the team hired.
    CLEAR_GRASS = 130.0, "h/ha", Read, "Primack: 12 to 40 for the first turning of the sod, 60 to 120 for the fence (the same page)";

    /// How many hands find work at once on so much ground: this times the hours of the
    /// whole job to the two thirds.
    GANG = 0.1, "hands", Chosen, "a hundred hours are two hands for a week, a million a thousand hands for four months";

    // Pieces of ways, where their entries do not say it themselves
    /// How far a lock lifts a boat.
    ROPE_M = 600.0, "m", WorkedOut, "the slope for which the rope incline of facts/builds/ways.toml is written";
    LOCK_M = 2.5, "m", ReadBefore, "29 locks for 237 feet at Caen Hill are 2.49 m each (Wikipedia); the lock of facts/builds/ways.toml is written for as much";
    /// How high something stands that carries a way.
    BRIDGE_M = 8.0, "m", Chosen, "over a river with room for boats";
    /// The power of its height by which a pier grows.
    PIERS_GROW = 1.9, "power", ReadBefore, "fitted to the masonry of seven viaducts of 29 to 78 metres, Ouse Valley to Goltzsch, 10.7 cubic metres a metre taken off for the deck (their pages in Wikipedia). Design page 8 has the same: 17 tonnes a metre at ten metres, 3,000 at a hundred and fifty";

    /// How far apart the shafts of a tunnel stand. It is dug from the foot of each, both ways.
    SHAFTS_M = 250.0, "m", Unchecked, "from memory: Kilsby had 18 in 2,200 m, Box 8 in 2,900 m";
    /// Deeper than this nobody sinks a shaft only to dig a tunnel from it. What lies under more
    /// of a hill is dug from the last ones on either side.
    SHAFT_DEEP = 180.0, "m", Unchecked, "from memory: the deepest at Woodhead, 1845";
    /// A metre of shaft beside a metre of tunnel.
    SHAFT_TAKES = 0.25, "share", Chosen, "a guess: an eighth of the ground, and all of it wound up";
    /// How steeply hills rise over a tunnel.
    HILLS_RISE = 0.2, "ratio", Chosen, "a guess, for telling from its depth how far a place lies from the nearest shaft";

    // What stands there already
    /// What an owner asks above what a thing is worth to them, when nobody forces them.
    WANTS_MORE = 0.25, "share", Chosen, "whoever does not want to move is not the one who came to sell";
    /// What a court adds for being made to sell.
    COURT_ADDS = 0.10, "share", Unchecked, "ten in a hundred was usual under the English act of 1845, from memory";
    /// Owners of walls who will not sell at any price.
    WILL_NOT = 0.3, "share", Chosen, "a guess, until people have tempers of their own";
    /// The same among those who hold fields.
    FIELD_WILL_NOT = 0.03, "share", Chosen, "a guess: a squire with a view";
    /// Hours to pull a building down, beside those it took to put it up.
    PULL_DOWN = 0.1, "share", Chosen, "a guess";
    /// Years for which somebody who buys ground thinks ahead.
    AHEAD = 100.0, "years", Chosen, "longer than anybody lives, so what comes after hardly counts";
    /// How deep a street's houses, yards and gardens reach on each side.
    PLOT_DEEP = 40.0, "m", Unchecked, "a plot of a terrace is some 25 to 40 m deep; as in land";
    /// Metres of new course for a road or railway that has to make room.
    NEW_COURSE = 300.0, "m", Chosen, "round a plot of a hectare or two, with the bends";
    /// Of what a pledge fetches in a hurry, the part that a lender never sees where no court makes
    /// anybody hand it over.
    NO_COURT = 0.25, "share", Chosen, "a guess, on the low side: the World Bank's lists, from memory, had lenders get back some 70 in the hundred where courts work and 20 to 40 where they do not";
    /// Of a debt that is not paid, what is got back in the end where a court works.
    GOT_BACK = 0.7, "share", Unchecked, "the same lists, from memory: some 70 in the hundred";

    // How a new way is taken up by those who know of it (`taking`)
    /// How steep the S of those who use a new way is in the usual case, before there were
    /// newspapers and trade schools to carry it. What people read and hear adds is in `Board::word`, and what
    /// schools add in `idea.spread`.
    TAKES_UP = 0.2, "a year", ReadBefore, "the middle of six counts before 1900 is 0.19: Newcomen's engine 0.055 in the middle county, threshing machines on German farms of one size 0.10, mule and power loom 0.19, Watt's engine 0.21, mowing machines 0.22. After 1900 the middle of seven is 0.46 (comparison/reading/ideas.md)";
    /// Where the counts end, on both sides.
    SLOWEST = 0.05, "a year", ReadBefore, "Newcomen's engine in the middle county of Britain, 0.055: Nuvolari, Verspagen and von Tunzelmann 2003, table 2";
    QUICKEST = 1.1, "a year", ReadBefore, "hybrid corn in Iowa: Sutch 2008, figures 1 and 2";
    /// Mansfield's line: how much steeper for each time over that it pays for itself, how much
    /// flatter for each hundredth of what the buyer owns that it costs, and what holds everybody back.
    GAIN_HURRIES = 0.53, "a year", ReadBefore, "Mansfield 1961, twelve machines in large American firms, in Hondap and Kydes 1979, p. 4. It is used for its shape alone";
    PRICE_SLOWS = 0.027, "a year", ReadBefore, "the same";
    HOLDS_BACK = 0.5, "a year", ReadBefore, "the same: 0.29 in brewing to 0.59 on the railways";
    /// What that line gives for the usual one of his twelve machines.
    USUAL_SHAPE = 0.47, "a year", ReadBefore, "the same: the mean of the twelve";
    /// Those who come to a thing by themselves, beside those who see it at a neighbour's, in shares of
    /// all users.
    BY_THEMSELVES = 0.03, "share", Chosen, "our sum: at 0.2 a year a tenth of the users have it after 8 years, half after 17 and nine tenths after 28. The mule took 9, 17 and 32";
    /// What changing over costs beside the price of the new thing, as a share of a year's cost of the
    /// work: learning, spoiled stuff, days on which all stands still.
    CHANGING_OVER = 0.1, "share", Chosen, "a guess: about five weeks";
    /// How long it is until the first in half of the towns of a country has a thing, and in nine
    /// tenths of them.
    HAD_BY_HALF = 25.0, "years", Chosen, "our sum of the rule by which ideas travel, on 28 towns 45 km apart where no craft is alike (comparison/reading/ideas.md, 1). Watt's engine took 3 years over fourteen counties and Newcomen's 8 over thirty, and most counties never had one";
    HAD_BY_MOST = 42.0, "years", Chosen, "the same";
    /// How much slower an idea travels to where it only just pays, how much sooner to where it pays
    /// well, and how many times over that is. Beyond that nobody hurries more.
    DRAWN_LEAST = 0.1, "times", Chosen, "comparison/reading/ideas.md, 2: with 3 for six towns in ten and 0.1 for the rest half have it after 8 years, nine tenths after 40, and the last after 70, as with Newcomen's engine";
    DRAWN_MOST = 3.0, "times", Chosen, "the same";
    PAYS_WELL = 3.0, "times over", Chosen, "the same; and the page has Mansfield's line end there, at the pace of hybrid corn in Iowa";
    // Getting about
    /// Journeys to work, market and school in a year, for each head in a town.
    TOWN_TRIPS = 300.0, "journeys a head a year", Unchecked, "most days one, there and back";

    // Pipes and wires
    /// Of its income, what the home in the middle would give for being joined to a pipe or a wire,
    /// beside what comes through it.
    JOINED_FOR = 0.015, "share", Chosen, "a guess: five days' pay a year, the rent of a meter and of the pipe to the door";

    // Dams
    /// Days in a year in which the streams have nothing to spare, and whoever needs water lives by what
    /// a lake has kept: canals, towns and fields.
    DRY_DAYS = 100.0, "days", Unchecked, "from memory: May to August; canals of the English midlands stored for some three to four months";
    /// Of the power of falling water, what comes out at the shaft of a turbine.
    TURBINE = 0.88, "share", Unchecked, "from memory: 0.85 to 0.93 for large ones";
    /// Cubic metres of bank or concrete that the bill of a dam has at size one, a lake of a million cubic
    /// metres or ten megawatts. It grows with the two thirds power of the size.
    DAM_HAS_M3 = 40_000.0, "m3", WorkedOut, "said with `dam_power` in the facts; and in `reservoir_dam` 150,000 hours of hauling, four to a cubic metre dug, carted and placed by hand";
    /// Of what a year brings down a stream, what a lake can hope to catch.
    LAKE_FILLS = 0.6, "share", Chosen, "a guess: the rest runs over in the wet months, or the river has to have it";

    // Rivers over their banks
    /// Of what a house costs to build, what has to be made good after a metre of water: floors,
    /// plaster, doors, the oven.
    HOUSE_WET = 0.16, "a metre", Unchecked, "from memory of tables that insurers use: a tenth to a quarter of the building at one metre";
    /// The most of a house that is left to be mended before it is pulled down.
    HOUSE_WET_MOST = 0.5, "share", Chosen, "what is half gone is built anew";
    /// Metres of water in which half of the houses fall.
    HOUSE_FALLS_M = 3.5, "m", Chosen, "a guess for walls of clay, thin brick and timber; stone stands more";
    /// How far from a river its water comes at all.
    FLOOD_PLAIN_M = 1200.0, "m", Chosen, "beyond it lies another valley, or the water has thinned out";
    /// How much lower the water stands for each metre away from the river.
    FLOOD_FALLS = 0.0002, "ratio", Chosen, "a guess: a hand's breadth on half a kilometre of grass";
    /// What a bridge loses to each metre of water over the bank: ice, trees and whole haystacks
    /// come down against its piers.
    BRIDGE_HURT = 0.2, "a metre", Unchecked, "from memory: the flood of 1771 took all but one bridge on the Tyne with some four metres";

    /// What has to be saved on the freight, of what a thing is worth, before anybody lays it in for that.
    LAYS_IN_FOR = 0.02, "share", Chosen, "a guess: for a penny in four shillings nobody turns his yard over";
    /// How many times its usual use somebody has brought in a week while he fills his yard for the winter.
    BEFORE_WINTER = 2.0, "times", Chosen, "a guess: a yard that lasts twelve weeks is filled in twelve";
    /// Metres of water in a river a metre wide; it grows with the width to the power of 0.8.
    DEEP_BY_WIDTH = 0.077, "m", WorkedOut, "from memory of Leopold and Maddock, 1953: width goes with the root of the flow and depth with its 0.4; 4.8 and 0.27 metres at one cubic metre a second. Three metres at a hundred wide, seven at three hundred";
    /// Hours that a pier takes for standing in water, for each metre of depth and each metre again.
    PIER_WET_HOURS = 400.0, "h/m2", Chosen, "a guess, far under the great bridges of London: Blackfriars, 1769, cost some five hundred pounds a metre with nine arches in five metres of water, and most of it lay there";
    /// Hours a day by which it takes a home longer to fetch its water where the village has no well.
    FETCHES_HOURS = 0.7, "h a day", Unchecked, "from memory of African villages: a round of half a mile with two pails, and two or three rounds a day";
    /// How near a river has to run for a town to drink from it.
    WATER_NEAR_M = 4000.0, "m", Chosen, "an hour's leat or a wheel and a pipe";
    /// Of what a river carries in some month, what a town may lead off.
    WATER_TAKES = 0.3, "share", Chosen, "a guess: the mills and the people below were there first";
    /// Water that springs and deep wells give a town.
    WELLS_M3_S = 0.02, "m3/s", WorkedOut, "a tenth of 600 mm of rain sinks into the ground, and a fifth of that can be had again: on the fifty square kilometres within an hour of a town that is 600,000 cubic metres a year, for some fifteen thousand people";
    /// Weeks for which new tools and machines can be put off while the old ones hold, and how
    /// much slower everything goes after that.
    PUT_OFF = 26.0, "weeks", Chosen, "a guess";
    BLUNT = 0.5, "share", Chosen, "a guess: blunt saws, and a machine that is out of order every other day";
    /// The same where what was put off is what people have in their hands. A spade is borrowed, mended and shared, and does not stand still for a day.
    MAKES_DO = 0.9, "share", Chosen, "a guess: an edge that is dull and hardened only in its skin does eight or nine tenths of a good one's work in an hour (the tools of a hearth without steel, facts/goods/machine.toml)";
    /// How far from a town, or from the fields, the valley of a lake may lie.
    LAKE_WITHIN_M = 20_000.0, "m", Unchecked, "from memory: Manchester's Longdendale, 1848, lies fifteen to thirty kilometres out";
    /// How much longer a line is than the straight way.
    WINDS = 1.2, "ratio", Unchecked, "railways in hilly country about 1.2 to 1.3";
    /// Goods that lie in a room of a shop or a store.
    ROOM_M3 = 30.0, "m3", Chosen, "a room of 20 m2 stacked to a man's height, with a way through";

    // Whose the houses of the first day are
    /// Of the houses of the first day in its streets and lanes, those in which the owner lives himself, by what
    /// he lives from: work on the land for hire; work in a shop; a desk; a business; savings.
    OWN_LAND = 0.12, "share", Chosen, "from memory: Gregory King counted some 180,000 families of freeholders among 1.36 million in 1688, most of them farmers; of cottagers some had their house free or by copy, or had put it up on the waste overnight";
    OWN_SHOP = 0.15, "share", Chosen, "the same, for smiths and weavers";
    OWN_DESK = 0.25, "share", Chosen, "a guess";
    OWN_BUSINESS = 0.5, "share", Chosen, "a guess: a master lives over his shop, and half of them bought or built it";
    OWN_OLD = 0.25, "share", Chosen, "a guess: who has savings has mostly put some of them into his roof";
    /// Years over which those who pack spread what the move costs, to another town or to free ground over the sea.
    PACKS_YEARS = 8.0, "years", Chosen, "a guess";
    /// Of the smiths, bakers and carters whose customers get a market of their own, the part that goes after them.
    FOLLOWS_CUSTOM = 0.5, "share", Chosen, "a guess: the others find something to do where they are, or move later by what they hear";
    /// How sharply whoever has beasts chooses between two kinds of corn for them: at 7 of one that costs a
    /// tenth more they feed half as much.
    FEEDS_BY_PRICE = 7.0, "power", Chosen, "a guess: no two farmers have the same in the bin";
    /// Of the price of a house, what has to be paid on the day where nobody lends more.
    ON_THE_DAY = 0.33, "share", Unchecked, "from memory: lenders of 1750 went to two thirds of what a house was worth; the same as OWN_LEAST in towns";
    /// Nobody reckons further ahead than this.
    HORIZON = 30.0, "years", Chosen, "a guess: a working life";
    /// How much less people buy when a thing gets dearer: 1 keeps the spending even.
    BENDS = 1.0, "in a hundred for one in a hundred", Chosen, "what a founder supposes; the buyers decide themselves";
    /// The same for what comes from kitchens, fields and far off, when it gets cheaper.
    OTHERS_BEND = 3.0, "in a hundred for one in a hundred", Chosen, "a guess: hand work gives way soon";
    /// Of what people need for their own use every week and go without, the part that a founder counts on where hardly any is bought: he has only their word for it.
    ON_THEIR_WORD = 0.25, "share", Chosen, "a guess, as with ideas that a town hears of and has no ground for (`knowing::given::UNFOUNDED`)";
}

/// Some of every kind of people move about, and rent however easily a house is had.
pub const MOST_OWN: f64 = 0.8;
