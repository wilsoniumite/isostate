//! What is given about governing: how much of a service a thousand people use, what they
//! would give for it, and how a purse that lives on taxes is kept.
//!
//! How long people work, what an hour is paid where nobody of the trade was ever hired, and
//! what a public body asks for waiting are the same for everybody, and stand with `cost`.

base::givens! { pub GIVENS:
    // Taxes
    /// How a tax is got round. Of a rate of one in ten this share of one in ten stays away,
    /// of twice the rate twice as large a share. It is why a rate can be too high to bring
    /// in more.
    HIDES = 0.7, "ratio", Unchecked, "from memory: Diamond and Saez put the rate that brings in most at about 0.7; that is what this comes to";
    /// How much of the way to what is needed the rates move at each review.
    MOVES = 0.5, "share", Chosen, "a guess: nobody trusts one quarter's figures wholly";
    /// Months of spending a public purse keeps in hand.
    IN_HAND = 3.0, "months", Chosen, "a guess: taxes come in on other days than wages go out";
    /// Clerk's hours for one due, asked for or paid out.
    HOURS_A_DUE = 0.2, "hours", Chosen, "a guess; gives a few hundred excise men for a million people in 1750, about as Britain had";
    /// Dues of a household in a year for each kind of tax or payment.
    DUES_A_YEAR = 12.0, "a year", WorkedOut, "one a month";
    /// People to a household.
    HOUSEHOLD = 4.8, "people", ReadBefore, "4.81 in England from 1750 to about 1820, servants among them (Oxford Companion to British History, households; read through a tool)";
    /// Clerks that a government needs before it is one.
    LEAST_CLERKS = 10.0, "clerks", Chosen, "a guess";
    /// 1 lets laws change by themselves in their years, 0 leaves them all to the player.
    LAWS_MOVE = 1.0, "yes or no", Chosen, "Stella, design page 2: politics can be dated until the politics system comes";

    /// Whoever makes more than this share of all there is of a good has no rival.
    ALONE = 0.6, "share", Chosen, "a guess, somewhat above half";
    /// Hands from which on a firm without a rival is one that the state would buy.
    LEAST_HANDS = 30.0, "hands", Unchecked, "from memory: when Britain took over its coal mines in 1947, those with no more than thirty men underground were left to their owners under a licence (Coal Industry Nationalisation Act 1946)";

    /// What whoever buys land pays to have it written in his name, of the price.
    DEED_COSTS = 0.015, "share", Unchecked, "from memory of conveyances of the 18th and 19th century: one to two in the hundred of a small estate, more of a smaller one";
    /// Hours of advocates and attorneys for each hour of a judge, where the court itself has to find them: for the crown, and
    /// for whoever has nobody.
    COUNSEL = 1.0, "ratio", Chosen, "a guess. What others spend on their suits is theirs";

    // Work and pay
    /// How long a public post lasts before it is agreed anew.
    POST_DAYS = 365.0, "days", Chosen, "a hiring by the year; each a little longer or shorter";
    /// How much more is offered each week that nobody took the post.
    KEENER = 0.04, "a week", Chosen, "a guess";
    /// What a child who works brings home beside a labourer.
    CHILD_EARNS = 0.3, "share", Unchecked, "from memory: a third or less";

    /// How much more the members of a union have than others who do the same.
    UNION_ADDS = 0.10, "share", Unchecked, "from memory: H. G. Lewis 1963 has ten to fifteen in a hundred for the United States, less in good years than in bad";

    // What people get
    /// Of those who could work and have no bread, the share that goes into a workhouse to be fed at once, and of the others in each
    /// month of hunger.
    ENTERS = 0.3, "share", Chosen, "a guess: few go in, which is what it was for. Of all paupers of England 12 to 15 in 100 were in a house from 1851 to 1871 and 26 in 1896 (Boyer, English Poor Laws, eh.net, table 1); the others had their bread at home, most of them old, sick or widowed";
    /// The age from which the parish brings somebody his bread and asks for no work.
    OLD_AT = 60.0, "years", ReadBefore, "most of those who had a weekly pension of their parish in the seventeenth century were 60 or older (Boyer, English Poor Laws, eh.net)";
    /// Weeks of bread that the rate for the poor leaves in every purse.
    LEFT_WEEKS = 4.0, "weeks", Chosen, "a guess: nobody is made a pauper by feeding the paupers";
    /// The part of a town that has to live on others before the town talks of it.
    POOR_TOLD = 0.05, "share", Chosen, "England had 8 in 100 on relief in 1841 and 3 to 5 from 1851 to 1896 (Boyer, English Poor Laws, eh.net, table 1)";
    /// Where a child's schooling begins.
    SCHOOL_FROM = 6.0, "years", Chosen, "the act of 1870 said five; `people` sends them at six";
    /// The age from which it takes a high school.
    HIGH_FROM = 12.0, "years", Chosen, "`people` sends them there from twelve";
    /// Years at a university, and years somebody works afterwards.
    STUDIES = 4.0, "years", Unchecked, "three to seven";
    WORKS_ON = 40.0, "years", Unchecked, "from twenty-two to sixty-two";
    /// Years at school from which a trade is learnt at a university.
    LEARNED_YEARS = 9.0, "years", Chosen, "engineers, chemists, doctors, programmers in facts/people/trades.toml";
    /// Hours of teaching a student gets in a year.
    TEACHING_A_STUDENT = 120.0, "hours", Unchecked, "one teacher to fifteen students, 1,800 hours a year";
    /// Hours of a parson for each seat in a church in a year.
    PARSON_A_SEAT = 8.0, "hours", Chosen, "one to a church of 300 seats (facts/builds/public.toml), 2,400 hours a year";
    /// Hours of judges for each place in a court house in a year.
    JUDGING_A_SEAT = 200.0, "hours", Chosen, "a guess: three judges to a court of thirty";

    /// How many more hours a clerk needs who has no desk in a hall, and carries his books from
    /// house to house.
    NO_DESK = 0.25, "share", Chosen, "a guess";
    /// Years over which people learn to count on a court or a constable, and forget it.
    COURT_YEARS = 3.0, "years", Chosen, "a guess: the length of a few suits";
    /// Of the constables, clerks or judges that there should be, the part that upholds half of the laws that hang on
    /// them, and how far below and above that part the first and the last of these laws go.
    HEEDED_FROM = 0.4, "share", Chosen, "a guess: one constable in two is still seen";
    HEEDED_SPREAD = 0.3, "share", Chosen, "a guess: some laws people keep by themselves for long, others not for a week";
    /// Laws hold although nobody is paid to uphold them, and a government stands although it cannot pay its clerks: 1.
    /// For whoever wants to see what a law does and not what a poor government can do. 0: as in life.
    LAWS_FORCED = 0.0, "1: yes", Chosen, "a switch of the player's and nothing about the world";

    /// What a child learns in a church on weekdays beside one who has a desk.
    TAUGHT_IN_CHURCH = 0.7, "share", Chosen, "a guess. Parish schools were held in the porch, the nave or the vestry for centuries";

    // How much of it a thousand people use
    BEDS = 3.0, "a thousand", Unchecked, "from memory: Britain had five in 1900 and three in 2000";
    CARE_BEDS = 5.0, "a thousand", Unchecked, "from memory: Britain 2000, about seven";
    STALLS = 3.0, "a thousand", Chosen, "a guess";
    SEATS_IN_CHURCH = 250.0, "a thousand", Unchecked, "from memory: the count of 1851 found four in ten there on a Sunday, some of them twice";
    /// People in a village of an old country from which on it has a church of its own.
    CHURCH_FROM = 300.0, "people", Chosen, "TOY.md; England had some 9,000 parishes for five million country people, one to five or six hundred, and a chapel in many a hamlet";
    SEATS_IN_COURT = 0.05, "a thousand", Chosen, "one court for some half a million people";
    READERS = 2.0, "a thousand", Chosen, "a guess";
    PARK_HA = 0.6, "hectares a thousand", Chosen, "a guess: London within its old bounds has some two";
    WATER_SIZE = 0.1, "works a thousand", WorkedOut, "facts/builds/public.toml: size 1 serves 10,000 people";
    DRAINS_SIZE = 0.1, "works a thousand", WorkedOut, "facts/builds/public.toml: size 1 serves 10,000 people";
    LAMPS_KM = 2.86, "tens a km", WorkedOut, "facts/builds/public.toml: ten lamps, 35 metres apart";
    CONSTABLES = 0.7, "a thousand", Unchecked, "from memory: English boroughs about 1850";
    CLERKS = 0.3, "a thousand", Chosen, "a guess: one town clerk in a small town";
    /// Thousand lumen hours a street lamp gives in a year.
    LAMP_LIGHT = 1200.0, "k lm h", Unchecked, "a gas flame of 300 lumens burning 4,000 hours";

    // What people would give for having the whole of it, of what they live on
    WORTH_BEDS = 0.008, "share", Chosen, "a guess, from what English towns gave to their infirmaries";
    WORTH_CARE = 0.002, "share", Chosen, "a guess";
    WORTH_WATER = 0.012, "share", Unchecked, "from memory: water rates of about 1850, threepence a week of a pound";
    WORTH_DRAINS = 0.004, "share", Chosen, "a guess, before anybody knows what dirt does";
    WORTH_LAMPS = 0.002, "share", Chosen, "a guess";
    WORTH_MARKET = 0.003, "share", Chosen, "a guess: dry stalls and honest scales";
    WORTH_HALL = 0.002, "share", Chosen, "a guess";
    WORTH_PARK = 0.0015, "share", Chosen, "a guess";
    WORTH_LIBRARY = 0.001, "share", Unchecked, "the act of 1850 allowed a halfpenny in the pound of rates";
    /// Hours of common pay a year that somebody with a car would give for finding a place for it in town.
    WORTH_PARKING = 25.0, "h a year", Chosen, "a guess: five minutes on each of three hundred journeys";
    /// Of the cars of a town, those that stand in its streets at the busiest hour of a market day, and want a place.
    STAND_IN_TOWN = 0.2, "share", Unchecked, "from memory of town plans of the 1950s and 1960s: a place in the middle for every four to six cars";
    WORTH_CHURCH = 0.004, "share", Chosen, "a guess, far under the tithe";
    WORTH_COURT = 0.002, "share", Chosen, "a guess";
    WORTH_STUDY = 0.003, "share", Chosen, "a guess: what students and their teachers spend in the town";
    /// How much more people give for clean water and drains once they know why, for all of
    /// the crowd sickness that the ideas they have take away.
    KNOWS_WHY = 8.0, "ratio", Chosen, "a guess: about three times as much after the first proof that dirt kills";
    /// Of what carriage costs on a sound road, how much more it costs on a ruined one.
    ROAD_RUIN = 0.5, "share", Unchecked, "from memory: a horse pulls half as much through mud";

    // Building with public money
    /// Share of a bill put up before the first stone is laid, and years to save for it.
    PUT_UP = 0.3, "share", Chosen, "a guess: the rest is borrowed";
    SAVES_FOR = 3.0, "years", Chosen, "a guess";
    /// Of what is still wanting for a house that the law has ordered, the part that the government
    /// pays to the builders in a month; and the part of an idle chest that one town gets for such a house.
    FINDS_THE_REST = 0.25, "a month", Chosen, "a guess: a school is built in about a year, and most of its bill falls into the first half";
    /// Years over which what was borrowed is paid back.
    PAYS_BACK = 30.0, "years", Unchecked, "from memory: loans to English towns ran thirty to sixty years";
    /// Metres round the middle of a town in which ground for a public building is sought.
    LOOKS_WITHIN = 1500.0, "m", Chosen, "a quarter of an hour's walk";

    // Beginnings
    /// People to one university in the old countries of 1750.
    UNIVERSITY_FOR = 1_000_000.0, "people", Unchecked, "from memory: some 140 universities for some 140 million people in Europe";

    /// How full schools, hospitals and pumps are in a usual year.
    USUALLY_FULL = 0.8, "share", Chosen, "a guess";
    /// Metres of street for each head in a town of a later year, before its streets are drawn, and the
    /// part of its people who have nothing in a usual year.
    STREET_A_HEAD = 1.4, "m", Chosen, "what the towns of the game have on their first day, by eye";
    POOR_SHARE = 0.03, "share", Unchecked, "from memory: some three in a hundred of the people of England were on relief about 1870 to 1900, fewer than one of them in a workhouse";

    // The mint
    /// Pounds that the mint strikes from a tonne of silver.
    MINT_PRICE = 8977.0, "pounds a tonne", WorkedOut, "a pound sterling of 1750 was 111.4 grams of fine silver: 62 shillings from a troy pound of 0.925";
    /// Share the mint keeps for its work.
    MINT_KEEPS = 0.02, "share", Chosen, "a guess; in England it was nothing, in France some seven in a hundred";
}
