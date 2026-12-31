//! What is given about how things come to be known, and how they are lost again.

base::givens! { pub GIVENS:
    // An idea comes
    /// How often in a year an idea comes for which nothing is missing any more, to a
    /// region of a million people without a scholar among them.
    COMES = 0.18, "a year", ReadBefore, "half of all ideas within 3.9 years once nothing is lacking, nine in ten within 12.8 (C. Fink, C. Menendez and J. Raffo, WIPO working paper 91, table 1: 31 inventions in 139 countries). Design page 13 has a fifth";
    /// So many people try things out as the rate above is meant for. A quarter as many
    /// people find things half as often.
    TINKERERS = 1_000_000.0, "people", Chosen, "about the people of a large region in 1750, which was the usual one until 28 December 2026. The usual one has half as many now";
    /// Years by which the whole calendar of ideas is late (or early, below nought).
    CALENDAR_LATE = 0.0, "years", Chosen, "design page 13: one setting moves the whole calendar";
    /// How fast, and with that how far, things go on that nobody has seen yet: 1 as the facts guess, 2
    /// for twice as fast, nought for not at all.
    AFTER_TODAY = 1.0, "ratio", Chosen, "nobody knows. The facts hold guesses at what comes after 2026: models that finish a job, know every trade and do research of their own, robots for any work, cells in two layers";
    /// The last year of which anybody can tell.
    TODAY = 2026.0, "year", Chosen, "when these facts were written";
    /// So many people at study among a thousand double what tinkering alone does. Beyond
    /// that it goes by the root.
    STUDY_DOUBLES = 3.0, "in a thousand", Chosen, "a guess; Britain had about one engineer, chemist or doctor in a thousand in 1800 and thirty in 2000";
    /// Years at school after which a trade counts as study.
    LEARNED_YEARS = 9.0, "years", Chosen, "engineers, chemists, doctors and programmers in facts/people/trades.toml";
    /// Of those who live on what they own, the share who study for pleasure.
    GENTLEMEN = 0.01, "share", Chosen, "a guess: a parson with a telescope, a landlord with a laboratory";
    /// Of the hours of a year that somebody who reads does not work, the part that goes into trying things out,
    /// reading and writing to others about it.
    SPARE_STUDY = 0.002, "share", Chosen, "a guess: one evening a year in the 1750s, for the mean of all who read. Stella, 26 Nov: the rate goes by the leisure that people have, too";
    /// Hours of a year in which somebody is awake and neither eats nor washes; and hours of a scholar's year.
    AWAKE = 4700.0, "hours a year", WorkedOut, "13 hours a day";
    SCHOLARS_YEAR = 2000.0, "hours a year", Chosen, "a guess: fifty weeks of forty hours";
    /// Students to one scholar at a university.
    TO_A_SCHOLAR = 10.0, "students", Unchecked, "from memory, usual about 1900";
    /// How much more an idea is drawn to a town for all the region's study being there.
    STUDY_DRAWS = 3.0, "ratio", Chosen, "design page 13: later ideas tend to start where the university stands";
    /// Worth of a good made or used in a month in the whole region from which on it counts
    /// as in use.
    A_LITTLE = 5.0, "pounds of 1750 a month", Chosen, "design page 13: a little is enough, because the year already holds the pace";
    /// For how long a good that nobody makes any more still counts as in use.
    STILL_AT_HAND = 3.0, "years", Chosen, "there are some left in the sheds";

    // How well it is known
    /// Skill in something quite new, 1 being as good as it gets.
    BEGINS = 0.25, "skill", Chosen, "a guess: the first works of a kind takes about twice of everything";
    /// Added where the best of the same craft is fully mastered.
    FROM_CRAFT = 0.35, "skill", Chosen, "design page 13: a region good at iron learns steel sooner";
    /// Added where those it is learnt from have mastered it.
    FROM_TEACHER = 0.2, "skill", Chosen, "a guess, less than what one's own craft gives";
    /// Hands at work for a year after which a town knows two thirds of what those works know that it did
    /// not.
    LEARNT_BY_HANDS = 150.0, "years of work", Chosen, "a guess: what a mill of a hundred hands can do is the talk of the town within two or three years. How fast the mill itself learns is `works::given::LEARN_YEARS`";
    /// Years in which two thirds are learnt of what is no works' trade: a cure, a rotation, a
    /// machine that everybody has in the shed.
    LEARNT_BY_YEARS = 12.0, "years", Chosen, "a guess: about as long as a new crop took to go round a county";
    /// Years in which two thirds of a skill are lost that nobody uses.
    FADES = 30.0, "years", Chosen, "a working life; those who could do it are old by then";
    /// What stays for good where everybody can read: it stands in books.
    IN_BOOKS = 0.1, "skill", Chosen, "a guess";
    /// Skill below which nobody can do it at all.
    LOST = 0.04, "skill", Chosen, "a guess";
    /// Skill in what was new when the game begins, and years until an old way is mastered.
    YOUNG_IN_1750 = 0.5, "skill", Chosen, "coke iron was forty years old, and until 1755 a handful of furnaces made it (King 2004, ch. 3)";
    OLD_AFTER = 60.0, "years", Chosen, "two generations";
    /// What settlers of a new town still can of what their home town could.
    SETTLERS_KEEP = 0.8, "share", Chosen, "a guess: not every master goes along";

    // From town to town
    /// How often in a year an idea passes between two towns that talk as much as a
    /// thousand people hear in a market town with a neighbour of its size next door.
    PASSES = 0.15, "a year", Chosen, "a guess. On a grid of 28 towns 45 km apart with 40 in 100 of their trade among each other half of them know a thing 10 years after the first and nine in ten after 17 (our sum); where no craft is alike 25 and 42. Watt's engine took 3 and 14 years over fourteen counties, Newcomen's 8 and 52 over thirty, and 54 counties hardly had one (comparison/reading/ideas.md, 1)";
    /// Talk that comes with goods, for all that a town buys and sells.
    TALK_TRADE = 6.0, "talk", Chosen, "a guess: carters and merchants stay the night";
    /// Talk that comes with people who settle, for as many as live there already.
    TALK_MOVERS = 30.0, "talk", Chosen, "a guess: whoever comes to stay brings what he can do";
    /// Talk along the road between two towns of ten thousand next to each other.
    TALK_ROAD = 0.5, "talk", Chosen, "a guess, less than what trade brings";
    /// Hours of travel over which visits fall to about a third.
    VISIT_HOURS = 10.0, "hours", Unchecked, "a day on the road; journeys fall off about so in every count of travellers";
    /// Hours of a year in which somebody in a town hears of another when there is one of talk of it between them.
    TALK_HOURS = 18.0, "hours a year", Chosen, "a guess: a few evenings with a carter in the inn, and the market days";
    /// Talk at home, with those who live in the same town and round it, beside which all from elsewhere is weighed.
    TALK_HOME = 40.0, "talk", WorkedOut, "two hours a day at 18 hours a year for one of talk. In a usual town of 1750 it leaves 8 in 100 of what somebody hears for all other towns; from memory, about half of the friends whom people in the United States have on the net live more than 80 km away";
    /// Talk by letter with kin, for as many who live there as live at home: only for whom letters go to.
    TALK_KIN = 30.0, "talk", Chosen, "a guess, as for those who came: whoever has gone writes home (design page 22)";
    /// How many times as much as a labourer somebody hears of other towns from those who pass: whoever lives
    /// on a business, and whoever lives on property, at a desk or at a university.
    MASTERS_HEAR = 3.0, "ratio", Chosen, "a guess: carters and merchants come to them first";
    GENTRY_HEARS = 2.0, "ratio", Chosen, "a guess: they travel, and are visited";
    /// Of what somebody hears from a town, the part that comes from those who live as he does, however few they are.
    OWN_KIND = 0.5, "share", Chosen, "a guess: labourers hear labourers and landlords hear landlords (design page 22)";
    /// People who sit round one set, or use one telephone.
    AROUND_A_SET = 4.0, "people", Chosen, "a home";
    /// Hours in which a traveller or a carter gets on in a day.
    DAY_ON_THE_ROAD = 10.0, "hours a day", Unchecked, "from memory: a carter's day; mail coaches and trains go on by night, but their hours are few";
    /// Days until one certain piece of news has been brought by somebody, from a town of which there is one of talk.
    TOLD_WITHIN = 5.0, "days", Chosen, "a guess: from a market town next door within the week, with one market day in it";
    /// Hours a year of letters or calls from a town for each head here at which two in three who have any use for its news get it by them.
    HEARS_IT = 0.2, "hours a year", WorkedOut, "a letter a day in a town of five thousand, at three hours for a letter";
    /// Hours a year with papers at which somebody has the news from them.
    READS_A_PAPER = 20.0, "hours a year", Chosen, "a guess: half an hour with a weekly paper";
    /// Days until what the first in a town have heard the whole market has.
    ROUND_THE_TOWN = 3.5, "days", WorkedOut, "until the next market day, on the mean of a week";
    /// Hours a year in which somebody of 1750 heard anything of others than those of his own village.
    BEYOND_THE_DOOR = 260.0, "hours a year", Chosen, "a guess: five hours a week, at market, at church and on the road";
    /// How much sooner an idea is taken up for a craft of its kind mastered already.
    ALIKE = 2.0, "ratio", Chosen, "design page 13: it takes hold sooner where something similar is made";
    /// How ready a town is where nobody went to school, beside one where everybody did.
    UNSCHOOLED = 0.4, "share", Chosen, "a guess; it can still be shown";
    /// How much slower for each forerunner nobody in town has heard of.
    UNFOUNDED = 0.25, "share", Chosen, "a guess: they hear it and understand a quarter";

    // The years before a game that opens later (`past`): what a lived year would have told
    /// People of a thousand who studied in 1800, and by how much more there were each year.
    STUDIED_1800 = 1.0, "in a thousand", Unchecked, "from memory, as for STUDY_DOUBLES: Britain had about one engineer, chemist or doctor in a thousand in 1800";
    STUDIED_GROWS = 0.017, "a year", WorkedOut, "from one in a thousand in 1800 to thirty in 2000";
    /// The part of the people that could read when the calendar began, and years until all could.
    READ_AT_FIRST = 0.4, "share", Unchecked, "from memory of marks and names in English parish registers about 1750: three men in five and two women in five could sign, and fewer read with ease";
    READ_BY_ALL = 150.0, "years", Unchecked, "from memory: nearly everybody could in Britain by 1900";
    /// Of all that a town buys and sells, the part that comes from other towns or goes there.
    TRADE_BEYOND = 0.35, "share", Chosen, "a guess; the plan of the first day has about so much";
    /// Of the hours of letters, papers and sets in those years (`past::NEWS_THEN`), the share that told of other towns.
    NEWS_AFAR = 0.4, "share", Chosen, "between a letter and a paper, as the facts have them (`tells`)";
    /// How fast somebody goes from town to town on foot, and how much longer the road is than the
    /// crow's.
    ON_FOOT = 4.5, "km/h", Unchecked, "a walker with a pack";
    WINDING = 1.3, "ratio", Unchecked, "from memory: country roads are a quarter to a half longer than the straight line";
    /// Years after it was first had until a carrier goes to every town.
    GOES_EVERYWHERE = 25.0, "years", Chosen, "a guess: the railways of Britain reached every town of any size between 1830 and 1855";
    /// Of those whom a cure or a doctor could help, the part that has any.
    HEALS_SO_MANY = 0.75, "share", Chosen, "a guess: whoever lives far from a town or has no coin does without";
    /// How often in a year a hidden bed that the borers of the time reach is found, where the signs
    /// can be read perfectly.
    BORED_A_YEAR = 0.04, "a year", Chosen, "a guess: most of the coal that could be reached was known a generation after borers went so deep";
    /// Hours in a year that a machine for the fields has work, for whoever reckons what one would bring.
    FIELD_SEASON = 300.0, "hours a year", Chosen, "a guess: reapers have three weeks and threshing sets a winter";

    // What lies below
    /// How often in a year one pair of eyes that lives on ore that shows knows it for ore.
    NOTICES = 0.002, "a year", Chosen, "a guess: four hundred people on ten square kilometres find it within a year or two, three hunters in a century";
    /// How much a passing traveller sees beside somebody who lives there.
    PASSER = 0.05, "share", Chosen, "a guess: one look on the way";
    /// How far from a town people gather wood, stones and berries.
    STROLL_KM = 3.0, "km", Chosen, "an hour's walk";
    /// On new land what shows is known this far from the landing on the first day.
    DAYS_JOURNEY_KM = 30.0, "km", Chosen, "design page 14: nothing is known beyond a day's journey from the landing";
    /// How far round it a shaft shows what lies there, and how often in a year.
    SHAFT_SEES_M = 600.0, "m", Chosen, "headings are driven about so far to look";
    SHAFT_FINDS = 0.3, "a year", Chosen, "a guess";
    /// Share of a bed that is known when it is found, and how much of the rest each year
    /// of digging shows.
    KNOWN_AT_FIRST = 0.25, "share", Chosen, "a guess";
    KNOWN_BY_DIGGING = 0.12, "a year", Chosen, "a guess: most of it within ten years";

    // Looking for more
    /// Years of digging that are enough to have in sight: nobody looks for more.
    ENOUGH_YEARS = 40.0, "years", Unchecked, "from memory: what mining firms have kept proved, for most metals and for oil, is twenty to fifty years";
    /// How often in years the owner of a piece of land thinks of what may lie under it.
    THINKS_OF_IT = 3.0, "years", Chosen, "a guess";
    /// Metres a hand borer goes before anybody knows better.
    HAND_BORER_M = 70.0, "m", Unchecked, "from memory: holes for coal of 1750 were usually twenty to a hundred metres. The deepest in the north of England in 1765 had 183 (Jars, in R. Galloway, Annals of Coal Mining, 1898, p. 283)";
    /// Depth at which each further metre costs twice the first, for the rods to be drawn.
    TWICE_AT_M = 400.0, "m", Chosen, "a guess, from half an hour to draw and set a hundred metres of rods";
    /// How much likelier ore is beside a known bed of it, and over how many kilometres
    /// that falls to a third.
    LIKELIER_NEAR = 6.0, "ratio", Chosen, "a guess: ores come in fields";
    FIELD_KM = 15.0, "km", Unchecked, "from memory: coal and ore fields are some tens of kilometres across";
    /// How often the ground looks promising where nothing is.
    FALSE_SIGNS = 0.1, "share", Chosen, "a guess";
    /// Years a mine is reckoned to run, and to wait before it does. What the owner of the
    /// ground gets of its ore, and what people ask for waiting, stands with `cost`.
    MINE_RUNS = 30.0, "years", Chosen, "a guess";
    MINE_WAITS = 4.0, "years", Chosen, "to find a taker and to sink the shaft";
    /// Share of the worth of what is made that goes for its ore, where nobody has ever
    /// sold any.
    ORE_IN_PRICE = 0.15, "share", Chosen, "a guess, about that of iron ore in iron";
}
