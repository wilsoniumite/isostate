//! What belongs to people and to no good, trade or machine among the files, and what more
//! than one part of the program has to know.

base::givens! { pub GIVENS:
    /// What a pair of hands gives at a crank or a windlass, all day long. Whoever has no horse,
    /// wheel or engine turns and lifts with that.
    HAND_KW = 0.061, "kW", ReadBefore, "a man at a crank, eight hours a day: 18 lb at 2.5 feet a second (W. J. M. Rankine, A Manual of the Steam Engine, 1859, art. 83, table I, line 7); at a capstan 0.072";
    /// Hours that one pair of hands works in a year of 1750, and a machine in one shift. What they are
    /// in a town on some later day is asked of `cost::year`, which begins with this.
    YEAR_HOURS = 2668.0, "hours a year", ReadBefore, "men in England in 1760, those on the land and those off it weighed by how many they were: H.-J. Voth, The Longest Years, Journal of Economic History 61 (2001), tables 5 to 7, as comparison/reading/spending.md adds them up. The same sum gives 3,293 for 1800 and 3,196 for 1830";
    /// What a year of learning adds to an hour's pay, as a share, each year on top of the ones
    /// before. Only for a trade that nobody in the region has been hired for yet: there is no
    /// wage to be seen.
    LEARNING = 0.11, "a year", ReadBefore, "a craftsman of the 1750s had 1.57 times his labourer's pay and one of the 1790s 1.50 (G. Clark 2005, table A2, in Acemoglu and Johnson 2024, table 4), which is 1.53 for a mason's four years here. It holds to about 1910; by 1950 the same craftsman had 1.19";
    /// How wide a face has to be for a man to stand at it with a hammer and a bar. Where the ore is thinner
    /// he breaks barren rock beside it.
    ROOM = 0.76, "metres", Read, "30 inches: 'the minimum stoping width which can be consistently broken with hand-holes' (H. C. Hoover, Principles of Mining, 1909, chapter X, p. 101; the text of Project Gutenberg, no. 26697). With machine drills he asks for four feet";
    /// Hours of common work that a hectare of ploughland is let for by the year.
    GROUND_HOURS = 276.0, "h/ha", Unchecked, "twelve shillings an acre in England about 1750, from memory, at 12.89 pence for a day of ten hours, which is read (cost::given::FIRST_WAGE)";
}
