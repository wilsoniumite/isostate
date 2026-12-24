//! What the world itself takes as given, and the list of everybody's.

use base::Given;

base::givens! { pub GIVENS:
    /// Of what trades and shops sell one another in a month of 1750, the part that is not paid for on the day.
    NOT_PAID_YET = 0.67, "share", Read, "D. Defoe, The Complete English Tradesman (1726): of all the trade of England two thirds may be reckoned to be carried on upon credit, and in some trades four parts of five";
    /// How many times its mean of three years a price has to stand at before it is told as
    /// news.
    RAN = 2.0, "times", Chosen, "design page 20: prices that rose fivefold were what one noticed; twice is where people begin to talk";
    /// How much of everything a town spends on goods a thing has to be for its price to be
    /// news there.
    MATTERS = 0.005, "share", Chosen, "a guess: a shilling in ten pounds";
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
        GIVENS,
    ];
    for list in lists {
        all.extend_from_slice(list);
    }
    all
}
