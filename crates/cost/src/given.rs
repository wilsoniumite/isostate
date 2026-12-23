//! What is given in the reckoning of costs and does not come out of the region.
//!
//! Some of it everybody else asks for here, so that one question has one answer: how patient
//! people are ([`WAITING`], [`PUBLIC_WAITS`]), how long they work in a year
//! ([`YEAR_HOURS`]) and on a day that is worked ([`WORKED_DAY`]), what an hour of it was first
//! paid ([`FIRST_WAGE`]) and what whoever holds the ground gets of its ore ([`ROYALTY`]).
//!
//! What an engine gives and eats is no given: it stands with the engine, among the goods.

base::givens! { pub GIVENS:
    /// What waiting is reckoned at in a cost that nobody in particular is asking about.
    /// Everybody who decides uses their own patience instead.
    WAITING = 0.10, "a year", Chosen, "Stella, 19 Dec 2026";
    /// What a public body reckons a year of waiting at. It pledges its taxes, so it pays
    /// less than whoever risks his own, and it builds of what lasts.
    PUBLIC_WAITS = 0.05, "a year", Unchecked, "from memory: towns borrowed at three to five in a hundred";

    // People
    /// Food grown for each head in a year, with drink, seed for the garden and feed for the
    /// working beasts.
    EATS = 1.5, "million kcal", Unchecked, "three quarters of a million is a body's least, facts/people/wants.toml; the rest is beer, horses and loss";
    /// Years that a beast works for which its good names none (`lasts_years`).
    BEAST_WORKS = 6.0, "years", Unchecked, "facts/living/herds.toml: an ox draws for six years and is then sold fat";
    /// What a year of learning adds to an hour's pay, as a share. Only for a trade that
    /// nobody in the region has been hired for yet: there is no wage to be seen.
    LEARNING = 0.06, "a year", Unchecked, "what later studies of schooling find, six to ten in a hundred, from memory";
    /// An hour of common work where nobody in the whole region was ever hired. It says how
    /// much a pound is worth on the first day, and nothing after that.
    FIRST_WAGE = 0.0054, "pounds an hour", Read, "a building labourer in England in 1750, 12.89 pence for a day of ten hours: Clark, English prices and wages, Lindert's sheet of 2006 (comparison/numbers/world.csv)";
    /// Hours that one pair of hands works in a year, and a machine in one shift. How long a
    /// day is follows from it ([`crate::day_hours`]), unless a law says otherwise.
    YEAR_HOURS = 2576.0, "hours a year", Read, "men in England in 1760: Voth 2001, table 5 (comparison/numbers/world.csv)";
    /// Hours of a day that is really worked, where no law says anything. A law on the length of
    /// the day is held against this one ([`crate::day_by_law`]). The mean day of the year is
    /// shorter, since there are days on which nobody is hired.
    WORKED_DAY = 10.5, "hours", Unchecked, "from memory: about eleven in summer and nine in winter, meals left out";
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

    /// What the holder of the ground gets of the price at the pit.
    ROYALTY = 0.06, "share", Unchecked, "Royal Commission on Mining Royalties, 1893, from memory: some fivepence halfpenny on eight shillings for coal";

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
    HEAVY_T_HA = 6.0, "t/ha", Chosen, "between corn and roots; as in fields";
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
    /// What a store of fodder may lose in a day and still feed a beast in spring.
    KEEPS = 0.004, "a day", Chosen, "leaves half of it after six months";
    /// A month in which this is reached is one in which things grow.
    GROWS_C = 10.0, "°C", Unchecked, "growing season of the temperate crops; as in planet";
    /// How much further than the edge of its market a town's people would go to dig.
    DIGS_TO = 1.5, "times", Chosen, "no market area is round";

    // Carriage
    /// Room on a cart for each tonne it can pull. What is bulkier pays for the room.
    CART_M3 = 3.0, "m3 a tonne", Unchecked, "a farm wagon of three tonnes holds about nine cubic metres, from memory";
    /// What it costs to walk a beast along a road, beside carrying its weight.
    ON_FOOT = 0.1, "share", Unchecked, "a drover takes some fifty head fifteen miles a day, from memory";

    // Earthwork. `land` uses the same hours to find the easiest level (land/src/given.rs).
    /// Hours by hand to spread and ram a cubic metre of filling.
    FILL_HOURS = 1.0, "h/m3", Unchecked, "design page 8 has four hours for digging, carting and placing together";
    /// Hours to cart a cubic metre a hundred metres by barrow.
    CARRY_HOURS = 1.0, "h/m3 for 100 m", Unchecked, "the rest of the same four hours";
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

    /// How many hands find work at once on so much ground: this times the hours of the
    /// whole job to the two thirds.
    GANG = 0.1, "hands", Chosen, "a hundred hours are two hands for a week, a million a thousand hands for four months";

    // Pieces of ways, where their entries do not say it themselves
    /// How far a lock lifts a boat.
    LOCK_M = 2.5, "m", Read, "facts/builds/ways.toml: size_is of the lock";
    /// How high something stands that carries a way.
    BRIDGE_M = 8.0, "m", Chosen, "over a river with room for boats";
    /// The power of its height by which a pier grows.
    PIERS_GROW = 1.9, "power", WorkedOut, "design page 8: 17 tonnes a metre at ten metres, 3,000 at a hundred and fifty";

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

    // Pipes and wires
    /// Of its income, what the home in the middle would give for being joined to a pipe or a wire,
    /// beside what comes through it.
    JOINED_FOR = 0.015, "share", Chosen, "a guess: five days' pay a year, the rent of a meter and of the pipe to the door";

    // Dams
    /// Of the power of falling water, what comes out at the shaft of a turbine.
    TURBINE = 0.88, "share", Unchecked, "from memory: 0.85 to 0.93 for large ones";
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
    /// What a bridge loses to each metre of water over the bank: ice, trees and whole haystacks
    /// come down against its piers.
    BRIDGE_HURT = 0.2, "a metre", Unchecked, "from memory: the flood of 1771 took all but one bridge on the Tyne with some four metres";
}
