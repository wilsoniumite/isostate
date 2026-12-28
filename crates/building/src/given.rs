//! What is given about building, keeping up, and the companies that lay ways.

pub use cost::given::{DRY_DAYS, LAKE_WITHIN_M, TOWN_TRIPS, WATER_NEAR_M, WINDS};

base::givens! { pub GIVENS:
    // At work. Days in a week are the books' to say, and hours in a year `cost`'s.
    /// How long hands are taken on for.
    HIRED_DAYS = 28.0, "days", Chosen, "by the month; long enough to be worth coming for, short enough to let go when bricks fail";
    /// How well somebody of another trade does the work of one who cannot be had.
    MAKESHIFT = 0.5, "share", Chosen, "a guess: a labourer lays half the bricks a mason does";
    /// Of the hours paid for and not used in a week, what can still be made good later.
    IDLE_KEEPS = 0.5, "share", Chosen, "a guess: there is always something to tidy";
    /// How far the work at one part has to be before the next part is begun.
    OVERLAPS = 0.7, "share", Chosen, "roofers begin at one end while masons finish the other";
    /// After how long without any progress a work is said to have stopped.
    AT_A_STAND = 60.0, "days", Chosen, "a guess: two months of waiting for one load";

    // Coin
    /// Weeks of work that have to be covered before the first spade goes in. What takes
    /// less time is covered whole.
    COVERED = 26.0, "weeks", Chosen, "design page 11 wants the whole covered; books hold no promise of a loan, so half a year stands for it";
    /// When less than so many weeks are covered, more is borrowed.
    RUNS_LOW = 8.0, "weeks", Chosen, "two market days for loans in every month";
    /// How long a plan waits for its first coin before it is dropped.
    WAITS = 540.0, "days", Chosen, "a guess: a year and a half of asking";
    /// Years a stopped work is kept in hope.
    HOPES = 6.0, "years", Chosen, "a guess";
    /// Years after which the owner of a row for which nobody has any coin sells it as it stands.
    RUN_DRY = 1.0, "years", Chosen, "a guess: twelve months of asking lenders and himself, and somebody else can go on at once";
    /// Of what a venture costs, the part its owners put up themselves where a lender gives the
    /// most that lenders ever give. Where it gives less they put up so much more.
    OWNERS_PUT = 0.45, "share", Chosen, "design page 11: what a lender would lose by selling in a hurry, and some of what turns out dearer; railways of the 1840s were lent a third and a quarter";
    /// Of a bill, the most that a lender lends while the thing is rising.
    LENT_AT_MOST = 0.5, "share", ReadBefore, "comparison/reading/banks.md: mills and power works borrowed 40 to 50 in a hundred; it is about what `banks` leaves when it has taken off half for going on and half for being broken up";
    /// Of a bill, what has to be covered beyond it before anybody begins: bricks turn out
    /// dearer, and interest is added while it rises.
    DEARER = 0.05, "share", Chosen, "a guess: half a year's interest on the lent part, and a little";
    /// Of the coin in an owner's purse, what goes into work of theirs that has run short, once
    /// a month at most. They have a mill to run or children to feed besides.
    OWNER_SPARES = 0.33, "share", Chosen, "a guess";
    /// Months of living that a promoter supposes people keep back before they would put
    /// coin into a company. What they really keep is theirs to say.
    KEEPS_BACK = 6.0, "months", Chosen, "a guess at what `people` calls their cushion";
    /// How long a company waits for people to put coin in.
    ASKS_FOR = 60.0, "days", Chosen, "a guess: the lists of canals and railways stood open for some weeks";
    /// How long a line takes from the first spade to the last, as far as a promoter can say before he has walked it.
    LINE_TAKES = 2.0, "years", Chosen, "a guess: the first part of the Bridgewater Canal took two, thirty miles of railway about three, a mile of made road some weeks; whoever has walked a line goes by its own bill";
    /// Years before the owners of a line under way are asked for more coin again, where nothing was built with the last.
    ASKS_AGAIN = 1.0, "years", Chosen, "a guess";
    /// What the old owners of a company are left with at least when new ones come in, beside
    /// what the new ones bring.
    OLD_HANDS = 0.1, "share", Chosen, "a guess: the plans, the name and the right to build";
    /// Years of upkeep and of lenders that stay in a company's purse.
    KEEPS_RUNNING = 0.5, "years", Chosen, "a guess: until the next good season";
    /// Of what is left then, the part kept for pieces that are to follow.
    FOR_THE_NEXT = 0.5, "share", Chosen, "a guess";
    /// Years for which a piece that does not pay yet stays in a company's plans.
    PLAN_KEPT = 10.0, "years", Chosen, "a guess: the powers to build a line lapsed sooner";
    /// Of the county's coin, what it puts into one great road.
    COUNTY_ROAD = 0.2, "share", Chosen, "a guess";
    /// The least part of a great road's cost that the county has itself.
    COUNTY_LEAST = 0.3, "share", Chosen, "a guess: the rest is lent on its taxes";
    /// Of the county's coin, what goes into one common road: there are many.
    COUNTY_PUTS = 0.1, "share", Chosen, "a guess";
    /// The same for a parish or a town, which has few.
    PARISH_PUTS = 0.33, "share", Chosen, "a guess";
    /// The least part of a common road's cost that a council or the county has itself.
    PUBLIC_LEAST = 0.4, "share", Chosen, "a guess: the rest is lent on taxes";
    /// Of a council's coin, what it puts into a quay.
    QUAY_PUTS = 0.4, "share", Chosen, "a guess: it is seldom done twice in a lifetime";
    /// The least part of a quay's cost that the council has itself.
    QUAY_LEAST = 0.3, "share", Chosen, "a guess";
    /// Of a company's coin, what goes into bettering a line it has.
    LINE_PUTS = 0.6, "share", Chosen, "a guess: trains have to run meanwhile";
    /// How far patience differs from one to the next.
    PATIENCE_SPREAD = 0.2, "ratio", Chosen, "Stella, 22 Dec 2026: it differs from person to person; how far is a guess";
    /// The most that people who found companies expect traffic to grow by in a year.
    HOPEFUL = 0.02, "a year", Chosen, "a guess: the most hopeful are the ones who begin";
    /// What a buyer gives over the usual price without thinking about it.
    HAGGLES = 0.1, "share", Chosen, "a guess";
    /// Beside the usual price, what a builder gives for goods or hands wanted in two months.
    CAN_WAIT = 0.95, "ratio", Chosen, "a guess";
    /// The same for what is wanted in a quarter or later: only a bargain is stocked.
    STOCKS_AT = 0.8, "ratio", Chosen, "a guess";
    /// Of the dearest loan that a plan bears, what is given for coin wanted after a quarter.
    COIN_LATER = 0.7, "ratio", Chosen, "a guess: idle coin has to be paid for too";
    /// The same for coin wanted after half a year.
    COIN_LAST = 0.5, "ratio", Chosen, "a guess";

    // What nobody knew
    /// How many times its bill a line, a mine or a large works comes to in the middle, where nobody
    /// has built one before. Drawn for each, and told to nobody.
    COMES_TO = 1.5, "ratio", ReadBefore, "cost over estimate: 2.04 for six railways of 1836 together (Reed in Odlyzko, table 6), 1.6 for the Leeds and Selby, about 1.5 for the lines of the 1840s, 1.4 for the Erie Canal, 1.67 for the first trunk lines of India (comparison/reading/ways.md, which takes 1.5 in the middle of 1.0 and 2.5)";
    /// How far they differ, in logarithms.
    COMES_TO_SPREAD = 0.31, "ratio", WorkedOut, "nine in ten between 1.0 and 2.5, the range of the same page";
    /// By which power of how many of a sort have been built the error becomes smaller.
    PRACTISED = 0.12, "power", WorkedOut, "from 2.04 times the bill in 1836 to 1.5 in the 1840s, when about a hundred lines lay between them (the same page; the hundred is from memory)";
    /// A line of one's own counts for so many of other people's.
    OWN_LINES = 5.0, "count", Chosen, "a guess: the same engineer and the same gangs";
    /// Of that error, what is left where a mill or a hall is built: on ground that one can walk
    /// over, after another that stands.
    MILLS_SURER = 0.5, "share", Chosen, "a guess: nothing was read of mills";
    /// How likely something above the ground is to go wrong, beside what lies in it.
    SEEN_ABOVE = 0.4, "share", Chosen, "a guess: rails and walls can be counted, and a hill cannot be looked into";
    /// One that was given up half built counts as if it had come to so much more of its bill.
    LOST_COUNTS = 1.0, "times", Chosen, "a guess: whoever put coin into it has nothing, as if it had cost him twice as much";
    /// Years for which people talk of what the last ones came to.
    TALKED_OF = 8.0, "years", Chosen, "a guess: the lines of 1836 came to twice their bills, and in 1844 the lists were full again";

    // Ground
    /// How long a court takes to let somebody buy against the owner's will.
    COURT_DAYS = 240.0, "days", Chosen, "a guess, with notices, hearing and valuation";
    /// What it costs, beside what the ground costs.
    COURT_COSTS = 0.12, "share", Unchecked, "from memory: law and parliament took some five to ten in a hundred of early railways' outlay";
    /// How long a stretch of line is staked out in one piece.
    STAKED_M = 1200.0, "m", Chosen, "short enough for an outline without knots";
    /// Years until a half-built wall is good for nothing.
    RUIN_YEARS = 30.0, "years", Chosen, "a guess: without a roof frost takes a wall in a generation";
    /// What somebody pays for work already done that another has given up.
    RUIN_PRICE = 0.3, "share", Chosen, "a guess: nobody else is bidding";

    // Traffic
    /// Of what a line would cost, what it has to be worth by the pencil to be walked at all.
    /// By so much the pencil may be wrong.
    PENCIL = 0.6, "share", Chosen, "a guess: earth and ends are the most uncertain";
    /// So many times what it was hoped to bring, and the same line is looked at again before
    /// its time.
    MORE_GOES = 1.4, "ratio", Chosen, "a guess";
    /// How strongly trade grows when a load arrives cheaper: for one in a hundred off the
    /// price at the door, so many in a hundred more loads.
    TRADE_BENDS = 3.0, "ratio", Unchecked, "studies of trade between countries find three to eight";
    /// The same for travellers, by the whole cost of a journey with its time.
    TRIPS_BEND = 1.4, "ratio", Unchecked, "from memory of studies of journeys, one to two";
    /// Of what a place uses, the part that would come from a cheaper place once the way
    /// allows it.
    WOULD_COME = 0.3, "share", Chosen, "a guess: makers at home lower their price too";
    /// Of all that passes on the present way, the part that would take a new one beside it.
    WOULD_TURN = 0.7, "share", Chosen, "a guess: some of it is only going to the next village";
    /// What a line costs beside its bare surface, before anybody has built one here.
    EARTH_TOO = 3.0, "ratio", Chosen, "a guess, replaced by the first line that is walked";
    /// How far somebody who has heard what a line came to moves from what he thought before to that.
    LEARNS_BY = 0.3, "share", Chosen, "a guess: the next hill is not the last one";
    /// How far promoters look for a town to join, as the crow flies.
    LOOKS_KM = 140.0, "km", Chosen, "about London to Birmingham and a little more";
    /// Years before the same line is looked for again, unless much more passes.
    LOOKS_AGAIN = 6.0, "years", Chosen, "a survey is remembered";
    /// Years somebody who lays a way reckons with.
    RECKONS = 40.0, "years", Chosen, "design page 11: a building is paid back over decades";
    /// Years of tolls that do not pay for the upkeep before a line is closed.
    LEAN_YEARS = 5.0, "years", Chosen, "a guess: owners hope for some years";
    /// Years before a line is judged by what it takes in.
    KNOWN_AFTER = 1.5, "years", Chosen, "a guess: carriers have to find it first";
    /// Years of upkeep that the county wants in its purse before it takes on a line.
    COUNTY_SURE = 10.0, "years", Chosen, "a guess";
    /// Hours that a traveller waits at a ford or a ferry.
    FERRY_WAIT = 0.25, "hours", Chosen, "a guess: shoes off, or the boat on the other side";
    /// What a load loses there, beside being taken off and put on.
    FERRY_LOAD = 0.5, "ratio", Chosen, "a guess: half of it is handed over";
    /// How far a toll is moved in one year to see whether it brings more.
    TOLL_STEP = 0.07, "share", Chosen, "a guess";
    /// A way as full as this, 1 being all it can pass, is worth another track or lane.
    FULL = 0.8, "share", Chosen, "a guess: beyond it one waits for the other";

    // Ends of ways
    /// Travellers a day that a station of size 1 serves.
    STATION_DAY = 700.0, "people a day", Chosen, "a guess for a country station of 1870 with twenty trains";
    /// Tonnes a day that a goods yard of size 1 serves.
    GOODS_DAY = 250.0, "t a day", Chosen, "a guess: fifty wagons";
    /// Tonnes a year over a metre of quay.
    QUAY_T = 150.0, "t a year", Unchecked, "from memory of general quays, 100 to 500";
    /// Tonnes a year through a dock of size 1.
    DOCK_T = 250_000.0, "t a year", Unchecked, "about 280 t a metre, with sheds and cranes";
    /// Tonnes a year through a container port of size 1.
    PORT_T = 3_000_000.0, "t a year", Unchecked, "from memory: 300,000 boxes of ten tonnes over a berth";
    /// Of the hours it takes to load on an open beach or bank, what a quay saves.
    QUAY_SAVES = 0.6, "share", WorkedOut, "from ways.BEACH: two and a half times the work without one";
    /// The same for a dock with sheds and cranes.
    DOCK_SAVES = 0.75, "share", Chosen, "a guess between the two";
    /// The same for a container port.
    PORT_SAVES = 0.95, "share", Unchecked, "design page 8: hardly any hands";
    /// A quay lying so far below its town is worth a crane.
    CLIFF_M = 18.0, "m", Chosen, "a guess: a cart climbs that by a road of some 200 m";
    /// What is left of the climb where a crane lifts the load.
    CRANE_LEAVES = 0.15, "share", Chosen, "a guess";

    // Water for canals
    /// Water let down each time a boat passes a lock.
    LOCKFUL_M3 = 280.0, "m3", WorkedOut, "a chamber of 25 by 4.5 m and a rise of 2.5 m";

    // Pipes and wires in the streets
    /// Grown people to a home: two and two, and some alone.
    GROWN_A_HOME = 1.8, "people", Chosen, "as `people` counts homes";
    /// Of the homes before whose door a pipe is laid, those that whoever lays the first one
    /// expects to be joined.
    NET_JOIN = 0.3, "share", Unchecked, "from memory: gas was in a quarter to a third of the houses along its mains for decades, and in most only when meters with a slot came";
    /// How far from his works he looks for streets.
    NET_FAR_M = 5000.0, "m", Chosen, "a guess: villages further out are reached by a line of their own or not at all";
    /// Years before he goes by how many have really come.
    NET_SEEN = 3.0, "years", Chosen, "a guess";
    /// What the owner of a net asks above what it costs him in a year, his waiting counted.
    NET_GAINS = 0.3, "share", Chosen, "a guess: nobody else digs in the same street, and the English law on gasworks of 1847 let them pay their owners ten in a hundred and no more";
    /// Of what a works sells through its pipes, the lack at which it lays no more of them.
    NET_SHORT = 0.1, "share", Chosen, "a guess: it needs another retort first";
    /// Of a purse, what goes into one stretch of pipes; and of its cost, the least that the owner
    /// has himself.
    NET_PUTS = 0.3, "share", Chosen, "a guess: the works has to run meanwhile";
    /// The least part of a stretch that its owner has himself.
    NET_LEAST = 0.4, "share", Chosen, "a guess: what a lender leaves to whoever digs in other people's streets";
    /// Years without repair after which a pipe or a wire is none any more.
    NET_ROTS = 25.0, "years", Chosen, "a guess: joints, then rust; poles go sooner and cast iron much later";

    // Trams
    /// How far people walk to a tram.
    TRAM_NEAR_M = 450.0, "m", Unchecked, "five or six minutes, as planners reckon";
    /// The most of those who live near a line and far out who take it.
    TRAM_MOST = 0.6, "share", Chosen, "a guess: the rest walk to save the penny, or work round the corner";
    /// Nearer to the middle than this everybody walks, and further out than that as many ride as ever will.
    TRAM_FROM_KM = 0.4, "km", Chosen, "a guess: five minutes on foot, which is what one waits for a car";
    TRAM_ALL_KM = 2.5, "km", Chosen, "a guess: more than half an hour on foot";
    /// Of what a ride saves in time, what is asked for it.
    TRAM_FARE = 0.5, "share", Chosen, "a guess: half for the council, half for the rider, when the carriers have been paid for the car";
    /// Of the seats of one bus that goes up and down all day, those that have to be taken before anybody runs it.
    BUS_FILLS = 0.3, "share", Unchecked, "from memory: town buses run a quarter to a third full over the day";
    /// The shortest line that is worth laying.
    TRAM_LEAST_M = 1200.0, "m", Chosen, "a quarter of an hour on foot";

    // Walls along rivers
    /// Years over which people spread what a flood has cost, and after which they begin to forget it.
    FLOOD_YEARS = 15.0, "years", Chosen, "design page 4: people build there all the same, because the last flood was long ago; how long is a guess";
    /// How much higher than the highest water that anybody remembers a wall is made.
    WALL_OVER = 0.25, "share", Chosen, "a guess: a foot on a yard";
    /// The lowest bank that is worth carting clay for.
    WALL_LEAST_M = 1.0, "m", Chosen, "a guess: anything less is a hedge bank";
    /// Metres beyond the last house at which a bank turns away from the river, and beyond the last street
    /// at which it closes where there is no high ground to turn to.
    WALL_TURNS_M = 150.0, "m", Chosen, "a guess";
    /// Of a purse, what goes into a river wall.
    WALL_PUTS = 0.4, "share", Chosen, "a guess, as for a quay";
    /// The least part of it that the builders have themselves.
    WALL_LEAST = 0.3, "share", Chosen, "a guess, as for a quay: the rest is lent";
    /// Years without repair after which a bank is no bank any more.
    WALL_ROTS = 12.0, "years", Chosen, "a guess: moles, cattle and willows";

    // Water for towns and fields

    /// Years for which somebody waits with a plan for a thing that nobody makes yet.
    ORDER_WAITS = 2.0, "years", Chosen, "a guess: a kiln or a foundry is built in one, once somebody has seen the order";

    // Keeping up
    /// Weeks of work the menders of a town like to have before them.
    MENDERS_WEEKS = 8.0, "weeks", Chosen, "a guess";
    /// Weeks of work for which the masters of a menders' yard have coin of their own in hand: the hands are paid on Saturday, the slates when they are
    /// fetched, and the owner pays when he sees what was done.
    MENDERS_FLOAT = 4.0, "weeks", Chosen, "a guess: a week until the work is done, one until the bill is paid, and as much again for one that is paid late";
    /// They take home what is over when it is more than this part of it.
    MENDERS_OVER = 0.1, "share", Chosen, "a guess: nobody shares out pence";
    /// Weeks after which an owner has back what he gave for work that nobody has begun.
    ORDER_LIES = 26.0, "weeks", Chosen, "a guess: whoever has not come before the winter is not coming";
    /// Hands to one master mason, himself among them.
    HANDS_A_MASTER = 4.0, "people", Chosen, "a guess: a master, two journeymen and a boy";

    /// People in one house of a village, and houses that draw from one well.
    IN_A_HOUSE = 4.75, "people", ReadBefore, "England, seventeenth to nineteenth century (P. Laslett)";
    HOUSES_A_WELL = 25.0, "houses", Chosen, "a guess: a pail every three minutes on a morning of an hour and a half";
    /// What an hour at home is worth beside one of common pay.
    HOUR_AT_HOME = 0.4, "share", Chosen, "a guess: most of those who fetch water would find no other work that day";
}
