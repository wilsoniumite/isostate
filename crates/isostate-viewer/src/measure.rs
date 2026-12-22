//! The measures: every quantity the map shows is a row of one table
//! (docs/designs/map-views.md, "Measures"). A row gives the term, what it is
//! of (a square, a market area, a town, a way), its unit, whether it is a
//! total, its scale, whether it takes a good or a kind of ground, and the
//! readers that give a year's figures from what the game holds: the figures a
//! scale is taken over (`sample`), the year painted (`paint`), what a square
//! holds in words (`said`), a round figure on the legend (`tick`), and where
//! it has a Trend, the figures the Trend is reckoned from.
//!
//! A new view is one more row. Until 18 December 2026 each view was a branch
//! of an enum, `Overlay`, in about ten `match`es (its chip, word, scale,
//! sample, ticks, wash, words for a square, trend); a new view touched all of
//! them. The rows' painting is what those branches held, moved here whole.

use super::*;

/// A measure, by its place in `MEASURES`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct M(pub u8);

impl M {
    pub const RENT: M = M(0);
    pub const AREAS: M = M(1);
    pub const REACH: M = M(2);
    pub const PRICE: M = M(3);
    pub const MADE: M = M(4);
    pub const WAGES: M = M(5);
    pub const GROWTH: M = M(6);
    pub const RESIDENTS: M = M(7);
    pub const DEPOSITS: M = M(8);
    pub const TRAFFIC: M = M(9);
    pub const WORKERS: M = M(10);
    pub const PEOPLE: M = M(11);
    pub const URBAN: M = M(12);
    pub const METHODS: M = M(13);
    pub const DENSITY: M = M(14);
    pub const MADE_KM2: M = M(15);
    pub const MADE_HEAD: M = M(16);
    pub const TRADE: M = M(17);
    pub const WORKS: M = M(18);
    pub const ROUTES: M = M(19);
    pub const MIGRATION: M = M(20);
    pub const COST: M = M(21);
    pub const GAP: M = M(22);
    #[allow(dead_code)]
    pub const USED: M = M(23);
    pub const LIVING: M = M(24);

    /// Its row of the table.
    pub fn row(self) -> &'static Measure {
        &MEASURES[self.0 as usize]
    }

    /// Every measure, in the table's order.
    pub fn all() -> impl Iterator<Item = M> {
        (0..MEASURES.len() as u8).map(M)
    }

    pub fn word(self) -> &'static str {
        self.row().word
    }

    /// Whether it colours by a number, and so has a range to choose.
    pub fn scaled(self) -> bool {
        self.row().spec.is_some()
    }

    pub fn spec(self) -> Spec {
        self.row().spec.unwrap_or(Spec { log: false, pinned: None })
    }

    /// Whether its scale begins at the year's lowest town, and its key says what that is: the
    /// figures of towns that lie evenly and are never below nothing, so that the lowest can add
    /// no more than itself to the scale's length, where the highest could flatten the rest of it
    /// (21 December 2026: the Wages key ended at "£5.00 and below", and the largest town's £1.58
    /// read as £4).
    pub fn from_lowest(self) -> bool {
        matches!(self, M::PRICE | M::WAGES | M::COST | M::LIVING)
    }

    /// Whether the legend offers to lay its figures evenly in place of by
    /// ratio: the views whose figures lie by ratio as they come (Stella's
    /// note of 6 December).
    pub fn switches_scale(self) -> bool {
        self.spec().log
    }

    /// Whether its change since a year can be shown: those the table gives a Trend of their own,
    /// and those with a figure at each square or town that can be washed in colour.
    pub fn trends(self) -> bool {
        let row = self.row();
        row.trend.is_some() || (row.spec.is_some() && row.rows.contains(&Row::Colour) && (row.at.is_some() || row.town.is_some()))
    }
}

/// What a measure is of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Of {
    /// a 2 km square of the grid
    Square,
    /// a town's market area: every square of it takes the town's figure
    Area,
    /// a way between two squares
    Way,
    /// a town, with its district
    Town,
}

/// What a measure asks to be told besides the year.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Takes {
    Nothing,
    /// a good, the trail's (`MapOverlay::good`)
    Good,
    /// a kind of ground (`KINDS`)
    Ground,
}

/// How its figures lie on its tints: by ratio (rent, residents, what is
/// made, which run over powers of ten) or evenly, and the low end where the
/// measure's nature sets it.
#[derive(Clone, Copy, Debug)]
pub struct Spec {
    pub log: bool,
    pub pinned: Option<f32>,
}

/// A measure's Trend: the figures it is reckoned from in a year, and its words.
pub struct Trend {
    pub figures: fn(&Replay, usize, usize) -> Option<trend::Figures>,
    /// what the title calls it, of a good's label: "Land rent", "The price of coal"
    pub what: fn(&str) -> String,
    /// the tooltip's first words, of the good's label, the year, the span's first year and whether it goes town by town
    pub lead: fn(&str, i32, i32, bool) -> String,
    /// how far its tints blend across a square's edge
    pub soft: f32,
    /// how its tints lie on the ground
    pub lie: TrendLie,
}

/// How a Trend's tints lie on the ground (`Lie`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TrendLie {
    /// over all of each square's land
    Land,
    /// on the built ground where something changed, ground gone as a soft patch
    Built,
    /// the same where it goes town by town (a good of the works), else over the land
    BuiltByTown,
    /// on town ground by its own squares, the country's round it (rent)
    Joined,
}

/// One row of the table.
// (what it is of, its unit and whether it is a total are read by the graph and the stacks' legends to come)
#[allow(dead_code)]
pub struct Measure {
    /// its word on the command line, in scripts and in a kept stack
    pub word: &'static str,
    /// the rows of a stack it may lie in
    pub rows: &'static [Row],
    /// each square's figure in a year (NaN where none), where it goes square by square: what the
    /// Contours row draws its lines through
    pub grid: Option<fn(&Replay, usize, usize) -> Option<Vec<f32>>>,
    /// a square's figure in a year, where it has one of its own: what the graph on the timeline
    /// follows at a square, and sums or averages over an area (graph.rs)
    pub at: Option<fn(&Replay, usize, usize, usize) -> Option<f32>>,
    /// a town's figure in a year, where it has one: what the Towns row sizes its discs by and the
    /// Labels row writes under a name
    pub town: Option<fn(&Replay, usize, usize, usize) -> Option<f32>>,
    /// its term on the column: the glossary's word for it
    pub term: &'static str,
    pub of: Of,
    /// its unit, as the legend writes it
    pub unit: &'static str,
    /// whether a place's figure is the sum of its parts (people, output), not a rate
    pub total: bool,
    pub takes: Takes,
    /// how its figures lie on its tints; None where it colours by category
    pub spec: Option<Spec>,
    /// the range it opens with
    pub range: Range,
    /// whether its figures are money, written to the penny along one scale
    pub money: bool,
    /// whether it goes by market towns, so that the map names them all
    pub towns: bool,
    /// whether it shows the month that is over where the clock shows one (prices and wages)
    pub monthly: bool,
    /// the year's figures its scale is taken over (in its own units): the
    /// towns' for those by area, the squares' or the ways' for the rest. None
    /// where the year shows nothing
    pub sample: fn(&Replay, usize, usize) -> Option<Vec<f32>>,
    /// the year painted
    pub paint: fn(&Ctx) -> Wash,
    /// what it says of a square, for the note of what was clicked: a term and its figure, split by a tab
    pub said: fn(&Replay, usize, usize, usize, Option<&Month>) -> Option<String>,
    /// a round figure on its legend's scale
    pub tick: fn(f32) -> String,
    pub trend: Option<Trend>,
}

/// The table. Today's ten views, in the order of their old chips, Workers on
/// the land and People; then the numbers of a town's page that had no measure
/// (the people of the town itself, the methods known), and the totals as a
/// rate of ground or of people, which the Colour row can wash (people and
/// output per km², output per head).
pub static MEASURES: [Measure; 25] = [
    Measure {
        word: "rent",
        at: Some(|r, k, _, c| rent_year(r, k, c)),
        rows: &[Row::Colour, Row::Contours],
        grid: Some(grid_rent),
        town: None,
        term: "Rent",
        of: Of::Square,
        unit: "£ /yr",
        total: false,
        takes: Takes::Nothing,
        spec: Some(Spec { log: true, pinned: None }),
        range: Range::Thirty,
        money: true,
        towns: false,
        monthly: false,
        sample: sample_rent,
        paint: paint_rent,
        said: said_rent,
        tick: about,
        trend: Some(Trend { figures: figures_rent, what: |_| "Land rent".into(), lead: |_, year, y0, _| format!("What the ground of each square earns in a year, {year} against {y0}"), soft: 0.5, lie: TrendLie::Joined }),
    },
    Measure {
        word: "areas",
        at: None,
        rows: &[Row::Colour, Row::Borders],
        grid: None,
        town: None,
        // (the glossary's own term, so that "Markets" is the panel alone: docs/designs/goods-ui.md at v0.6.0)
        term: "Market areas",
        of: Of::Area,
        unit: "",
        total: false,
        takes: Takes::Nothing,
        spec: None,
        range: Range::Thirty,
        money: false,
        towns: true,
        monthly: false,
        sample: |_, _, _| None,
        paint: paint_areas,
        said: said_areas,
        tick: |_| String::new(),
        trend: None,
    },
    Measure {
        word: "reach",
        at: Some(|r, k, _, c| reach_km(r, k, c)),
        rows: &[Row::Colour, Row::Contours],
        grid: Some(grid_reach),
        town: None,
        term: "Reach",
        of: Of::Square,
        unit: "km",
        total: false,
        takes: Takes::Nothing,
        spec: Some(Spec { log: false, pinned: Some(0.0) }),
        range: Range::Thirty,
        money: false,
        towns: false,
        monthly: false,
        sample: sample_reach,
        paint: paint_reach,
        said: said_reach,
        tick: |v| format!("{v:.0} km"),
        trend: None,
    },
    Measure {
        word: "price",
        at: None,
        rows: &[Row::Colour, Row::Labels],
        grid: None,
        // (a good not made yet has prices in the record that nothing was sold at: no figure under a
        // town's name, as the town's card says "not made yet", 21 December 2026)
        town: Some(|r, k, g, t| if made(r, k, g, None) { price(r, k, t, g) } else { None }),
        term: "Prices",
        of: Of::Area,
        unit: "£",
        total: false,
        takes: Takes::Good,
        spec: Some(Spec { log: false, pinned: None }),
        range: Range::Thirty,
        money: true,
        towns: true,
        monthly: true,
        sample: sample_price,
        paint: paint_price,
        said: said_price,
        tick: money_tick,
        trend: Some(Trend {
            figures: figures_price,
            what: |label| format!("The price of {label}"),
            lead: |label, year, y0, _| format!("The price of {label} in each town's market in {year} against {y0}, the years' averages"),
            soft: 0.06,
            lie: TrendLie::Land,
        }),
    },
    Measure {
        word: "made",
        at: None,
        rows: &[Row::Colour, Row::Towns, Row::Labels],
        grid: None,
        town: Some(|r, k, g, t| r.holds.made(k, t, g, r.header.goods.len()).filter(|&v| v > 0.0)),
        term: "Output",
        of: Of::Square,
        unit: "/yr",
        total: true,
        takes: Takes::Good,
        spec: Some(Spec { log: true, pinned: None }),
        range: Range::Thirty,
        money: false,
        towns: true,
        monthly: false,
        sample: sample_made,
        paint: paint_made,
        said: said_made,
        tick: amount,
        trend: Some(Trend {
            figures: figures_made,
            what: |label| format!("The making of {label}"),
            lead: |label, year, y0, by_town| if by_town { format!("What each town's works made of {label} in {year} against {y0}, over the town's own ground") } else { format!("How much {label} each square grew or raised in {year} against {y0}") },
            soft: 0.06,
            lie: TrendLie::BuiltByTown,
        }),
    },
    Measure {
        word: "wages",
        at: None,
        rows: &[Row::Colour, Row::Labels],
        grid: None,
        town: Some(|r, k, _, t| wage(r, k, t)),
        term: "Wages",
        of: Of::Area,
        unit: "£ /mo",
        total: false,
        takes: Takes::Nothing,
        spec: Some(Spec { log: false, pinned: None }),
        // (the year's own spread: under inflation wages run away from a range held over thirty
        // years, and the land went one flat colour)
        range: Range::Year,
        money: true,
        towns: true,
        monthly: true,
        sample: sample_wages,
        paint: paint_wages,
        said: said_wages,
        tick: money_tick,
        trend: Some(Trend { figures: figures_wages, what: |_| "Wages".into(), lead: |_, year, y0, _| format!("What a month's work pays in each town in {year} against {y0}, across its market area"), soft: 0.06, lie: TrendLie::Land }),
    },
    Measure {
        word: "growth",
        at: None,
        rows: &[Row::Colour],
        grid: None,
        town: None,
        term: "Town growth",
        of: Of::Square,
        unit: "",
        total: false,
        takes: Takes::Nothing,
        spec: Some(Spec { log: false, pinned: None }),
        range: Range::Whole,
        money: false,
        towns: true,
        monthly: false,
        sample: sample_growth,
        paint: paint_growth,
        said: said_growth,
        tick: |v| format!("{v:.0}"),
        trend: None,
    },
    Measure {
        word: "residents",
        at: None,
        rows: &[Row::Colour],
        grid: None,
        town: None,
        term: "Residents",
        of: Of::Square,
        unit: "people",
        total: true,
        takes: Takes::Nothing,
        spec: Some(Spec { log: true, pinned: None }),
        range: Range::Thirty,
        money: false,
        towns: true,
        monthly: false,
        sample: sample_residents,
        paint: paint_residents,
        said: said_residents,
        tick: ui::thousands,
        trend: Some(Trend { figures: figures_residents, what: |_| "Residents".into(), lead: |_, year, y0, _| format!("The people living on each square of town ground in {year} against {y0}"), soft: 0.06, lie: TrendLie::Built }),
    },
    Measure {
        word: "deposits",
        at: None,
        rows: &[Row::Colour, Row::Contours],
        grid: Some(|r, k, i| ground_map(r, k, i).map(|g| (0..r.n).map(|c| if land(r, c) { g.cells[c] } else { f32::NAN }).collect())),
        town: None,
        term: "Deposits",
        of: Of::Square,
        unit: "",
        total: false,
        takes: Takes::Ground,
        spec: Some(Spec { log: false, pinned: Some(0.0) }),
        range: Range::Whole,
        money: false,
        towns: false,
        monthly: false,
        sample: sample_deposits,
        paint: paint_deposits,
        said: said_deposits,
        tick: |v| {
            let s = format!("{v:.2}");
            let s = s.trim_end_matches('0');
            s.strip_suffix('.').map_or(s.to_string(), |w| w.to_string())
        },
        trend: None,
    },
    Measure {
        word: "traffic",
        at: None,
        rows: &[Row::Flows],
        grid: None,
        town: None,
        term: "Traffic",
        of: Of::Way,
        unit: "/yr",
        total: true,
        takes: Takes::Nothing,
        spec: Some(Spec { log: true, pinned: None }),
        range: Range::Thirty,
        money: false,
        towns: true,
        monthly: false,
        sample: sample_traffic,
        paint: paint_traffic,
        said: said_traffic,
        tick: amount,
        trend: None,
    },
    Measure {
        word: "workers",
        at: Some(|r, k, _, c| workers_km2(r, k, c)),
        rows: &[Row::Colour, Row::Contours],
        grid: Some(grid_workers),
        town: None,
        term: "Workers on the land",
        of: Of::Square,
        unit: "/km²",
        total: false,
        takes: Takes::Nothing,
        spec: Some(Spec { log: false, pinned: Some(0.0) }),
        range: Range::Thirty,
        money: false,
        towns: false,
        monthly: false,
        sample: sample_workers,
        paint: paint_workers,
        said: said_workers,
        // (to two figures below 10: a colony's land holds under one worker a km², which whole numbers write as 0)
        tick: amount,
        trend: None,
    },
    Measure {
        word: "people",
        at: None,
        rows: &[Row::Towns, Row::Labels],
        grid: None,
        town: Some(people),
        term: "People",
        of: Of::Town,
        unit: "people",
        total: true,
        takes: Takes::Nothing,
        // (a disc's area is its figure: no scale of tints)
        spec: None,
        range: Range::Year,
        money: false,
        towns: true,
        monthly: false,
        sample: sample_people,
        paint: paint_people,
        said: said_people,
        tick: ui::thousands,
        trend: None,
    },
    Measure {
        word: "urban",
        at: None,
        rows: &[Row::Towns, Row::Labels],
        grid: None,
        town: Some(urban),
        term: "Town people",
        of: Of::Town,
        unit: "people",
        total: true,
        takes: Takes::Nothing,
        spec: None,
        range: Range::Year,
        money: false,
        towns: true,
        monthly: false,
        sample: |r, k, _| towns_sample(r, k, |t| urban(r, k, 0, t)),
        paint: |x| towns_only(x, "Town people", "The people living on each town's own built ground, as discs sized by their number."),
        said: |r, k, c, _, _| {
            let t = market(r, k, c)?;
            Some(format!("Town people\t{} at {}", ui::thousands(urban(r, k, 0, t)?), town_name(r, t)))
        },
        tick: ui::thousands,
        trend: None,
    },
    Measure {
        word: "methods",
        at: None,
        rows: &[Row::Colour, Row::Labels],
        grid: None,
        town: Some(methods),
        term: "Methods known",
        of: Of::Area,
        unit: "methods",
        total: false,
        takes: Takes::Nothing,
        spec: Some(Spec { log: false, pinned: Some(0.0) }),
        range: Range::Thirty,
        money: false,
        towns: true,
        monthly: false,
        sample: |r, k, _| towns_sample(r, k, |t| methods(r, k, 0, t)),
        paint: |x| by_town(x, &SLATE, format!("Methods known in {}", x.year()), "How many of the methods known anywhere in the region each town knows, across its market area."),
        said: |r, k, c, _, _| said_by_town(r, k, c, "Methods known", |t| methods(r, k, 0, t), |v| format!("{v:.0}")),
        tick: |v| format!("{v:.0}"),
        trend: None,
    },
    Measure {
        word: "density",
        at: None,
        rows: &[Row::Colour, Row::Labels],
        grid: None,
        town: Some(density),
        term: "People per km\u{00b2}",
        of: Of::Area,
        unit: "/km\u{00b2}",
        total: false,
        takes: Takes::Nothing,
        spec: Some(Spec { log: true, pinned: None }),
        range: Range::Thirty,
        money: false,
        towns: true,
        monthly: false,
        sample: |r, k, _| towns_sample(r, k, |t| density(r, k, 0, t)),
        paint: |x| by_town(x, &INDIGO, format!("People per km\u{00b2} in {}", x.year()), "The people of each town's market area, town and country, for each square kilometre of its ground."),
        said: |r, k, c, _, _| said_by_town(r, k, c, "People per km\u{00b2}", |t| density(r, k, 0, t), per_km2_words),
        tick: per_km2_words,
        trend: Some(Trend { figures: |r, k, _| Some(towns_figures(r, k, |t| density(r, k, 0, t))), what: |_| "People per km\u{00b2}".into(), lead: |_, year, y0, _| format!("The people for each km\u{00b2} of each town's market area in {year} against {y0}"), soft: 0.06, lie: TrendLie::Land }),
    },
    Measure {
        word: "made_km2",
        at: None,
        rows: &[Row::Colour, Row::Labels],
        grid: None,
        town: Some(made_km2),
        term: "Output per km\u{00b2}",
        of: Of::Area,
        unit: "/km\u{00b2}",
        total: false,
        takes: Takes::Good,
        spec: Some(Spec { log: true, pinned: None }),
        range: Range::Thirty,
        money: false,
        towns: true,
        monthly: false,
        sample: |r, k, g| towns_sample(r, k, |t| made_km2(r, k, g, t)),
        paint: |x| {
            let label = good_label(x.r, x.which);
            by_town(x, &OCHRE, format!("{} made per km\u{00b2} in {}", first_up(&label), x.year()), "What each town's works, farms and pits made in the year, for each square kilometre of its market area.")
        },
        said: |r, k, c, g, _| said_by_town(r, k, c, &format!("Output of {} per km\u{00b2}", good_label(r, g)), |t| made_km2(r, k, g, t), amount),
        tick: amount,
        trend: Some(Trend { figures: |r, k, g| Some(towns_figures(r, k, |t| made_km2(r, k, g, t))), what: |label| format!("The making of {label} per km\u{00b2}"), lead: |label, year, y0, _| format!("What each town made of {label} for each km\u{00b2} of its market area in {year} against {y0}"), soft: 0.06, lie: TrendLie::Land }),
    },
    Measure {
        word: "made_head",
        at: None,
        rows: &[Row::Colour, Row::Labels],
        grid: None,
        town: Some(made_head),
        term: "Output per head",
        of: Of::Area,
        unit: "/person",
        total: false,
        takes: Takes::Good,
        spec: Some(Spec { log: true, pinned: None }),
        range: Range::Thirty,
        money: false,
        towns: true,
        monthly: false,
        sample: |r, k, g| towns_sample(r, k, |t| made_head(r, k, g, t)),
        paint: |x| {
            let label = good_label(x.r, x.which);
            by_town(x, &OCHRE, format!("{} made per person in {}", first_up(&label), x.year()), "What each town's works, farms and pits made in the year, for each person of its market area, town and country.")
        },
        said: |r, k, c, g, _| said_by_town(r, k, c, &format!("Output of {} per head", good_label(r, g)), |t| made_head(r, k, g, t), amount),
        tick: amount,
        trend: Some(Trend { figures: |r, k, g| Some(towns_figures(r, k, |t| made_head(r, k, g, t))), what: |label| format!("The making of {label} per head"), lead: |label, year, y0, _| format!("What each town made of {label} for each person of its market area in {year} against {y0}"), soft: 0.06, lie: TrendLie::Land }),
    },
    Measure {
        word: "trade",
        at: None,
        rows: &[Row::Flows],
        grid: None,
        // (the strip's line: what a town received from other towns, the region's all that went between them)
        town: Some(|r, k, g, t| r.holds.sent(k, t, g, r.header.goods.len()).map(|s| s.1).filter(|&v| v > 0.0)),
        term: "Trade",
        of: Of::Way,
        unit: "/yr",
        total: true,
        takes: Takes::Good,
        spec: None,
        range: Range::Year,
        money: false,
        towns: true,
        monthly: false,
        sample: |_, _, _| None,
        paint: paint_trade,
        said: said_trade,
        tick: amount,
        trend: None,
    },
    Measure {
        word: "works",
        at: None,
        rows: &[Row::Works],
        grid: None,
        town: None,
        term: "Works and pits",
        of: Of::Square,
        unit: "",
        total: true,
        takes: Takes::Nothing,
        spec: None,
        range: Range::Year,
        money: true,
        towns: false,
        monthly: false,
        sample: |_, _, _| None,
        paint: |x| wash_of(land_paper(x), Vec::new(), no_scale(format!("Works and pits in {}", x.year()), String::new()), 0.5, false),
        said: |_, _, _, _, _| None,
        tick: coin,
        trend: None,
    },
    Measure {
        word: "routes",
        at: None,
        rows: &[Row::Flows],
        grid: None,
        town: None,
        term: "Routes",
        of: Of::Way,
        unit: "/yr",
        total: true,
        takes: Takes::Good,
        spec: None,
        range: Range::Year,
        money: false,
        towns: true,
        monthly: false,
        sample: |_, _, _| None,
        paint: paint_routes,
        said: said_trade,
        tick: amount,
        trend: None,
    },
    Measure {
        word: "migration",
        at: None,
        rows: &[Row::Flows],
        grid: None,
        // (the strip's line: who came to a town in the year, from another town or by sea)
        town: Some(|r, k, _, t| Some(crate::arcs::moves(r, k).iter().filter(|m| m.1 == t && m.0 != Some(t)).map(|m| m.2).sum::<f32>()).filter(|&v| v > 0.0)),
        term: "Migration",
        of: Of::Way,
        unit: "people /yr",
        total: true,
        takes: Takes::Nothing,
        spec: None,
        range: Range::Year,
        money: false,
        towns: true,
        monthly: false,
        sample: |_, _, _| None,
        paint: paint_migration,
        said: said_migration,
        tick: |v| ui::thousands(v),
        trend: None,
    },
    // the reckoning (docs/rules/reckoning.md): what a good costs to make or bring in each town,
    // and how far its market price stands off that
    Measure {
        word: "cost",
        at: None,
        rows: &[Row::Colour, Row::Labels],
        grid: None,
        town: Some(|r, k, g, t| r.holds.reckoned(k, t, g, r.header.goods.len())),
        term: "Cost floor",
        of: Of::Area,
        unit: "£",
        total: false,
        takes: Takes::Good,
        spec: Some(Spec { log: false, pinned: None }),
        range: Range::Thirty,
        money: true,
        towns: true,
        monthly: false,
        sample: sample_cost,
        paint: paint_cost,
        said: said_cost,
        tick: money_tick,
        trend: Some(Trend {
            figures: figures_cost,
            what: |label| format!("The cost floor of {label}"),
            lead: |label, year, y0, _| format!("The least {label} could cost to make or bring in each town in {year} against {y0}"),
            soft: 0.06,
            lie: TrendLie::Land,
        }),
    },
    Measure {
        word: "gap",
        at: None,
        rows: &[Row::Colour, Row::Labels],
        grid: None,
        town: Some(|r, k, g, t| r.holds.gap(k, t, g, r.header.goods.len()).map(|v| 100.0 * v)),
        term: "Price over floor",
        of: Of::Area,
        unit: "%",
        total: false,
        takes: Takes::Good,
        spec: Some(Spec { log: false, pinned: None }),
        range: Range::Thirty,
        money: false,
        towns: true,
        monthly: false,
        sample: sample_gap,
        paint: paint_gap,
        said: said_gap,
        tick: |v| if v.abs() < 0.5 { "0%".into() } else { format!("{v:+.0}%") },
        trend: None,
    },
    // what each town's households, landlords, works and farms bought of a good in the year: the
    // rings of Where it goes, and a town's disc where a player puts it in the Towns row
    Measure {
        word: "used",
        at: None,
        rows: &[Row::Towns, Row::Labels],
        grid: None,
        town: Some(|r, k, g, t| r.holds.used(k, t, g, r.header.goods.len()).filter(|&v| v > 0.0)),
        term: "Use",
        of: Of::Town,
        unit: "/yr",
        total: true,
        takes: Takes::Good,
        spec: None,
        range: Range::Year,
        money: false,
        towns: true,
        monthly: false,
        sample: |r, k, g| towns_sample(r, k, |t| r.holds.used(k, t, g, r.header.goods.len()).filter(|&v| v > 0.0)),
        paint: |x| {
            let label = good_label(x.r, x.which);
            towns_only(x, &format!("Use of {label}"), &format!("What each town's households, firms and farms bought of {label} in the year, as discs sized by it."))
        },
        said: |r, k, c, g, _| {
            let t = market(r, k, c)?;
            let ng = r.header.goods.len();
            Some(format!("Use of {}\t{} at {}", good_label(r, g), good_amount(r, g, r.holds.used(k, t, g, ng)?), town_name(r, t)))
        },
        tick: amount,
        trend: None,
    },
    // what draws people from town to town (docs/rules/people.md, Migration), in Wages' style
    Measure {
        word: "income",
        at: None,
        rows: &[Row::Colour, Row::Labels],
        grid: None,
        town: Some(|r, k, _, t| living(r, k, t)),
        term: "Real income",
        of: Of::Area,
        unit: "\u{00d7} bare living",
        total: false,
        takes: Takes::Nothing,
        spec: Some(Spec { log: false, pinned: None }),
        range: Range::Year,
        money: false,
        towns: true,
        monthly: false,
        sample: |r, k, _| towns_sample(r, k, |t| living(r, k, t)),
        paint: |x| by_town(x, &MULBERRY, format!("Real income in {}", x.year()), &format!("What a worker's household can spend after house rent, over the cost of a bare living at the town's prices. {}", why_move(x.r, x.k))),
        said: |r, k, c, _, _| said_by_town(r, k, c, "Real income", |t| living(r, k, t), times),
        tick: times,
        trend: Some(Trend {
            figures: |r, k, _| (!r.town_living.is_empty()).then(|| towns_figures(r, k, |t| living(r, k, t))),
            what: |_| "Real income".into(),
            lead: |_, year, y0, _| format!("What a household can spend over the cost of a bare living in each town in {year} against {y0}, across its market area"),
            soft: 0.06,
            lie: TrendLie::Land,
        }),
    },
];

/// So many times: "3.10×".
pub fn times(v: f32) -> String {
    format!("{v:.2}\u{00d7}")
}

/// A good's unit on the map, and how many of it one of the good's own units is: tonnes where a
/// load has a mass (`docs/designs/units.md`), else the good's own units.
pub fn good_unit(r: &Replay, g: usize) -> (&'static str, f32) {
    match r.header.goods.get(g).and_then(|g| crate::goods_list::unit_kg(&g.name)) {
        Some(kg) if kg > 0.0 => ("t", (kg / 1000.0) as f32),
        _ => ("units", 1.0),
    }
}

/// An amount of a good in its unit on the map, with the unit: "3,400 t", "12 units".
pub fn good_amount(r: &Replay, g: usize, q: f32) -> String {
    let (unit, per) = good_unit(r, g);
    with_unit(amount(q * per), unit)
}

/// A figure and its unit, agreeing: "1 unit", "12 units", "1 t" (21 December 2026: a legend
/// read "1 units").
pub fn with_unit(figure: String, unit: &str) -> String {
    match unit {
        "units" if figure == "1" => format!("{figure} unit"),
        _ => format!("{figure} {unit}"),
    }
}

/// A sum of money's round figure on a legend: whole pounds without pence.
pub fn money_tick(v: f32) -> String {
    if v.fract().abs() < 1e-3 && v >= 1.0 { format!("\u{00a3}{v:.0}") } else { coin(v) }
}

// ------------------------------------------------------------------ painting a year

/// What a row's painting is given: the year, the good or kind of ground, the
/// month where prices and wages show one, and the scale's range and ends.
pub struct Ctx<'a> {
    pub r: &'a Replay,
    pub k: usize,
    pub m: M,
    pub which: usize,
    pub month: Option<&'a Month<'a>>,
    pub scaling: Scaling,
}

impl Ctx<'_> {
    fn year(&self) -> i32 {
        self.r.y0 + self.k as i32
    }

    /// The scale the range gives; None for a view with no figures at all, which says so.
    fn scale(&self) -> Option<Scale> {
        self.scaling.ends.map(|e| Scale::of(e, self.scaling.log))
    }

    /// Every land cell carries its market as its region, so the shader can rule the boundaries.
    fn region(&self, c: usize) -> u8 {
        market(self.r, self.k, c).map_or(255, |t| (t + 1).min(254) as u8)
    }

    fn cells(&self) -> Vec<u8> {
        vec![0u8; self.r.n * 4]
    }

    fn put(&self, cells: &mut [u8], c: usize, col: [u8; 3]) {
        cells[c * 4..c * 4 + 4].copy_from_slice(&[col[0], col[1], col[2], self.region(c)]);
    }

    fn lands(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.r.n).filter(|&c| land(self.r, c))
    }

    /// Every land square paper, as a view with nothing to show leaves it.
    fn blank(&self, cells: &mut [u8]) {
        for c in self.lands() {
            self.put(cells, c, rgb(BLANK));
        }
    }

    /// The word at the key's low end where the scale begins at the lowest town on the map
    /// (`M::from_lowest`): that town's figure. None, and so "and below", where it begins
    /// somewhere else: over a longer range, or with a month's figures on the year's scale.
    fn lowest(&self, sc: &Scale, lo: f32, says: String) -> Option<String> {
        (self.m.from_lowest() && (sc.lo - lo).abs() <= 0.005 * lo.abs()).then(|| format!("lowest {says}"))
    }

    fn legend(&self, title: String, note: String, stops: &[u32; 5], sc: &Scale, pinned_word: Option<&str>) -> Legend {
        let (ticks, ends) = scale_words(self.m, sc);
        Legend {
            title,
            note,
            ramp: ramp_bar(stops),
            ticks,
            low: pinned_word.unwrap_or("and below").to_string(),
            high: "and above".to_string(),
            ends,
            range: Some(self.scaling.range),
            keys: Vec::new(),
            movers: None,
            ratio: self.m.switches_scale().then_some(self.scaling.log),
            missing: Vec::new(),
            shapes: Vec::new(),
            ways: Default::default(),
        }
    }
}

/// The unit a view's scale is read in, written beside its ends (docs/designs/words.md: units as
/// symbols): the table's `unit` with what it is counted over, a site of 4 km² or a market area.
/// Empty where the figures are years or names.
pub fn unit_words(m: M) -> &'static str {
    match m.word() {
        "rent" => "\u{a3}/yr per site",
        "reach" => "km",
        "price" | "cost" => "\u{a3} per unit",
        "made" => "units/yr per site",
        "wages" => "\u{a3}/mo",
        "income" => "\u{d7} bare living",
        "residents" => "people per site",
        "deposits" => "richness",
        "traffic" | "trade" | "routes" => "units/yr",
        "workers" => "workers/km\u{b2}",
        "people" | "urban" => "people",
        "methods" => "methods",
        "density" => "people/km\u{b2}",
        "made_km2" => "units/yr per km\u{b2}",
        "made_head" => "units/yr per head",
        "migration" => "people/yr",
        "gap" => "%",
        _ => "",
    }
}

/// A legend with no scale: a title and its tooltip.
pub fn no_scale(title: String, note: String) -> Legend {
    Legend { title, note, ramp: Vec::new(), ticks: Vec::new(), low: String::new(), high: String::new(), ends: String::new(), range: None, keys: Vec::new(), movers: None, ratio: None, missing: Vec::new(), shapes: Vec::new(), ways: Default::default() }
}

fn wash_of(cells: Vec<u8>, under: Vec<u8>, legend: Legend, soft: f32, lines: bool) -> Wash {
    Wash { cells, under, legend, soft, lines }
}

// ------------------------------------------------------------------ rent

/// The rent a square's ground earns in a year (the record holds a month's).
pub fn rent_year(r: &Replay, k: usize, c: usize) -> Option<f32> {
    r.rent.get(k * r.n + c).map(|&b| 12.0 * replay::rent_of(b) * r.rent_scale(k))
}

fn sample_rent(r: &Replay, k: usize, _: usize) -> Option<Vec<f32>> {
    let v: Vec<f32> = (0..r.n).filter(|&c| land(r, c)).filter_map(|c| rent_year(r, k, c)).filter(|&v| v > 0.0).collect();
    (!v.is_empty()).then_some(v)
}

fn paint_rent(x: &Ctx) -> Wash {
    let (r, k) = (x.r, x.k);
    let mut cells = x.cells();
    let title = format!("Land rent in {}", x.year());
    let Some(sc) = x.scale() else {
        return wash_of(cells, Vec::new(), no_scale(title, "This record does not hold the rent of the land.".into()), 0.5, false);
    };
    for c in x.lands() {
        let v = rent_year(r, k, c).unwrap_or(0.0);
        x.put(&mut cells, c, ramp(&SEPIA, sc.at(v)));
    }
    // a town's rent lies on its built ground, the country's round it
    let under = lie_built(r, &cells, |c| if r.joined(k, c).is_some() { Lie::Built } else { Lie::Land }, Under::Round);
    let note = "What the ground of each square earns its owners in a year, from farms, mines, works and town houses.".into();
    wash_of(cells, under, x.legend(title, note, &SEPIA, &sc, None), 0.5, false)
}

fn said_rent(r: &Replay, k: usize, c: usize, _: usize, _: Option<&Month>) -> Option<String> {
    Some(match rent_year(r, k, c)? {
        // the record's scale stops at its top step, which the middle of a town reaches
        v if r.rent[k * r.n + c] == u8::MAX => format!("Rent\t{}+ a year", about(v)),
        v if v > 0.0 => format!("Rent\t{} a year", about(v)),
        _ => "Rent\tnone".to_string(),
    })
}

fn figures_rent(r: &Replay, k: usize, _: usize) -> Option<trend::Figures> {
    if r.rent.is_empty() {
        return None;
    }
    let nt = r.header.towns.len();
    let mut cells = vec![None; r.n];
    let mut sum = vec![(0.0f32, 0usize); nt];
    for c in (0..r.n).filter(|&c| land(r, c)) {
        let Some(v) = rent_year(r, k, c).filter(|&v| v > 0.0) else { continue };
        cells[c] = Some(v);
        if let Some(t) = market(r, k, c) {
            sum[t].0 += v;
            sum[t].1 += 1;
        }
    }
    Some(trend::Figures { cells, towns: sum.into_iter().map(|(s, n)| (n > 0).then(|| s / n as f32)).collect(), on_town_ground: false })
}

// ------------------------------------------------------------------ market areas

fn paint_areas(x: &Ctx) -> Wash {
    let (r, k) = (x.r, x.k);
    let mut cells = x.cells();
    let tint = area_tints(r, k);
    for c in x.lands() {
        x.put(&mut cells, c, rgb(market(r, k, c).map_or(BLANK, |t| AREAS[tint[t]])));
    }
    let n = markets(r, k).len();
    let legend = no_scale(
        format!("Market areas in {}", x.year()),
        format!("Each tint is the country that buys and sells in one town's market, and the lines are where one town's pull gives way to the next. {n} market{}.", if n == 1 { "" } else { "s" }),
    );
    wash_of(cells, Vec::new(), legend, 0.06, false)
}

fn said_areas(r: &Replay, k: usize, c: usize, _: usize, _: Option<&Month>) -> Option<String> {
    Some(match market(r, k, c) {
        Some(t) => {
            let n = (0..r.n).filter(|&d| land(r, d) && market(r, k, d) == Some(t)).count();
            format!("Market\t{} \u{00b7} {n} squares", town_name(r, t))
        }
        None => "Market\tnone".to_string(),
    })
}

// ------------------------------------------------------------------ reach

/// How far a square is from its market, in kilometres of flat open country:
/// the record's path cost counts one for a 2 km square of lowland with no road,
/// in quarters. None where there is no way to a market at all.
pub fn reach_km(r: &Replay, k: usize, c: usize) -> Option<f32> {
    r.dist.get(k * r.n + c).filter(|&&b| b < 255).map(|&b| b as f32 * 0.5)
}

fn sample_reach(r: &Replay, k: usize, _: usize) -> Option<Vec<f32>> {
    let v: Vec<f32> = (0..r.n).filter(|&c| land(r, c)).filter_map(|c| reach_km(r, k, c)).collect();
    (!v.is_empty()).then_some(v)
}

fn paint_reach(x: &Ctx) -> Wash {
    let (r, k) = (x.r, x.k);
    let mut cells = x.cells();
    let title = format!("The way to market in {}", x.year());
    let (Some(sc), false) = (x.scale(), r.dist.is_empty()) else {
        return wash_of(cells, Vec::new(), no_scale(title, "This record does not hold the way to market.".into()), 0.5, false);
    };
    for c in x.lands() {
        // land with no way to a market is as far as can be
        x.put(&mut cells, c, ramp(&SLATE, reach_km(r, k, c).map_or(1.0, |v| sc.at(v))));
    }
    let note = "How far each square is from the market it trades in, counted as kilometres of flat open country. Roads, rivers, the sea and railways shorten the way; hills and woods lengthen it.".into();
    wash_of(cells, Vec::new(), x.legend(title, note, &SLATE, &sc, Some("at the market")), 0.5, false)
}

fn said_reach(r: &Replay, k: usize, c: usize, _: usize, _: Option<&Month>) -> Option<String> {
    Some(match (reach_km(r, k, c), market(r, k, c)) {
        (Some(v), Some(t)) if v < 0.25 => format!("Way to market\t{}, here", town_name(r, t)),
        (Some(v), Some(t)) => format!("Way to market\t{} km to {}", if v < 10.0 { format!("{v:.1}") } else { format!("{v:.0}") }, town_name(r, t)),
        _ if r.dist.is_empty() => return None,
        _ => "Way to market\tnone".to_string(),
    })
}

// ------------------------------------------------------------------ prices and wages

/// The year's mean price of a good in a town, if it had one: the books' (`Holds::price`).
pub fn price(r: &Replay, k: usize, t: usize, good: usize) -> Option<f32> {
    r.holds.price(k, t, good, r.header.goods.len())
}

pub fn wage(r: &Replay, k: usize, t: usize) -> Option<f32> {
    r.town_wage.get(k * r.n_towns + t).copied().filter(|w| w.is_finite() && *w > 0.0)
}

/// Town `t`'s real income in year `k`: what a worker's household has to spend a head after house
/// rent, over the cost of a bare living at the town's prices, the year's mean. The number
/// `people::migration` weighs (the core's `State::y_ratio`), read and not reckoned.
pub fn living(r: &Replay, k: usize, t: usize) -> Option<f32> {
    r.town_living.get(k * r.n_towns + t).copied().filter(|v| v.is_finite() && *v > 0.0)
}

/// The region's real income in year `k`: its towns' weighted by their people.
pub fn living_region(r: &Replay, k: usize) -> Option<f32> {
    let (sum, n) = (0..r.n_towns).filter_map(|t| Some((living(r, k, t)?, people(r, k, 0, t)?))).fold((0.0f64, 0.0f64), |a, (v, p)| (a.0 + f64::from(v * p), a.1 + f64::from(p)));
    (n > 0.0).then(|| (sum / n) as f32)
}

/// Whether people follow real income in year `k`, or (after `CityParams::from`) wages and new
/// jobs (`city::pull`).
pub fn income_draws(r: &Replay, k: usize) -> bool {
    i64::from(r.y0) + k as i64 <= isostate_core::city::CityParams::default().from
}

/// Why people move, in the year on the clock.
pub fn why_move(r: &Replay, k: usize) -> &'static str {
    if income_draws(r, k) { "People move toward towns where it is higher, sooner to near ones." } else { "Since 1900 people follow wages and new jobs instead." }
}

fn sample_price(r: &Replay, k: usize, which: usize) -> Option<Vec<f32>> {
    if !made(r, k, which, None) {
        return None;
    }
    let v: Vec<f32> = markets(r, k).into_iter().filter_map(|t| price(r, k, t, which)).collect();
    (!v.is_empty()).then_some(v)
}

fn sample_wages(r: &Replay, k: usize, _: usize) -> Option<Vec<f32>> {
    let v: Vec<f32> = markets(r, k).into_iter().filter_map(|t| wage(r, k, t)).collect();
    (!v.is_empty()).then_some(v)
}

fn paint_price(x: &Ctx) -> Wash {
    prices_or_wages(x, true)
}

fn paint_wages(x: &Ctx) -> Wash {
    prices_or_wages(x, false)
}

fn prices_or_wages(x: &Ctx, is_price: bool) -> Wash {
    let (r, k, month) = (x.r, x.k, x.month);
    let mut cells = x.cells();
    let good = x.which;
    let label = r.header.goods.get(good).map_or("goods".to_string(), |g| g.label.to_lowercase());
    let value = |t: usize| match month {
        Some(m) => if is_price { m.months.price(m.t, t, good) } else { m.months.wage(m.t, t) }.filter(|v| v.is_finite() && *v > 0.0),
        None => if is_price { price(r, k, t, good) } else { wage(r, k, t) },
    };
    let when = month.map_or(format!("{}", x.year()), |m| m.label.clone());
    let title = if is_price { format!("The price of {label} in {when}") } else { format!("Wages in {when}") };
    // a good no works has made yet has prices in the record that nothing was sold at: no map of those
    let unmade = is_price && !made(r, k, good, month);
    // the cheapest and the dearest market, named in the note
    let towns: Vec<(usize, f32)> = if unmade { Vec::new() } else { markets(r, k).into_iter().filter_map(|t| value(t).map(|v| (t, v))).collect() };
    let lo = towns.iter().copied().min_by(|a, b| a.1.total_cmp(&b.1));
    let hi = towns.iter().copied().max_by(|a, b| a.1.total_cmp(&b.1));
    let (Some(lo), Some(hi), Some(sc)) = (lo, hi, x.scale()) else {
        x.blank(&mut cells);
        let note = if !is_price {
            "This record does not hold the towns' wages.".to_string()
        } else if unmade {
            format!("No {label} has been made in the region by {when}, so no market has a price for it.")
        } else if r.holds.price.is_empty() {
            "This record does not hold the towns' prices.".to_string()
        } else {
            format!("No market has a price for {label} in {when}.")
        };
        return wash_of(cells, Vec::new(), no_scale(title, note), 0.06, false);
    };
    let stops = if is_price { &MADDER } else { &MULBERRY };
    for c in x.lands() {
        x.put(&mut cells, c, market(r, k, c).and_then(value).map_or(rgb(BLANK), |v| ramp(stops, sc.at(v))));
    }
    let lead = match (is_price, month.is_some()) {
        (true, false) => "Each square takes the price in the market it trades in, the year's average. Carriage to and from the market is not counted.",
        (true, true) => "Each square takes the price in the market it trades in, as it stood at the month's end. Carriage to and from the market is not counted.",
        (false, false) => "What a month's work pays in each town, the year's average, shown across the town's market area.",
        (false, true) => "What the month's work paid in each town, shown across the town's market area.",
    };
    let note = if lo.0 == hi.0 {
        format!("{lead} {} at {}.", coin(lo.1), town_name(r, lo.0))
    } else if is_price {
        format!("{lead} The cheapest market is {} at {}, the dearest {} at {}.", town_name(r, lo.0), coin(lo.1), town_name(r, hi.0), coin(hi.1))
    } else {
        format!("{lead} The lowest pay is at {}, {}, the highest at {}, {}.", town_name(r, lo.0), coin(lo.1), town_name(r, hi.0), coin(hi.1))
    };
    wash_of(cells, Vec::new(), x.legend(title, note, stops, &sc, x.lowest(&sc, lo.1, coin(lo.1)).as_deref()), 0.06, false)
}

fn said_price(r: &Replay, k: usize, c: usize, good: usize, month: Option<&Month>) -> Option<String> {
    let g = r.header.goods.get(good)?;
    let town = market(r, k, c);
    let of = |t: usize| match month {
        Some(m) => m.months.price(m.t, t, good).filter(|p| p.is_finite() && *p > 0.0),
        None => price(r, k, t, good),
    };
    let term = month.map_or_else(|| format!("Price of {}", g.label.to_lowercase()), |m| format!("Price of {}, {}", g.label.to_lowercase(), m.label));
    if !made(r, k, good, month) {
        return Some(format!("{term}\tnot made yet"));
    }
    Some(match town.map(|t| (t, of(t))) {
        Some((t, Some(p))) => format!("{term}\t{} at {}", coin(p), town_name(r, t)),
        Some((t, None)) => format!("{term}\tnone at {}", town_name(r, t)),
        None => format!("{term}\tno market"),
    })
}

fn said_wages(r: &Replay, k: usize, c: usize, _: usize, month: Option<&Month>) -> Option<String> {
    let of = |t: usize| match month {
        Some(m) => m.months.wage(m.t, t).filter(|w| w.is_finite() && *w > 0.0),
        None => wage(r, k, t),
    };
    let (t, w) = market(r, k, c).and_then(|t| of(t).map(|w| (t, w)))?;
    Some(match month {
        Some(m) => format!("Wage, {}\t{} a month at {}", m.label, coin(w), town_name(r, t)),
        None => format!("Wage\t{} a month at {}", coin(w), town_name(r, t)),
    })
}

fn towns_figures(r: &Replay, k: usize, of: impl Fn(usize) -> Option<f32>) -> trend::Figures {
    let mut towns = vec![None; r.header.towns.len()];
    for t in markets(r, k) {
        towns[t] = of(t);
    }
    trend::Figures { cells: Vec::new(), towns, on_town_ground: false }
}

fn figures_price(r: &Replay, k: usize, which: usize) -> Option<trend::Figures> {
    (!r.holds.price.is_empty() && made(r, k, which, None)).then(|| towns_figures(r, k, |t| price(r, k, t, which)))
}

fn figures_wages(r: &Replay, k: usize, _: usize) -> Option<trend::Figures> {
    (!r.town_wage.is_empty()).then(|| towns_figures(r, k, |t| wage(r, k, t)))
}

// ------------------------------------------------------------------ the reckoning

/// The four parts of a reckoned price, as the goods screen and the notes name them.
pub const PARTS: [&str; 4] = ["hours", "ground", "waiting", "carriage"];

/// Where a reckoned price comes from, in words: a way of making or a town.
pub fn cost_from(r: &Replay, code: i32) -> String {
    let (nm, ns) = (r.header.methods.len(), r.holds.sectors.len());
    match isostate_core::reckoning::Source::of_code(code.max(0) as u32, nm, ns) {
        isostate_core::reckoning::Source::Method(m) => r.header.methods.get(m).map_or("works".into(), |m| m.label.to_lowercase()),
        isostate_core::reckoning::Source::Sector(s) => r.holds.sectors.get(s).map_or("the land".into(), |s| s.label.to_lowercase()),
        isostate_core::reckoning::Source::Town(t) => format!("brought from {}", town_name(r, t)),
        isostate_core::reckoning::Source::None => "nowhere".into(),
    }
}

fn sample_cost(r: &Replay, k: usize, which: usize) -> Option<Vec<f32>> {
    let ng = r.header.goods.len();
    let v: Vec<f32> = markets(r, k).into_iter().filter_map(|t| r.holds.reckoned(k, t, which, ng)).collect();
    (!v.is_empty()).then_some(v)
}

/// The gaps' figures, each with its mirror, so that the scale stands evenly about nothing.
fn sample_gap(r: &Replay, k: usize, which: usize) -> Option<Vec<f32>> {
    let ng = r.header.goods.len();
    let v: Vec<f32> = markets(r, k).into_iter().filter_map(|t| r.holds.gap(k, t, which, ng)).flat_map(|g| [100.0 * g, -100.0 * g]).collect();
    (!v.is_empty()).then_some(v)
}

fn figures_cost(r: &Replay, k: usize, which: usize) -> Option<trend::Figures> {
    let ng = r.header.goods.len();
    (!r.holds.reckoned.is_empty()).then(|| towns_figures(r, k, |t| r.holds.reckoned(k, t, which, ng)))
}

fn paint_cost(x: &Ctx) -> Wash {
    cost_or_gap(x, false)
}

fn paint_gap(x: &Ctx) -> Wash {
    cost_or_gap(x, true)
}

fn cost_or_gap(x: &Ctx, gap: bool) -> Wash {
    let (r, k) = (x.r, x.k);
    let ng = r.header.goods.len();
    let mut cells = x.cells();
    let good = x.which;
    let label = r.header.goods.get(good).map_or("goods".to_string(), |g| g.label.to_lowercase());
    let value = |t: usize| if gap { r.holds.gap(k, t, good, ng).map(|v| 100.0 * v) } else { r.holds.reckoned(k, t, good, ng) };
    let title = if gap { format!("The price of {label} over its cost floor in {}", x.year()) } else { format!("The cost floor of {label} in {}", x.year()) };
    let towns: Vec<(usize, f32)> = markets(r, k).into_iter().filter_map(|t| value(t).map(|v| (t, v))).collect();
    let lo = towns.iter().copied().min_by(|a, b| a.1.total_cmp(&b.1));
    let hi = towns.iter().copied().max_by(|a, b| a.1.total_cmp(&b.1));
    let (Some(lo), Some(hi), Some(sc)) = (lo, hi, x.scale()) else {
        x.blank(&mut cells);
        let note = if r.holds.reckoned.is_empty() {
            "This record does not hold the reckoning of what goods cost to make.".to_string()
        } else {
            format!("No town could make or bring {label} in {}.", x.year())
        };
        return wash_of(cells, Vec::new(), no_scale(title, note), 0.06, false);
    };
    for c in x.lands() {
        let tint = market(r, k, c).and_then(value).map_or(rgb(BLANK), |v| if gap { diverge(sc.at(v)) } else { ramp(&MADDER, sc.at(v)) });
        x.put(&mut cells, c, tint);
    }
    let words = |v: f32| if gap { (MEASURES[M::GAP.0 as usize].tick)(v) } else { coin(v) };
    let lead = if gap {
        "Each market area takes its town's price of the year over the good's cost floor there, less one: blue where it sells for more, red where it sells for less. Firms pay market prices for materials, so a gap is not all profit."
    } else {
        "Each market area takes the least a unit could cost its town: made by the least costly way the town knows, every material at its own cost floor, with 12% a year on the equipment, or brought from the town where it costs least. Firms pay market prices for materials, which can be more."
    };
    let note = if lo.0 == hi.0 {
        format!("{lead} {} at {}.", words(lo.1), town_name(r, lo.0))
    } else if gap {
        format!("{lead} Lowest at {}, {}; highest at {}, {}.", town_name(r, lo.0), words(lo.1), town_name(r, hi.0), words(hi.1))
    } else {
        format!("{lead} Lowest at {}, {}; highest at {}, {}.", town_name(r, lo.0), words(lo.1), town_name(r, hi.0), words(hi.1))
    };
    let mut legend = x.legend(title, note, &MADDER, &sc, x.lowest(&sc, lo.1, words(lo.1)).as_deref());
    if gap {
        legend.ramp = (0..24).map(|i| diverge(i as f32 / 23.0)).collect();
    }
    wash_of(cells, Vec::new(), legend, 0.06, false)
}

fn said_cost(r: &Replay, k: usize, c: usize, good: usize, _: Option<&Month>) -> Option<String> {
    let g = r.header.goods.get(good)?;
    let ng = r.header.goods.len();
    let term = format!("Cost floor of {}", g.label.to_lowercase());
    let t = market(r, k, c)?;
    Some(match r.holds.reckoned_parts(k, t, good, ng) {
        Some((parts, from)) => {
            let p = r.holds.reckoned(k, t, good, ng).unwrap_or(f32::NAN);
            let shares: Vec<String> = PARTS.iter().zip(parts).map(|(n, s)| format!("{n} {:.0}%", 100.0 * s)).collect();
            format!("{term}\t{} at {}, {}; {}", coin(p), town_name(r, t), cost_from(r, from), shares.join(", "))
        }
        None => format!("{term}\tnone at {}", town_name(r, t)),
    })
}

fn said_gap(r: &Replay, k: usize, c: usize, good: usize, _: Option<&Month>) -> Option<String> {
    let g = r.header.goods.get(good)?;
    let ng = r.header.goods.len();
    let t = market(r, k, c)?;
    let term = format!("Price of {} over floor", g.label.to_lowercase());
    Some(match (r.holds.price(k, t, good, ng), r.holds.reckoned(k, t, good, ng)) {
        (Some(p), Some(q)) => format!("{term}\t{:+.0}% at {}: {} against {}", 100.0 * (p / q - 1.0), town_name(r, t), coin(p), coin(q)),
        _ => format!("{term}\tnone at {}", town_name(r, t)),
    })
}

// ------------------------------------------------------------------ output

fn sample_made(r: &Replay, k: usize, which: usize) -> Option<Vec<f32>> {
    let m = made_map(r, k, which)?;
    let v: Vec<f32> = if m.by_land { m.cells.into_iter().filter(|&v| v > 0.0).collect() } else { m.towns.into_iter().filter(|&v| v > 0.0).collect() };
    (!v.is_empty()).then_some(v)
}

fn paint_made(x: &Ctx) -> Wash {
    let (r, k) = (x.r, x.k);
    let mut cells = x.cells();
    let good = x.which;
    let year = x.year();
    let label = r.header.goods.get(good).map_or("goods".to_string(), |g| g.label.to_lowercase());
    // (services, chemicals and electricals are many things)
    let title = format!("Where {label} {} made in {year}", if label.ends_with('s') { "were" } else { "was" });
    let Some(m) = made_map(r, k, good) else {
        x.blank(&mut cells);
        return wash_of(cells, Vec::new(), no_scale(title, "This record does not keep what each town makes: the books of account, which hold it, are kept under the game's rules.".into()), 0.06, false);
    };
    let (Some(sc), true) = (x.scale(), m.total > 0.0) else {
        x.blank(&mut cells);
        return wash_of(cells, Vec::new(), no_scale(title, format!("Nobody made any {label} in the region in {year}.")), 0.06, false);
    };
    for c in x.lands() {
        let v = m.cells[c];
        x.put(&mut cells, c, if v > 0.0 { ramp(&OCHRE, sc.at(v)) } else { rgb(BLANK) });
    }
    let top = (0..m.towns.len()).max_by(|&a, &b| m.towns[a].total_cmp(&m.towns[b]));
    let most = top.map_or(String::new(), |t| format!(" Most was made at {}, {}.", town_name(r, t), amount(m.towns[t])));
    let making = m.towns.iter().filter(|&&v| v > 0.0).count();
    // a good of the works lies on its town's built ground
    let under = if m.from_workings || m.by_land { Vec::new() } else { lie_built(r, &cells, |c| if m.cells[c] > 0.0 { Lie::Built } else { Lie::Land }, Under::Blank) };
    let note = if m.from_workings {
        format!("What each working raised in the year, at its pit head, in the good's own units. {} made in the region, by {making} town{}.{most}", amount(m.total), if making == 1 { "" } else { "s" })
    } else if m.by_land && r.holds.sectors.iter().any(|a| a.good == good && r.holds.sectors.iter().any(|b| b.class == a.class && b.good != good)) {
        format!("The map groups hay meadows and grazing land together. Each town's output is spread across its pasture by area and fertility. {} made in the region.{most}", amount(m.total))
    } else if m.by_land {
        format!("What each square grew or felled in the year, in the good's own units: each town's figure shared among the squares of its market by how much of each is given to it and how rich its ground is. {} made in the region.{most}", amount(m.total))
    } else {
        format!("What each town's works made in the year, in the good's own units, laid over the town's own ground. {} made in the region, in {making} town{}.{most}", amount(m.total), if making == 1 { "" } else { "s" })
    };
    wash_of(cells, under, x.legend(title, note, &OCHRE, &sc, None), 0.06, false)
}

fn said_made(r: &Replay, k: usize, c: usize, good: usize, _: Option<&Month>) -> Option<String> {
    let g = r.header.goods.get(good)?;
    let term = format!("Output of {}", g.label.to_lowercase());
    let m = made_map(r, k, good)?;
    Some(match (m.by_land, market(r, k, c)) {
        (true, _) if m.cells[c] > 0.0 => format!("{term}\t{}{}", amount(m.cells[c]), if m.from_workings { " at the pit head" } else { "" }),
        (true, Some(t)) => format!("{term}\tnone here \u{00b7} {} {}", town_name(r, t), amount(m.towns.get(t).copied().unwrap_or(0.0))),
        (false, Some(t)) => format!("{term}\t{} at {}", amount(m.towns.get(t).copied().unwrap_or(0.0)), town_name(r, t)),
        (_, None) => format!("{term}\tnone"),
    })
}

fn figures_made(r: &Replay, k: usize, which: usize) -> Option<trend::Figures> {
    let m = made_map(r, k, which)?;
    let mut towns: Vec<Option<f32>> = m.towns.iter().map(|&v| Some(v)).collect();
    towns.resize(r.header.towns.len(), None);
    let cells = if m.by_land { m.cells.into_iter().map(Some).collect() } else { Vec::new() };
    // a good of the works is each town's over its own ground, as the plain view lays it
    Some(trend::Figures { cells, towns, on_town_ground: true })
}

// ------------------------------------------------------------------ town ground

fn sample_growth(r: &Replay, k: usize, _: usize) -> Option<Vec<f32>> {
    let v: Vec<f32> = (0..r.n).filter(|&c| land(r, c)).filter_map(|c| r.joined(k, c)).map(|y| y as f32).collect();
    (!v.is_empty()).then_some(v)
}

fn sample_residents(r: &Replay, k: usize, _: usize) -> Option<Vec<f32>> {
    let v: Vec<f32> = (0..r.n).filter(|&c| land(r, c) && r.joined(k, c).is_some()).map(|c| r.residents(k, c)).filter(|&v| v > 0.0).collect();
    (!v.is_empty()).then_some(v)
}

fn paint_growth(x: &Ctx) -> Wash {
    town_ground_wash(x, true)
}

fn paint_residents(x: &Ctx) -> Wash {
    town_ground_wash(x, false)
}

/// (task A) the two views of town ground that is kept (docs/rules/towns.md)
fn town_ground_wash(x: &Ctx, growth: bool) -> Wash {
    let (r, k, scaling) = (x.r, x.k, x.scaling);
    let year = x.year();
    let mut cells = x.cells();
    let title = if growth { format!("Town ground in {year}, by when it joined") } else { format!("Residents of town ground in {year}") };
    if !r.kept() {
        // (the land is left blank, each square with its market, as on any other view)
        x.blank(&mut cells);
        return wash_of(cells, Vec::new(), no_scale(title, "This record does not hold the towns' ground: under its rules a town does not keep the ground it builds on.".into()), 0.06, false);
    }
    // the whole run of when ground joined is its own scale, the same in every year, so a
    // square keeps its tint for as long as its figure stands: from the oldest ground the
    // record dates to the run's last year. Residents go by ratio, as rent does: for most of
    // the century the towns' ground holds 400 to 700, and on an even scale it was all one pale tint
    let last = r.y0 + r.ny as i32 - 1;
    let sc = if growth && scaling.range == Range::Whole {
        Scale { lo: OLDEST_GROUND, hi: last as f32, log: false }
    } else if let Some(sc) = x.scale() {
        sc
    } else {
        x.blank(&mut cells);
        return wash_of(cells, Vec::new(), no_scale(title, "No square is town ground this year.".into()), 0.06, false);
    };
    let stops = if growth { &BRICK } else { &INDIGO };
    let (mut squares, mut people) = (0usize, 0.0f32);
    for c in x.lands() {
        let tint = r.joined(k, c).map(|y| {
            squares += 1;
            people += r.residents(k, c);
            ramp(stops, sc.at(if growth { y as f32 } else { r.residents(k, c) }))
        });
        x.put(&mut cells, c, tint.unwrap_or(rgb(BLANK)));
    }
    let under = lie_built(r, &cells, |c| if r.joined(k, c).is_some() { Lie::Built } else { Lie::Land }, Under::Blank);
    let s = if squares == 1 { "" } else { "s" };
    let note = if growth {
        format!("When each square of town ground joined its town. A town keeps the ground it builds on and grows outward from it, so its oldest ground is its middle. {squares} square{s} of town ground.")
    } else {
        format!("The people living on each square of town ground. Ground holds 300 people the year it joins its town and fills as it ages. {} people on {squares} square{s}.", ui::thousands(people))
    };
    let pinned = (growth && scaling.range == Range::Whole).then_some("and before");
    let mut l = x.legend(title, note, stops, &sc, pinned);
    if growth && scaling.range == Range::Whole {
        l.high = format!("{last}");
    }
    wash_of(cells, under, l, 0.06, false)
}

fn said_growth(r: &Replay, k: usize, c: usize, _: usize, _: Option<&Month>) -> Option<String> {
    if !r.kept() {
        return None;
    }
    Some(match (r.joined(k, c), market(r, k, c)) {
        (Some(y), Some(t)) if y < r.y0 => format!("Town ground\t{} since about {y}", town_name(r, t)),
        (Some(y), Some(t)) => format!("Town ground\t{} since {y}", town_name(r, t)),
        (Some(y), None) => format!("Town ground\tsince {y}"),
        (None, _) => "Town ground\tnone".to_string(),
    })
}

fn said_residents(r: &Replay, k: usize, c: usize, _: usize, _: Option<&Month>) -> Option<String> {
    if !r.kept() {
        return None;
    }
    Some(match r.joined(k, c) {
        Some(_) => format!("Residents\tabout {}", ui::thousands(r.residents(k, c))),
        None => "Residents\tnone".to_string(),
    })
}

fn figures_residents(r: &Replay, k: usize, _: usize) -> Option<trend::Figures> {
    if !r.kept() {
        return None;
    }
    let mut cells = vec![None; r.n];
    let mut towns = vec![0.0f32; r.header.towns.len()];
    for c in (0..r.n).filter(|&c| land(r, c) && r.joined(k, c).is_some()) {
        let v = r.residents(k, c);
        if v > 0.0 {
            cells[c] = Some(v);
            if let Some(t) = market(r, k, c) {
                towns[t] += v;
            }
        }
    }
    Some(trend::Figures { cells, towns: towns.into_iter().map(Some).collect(), on_town_ground: false })
}

// ------------------------------------------------------------------ what the ground holds

fn sample_deposits(r: &Replay, k: usize, which: usize) -> Option<Vec<f32>> {
    let v: Vec<f32> = ground_map(r, k, which)?.cells.into_iter().filter(|&v| v > 0.0).collect();
    (!v.is_empty()).then_some(v)
}

fn paint_deposits(x: &Ctx) -> Wash {
    let (r, k) = (x.r, x.k);
    let mut cells = x.cells();
    let year = x.year();
    let i = x.which.min(KINDS.len() - 1);
    let kd = &KINDS[i];
    let title = match kd.word {
        "timber" => format!("Standing timber in {year}"),
        "soil" => format!("The soil in {year}"),
        "grazing" => format!("The grazing in {year}"),
        "fish" => format!("Fish in the water in {year}"),
        _ if isostate_core::world::is_crop(kd.field) => format!("Ground for {} in {year}", kd.label.to_lowercase()),
        _ => format!("{} in the ground in {year}", kd.label),
    };
    let Some(g) = ground_map(r, k, i) else {
        x.blank(&mut cells);
        return wash_of(cells, Vec::new(), with_missing(no_scale(title, "This record does not hold what the ground holds.".into()), x.r), 0.5, false);
    };
    let Some(sc) = x.scale() else {
        x.blank(&mut cells);
        return wash_of(cells, Vec::new(), with_missing(no_scale(title, format!("There is no {} anywhere in the region.", kd.label.to_lowercase())), x.r), 0.5, false);
    };
    let is_deposit = replay::DEPOSIT_FIELDS.contains(&kd.field);
    for c in x.lands() {
        let v = g.cells[c];
        let col = if v > 0.0 { ramp(&kd.stops, sc.at(v)) } else { rgb(BLANK) };
        // the squares that have been worked are a region of their own, ruled round in ink
        let reg = if is_deposit { if g.worked[c] { 2 } else { 1 } } else { x.region(c) };
        cells[c * 4..c * 4 + 4].copy_from_slice(&[col[0], col[1], col[2], reg]);
    }
    let lname = kd.label.to_lowercase();
    let note = match (kd.word, is_deposit) {
        ("timber", _) if g.standing => "The timber standing on each square as the year ends, on the scale the ground's richness is kept in: 1 is as thick a wood as the richest ground could carry.".to_string(),
        ("timber", _) => "How much timber each square could carry, as much of it as is wood: this record does not keep the timber standing.".to_string(),
        ("soil", _) => "How fertile each square's soil is, on the scale the ground's richness is kept in, 1 the richest there could be.".to_string(),
        ("grazing", _) => "How good each square's grazing is, on the scale the ground's richness is kept in, 1 the best there could be.".to_string(),
        (_, true) => match g.share_left {
            // GROUND-BRUSH: with the hand's strokes it is no longer only what is left
            Some(s) if g.by_hand => format!("How rich the {lname} under each square is now: the richness the hands would meet there, which falls as it is worked, with what the hand has laid down or taken away. The squares ruled round in ink have been worked. With the hand's strokes, the ground holds {:.0}% of the {lname} the region began with.", s * 100.0),
            Some(s) => format!("How rich the {lname} under each square is now: the richness the hands would meet there, which falls as it is worked. The squares ruled round in ink have been worked. Of the {lname} the region began with, {:.0}% is left.", s * 100.0),
            None => format!("How rich the {lname} under each square was when the game began: this record does not keep what has been worked out of it."),
        },
        _ => String::new(),
    };
    wash_of(cells, Vec::new(), with_missing(x.legend(title, note, &kd.stops, &sc, Some("none")), x.r), 0.5, is_deposit)
}

fn said_deposits(r: &Replay, k: usize, c: usize, which: usize, _: Option<&Month>) -> Option<String> {
    let i = which.min(KINDS.len() - 1);
    let g = ground_map(r, k, i)?;
    let first = r.holds.field(KINDS[i].field).map(|f| f[c] as f32 / 255.0);
    let name = KINDS[i].label;
    // (on the scale of the richest ground, from 0 to 1)
    let pct = |v: f32| format!("{:.0}%", v * 100.0);
    Some(match KINDS[i].word {
        "timber" if g.standing => format!("{name}\t{} of the richest", pct(g.cells[c])),
        "timber" => format!("{name}\tcould carry {} of the richest", pct(g.cells[c])),
        _ if g.cells[c] <= 0.0 && first.is_none_or(|f| f <= 0.0) => format!("{name}\tnone"),
        _ if g.worked[c] => format!("{name}\t{} of the richest, {} at the start, worked", pct(g.cells[c]), pct(first.unwrap_or(0.0))),
        _ => format!("{name}\t{} of the richest", pct(g.cells[c])),
    })
}

// ------------------------------------------------------------------ traffic

fn sample_traffic(r: &Replay, k: usize, _: usize) -> Option<Vec<f32>> {
    if !r.traffic.kept() || k >= r.filled.min(r.ny) {
        return None;
    }
    let t = &r.traffic;
    let v: Vec<f32> = (0..r.n * 4).map(|l| t.weight(r.n, k, l / 4, l % 4)).filter(|&v| v > 0.0).collect();
    (!v.is_empty()).then_some(v)
}

/// The traffic's legend, and the land as plain paper, so that the ribbons laid over it (`traffic.rs`) read.
fn paint_traffic(x: &Ctx) -> Wash {
    let (r, k) = (x.r, x.k);
    let mut cells = x.cells();
    let title = format!("What the ways carried in {}", x.year());
    for c in x.lands() {
        x.put(&mut cells, c, rgb(TRAFFIC_PAPER));
    }
    if !r.traffic.kept() {
        return wash_of(cells, Vec::new(), no_scale(title, "This record does not keep what the ways carry: the traffic is kept under the game's rules from 25 November 2026.".into()), 0.5, false);
    }
    let Some(sc) = x.scale() else {
        return wash_of(cells, Vec::new(), no_scale(title, format!("Nothing was carried over the ways in {}.", x.year())), 0.5, false);
    };
    let t = &r.traffic;
    // what each way carried, weight times length, and the busiest link
    let (mut by, mut top) = ([0.0f64; 4], (0.0f32, 0usize, 0usize));
    for c in 0..r.n {
        for s in 0..4 {
            let w = t.weight(r.n, k, c, s);
            if w > 0.0 {
                by[t.mode(r.n, k, c, s) as usize & 3] += w as f64 * isostate_core::traffic::slot_len(s);
                if w > top.0 {
                    top = (w, c, s);
                }
            }
        }
    }
    let all: f64 = by.iter().sum();
    // the lorry (the core's docs/rules/tasks.md, "The lorry"): the record's two bits of mode say
    // only "by road", so the year's share of the carting's hauling done by lorry,
    // which a run with the lorry keeps as a series, says how much of that was lorries
    let lorries = crate::replay::annual(r, "lorry_share", k).filter(|v| v.is_finite() && *v >= 0.005);
    let words = if lorries.is_some() { ["by road", "by boat", "by rail", "by sea"] } else { ["by cart", "by boat", "by rail", "by sea"] };
    let mut shares: Vec<(f64, &str)> = by.iter().zip(words).map(|(&v, w)| (v / all.max(1e-9), w)).filter(|s| s.0 >= 0.005).collect();
    shares.sort_by(|a, b| b.0.total_cmp(&a.0));
    let shares: Vec<String> = shares.iter().map(|(v, w)| format!("{:.0}% {w}", v * 100.0)).collect();
    let busiest = match market(r, k, top.1) {
        Some(town) => format!(" The busiest way, near {}, carried {} {}.", town_name(r, town), amount(top.0), words[t.mode(r.n, k, top.1, top.2) as usize & 3]),
        None => format!(" The busiest way carried {} {}.", amount(top.0), words[t.mode(r.n, k, top.1, top.2) as usize & 3]),
    };
    let (brown, by_lorry) = match lorries {
        Some(v) => ("brown by road, cart or lorry", format!(" By road, lorries did {:.0}% of the carting's hauling this year, and carts and horses the rest.", v * 100.0)),
        None => ("brown by cart", String::new()),
    };
    let note = format!(
        "Each way between two squares is drawn as wide as the weight carried over it in the year, both ways together, in the goods' units: {brown}, blue by river or canal, black by rail, pale blue by sea. Of the weight carried, times how far: {}.{by_lorry}{busiest}",
        shares.join(", ")
    );
    wash_of(cells, Vec::new(), x.legend(title, note, &TRAFFIC_INK, &sc, None), 0.5, false)
}

fn said_traffic(r: &Replay, k: usize, c: usize, _: usize, _: Option<&Month>) -> Option<String> {
    let t = &r.traffic;
    if !t.kept() {
        return None;
    }
    // the square's eight ways: its own four links and its neighbours' four that end here
    let dirs = ["east", "south", "south-east", "south-west"];
    let back = ["west", "north", "north-west", "north-east"];
    let words = ["by cart", "by boat", "by rail", "by sea"];
    let mut ways: Vec<(f32, &str, u8)> = Vec::new();
    for s in 0..4 {
        ways.push((t.weight(r.n, k, c, s), dirs[s], t.mode(r.n, k, c, s)));
        let (dx, dy) = isostate_core::traffic::SLOTS[s];
        let (x, y) = ((c % r.w) as isize - dx, (c / r.w) as isize - dy);
        if x >= 0 && y >= 0 && (x as usize) < r.w && (y as usize) < r.h {
            let o = y as usize * r.w + x as usize;
            ways.push((t.weight(r.n, k, o, s), back[s], t.mode(r.n, k, o, s)));
        }
    }
    ways.retain(|w| w.0 > 0.0);
    ways.sort_by(|a, b| b.0.total_cmp(&a.0));
    Some(match ways.first() {
        None => "Traffic\tnone".to_string(),
        Some(&(w, d, m)) => {
            let more = ways.get(1).map_or(String::new(), |&(w2, d2, m2)| format!("\nNext way, {d2}\t{} {}", amount(w2), words[m2 as usize & 3]));
            format!("Busiest way, {d}\t{} {}{more}", amount(w), words[m as usize & 3])
        }
    })
}

// ------------------------------------------------------------------ workers on the land

/// A square of the grid, in km².
pub const SQUARE_KM2: f32 = (isostate_core::crossings::CELL_M / 1000.0) * (isostate_core::crossings::CELL_M / 1000.0);

/// The workers on a square's land as the year ends, for each km² of it. None
/// where the record does not keep them (a record made before 4 December 2026).
pub fn workers_km2(r: &Replay, k: usize, c: usize) -> Option<f32> {
    r.holds.hands(k, r.n, c).map(|h| h / SQUARE_KM2)
}

fn sample_workers(r: &Replay, k: usize, _: usize) -> Option<Vec<f32>> {
    let v: Vec<f32> = (0..r.n).filter(|&c| land(r, c)).filter_map(|c| workers_km2(r, k, c)).filter(|&v| v > 0.0).collect();
    (!v.is_empty()).then_some(v)
}

fn paint_workers(x: &Ctx) -> Wash {
    let (r, k) = (x.r, x.k);
    let mut cells = x.cells();
    let title = format!("Workers on the land in {}", x.year());
    let Some(sc) = x.scale().filter(|_| !r.holds.hands.is_empty()) else {
        x.blank(&mut cells);
        return wash_of(cells, Vec::new(), no_scale(title, "This record does not keep the workers on the land.".into()), 0.5, false);
    };
    let mut all = 0.0f32;
    for c in x.lands() {
        let v = workers_km2(r, k, c).unwrap_or(0.0);
        all += v * SQUARE_KM2;
        x.put(&mut cells, c, if v > 0.0 { ramp(&DUSK, sc.at(v)) } else { rgb(BLANK) });
    }
    let note = format!("The workers on each square's farms, woods and pits as the year ends, for each square kilometre. {} in the region.", ui::thousands(all));
    wash_of(cells, Vec::new(), x.legend(title, note, &DUSK, &sc, Some("none")), 0.5, false)
}

fn said_workers(r: &Replay, k: usize, c: usize, _: usize, _: Option<&Month>) -> Option<String> {
    let v = workers_km2(r, k, c)?;
    Some(if v > 0.0 { format!("Workers on the land\t{} /km\u{00b2}", if v < 10.0 { format!("{v:.1}") } else { format!("{v:.0}") }) } else { "Workers on the land\tnone".to_string() })
}

// ------------------------------------------------------------------ the readers of squares

fn grid_of(r: &Replay, f: impl Fn(usize) -> Option<f32>) -> Vec<f32> {
    (0..r.n).map(|c| if land(r, c) { f(c).unwrap_or(f32::NAN) } else { f32::NAN }).collect()
}

fn grid_rent(r: &Replay, k: usize, _: usize) -> Option<Vec<f32>> {
    (!r.rent.is_empty()).then(|| grid_of(r, |c| rent_year(r, k, c)))
}

fn grid_reach(r: &Replay, k: usize, _: usize) -> Option<Vec<f32>> {
    (!r.dist.is_empty()).then(|| grid_of(r, |c| reach_km(r, k, c)))
}

fn grid_workers(r: &Replay, k: usize, _: usize) -> Option<Vec<f32>> {
    (!r.holds.hands.is_empty()).then(|| grid_of(r, |c| workers_km2(r, k, c)))
}

// ------------------------------------------------------------------ people

/// The people of a town and its district at the end of year `k`, where the town stands.
pub fn people(r: &Replay, k: usize, _: usize, t: usize) -> Option<f32> {
    let active = r.town_active.get(k * r.n_towns + t).is_some_and(|&a| a > 0);
    r.town_pop.get(k * r.n_towns + t).copied().filter(|v| active && v.is_finite() && *v > 0.0)
}

fn sample_people(r: &Replay, k: usize, _: usize) -> Option<Vec<f32>> {
    let v: Vec<f32> = (0..r.n_towns).filter_map(|t| people(r, k, 0, t)).collect();
    (!v.is_empty()).then_some(v)
}

/// People are a total of towns, drawn as discs: as a Colour they leave the land alone and say so.
fn paint_people(x: &Ctx) -> Wash {
    let mut cells = x.cells();
    x.blank(&mut cells);
    let all: f32 = (0..x.r.n_towns).filter_map(|t| people(x.r, x.k, 0, t)).sum();
    let note = format!("The people of each town and its district, as discs sized by their number. {} in the region.", ui::thousands(all));
    wash_of(cells, Vec::new(), no_scale(format!("People in {}", x.year()), note), 0.06, false)
}

fn said_people(r: &Replay, k: usize, c: usize, _: usize, _: Option<&Month>) -> Option<String> {
    let t = market(r, k, c)?;
    Some(format!("People\t{} at {}", ui::thousands(people(r, k, 0, t)?), town_name(r, t)))
}

// ------------------------------------------------------------------ the numbers of a town's page, and rates of totals

/// The people of a town's own built ground at the end of year `k`, where the town stands.
pub fn urban(r: &Replay, k: usize, _: usize, t: usize) -> Option<f32> {
    let active = r.town_active.get(k * r.n_towns + t).is_some_and(|&a| a > 0);
    r.town_urban.get(k * r.n_towns + t).copied().filter(|v| active && v.is_finite() && *v > 0.0)
}

/// How many of the methods known anywhere in the region town `t` knows in year `k`.
pub fn methods(r: &Replay, k: usize, _: usize, t: usize) -> Option<f32> {
    crate::goods_card::methods_count(r, k, t).map(|(here, _)| here as f32).filter(|_| r.town_active.get(k * r.n_towns + t).is_some_and(|&a| a > 0))
}

/// The ground of town `t`'s market area in year `k`, in km²: its land squares.
pub fn area_km2(r: &Replay, k: usize, t: usize) -> f32 {
    (0..r.n).filter(|&c| land(r, c) && market(r, k, c) == Some(t)).count() as f32 * SQUARE_KM2
}

/// The people of town `t`'s market area for each km² of its ground.
pub fn density(r: &Replay, k: usize, w: usize, t: usize) -> Option<f32> {
    let a = area_km2(r, k, t);
    (a > 0.0).then(|| people(r, k, w, t).map(|p| p / a)).flatten()
}

/// What town `t` made of good `g` for each km² of its market area.
pub fn made_km2(r: &Replay, k: usize, g: usize, t: usize) -> Option<f32> {
    let a = area_km2(r, k, t);
    let v = r.holds.made(k, t, g, r.header.goods.len()).filter(|&v| v > 0.0)?;
    (a > 0.0).then(|| v / a)
}

/// What town `t` made of good `g` for each person of its market area.
pub fn made_head(r: &Replay, k: usize, g: usize, t: usize) -> Option<f32> {
    let p = people(r, k, 0, t)?;
    let v = r.holds.made(k, t, g, r.header.goods.len()).filter(|&v| v > 0.0)?;
    Some(v / p)
}

fn per_km2_words(v: f32) -> String {
    if v < 10.0 { format!("{v:.1}") } else { format!("{v:.0}") }
}

pub fn good_label(r: &Replay, g: usize) -> String {
    r.header.goods.get(g).map_or("goods".to_string(), |g| g.label.to_lowercase())
}

fn first_up(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

/// The figures of the towns standing in year `k`, for a scale.
fn towns_sample(r: &Replay, k: usize, of: impl Fn(usize) -> Option<f32>) -> Option<Vec<f32>> {
    let v: Vec<f32> = markets(r, k).into_iter().filter_map(of).filter(|v| v.is_finite() && *v > 0.0).collect();
    (!v.is_empty()).then_some(v)
}

/// A measure of towns drawn as discs and figures, not washed: as a Colour it leaves the land alone and says so.
fn towns_only(x: &Ctx, term: &str, note: &str) -> Wash {
    let mut cells = x.cells();
    x.blank(&mut cells);
    wash_of(cells, Vec::new(), no_scale(format!("{term} in {}", x.year()), note.to_string()), 0.06, false)
}

/// A measure of towns washed across each town's market area, on its scale, with the least and
/// the greatest named.
fn by_town(x: &Ctx, stops: &[u32; 5], title: String, lead: &str) -> Wash {
    let (r, k) = (x.r, x.k);
    let mut cells = x.cells();
    let Some(town) = x.m.row().town else { return towns_only(x, &title, lead) };
    let values: Vec<Option<f32>> = (0..r.header.towns.len()).map(|t| town(r, k, x.which, t).filter(|v| v.is_finite() && *v > 0.0)).collect();
    let named: Vec<(usize, f32)> = markets(r, k).into_iter().filter_map(|t| values.get(t).copied().flatten().map(|v| (t, v))).collect();
    let lo = named.iter().copied().min_by(|a, b| a.1.total_cmp(&b.1));
    let hi = named.iter().copied().max_by(|a, b| a.1.total_cmp(&b.1));
    let (Some(lo), Some(hi), Some(sc)) = (lo, hi, x.scale()) else {
        x.blank(&mut cells);
        return wash_of(cells, Vec::new(), no_scale(title, format!("{lead} No town has a figure this year.")), 0.06, false);
    };
    for c in x.lands() {
        x.put(&mut cells, c, market(r, k, c).and_then(|t| values.get(t).copied().flatten()).map_or(rgb(BLANK), |v| ramp(stops, sc.at(v))));
    }
    let words = x.m.row().tick;
    let note = if lo.0 == hi.0 { format!("{lead} {} at {}.", words(lo.1), town_name(r, lo.0)) } else { format!("{lead} The least is at {}, {}, the most at {}, {}.", town_name(r, lo.0), words(lo.1), town_name(r, hi.0), words(hi.1)) };
    wash_of(cells, Vec::new(), x.legend(title, note, stops, &sc, x.lowest(&sc, lo.1, words(lo.1)).as_deref()), 0.06, false)
}

/// What a measure of towns says of a square: its market town's figure.
fn said_by_town(r: &Replay, k: usize, c: usize, term: &str, of: impl Fn(usize) -> Option<f32>, words: impl Fn(f32) -> String) -> Option<String> {
    let t = market(r, k, c)?;
    Some(match of(t) {
        Some(v) => format!("{term}\t{} at {}", words(v), town_name(r, t)),
        None => format!("{term}\tnone at {}", town_name(r, t)),
    })
}

// ------------------------------------------------------------------ a panel's terms

/// The measure a panel's term stands for, with the good or the kind of ground it names, where the
/// map can show it: a town's page ("Market area", "Town", "Methods"), a square's ("Rent",
/// "Workers on the land", "Price of coal") and the map's own lines for a square. None for a term
/// of no measure.
pub fn of_term(r: &Replay, term: &str) -> Option<(M, Option<usize>)> {
    let t = term.trim();
    // (a term for a month or a year after a comma, "Price of coal, March 1850", names the same measure)
    let head = t.split(',').next().unwrap_or(t).trim();
    let good = |label: &str| r.header.goods.iter().position(|g| g.label.eq_ignore_ascii_case(label.trim()) || g.name.eq_ignore_ascii_case(label.trim()));
    if let Some(rest) = head.strip_prefix("Price of ") {
        return Some((M::PRICE, good(rest)));
    }
    if let Some(rest) = head.strip_prefix("Output of ") {
        if let Some(g) = rest.strip_suffix(" per km\u{00b2}") {
            return Some((M::MADE_KM2, good(g)));
        }
        if let Some(g) = rest.strip_suffix(" per head") {
            return Some((M::MADE_HEAD, good(g)));
        }
        return Some((M::MADE, good(rest)));
    }
    if head.starts_with("Busiest way") || head.starts_with("Next way") {
        return Some((M::TRAFFIC, None));
    }
    if let Some(i) = KINDS.iter().position(|k| k.label.eq_ignore_ascii_case(head)) {
        return Some((M::DEPOSITS, Some(i)));
    }
    let m = match head {
        "Market area" | "People" | "people in its market area" => M::PEOPLE,
        "Town" | "Town people" | "people in the town" => M::URBAN,
        "Methods" | "Methods known" => M::METHODS,
        "Market" => M::AREAS,
        "Rent" => M::RENT,
        "Way to market" => M::REACH,
        "Wage" | "Wages" => M::WAGES,
        "Real income" => M::LIVING,
        "Workers on the land" => M::WORKERS,
        "Residents" => M::RESIDENTS,
        "Town ground" => M::GROWTH,
        "People per km\u{00b2}" => M::DENSITY,
        _ => return None,
    };
    Some((m, None))
}

/// Whether a panel's term has a map mark: `of_term` without the run, for the panels that lay out
/// their rows.
pub fn sends_term(term: &str) -> bool {
    let head = term.split(',').next().unwrap_or(term).trim();
    ["Price of ", "Output of ", "Busiest way", "Next way"].iter().any(|p| head.starts_with(p))
        || KINDS.iter().any(|k| k.label.eq_ignore_ascii_case(head))
        || matches!(head, "Market area" | "People" | "people in its market area" | "Town" | "Town people" | "people in the town" | "Methods" | "Methods known" | "Market" | "Rent" | "Way to market" | "Wage" | "Wages" | "Real income" | "Workers on the land" | "Residents" | "Town ground" | "People per km\u{00b2}")
}

// ------------------------------------------------------------------ trade between towns

/// The land as plain paper, as the traffic's is, for a measure drawn over it.
fn land_paper(x: &Ctx) -> Vec<u8> {
    let mut cells = x.cells();
    for c in x.lands() {
        x.put(&mut cells, c, rgb(TRAFFIC_PAPER));
    }
    cells
}

/// The Trade measure's legend: its arcs are laid by `arcs.rs`, from the books' flows.
fn paint_trade(x: &Ctx) -> Wash {
    let (r, k, g) = (x.r, x.k, x.which);
    let label = good_label(r, g);
    let title = format!("Trade in {label}, {}", x.year());
    let cells = land_paper(x);
    if r.holds.flows.is_empty() {
        return wash_of(cells, Vec::new(), no_scale(title, "This record does not keep the books' trade between towns.".into()), 0.5, false);
    }
    let arcs = crate::arcs::arcs(r, k, g);
    let Some(top) = arcs.iter().map(|a| a.2).reduce(f32::max) else {
        return wash_of(cells, Vec::new(), no_scale(title, format!("No town sold {label} to another in {}.", x.year())), 0.5, false);
    };
    let total: f32 = arcs.iter().map(|a| a.2).sum();
    let shown = crate::arcs::drawn(arcs.clone());
    let share = shown.iter().map(|a| a.2).sum::<f32>() / total.max(1e-9);
    let note = format!(
        "Each line is {label} one town sold another in the year, along the way it went. A line is as wide as the quantity where it leaves the seller, and narrows toward the buyer. {} pairs of towns traded {} in all. The {} largest lines are drawn, {:.0}% of it, and the widest carried {}.",
        arcs.len(),
        good_amount(r, g, total),
        shown.len(),
        share * 100.0,
        good_amount(r, g, top)
    );
    let mut l = no_scale(title, note);
    l.ends = format!("{} arcs, widest {}", arcs.len(), amount(top));
    wash_of(cells, Vec::new(), l, 0.5, false)
}

/// The Routes measure's legend: its ribbons and moving marks are laid by `routes.rs`, from the
/// paths the record keeps and the books' flows.
fn paint_routes(x: &Ctx) -> Wash {
    let (r, k, g) = (x.r, x.k, x.which);
    let label = good_label(r, g);
    let title = format!("Routes of {label}, {}", x.year());
    let cells = land_paper(x);
    if !r.traffic.routes.kept() {
        return wash_of(cells, Vec::new(), no_scale(title, "This record does not keep the paths the goods took: the game has kept them since 18 December 2026.".into()), 0.5, false);
    }
    let Some(links) = crate::routes::carried(r, k, g) else {
        return wash_of(cells, Vec::new(), no_scale(title, format!("The paths of {} are not kept.", x.year())), 0.5, false);
    };
    let Some(top) = links.0.values().map(|v| v.0).reduce(f64::max).filter(|&t| t > 0.0) else {
        return wash_of(cells, Vec::new(), no_scale(title, format!("No {label} went to market or from town to town in {}.", x.year())), 0.5, false);
    };
    let note = format!(
        "Each ribbon is a way {label} went by in the year, from the fields and pits to their market and on from town to town, as wide as the square root of what went over it. The marks move the way most of it went. {} ways carried it, and the busiest carried {}.",
        links.0.len(),
        amount(top as f32)
    );
    let mut l = no_scale(title, note);
    l.ends = format!("{} ways, busiest {}", links.0.len(), amount(top as f32));
    wash_of(cells, Vec::new(), l, 0.5, false)
}

/// The Migration measure's legend: its arcs are laid by `arcs.rs`, from the record's moves.
fn paint_migration(x: &Ctx) -> Wash {
    let (r, k) = (x.r, x.k);
    let title = format!("Migration, {}", x.year());
    let cells = land_paper(x);
    if r.holds.moves.is_empty() {
        return wash_of(cells, Vec::new(), no_scale(title, "This record does not keep who moved: the game has kept it since 18 December 2026.".into()), 0.5, false);
    }
    let all = crate::arcs::moves(r, k);
    let between: f32 = all.iter().filter(|m| m.0.is_some()).map(|m| m.2).sum();
    let by_sea: f32 = all.iter().filter(|m| m.0.is_none()).map(|m| m.2).sum();
    if all.is_empty() {
        return wash_of(cells, Vec::new(), no_scale(title, format!("Nobody moved from one town to another in {}.", x.year())), 0.5, false);
    }
    let everyone = crate::arcs::all_moved(r, k).max(between);
    let drawn = crate::arcs::people_drawn(&all);
    let mut note = format!(
        "{} Each arc is what one town lost to another in the year, those who went each way set against each other: wide where they left, narrow where they arrived. The largest are drawn, until they carry half of it. Each town's ring is what it gained, in green, or lost, in rust. {} moved between towns, {} of them net along {} arcs.",
        if income_draws(r, k) { "People move toward towns where real income is higher, sooner to near ones." } else { "People move toward towns where the wage is higher and firms take on workers." },
        ui::thousands(everyone),
        ui::thousands(drawn.iter().map(|m| m.2).sum::<f32>()),
        drawn.len()
    );
    if by_sea > 0.0 {
        note += &format!(" {} came by ship, drawn from the sea to the port they landed at.", ui::thousands(by_sea));
    }
    let mut l = no_scale(format!("Migration \u{00b7} people /yr \u{00b7} {}", x.year()), note);
    // the arcs' three widths, and the rings' two inks
    if let Some(hi) = crate::arcs::people_hi(r, k) {
        for v in [hi, round_down(hi / 2.0), round_down(hi / 10.0)] {
            l.shapes.push((Shape::Moves, (crate::arcs::LINE_MAX * v / hi).max(crate::arcs::LINE_LEAST), format!("{} people", ui::thousands(v))));
        }
    }
    let ink = |c: Color| {
        let s = c.to_srgba();
        [(s.red * 255.0) as u8, (s.green * 255.0) as u8, (s.blue * 255.0) as u8]
    };
    l.keys = vec![(ink(crate::marks::GAINED), "gained".to_string()), (ink(crate::marks::LOST), "lost".to_string())];
    // why: what draws people, at the two ends of the largest arcs
    l.ways = (if income_draws(r, k) { "Real income" } else { "Wage" }.to_string(), drawn.iter().rev().take(WAYS_SHOWN).filter_map(|&(a, b, _)| Some((format!("{} to {}", town_name(r, a), town_name(r, b)), format!("{} to {}", draws(r, k, a)?, draws(r, k, b)?)))).collect());
    l.ends = if by_sea > 0.0 { format!("{} moved, {} by sea", ui::thousands(everyone), ui::thousands(by_sea)) } else { format!("{} moved", ui::thousands(everyone)) };
    wash_of(cells, Vec::new(), l, 0.5, false)
}

/// How many of the largest arcs the Migration key gives the reason of.
const WAYS_SHOWN: usize = 5;

/// What draws people to town `t` in year `k`, as a figure: its real income, or after 1900 its wage
/// (`city::pull` raises that by the works' new hands, which the record does not hold by town).
fn draws(r: &Replay, k: usize, t: usize) -> Option<String> {
    if income_draws(r, k) { living(r, k, t).map(times) } else { wage(r, k, t).map(coin) }
}

/// Who came to the square's town in the year and who left it, in the moves the arcs draw.
fn said_migration(r: &Replay, k: usize, c: usize, _: usize, _: Option<&Month>) -> Option<String> {
    let t = market(r, k, c)?;
    let all = crate::arcs::moves(r, k);
    let came: f32 = all.iter().filter(|m| m.1 == t).map(|m| m.2).sum();
    let left: f32 = all.iter().filter(|m| m.0 == Some(t)).map(|m| m.2).sum();
    let arcs = format!("Arcs\t{} came, {} left", ui::thousands(came), ui::thousands(left));
    Some(match draws(r, k, t) {
        Some(v) => format!("{arcs}\n{}\t{v} at {}", if income_draws(r, k) { "Real income" } else { "Wage" }, town_name(r, t)),
        None => arcs,
    })
}

/// What the square's town sent of the good to other towns and received from them, by the books.
fn said_trade(r: &Replay, k: usize, c: usize, g: usize, _: Option<&Month>) -> Option<String> {
    let t = market(r, k, c)?;
    let ng = r.header.goods.len();
    let (sent, got) = r.holds.sent(k, t, g, ng)?;
    Some(format!("Trade in {}\tsent {}, received {}", good_label(r, g), amount(sent), amount(got)))
}
