//! What is given about merchants and carriers and does not come out, each with its unit and
//! where it was had from. What stands as a bare number in a rule only keeps small things from
//! being done too often: half a consignment, a bid too low to be worth writing down.
//!
//! What a year's waiting is asked, how long people work and what the first hour was paid is
//! the same for everybody and stands in `cost::given`.

pub use cost::given::{CARRIER_KEEPS as KEEPS, ROOM_M3, UNDER_WAY, YOKE_DAYS, YOKE_HOURS};

base::givens! { pub GIVENS:
    // ---------------------------------------------------------------- merchants
    /// How far merchants differ from one another in patience, margin and what they go by.
    DIFFER = 0.25, "spread", Chosen, "a guess: two in three within a quarter of the middle";
    /// How fast a house changes its mind about what it sells in a week.
    FOLLOWS = 0.2, "a week", Chosen, "a guess: about five weeks' memory, so one good market does not double an order";
    /// How much more buyers take when a price falls, as a merchant reckons it: 1 keeps their
    /// spending even. Below the truth for most goods, on purpose of the merchant and not of
    /// the game: a cart on the road cannot be called back, and the rest can go next week. It is said of all together that serves
    /// a want. How many come over from the other kinds when one of them alone grows cheaper stands with each want in the facts (`crate::beside`).
    BEND = 0.5, "ratio", Chosen, "a guess between bread (Davenant 1699: a tenth less grain, three tenths dearer) and cloth";
    /// Hours of writing, weighing and waiting that each consignment takes, however small.
    LOT_HOURS = 3.0, "hours", Chosen, "a guess: a waybill, a letter, an entry at both ends, an hour at the gate";
    /// The part of its largest stock that a house pays for with its own coin. The rest it borrows.
    OWN_PART = 0.5, "share", Chosen, "design page 11: what a lender would lose by selling in a hurry, with room to spare";
    /// How long a loan on goods runs.
    LOAN_DAYS = 180.0, "days", Unchecked, "from memory: bills ran three to six months";
    /// The part of its coin that a house lays out on one market day, so that tomorrow's
    /// goods find something left.
    ONE_DAY = 0.5, "share", Chosen, "a guess";
    /// The part of a desk's coin that goes at most for clerks, shop hands or rooms in a week.
    FOR_SERVICES = 0.1, "share", Chosen, "a guess";
    /// How much of what is left over goes to the owners each month. Slowly, so that no
    /// month's shares lurch.
    PAYS_OUT = 0.25, "a month", Chosen, "a guess";
    /// Of the coin in his purse, what a merchant puts into one road at most: the rest is in goods.
    FOR_ONE_ROAD = 0.1, "share", Chosen, "a guess";
    /// How often a merchant looks round for something new to deal in.
    LOOKS_DAYS = 28.0, "days", Chosen, "a guess: once a month, each on a day of their own";
    /// How many new things one merchant begins at a time.
    STARTS = 3.0, "count", Chosen, "a guess: what one person can see to";
    /// The part of a gap that a newcomer means to fill, shared with all who are there already.
    ENTRY = 0.5, "share", Chosen, "a guess: half, since others see the same gap";
    /// Of what a merchant means to have on a shelf, the part that has to be there or on its way before he means to sell more from it.
    HALF_THERE = 0.5, "share", Chosen, "a guess: whoever has less than half of what he wants gets no more by wanting more";
    /// How likely a merchant is to try something nobody has sold in a town, each time they look.
    TRIES = 0.25, "chance", Chosen, "a guess: some three times a year";
    /// The part of its coin a house puts at risk on such a trial.
    TRIAL = 0.004, "share", Chosen, "a guess";
    /// After so many days in which nothing came or went, a shelf is cleared.
    GIVES_UP_DAYS = 182.0, "days", Chosen, "a guess: half a year";
    /// The part of its coin with which a carrier sets somebody up in a new town.
    SETS_UP = 0.25, "share", Chosen, "a guess";
    /// Days for which a house or a carrier without an owner waits for partners.
    STAKE_DAYS = 60.0, "days", Chosen, "a guess: long enough for everybody in a town to have thought about it";
    /// How often somebody in a town asks himself whether another shop for one kind of goods would feed him.
    RIVALS_DAYS = 91.0, "days", Chosen, "a guess: whoever is behind the counter sees every day what it earns, and one in a season dares";
    /// Which part of a common family's living a house has to gain in a year where others deal in the same, or it is given up.
    LIVES_ON = 0.5, "share", Chosen, "a guess: the wife's garden and a room that is let make up for the rest";
    /// How long a new house is given before anybody asks whether it feeds a family.
    TRIED_YEARS = 2.0, "years", Chosen, "a guess: a year to find its trade and a year to live by it. Of owners in the America of 1946 to 1954 a third had gone after one and half after two (comparison/reading/markets.md)";
    /// Towns a house keeps an eye on: the nearest, and beyond them the largest for their distance.
    NEAR_TOWNS = 4.0, "count", Chosen, "a guess: a small view (design page 2), of towns 45 km apart (TOY.md)";
    FAR_TOWNS = 3.0, "count", Chosen, "a guess: a small view (design page 2), of a dozen or two towns (TOY.md)";

    /// By how many times a way has to be longer than the straight line before the page of a good says that it goes round
    /// something; and which part of what the way takes something has to be to be named as the reason.
    GOES_ROUND = 1.8, "ratio", Chosen, "roads wind by some 1.4 (cost::given); beyond this there is a bay or a hill between";
    MOST_OF_THE_WAY = 0.4, "share", Chosen, "a guess: more than any of the other four has as a rule";

    // ---------------------------------------------------------------- the counter
    /// What a customer carries off at one time, by how the good is packed.
    BUYS_LOOSE_KG = 50.0, "kg", Chosen, "a guess: a sack of coal";
    BUYS_SACKS_KG = 5.0, "kg", Chosen, "a guess: flour for a week";
    BUYS_BOXED_KG = 1.5, "kg", Chosen, "a guess: butter, soap, a plate";
    /// Minutes at a counter for one such purchase.
    COUNTER_MINUTES = 3.0, "minutes", Chosen, "a guess: asked for, weighed, wrapped, paid";
    /// Letters for each consignment, in thousands.
    LETTERS = 0.002, "thousand", Chosen, "a guess: an order and an answer";

    // ---------------------------------------------------------------- carriers
    /// The length of haul for which a carrier is chosen where several could go.
    HAUL_KM = 55.0, "km", Chosen, "to the next town, 45 km off for a crow (TOY.md)";
    /// Over open ground beside a path.
    OPEN_HARDER = 1.4, "ratio", Chosen, "a guess: hedges, brooks and soft ground";
    /// Hours that go by for somebody who changes from one carrier to the next, or gets on.
    CHANGE_HOURS = 0.75, "hours", Chosen, "a guess: the walk to the station and the wait for the next one";
    /// Whoever gets less than this part of the coal that his trains burn says that he has none: loads that stay away count as lost to him, and he asks for coal for them too.
    NO_FUEL = 0.5, "share", Chosen, "a guess: half of them stand";
    /// Somebody on a journey, his bag with him. What takes more weight of people than of goods goes for the people, and nobody sends corn by it.
    PERSON_T = 0.07, "tonnes", Unchecked, "from memory: 60 kg and a bag";
    /// Days that a load stands each time it is put on or taken off.
    CHANGE_DAYS = 0.5, "days", Chosen, "a guess: it goes on with the next that leaves";
    /// Beasts that one drover brings along, and how fast they go. The price of it is reckoned
    /// with all other carriage (`cost::given::ON_FOOT`); this is how many hands it takes.
    DROVE = 30.0, "count", Unchecked, "from memory of the Welsh droves: a man for some twenty to forty";
    DROVE_KM_HOUR = 2.0, "km an hour", Unchecked, "from memory: grazing on the way, some 18 km a day";
    DROVE_HOURS = 9.0, "hours a day", Unchecked, "as the line above";
    /// How readily merchants and carriers do without hands, feed and clerks when they get
    /// dearer. At 1 they would spend the same on fewer; they can put things off for a while.
    PUTS_OFF = 3.0, "ratio", Chosen, "a guess: a half dearer, and they take less than a third of it";
    /// Hours a day that a carrier's own family puts in for what is left over. So no town is
    /// ever quite without a cart.
    FAMILY_HOURS = 16.0, "hours a day", Chosen, "two people";
    /// How much more a carrier offers when it has none of the hands it wants.
    SHORT_OF_HANDS = 0.2, "share", Chosen, "a guess";
    /// Hands beside what the work wants, beyond which some are let go.
    LAYS_OFF = 1.25, "ratio", Chosen, "a guess: nobody is sent home for one slow week";
    /// For how long a carrier thinks that freight will stay as dear as it is when carts are short.
    DEAR_LASTS = 120.0, "days", Chosen, "a guess: a cart is two months in the making, and he who makes it has to hear of it first";
    /// How much more feed or fuel is worth to a carrier who has none of it.
    EMPTY_MANGER = 0.5, "share", Chosen, "a guess";
    /// Seats made ready beside those that were sold in other weeks.
    SPARE_SEATS = 1.1, "ratio", Chosen, "a guess: a tenth of them empty, beside what the facts allow already";
    /// How long a carrier hires a hand for.
    JOB_DAYS = 120.0, "days", Chosen, "a guess: a season";
    /// Tonnes of hay that do as much for a horse as one of oats.
    HAY_FOR_OATS = 2.0, "ratio", Unchecked, "from memory of feeding tables: a pound of oats is worth two of hay";
    /// What goes faster than this over the day goes at a trot, and nobody puts oxen before it.
    WALKS_BEFORE_A_CART = 5.5, "km an hour", Unchecked, "from memory: a horse walks five to six kilometres an hour, and a coach changes horses to go faster";
    /// Weeks of feed and fuel in a carrier's yard.
    FEED_WEEKS = 3.0, "weeks", Chosen, "a guess";
    /// A carrier hires so as to clear what waits within so many days.
    CLEARS_DAYS = 14.0, "days", Chosen, "a guess";
    /// Of a carrier's hands, how many go behind cattle at most while carts are waiting too.
    DROVERS = 0.5, "share", Chosen, "a guess: beasts that wait eat, and sacks do not";
    /// From this part on a shelf is as good as sold out, and a yard as good as whole.
    AS_GOOD_AS_ALL = 0.9, "share", Chosen, "a guess";
    /// A load smaller than this is none: whoever has no more room than that has none.
    HANDFUL_T = 0.05, "tonnes", Chosen, "a sack";
    /// Of what a carrier can still take on within those days, how much he promises to one who comes.
    ONE_SENDER = 0.25, "share", Chosen, "a guess: a few merchants come to him on one day";
    /// What somebody gives more who gets his goods a week earlier, whatever they are; and what villagers are asked beside
    /// the usual while loads have to wait.
    RUSH = 0.1, "a week", Chosen, "a guess: whoever is in a hurry gives a tenth more";
    /// What is given for a better place on the cart, as times of the fare, from the last but one to the first.
    PLACE_SECOND = 1.15, "times", Chosen, "a guess: the first step is small, so that whoever loses a little more than others can say so";
    PLACE_THIRD = 1.4, "times", Chosen, "a guess, as the line above";
    PLACE_FOURTH = 1.8, "times", Chosen, "a guess, as the line above";
    PLACE_FIRST = 2.5, "times", Chosen, "a guess: for so much a cart of his own would come for it";
    /// How much of the way home a cart has room for beside each tonne that it brought out. A load out, and home half empty, is what every
    /// carrier of facts/ways.toml counts on; so the other half of the cart is what he can let go for less.
    GOES_HOME_EMPTY = 0.5, "share", WorkedOut, "the head of facts/ways.toml: a full load out and half a load home is three quarters of a load on the mean";
    /// What a loaded cart takes more than an empty one on the same way: feed, and a slower pace. For less than that no carter takes a load home.
    LADEN = 0.2, "share", Unchecked, "from memory: a horse before an empty cart eats and walks nearly as much";
    /// Journeys a carrier starts with, kilometres a head and week, until it sees what is asked.
    FIRST_JOURNEYS = 0.05, "km", Chosen, "a guess: one short coach journey in some years";

    /// Of all the kilometres for which people buy a seat, the part that leads to another town, for the
    /// years before a game that opens later than the calendar begins.
    RIDES_OUT = 0.3, "share", Chosen, "a guess: most rides are to work and to market";
    /// Of the hours on the way that are left when somebody has been to work, to market and to school
    /// (`board::About`), those that lead to another town. On foot they do not lead far.
    FAR_PART = 0.04, "share", Chosen, "a guess: twelve hours of some three hundred, sixty kilometres on foot, three times to another town and back, ten kilometres each way: a fair, a hiring, a wedding";

    // ---------------------------------------------------------------- how often
    /// How often a carrier reckons its prices afresh.
    FARES_DAYS = 14.0, "days", Chosen, "often enough for the price of oats";
    /// How often the ways out of a town are looked over, if nothing new was built near it.
    ROUTES_DAYS = 60.0, "days", Chosen, "ways change slowly; a new one is heard of at once";
    /// How often it is looked up which market lies nearest to every field.
    REACH_DAYS = 120.0, "days", Chosen, "ways change slowly";

    // ---------------------------------------------------------------- the first day
    /// Days from the laying out of a region in which houses and carriers are given to somebody.
    /// Later whoever wants a share pays for it.
    GIVEN_DAYS = 60.0, "days", Chosen, "until every town has people with a purse and every house has reckoned once";
    /// Coin that merchants and carriers begin with, for each person living round a town.
    FIRST_COIN = 0.5, "pounds", Chosen, "a guess: some 15 million pounds of coin for 6 million people in 1750, a fifth of it in trade";
    /// How far a load goes in a day on the roads of the old country.
    A_DAY_KM = 30.0, "km", Unchecked, "a loaded waggon went some twenty miles in a day";
    /// Coin that the carriers of an old country begin with, for each head.
    FIRST_CARRIER_COIN = 0.1, "pounds", Chosen, "a guess: a fifth of the merchants'";
    /// And between a town and its villages, for each head out there. Horses and carts for both stand in the yard.
    FIRST_ROUNDS = 7.5, "t km a year", WorkedOut, "0.3 t a head over 25 km (TOY.md: 0.6 t a head, half of it corn that farmers cart themselves)";
    /// People, in town and round it, who keep one merchant's family.
    HEADS_A_HOUSE = 300.0, "people", Chosen, "a guess: they spend 8 pounds a head, a third through merchants, who live on a twentieth of that";

    // ---------------------------------------------------------------- thieves
    /// Of what lies in the shops and stores of a town, the share that is stolen in a year where
    /// nobody keeps watch.
    STOLEN = 0.03, "a year", Unchecked, "from memory: Colquhoun put what was stolen in the port of London about 1797 at half a million pounds of some seventy that passed through; that lay there for a quarter of a year or so";
    /// How much of that constables prevent who go their round through all of it.
    WATCH_KEEPS = 0.6, "share", Unchecked, "from memory: the river police of 1798 was said to have ended most of it";
    /// And how much of the rest lit streets prevent.
    LAMPS_KEEP = 0.2, "share", Unchecked, "from memory: Farrington and Welsh, a dozen trials of better street lighting, a fifth less crime";
    /// How much of the hands' work at loading and unloading a hall with a floor, a roof and scales saves.
    STALLS_SAVE = 0.15, "share", Chosen, "a guess";
}
