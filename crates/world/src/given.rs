//! What the world itself takes as given, and the list of everybody's.

use base::Given;

base::givens! { pub GIVENS:
    /// Of what trades and shops sell one another in a month of 1750, the part that is not paid for on the day.
    NOT_PAID_YET = 0.67, "share", Read, "D. Defoe, The Complete English Tradesman (1726): of all the trade of England two thirds may be reckoned to be carried on upon credit, and in some trades four parts of five";
    /// How many times as wide as on the map the open sea is, beyond ten kilometres from every coast, for goods, for people and for news: so
    /// the same two shores can be near each other or an ocean apart. It is asked for once, when a game begins.
    OPEN_SEA = 1.0, "times", Chosen, "the map as it is; a planet of ours is eighteen times smaller than the Earth, so at forty a strait of a hundred kilometres is about as wide as the Atlantic";
    /// How many times its mean of three years a price has to stand at before it is told as
    /// news.
    RAN = 2.0, "times", Chosen, "design page 20: prices that rose fivefold were what one noticed; twice is where people begin to talk";
    /// How much of everything a town spends on goods a thing has to be for its price to be
    /// news there.
    MATTERS = 0.005, "share", Chosen, "a guess: a shilling in ten pounds";
    /// For a game that opens later than the calendar begins (`between`): years over which a thing that
    /// feeds fields goes from the first of them to two thirds of all; and how near a whole country
    /// comes to what a crop bears that has all it can use.
    SPREADS = 40.0, "years", Unchecked, "from memory of Britain: some 60 kg of plant food a hectare about 1939 and over 200 in 1975, a century after superphosphate was first sold";
    FED_REALLY = 0.8, "share", Chosen, "a guess: farms get about a fifth less than trial fields";
    /// Of the people out in the country, the part that lives from the land in a year in which few do.
    /// The rest are smiths, publicans, carriers and their families.
    LIVE_FROM_LAND = 0.55, "share", Unchecked, "from memory of the English counts of 1851 to 1901: about half of the families of a farming county were not on the land";
    /// How large a happening of the years before the first day has to be, beside an
    /// ordinary one of its kind, to be handed on to the record.
    REMEMBERED = 1.0, "times", Chosen, "whatever is ordinary or more; smaller things nobody asks about later";
}

/// From the ground up, in the order of the crates (`TREATIES.md`, 24).
pub(crate) fn all() -> Vec<&'static Given> {
    let mut all = Vec::new();
    all.extend_from_slice(facts::GIVENS);
    all.extend(matter::givens());
    all.extend(planet::givens());
    let lists = [
        land::GIVENS,
        ways::GIVENS,
        market::GIVENS,
        judging::GIVENS,
        cost::GIVENS,
        people::GIVENS,
        works::GIVENS,
        fields::GIVENS,
        trade::GIVENS,
        building::GIVENS,
        towns::GIVENS,
        banks::GIVENS,
        state::GIVENS,
        knowing::GIVENS,
        crate::weighed::GIVENS,
        GIVENS,
    ];
    for list in lists {
        all.extend_from_slice(list);
    }
    all
}
