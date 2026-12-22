use super::*;
use crate::replay::{Good, Header, Meta, Town};

/// A strip of four squares in one year: sea, then two squares that trade at
/// Ashby (which stands on the first of them), then one that trades at Brill.
fn strip() -> Replay {
    let town = |name: &str, node: usize| Town { name: name.into(), node, founded: 1700 };
    let good = |name: &str, label: &str| Good { name: name.into(), label: label.into(), weight: None, price: None, begins: None };
    let header = Header {
        meta: Meta { label: String::new(), lite: false, seed: 1, w: 4, h: 1, start_year: 1750, n_years: 1, town_bytes: 0 },
        goods: vec![good("grain", "Grain"), good("coal", "Coal")],
        methods: Vec::new(),
        towns: vec![town("Ashby", 1), town("Brill", 3)],
        firms: Vec::new(),
        events: Vec::new(),
        disp: Vec::new(),
        uses: Vec::new(),
        arrays: Vec::new(),
        series: Default::default(),
        land: None,
        crossings: Vec::new(),
        canals: Default::default(),
        ports: Vec::new(),
        techs: Vec::new(),
        goods_sections: Vec::new(),
        goods_groups: Vec::new(),
    };
    Replay {
        header,
        w: 4,
        h: 1,
        n: 4,
        ny: 1,
        y0: 1750,
        n_towns: 2,
        elev: vec![0; 4],
        terrain: vec![0, 1, 1, 2],
        river: vec![0; 4],
        down: vec![-1; 4],
        use_: vec![0; 4],
        inten: vec![0; 4],
        trans: vec![0; 4],
        catch: vec![0, 1, 1, 2],
        // a month's rent of 0.001, 1 and 1000 on the record's scale; none for the sea
        rent: vec![0, 1, 128, 255],
        // quarter units of path cost: at the market, 3 units away, and no way at all
        dist: vec![0, 0, 12, 255],
        mix_a: vec![0; 4],
        mix_b: vec![0; 4],
        mix_s: vec![255; 4],
        town_active: vec![1, 1],
        town_pop: vec![100.0, 50.0],
        town_urban: vec![10.0, 5.0],
        town_wage: vec![2.0, 3.0],
        town_living: vec![3.0, 2.0],
        firm_first: Vec::new(),
        firm_len: Vec::new(),
        firm_off: Vec::new(),
        firm_k: Vec::new(),
        series_names: Vec::new(),
        series: Vec::new(),
        series_len: 12,
        filled: 1,
        built: Vec::new(),
        res: Vec::new(),
        works: Vec::new(),
        workings: Vec::new(),
        rent_scale: Vec::new(),
        builds: Default::default(),
        land: None,
        // grain in both towns; coal only at Brill (the books' prices)
        holds: replay::Holds { made_towns: 2, price: vec![1.0, 0.0, 1.5, 0.8], ..Default::default() },
        traffic: Default::default(),
        wages: Default::default(),
        goods: Default::default(),
    }
}

/// The strip run for `ny` years, each year the first's, with what the ground
/// holds and what each town made: grain grown on farmland (the second square
/// twice as fertile as the third, which is half farmland), coal raised at a
/// working on the last square, and the coal under the two land squares of Ashby.
pub(crate) fn strip_years(ny: usize) -> Replay {
    let mut r = strip();
    let per_year = |v: &Vec<u8>| -> Vec<u8> { (0..ny).flat_map(|_| v.iter().copied()).collect() };
    r.ny = ny;
    r.filled = ny;
    r.header.meta.n_years = ny;
    for layer in [&mut r.use_, &mut r.inten, &mut r.trans, &mut r.catch, &mut r.rent, &mut r.dist] {
        *layer = per_year(layer);
    }
    // farmland on the three land squares, the third half of it pasture
    r.mix_a = per_year(&vec![0, 1, 1, 1]);
    r.mix_b = per_year(&vec![0, 1, 2, 1]);
    r.mix_s = per_year(&vec![255, 255, 128, 255]);
    r.town_active = (0..ny).flat_map(|_| [1, 1]).collect();
    r.town_pop = (0..ny).flat_map(|_| [100.0, 50.0]).collect();
    r.town_urban = (0..ny).flat_map(|_| [10.0, 5.0]).collect();
    r.town_wage = (0..ny).flat_map(|_| [2.0, 3.0]).collect();
    r.town_living = (0..ny).flat_map(|_| [3.0, 2.0]).collect();
    // grain in both towns; coal only at Brill (the books' prices)
    r.holds.price = (0..ny).flat_map(|_| [1.0, 0.0, 1.5, 0.8]).collect();
    let sector = |name: &str, good: usize, class: u8, digs: bool| crate::replay::Sector { name: name.into(), good, label: name.into(), class, digs, field: if digs { "coal" } else { "fertility" }.into() };
    r.holds.sectors = vec![sector("farm", 0, 1, false), sector("coalmine", 1, 8, true)];
    r.holds.fields = vec![("fertility".into(), vec![0, 200, 100, 50]), ("coal".into(), vec![0, 255, 51, 0])];
    // Ashby grows 30 grain, Brill 12; Brill raises 5 coal
    r.holds.made_towns = 2;
    r.holds.made = (0..ny).flat_map(|_| [30.0, 0.0, 12.0, 5.0]).collect();
    // what each costs to make there: grain made at home, coal brought to Ashby from Brill
    // (docs/rules/reckoning.md; a source's code is 1 + the methods + the sectors + the town)
    r.holds.reckoned = (0..ny).flat_map(|_| [0.9, 1.1, 1.2, 0.7]).collect();
    r.holds.reckoned_parts = (0..ny).flat_map(|_| [140, 60, 0, 55, 90, 50, 20, 95, 150, 50, 0, 55, 120, 80, 30, 25]).collect();
    r.holds.reckoned_from = (0..ny).flat_map(|_| [1, 4, 1, 2]).collect();
    assert_eq!(crate::overlay::measure::cost_from(&r, 4), "brought from Brill");
    r.workings = (0..ny).map(|_| vec![replay::Working { cell: 3, sector: 0, class: 8, opened: 1750, hands: 4.0, water: false, out: 5.0, heap: 20.0, surface: 0.01 }]).collect();
    // traffic: carts from the third square to Ashby's, by cart, and from Brill's to the third, by rail
    let mut goods = vec![0u8; 4 * 4];
    goods[4] = isostate_core::traffic::goods_byte(3_000.0);
    goods[2 * 4] = isostate_core::traffic::goods_byte(90_000.0);
    r.traffic.goods = per_year(&goods);
    r.traffic.mode = per_year(&vec![0, 0, isostate_core::traffic::RAIL, 0]);
    r
}

fn tint(w: &Wash, c: usize) -> [u8; 4] {
    [w.cells[c * 4], w.cells[c * 4 + 1], w.cells[c * 4 + 2], w.cells[c * 4 + 3]]
}

/// A view as it is painted, its colours spread over the year's own figures.
fn wash_year(r: &Replay, k: usize, kind: M, which: usize, month: Option<&Month>) -> Wash {
    wash(r, k, kind, which, month, Scaling::reckon(r, k, kind, which, Range::Year))
}

#[test]
fn the_sea_is_left_alone_and_land_carries_its_market() {
    let r = strip();
    for kind in M::all().filter(|&k| k != M::DEPOSITS) {
        let w = wash_year(&r, 0, kind, 0, None);
        assert_eq!(tint(&w, 0), [0, 0, 0, 0], "{kind:?} tints the sea");
        assert_eq!((tint(&w, 1)[3], tint(&w, 2)[3], tint(&w, 3)[3]), (1, 1, 2), "{kind:?} regions");
    }
}

#[test]
fn prices_and_wages_run_from_the_cheapest_town_to_the_dearest() {
    let r = strip();
    let w = wash_year(&r, 0, M::PRICE, 0, None);
    // the cheapest and the dearest are named in the note, and the scale begins at the cheapest
    assert!(w.legend.note.ends_with("The cheapest market is Ashby at \u{00a3}1.00, the dearest Brill at \u{00a3}1.50."), "{}", w.legend.note);
    assert_eq!((w.legend.low.as_str(), w.legend.high.as_str()), ("lowest \u{00a3}1.00", "and above"));
    assert_eq!(w.legend.range, Some(Range::Year));
    assert_eq!(&tint(&w, 1)[..3], &rgb(MADDER[0]));
    assert_eq!(&tint(&w, 3)[..3], &rgb(MADDER[4]));
    // the market areas are ruled round by the Borders row, not by the price
    assert!(!w.lines);
    // the round figures along the scale sit between the ends, in order
    let at: Vec<f32> = w.legend.ticks.iter().map(|t| t.0).collect();
    assert!(!at.is_empty() && at.windows(2).all(|p| p[0] < p[1]) && at.iter().all(|&a| (0.0..=1.0).contains(&a)), "{:?}", w.legend.ticks);
    // coal has a price only at Brill: Ashby's squares are blank, and the inspector says so
    let w = wash_year(&r, 0, M::PRICE, 1, None);
    assert_eq!(&tint(&w, 1)[..3], &rgb(BLANK));
    assert_eq!(said(&r, 0, 2, M::PRICE, 1, None).unwrap(), "Price of coal\tnone at Ashby");
    assert_eq!(said(&r, 0, 3, M::PRICE, 1, None).unwrap(), "Price of coal\t\u{00a3}0.80 at Brill");
    // a square outside every market area has no price to take
    let mut lone = strip();
    lone.catch[3] = 0;
    assert_eq!(said(&lone, 0, 3, M::PRICE, 0, None).unwrap(), "Price of grain\tno market");
    let w = wash_year(&r, 0, M::WAGES, 0, None);
    assert!(w.legend.note.ends_with("The lowest pay is at Ashby, \u{00a3}2.00, the highest at Brill, \u{00a3}3.00."), "{}", w.legend.note);
    assert_eq!(said(&r, 0, 2, M::WAGES, 0, None).unwrap(), "Wage\t\u{00a3}2.00 a month at Ashby");
}

#[test]
fn where_the_clock_shows_a_month_prices_and_wages_are_the_months() {
    let r = strip();
    let mut months = Months::default();
    // January to March of the second year, as a live game sends them
    for (m, grain) in [(0, 1.3), (1, 1.25), (2, 1.2)] {
        months.add(&isostate_core::LiveMonth { year: 1751, month: m, index: 12 + m, series: Vec::new(), wage: vec![2.5, 2.8], price: vec![grain, 0.0, 1.1, 0.9], events: Vec::new() });
    }
    // the clock a little into April: March is the last month over
    let t = crate::clock::at(0, 3) + 0.04;
    assert_eq!(month_shown(&months, t, true), Some(14));
    // at the turn the last month over is December of the year before, which is not held: the year's averages
    assert_eq!(month_shown(&months, 0.0, true), None);
    // where the bar shows no month, the year's
    assert_eq!(month_shown(&months, t, false), None);
    // a month that has not come: the newest of its year that has
    assert_eq!(month_shown(&months, crate::clock::at(0, 8), true), Some(14));
    // and a year the viewer holds nothing of
    assert_eq!(month_shown(&months, crate::clock::at(4, 8), true), None);

    let month = Month::of(&r, &months, 14);
    assert_eq!(month.label, "March 1751");
    let w = wash_year(&r, 0, M::PRICE, 0, Some(&month));
    assert_eq!(w.legend.title, "The price of grain in March 1751");
    assert!(w.legend.note.contains("at the month's end"), "{}", w.legend.note);
    // the month's prices, not the year's (which have Ashby the cheaper)
    assert!(w.legend.note.ends_with("The cheapest market is Brill at \u{00a3}1.10, the dearest Ashby at \u{00a3}1.20."), "{}", w.legend.note);
    assert_eq!(said(&r, 0, 2, M::PRICE, 0, Some(&month)).unwrap(), "Price of grain, March 1751\t\u{00a3}1.20 at Ashby");
    assert_eq!(said(&r, 0, 2, M::PRICE, 1, Some(&month)).unwrap(), "Price of coal, March 1751\tnone at Ashby");
    let w = wash_year(&r, 0, M::WAGES, 0, Some(&month));
    assert_eq!(w.legend.title, "Wages in March 1751");
    assert!(w.legend.note.contains("Ashby, \u{00a3}2.50"), "{}", w.legend.note);
    assert_eq!(said(&r, 0, 2, M::WAGES, 0, Some(&month)).unwrap(), "Wage, March 1751\t\u{00a3}2.50 a month at Ashby");
    // the views that go by the year take no notice of a month
    assert_eq!(wash_year(&r, 0, M::RENT, 0, Some(&month)).legend.title, wash_year(&r, 0, M::RENT, 0, None).legend.title);
}

#[test]
fn the_inspector_says_what_the_overlay_shows() {
    let r = strip();
    assert_eq!(said(&r, 0, 0, M::RENT, 0, None), None);
    // 12 months of the record's middle value: 10^(128/255*6 - 3) is about 1.03 a month
    assert_eq!(said(&r, 0, 2, M::RENT, 0, None).unwrap(), "Rent\t\u{00a3}12 a year");
    // the record's top step is a floor, not a figure
    assert_eq!(said(&r, 0, 3, M::RENT, 0, None).unwrap(), "Rent\t\u{00a3}12k+ a year");
    assert_eq!(said(&r, 0, 2, M::AREAS, 0, None).unwrap(), "Market\tAshby \u{00b7} 2 squares");
    assert_eq!(said(&r, 0, 1, M::REACH, 0, None).unwrap(), "Way to market\tAshby, here");
    assert_eq!(said(&r, 0, 2, M::REACH, 0, None).unwrap(), "Way to market\t6.0 km to Ashby");
    assert_eq!(said(&r, 0, 3, M::REACH, 0, None).unwrap(), "Way to market\tnone");
}

#[test]
fn neighbouring_markets_never_share_a_tint() {
    let r = strip();
    let t = area_tints(&r, 0);
    assert_ne!(t[0], t[1]);
    let w = wash_year(&r, 0, M::AREAS, 0, None);
    assert_ne!(&tint(&w, 2)[..3], &tint(&w, 3)[..3]);
    // the year is in the title, and is not said again; the markets have no range to choose
    assert_eq!(w.legend.title, "Market areas in 1750");
    assert!(w.legend.note.ends_with("gives way to the next. 2 markets."));
    assert_eq!(w.legend.range, None);
}

#[test]
fn the_traffic_view_says_what_went_how_and_a_square_its_busiest_way() {
    let r = strip_years(3);
    let sc = Scaling::reckon(&r, 2, M::TRAFFIC, 0, Range::Year);
    let w = wash(&r, 2, M::TRAFFIC, 0, None, sc);
    assert_eq!(w.legend.title, "What the ways carried in 1752");
    assert!(w.legend.note.contains("97% by rail, 3% by cart") && w.legend.note.contains("near Ashby"), "{}", w.legend.note);
    let s = said(&r, 2, 2, M::TRAFFIC, 0, None).unwrap();
    assert!(s.starts_with("Busiest way, east\t") && s.contains("by rail\nNext way, west\t") && s.ends_with("by cart"), "{s}");
    // a record that keeps no traffic says so
    let mut bare = strip_years(3);
    bare.traffic = Default::default();
    let w = wash(&bare, 2, M::TRAFFIC, 0, None, Scaling::reckon(&bare, 2, M::TRAFFIC, 0, Range::Year));
    assert!(w.legend.note.starts_with("This record does not keep what the ways carry") && w.legend.range.is_none());
}

#[test]
fn the_key_steps_through_every_ready_stack_and_back_to_the_plain_map() {
    let mut ov = MapOverlay::new(None, 0);
    let mut seen = Vec::new();
    for _ in 0..READY.len() + 1 {
        ov.step(false);
        seen.push(ov.ready().filter(|_| ov.on()));
    }
    let mut all: Vec<Option<usize>> = (0..READY.len()).map(Some).collect();
    all.push(None);
    assert_eq!(seen, all);
    // backwards from the plain map is the last of them, and the pill remembers it
    ov.step(true);
    assert_eq!(ov.ready(), Some(READY.len() - 1));
    ov.set(None);
    assert_eq!(ov.last, READY.len() - 1);
}

#[test]
fn todays_ten_views_are_ten_rows_and_ready_stacks_and_workers_on_the_land_is_one_more() {
    // the table's words are the ready stacks' and the command line's, each once
    let words: Vec<&str> = M::all().map(|m| m.word()).collect();
    assert_eq!(words, ["rent", "areas", "reach", "price", "made", "wages", "growth", "residents", "deposits", "traffic", "workers", "people", "urban", "methods", "density", "made_km2", "made_head", "trade", "works", "routes", "migration", "cost", "gap", "used", "income"]);
    // (a good's routes lie over its prices: its stack's first row is the Colour's; a town's use is
    // the rings of Where it goes)
    for m in M::all().filter(|&m| m != M::PEOPLE && m != M::URBAN && m != M::ROUTES && m != M::USED) {
        let i = stack::ready(m.word()).unwrap_or_else(|| panic!("{m:?}"));
        assert_eq!(READY[i].stack.main(), Some(m));
        assert!(is_word(m.word()), "{m:?}");
        // and each measure lies in the rows it says it may
        for (row, m) in READY[i].stack.layers() {
            assert!(m.row().rows.contains(&row), "{m:?} in {row:?}");
        }
    }
    // a market's own figure is ruled round its market area; the traffic lies on paper
    assert_eq!(READY[stack::ready("price").unwrap()].stack.get(Row::Borders), Some(M::AREAS));
    assert_eq!(READY[stack::ready("traffic").unwrap()].stack, Stack::PLAIN.on(Base::Paper).with(Row::Flows, M::TRAFFIC));
    // the workers on the land, square by square, for each km²
    let mut r = strip();
    r.holds.hands = vec![0, isostate_core::record::hands_byte(40.0), isostate_core::record::hands_byte(8.0), 0];
    let w = wash_year(&r, 0, M::WORKERS, 0, None);
    assert_eq!((w.legend.range, w.legend.title.as_str()), (Some(Range::Year), "Workers on the land in 1750"));
    assert_eq!(&tint(&w, 3)[..3], &rgb(BLANK));
    assert_ne!(tint(&w, 1), tint(&w, 2));
    let line = said(&r, 0, 1, M::WORKERS, 0, None).unwrap();
    assert!(line.starts_with("Workers on the land\t") && line.ends_with(" /km\u{00b2}"), "{line}");
    // a record without them says so
    let w = wash_year(&strip(), 0, M::WORKERS, 0, None);
    assert!(w.legend.note.starts_with("This record does not keep the workers on the land"), "{}", w.legend.note);
}

#[test]
fn the_search_finds_measures_and_a_measure_with_its_good() {
    let r = strip();
    let words = |q: &str| search_hits(&r, q, None).iter().map(|h| hit_words(&r, h)).collect::<Vec<_>>();
    assert_eq!(words("rent"), ["Rent"]);
    assert_eq!(words("work land"), ["Workers on the land"]);
    // (the price over its cost is found by its price too)
    assert_eq!(words("price coal"), ["Prices \u{00b7} Coal", "Price over floor \u{00b7} Coal"]);
    // (a good named alone is first its whole map)
    assert_eq!(words("coal"), ["Coal", "Prices \u{00b7} Coal", "Output \u{00b7} Coal", "Deposits \u{00b7} Coal", "Output per km\u{00b2} \u{00b7} Coal", "Output per head \u{00b7} Coal", "Trade \u{00b7} Coal", "Routes \u{00b7} Coal"]);
    assert!(words("").is_empty() && words("gin").is_empty());
    // an answer puts its measure on the map: the ready stack whose first measure it is
    let mut ov = MapOverlay::new(None, 0);
    ov.show(M::PRICE);
    assert_eq!(ov.ready(), stack::ready("price"));
}

#[test]
fn overlays_are_named_on_the_command_line() {
    let r = strip();
    let c = |word: &str, which, range| Some(Choice { stack: stack::ready(word), which, range, trend: None, own: false, even: None });
    assert_eq!(parse("rent", &r), c("rent", None, None));
    assert_eq!(parse("price:Coal", &r), c("price", Some(1), None));
    assert_eq!(parse("made:grain+year", &r), c("made", Some(0), Some(Range::Year)));
    assert_eq!(parse("rent+30", &r), c("rent", None, Some(Range::Thirty)));
    assert_eq!(parse("deposits:coal+all", &r), c("deposits", Some(0), Some(Range::Whole)));
    assert_eq!(parse("deposits:timber", &r), c("deposits", Some(4), None));
    assert_eq!(parse("workers", &r), c("workers", None, None));
    assert_eq!(parse("plain", &r), Some(Choice { stack: None, which: None, range: None, trend: None, own: false, even: None }));
    assert_eq!(parse("markets", &r), None);
    assert_eq!(parse("rent+ever", &r), None);
    assert!(is_word("price:coal") && is_word("areas") && is_word("made+all") && !is_word("markets") && !is_word("island") && !is_word("rent+ever"));
    // a word that would be passed over is complained of, a good one is not
    assert_eq!(complaint("price:coal", &r), None);
    assert_eq!(complaint("made:coal+year", &r), None);
    assert_eq!(complaint("deposits:ore", &r), None);
    assert_eq!(complaint("wages", &r), None);
    assert!(complaint("rents", &r).unwrap().contains("not a map view"));
    assert_eq!(complaint("price:gin", &r).unwrap(), "\"gin\" is not a good of this run: use one of grain, coal");
    assert!(complaint("deposits:cheese", &r).unwrap().starts_with("\"cheese\" is not a kind of ground"));
    // a choice sets the view, its good or kind, and its range, and the range is kept for the view
    let mut ov = MapOverlay::new(None, 0);
    ov.choose(&parse("deposits:clay+year", &r).unwrap());
    assert_eq!((ov.colour(), ov.deposit, ov.good, ov.range(M::DEPOSITS)), (Some(M::DEPOSITS), 2, 0, Range::Year));
    ov.choose(&parse("rent", &r).unwrap());
    assert_eq!((ov.range(M::RENT), ov.range(M::DEPOSITS)), (Range::Thirty, Range::Year));
}

#[test]
fn every_view_that_colours_by_a_number_takes_the_three_ranges() {
    let r = strip_years(40);
    for kind in M::all().filter(|k| k.scaled()) {
        for range in Range::ALL {
            let sc = Scaling::reckon(&r, 39, kind, 0, range);
            let w = wash(&r, 39, kind, 0, None, sc);
            // a view the strip has figures for shows its range on its card; growth and residents
            // need kept town ground, which the strip has not, and say so with no scale
            if matches!(kind, M::GROWTH | M::RESIDENTS | M::WORKERS | M::METHODS) {
                assert_eq!(w.legend.range, None, "{kind:?}");
            } else {
                assert_eq!(w.legend.range, Some(range), "{kind:?} {range:?}: {}", w.legend.note);
                assert!(!w.legend.ramp.is_empty(), "{kind:?} {range:?}");
            }
        }
    }
}

#[test]
fn one_wild_town_does_not_flatten_the_thirty_years() {
    // forty years of grain at 1.0 and 1.5; in year 30 Brill's price leaps to 20
    let mut r = strip_years(40);
    let ng = 2;
    r.holds.price[(30 * 2 + 1) * ng] = 20.0;
    let ends = |k: usize, range: Range| Scaling::reckon(&r, k, M::PRICE, 0, range).ends.unwrap();
    // this year alone, the wild year's high end is near the leap
    assert!(ends(30, Range::Year).hi > 15.0);
    // thirty years: the high end goes a fifth of the way toward it in the wild year, and on
    // from there no more than a fifth of what is left in each year after
    let calm = ends(29, Range::Thirty);
    let wild = ends(30, Range::Thirty);
    let to = ranges::window(&(0..=30).map(|j| year_ends(&r, j, M::PRICE, 0)).collect::<Vec<_>>(), 30).unwrap();
    assert!((wild.hi - (calm.hi + ranges::PACE * (to.hi - calm.hi))).abs() < 1e-4, "{calm:?} {wild:?} {to:?}");
    let mut before = wild;
    for k in 31..40 {
        let now = ends(k, Range::Thirty);
        let years: Vec<Option<Ends>> = (0..=k).map(|j| year_ends(&r, j, M::PRICE, 0)).collect();
        let to = ranges::window(&years, k).unwrap();
        assert!((now.hi - before.hi).abs() <= ranges::PACE * (to.hi - before.hi).abs() + 1e-4, "year {k}");
        before = now;
    }
    // the year after the leap, Brill's squares are no longer the darkest tint under thirty years
    let w = wash(&r, 31, M::PRICE, 0, None, Scaling::reckon(&r, 31, M::PRICE, 0, Range::Thirty));
    assert_ne!(&tint(&w, 3)[..3], &rgb(MADDER[4]));
}

#[test]
fn made_here_shares_a_crop_by_its_ground_and_takes_a_pit_as_it_is() {
    let r = strip_years(2);
    let m = made_map(&r, 1, 0).unwrap();
    assert!(m.by_land && !m.from_workings);
    // Ashby's 30 grain on its two squares: the first all farmland of fertility 200, the
    // second half farmland of 100, so four to one; Brill's 12 on its one square
    assert!((m.cells[1] - 24.0).abs() < 0.05 && (m.cells[2] - 6.0).abs() < 0.05, "{:?}", m.cells);
    assert!((m.cells[3] - 12.0).abs() < 1e-3);
    assert_eq!(m.total, 42.0);
    // coal comes from the working on the last square, with what it raised
    let m = made_map(&r, 1, 1).unwrap();
    assert!(m.from_workings);
    assert_eq!(m.cells, vec![0.0, 0.0, 0.0, 5.0]);
    let w = wash_year(&r, 1, M::MADE, 1, None);
    assert_eq!(&tint(&w, 1)[..3], &rgb(BLANK));
    assert_eq!(w.legend.title, "Where coal was made in 1751");
    assert_eq!(said(&r, 1, 3, M::MADE, 1, None).unwrap(), "Output of coal\t5 at the pit head");
    // a good of the works goes over each town's own ground, here its middle
    let mut works = strip_years(2);
    works.holds.sectors.clear();
    let m = made_map(&works, 1, 0).unwrap();
    assert!(!m.by_land);
    assert_eq!(m.cells, vec![0.0, 30.0, 0.0, 12.0]);
    // a good nobody made says so, and a run without books says that
    let mut none = strip_years(2);
    none.holds.made.iter_mut().for_each(|v| *v = 0.0);
    assert_eq!(wash_year(&none, 1, M::MADE, 0, None).legend.note, "Nobody made any grain in the region in 1751.");
    assert!(wash_year(&strip(), 0, M::MADE, 0, None).legend.note.starts_with("This record does not keep what each town makes"));
}

#[test]
fn the_deposits_show_what_is_left_and_rule_round_what_was_worked() {
    let mut r = strip_years(2);
    // in the second year the hands meet half the coal's first richness on the second square
    r.holds.left = vec![Vec::new(), vec![(1, 0, 128)]];
    let g = ground_map(&r, 1, 0).unwrap();
    assert!((g.cells[1] - 128.0 / 255.0).abs() < 1e-3 && g.worked[1] && !g.worked[2]);
    let s = g.share_left.unwrap();
    assert!((s - (128.0 / 255.0 + 0.2) / 1.2).abs() < 1e-3, "{s}");
    let w = wash(&r, 1, M::DEPOSITS, 0, None, Scaling::reckon(&r, 1, M::DEPOSITS, 0, Range::Whole));
    assert!(w.lines);
    assert_eq!((tint(&w, 1)[3], tint(&w, 2)[3]), (2, 1));
    assert_eq!(w.legend.low, "none");
    assert!(w.legend.note.ends_with("Of the coal the region began with, 58% is left."), "{}", w.legend.note);
    assert_eq!(said(&r, 1, 1, M::DEPOSITS, 0, None).unwrap(), "Coal\t50% of the richest, 100% at the start, worked");
    // the whole run's high end is the first year's, before any was worked
    assert!((Scaling::reckon(&r, 1, M::DEPOSITS, 0, Range::Whole).ends.unwrap().hi - year_ends(&r, 0, M::DEPOSITS, 0).unwrap().hi).abs() < 1e-6);
    // a kind of ground the run does not hold says so
    assert_eq!(wash_year(&r, 1, M::DEPOSITS, 1, None).legend.note, "This record does not hold what the ground holds.");
}

#[test]
fn scales_run_from_low_to_high() {
    let even = Scale { lo: 2.0, hi: 6.0, log: false };
    assert_eq!(even.at(1.0), 0.0);
    assert_eq!(even.at(4.0), 0.5);
    assert_eq!(even.at(9.0), 1.0);
    let ratio = Scale { lo: 1.0, hi: 100.0, log: true };
    assert!((ratio.at(10.0) - 0.5).abs() < 1e-6);
    assert_eq!(ratio.at(0.0), 0.0);
    // one town, or every town alike: the middle of the ramp, not a division by nothing
    assert_eq!(Scale { lo: 3.0, hi: 3.0, log: false }.at(3.0), 0.5);
    // a scale by ratio glides in logarithms, and comes back to its figures
    let e = Ends { lo: measured(10.0, true), hi: measured(1000.0, true) };
    let sc = Scale::of(e, true);
    assert!((sc.lo - 10.0).abs() < 1e-3 && (sc.hi - 1000.0).abs() < 1e-1);
}

#[test]
fn figures_are_rounded_and_written_plainly() {
    assert_eq!(round_sig(1234.0), 1200.0);
    assert!((round_sig(0.0456) - 0.046).abs() < 1e-6);
    assert_eq!(coin(1.2), "\u{00a3}1.20");
    assert_eq!(coin(12.34), "\u{00a3}12.3");
    assert_eq!(coin(480.0), "\u{00a3}480");
    assert_eq!(coin(2600.0), "\u{00a3}2,600");
    // a rough sum keeps its two figures and no more
    assert_eq!(about(97.3), "\u{00a3}97");
    assert_eq!(about(0.744), "\u{00a3}0.74");
    assert_eq!(about(4.38), "\u{00a3}4.40");
    assert_eq!(about(1234.0), "\u{00a3}1,200");
    assert_eq!((amount(0.42), amount(2.0), amount(2.5), amount(12.3), amount(3400.0), amount(1.3e6)), ("0.42".into(), "2".into(), "2.5".into(), "12".into(), "3,400".into(), "1.3m".into()));
    assert_eq!((M::PRICE.row().tick)(2.0), "\u{00a3}2");
    assert_eq!((M::PRICE.row().tick)(1.2), "\u{00a3}1.20");
}

#[test]
fn the_ramp_ends_on_its_end_stops() {
    assert_eq!(ramp(&SEPIA, 0.0), rgb(SEPIA[0]));
    assert_eq!(ramp(&SEPIA, 1.0), rgb(SEPIA[4]));
    assert_eq!(ramp(&SEPIA, 0.5), rgb(SEPIA[2]));
}

#[test]
fn a_town_that_doubles_in_ten_years_reads_seven_point_two_a_year_and_new_ground_reads_new() {
    let mut r = strip_years(11);
    r.town_urban = vec![3000.0; 11 * 2];
    // Ashby's wage doubles from £2 to £4 in the ten years; Brill's stays at £3
    r.town_wage[10 * 2] = 4.0;
    let m = trend::trend_map(&r, 10, M::WAGES, 0, Span::Ten).unwrap();
    let trend::Change::Rate(v) = m.towns[0] else { panic!("{:?}", m.towns) };
    assert_eq!(trend::rate_words(v), "+7.2%");
    assert_eq!(m.towns[1], trend::Change::Rate(0.0));
    // wages go by towns: each square takes its market's rate
    assert!(m.by_town && m.cells[2] == m.towns[0] && m.cells[0] == trend::Change::Nothing);
    // the movers: Ashby rising, and nobody falling (Brill held)
    let (up, down) = trend::movers(&r, &m);
    assert_eq!((up.len(), up[0].name.as_str(), down.len()), (1, "Ashby", 0));
    // a town under the floor at the span's start is left out, whatever it has grown to
    r.town_urban[0] = 500.0;
    assert!(trend::movers(&r, &m).0.is_empty());
    // the scale is even about nought, and never nearer than the least end
    let e = trend::trend_ends(&r, 10, M::WAGES, 0, Span::Ten).unwrap();
    assert!(e.lo == -e.hi && e.hi >= trend::LEAST_END, "{e:?}");
    // before the span's first year is held there is no trend, and the card says from when
    assert!(trend::trend_map(&r, 9, M::WAGES, 0, Span::Ten).is_none());
    let w = trend_wash(&r, 9, M::WAGES, 0, Span::Ten, Scaling::reckon_trend(&r, 9, M::WAGES, 0, Range::Year, Some(Span::Ten.into())));
    assert!(w.legend.note.starts_with("A change over 10 years can be shown from 1760"), "{}", w.legend.note);

    // residents, square by square: the second square is town ground throughout and doubles; the
    // third joins its town in the span and is new, the last is town ground only at the start and is gone
    let (n, ny) = (4, 11);
    r.built = vec![0; ny * n];
    r.res = vec![0; ny * n];
    for k in 0..ny {
        r.built[k * n + 1] = 10;
        r.res[k * n + 1] = if k < 10 { 40 } else { 80 };
    }
    r.built[10 * n + 2] = 100;
    r.res[10 * n + 2] = 20;
    r.built[3] = 10;
    r.res[3] = 30;
    let m = trend::trend_map(&r, 10, M::RESIDENTS, 0, Span::Ten).unwrap();
    assert!(!m.by_town);
    assert!(matches!(m.cells[1], trend::Change::Rate(v) if trend::rate_words(v) == "+7.2%"), "{:?}", m.cells);
    assert_eq!((m.cells[2], m.cells[3]), (trend::Change::New, trend::Change::Gone));
    let w = trend_wash(&r, 10, M::RESIDENTS, 0, Span::Ten, Scaling::reckon_trend(&r, 10, M::RESIDENTS, 0, Range::Thirty, Some(Span::Ten.into())));
    assert_eq!((&tint(&w, 2)[..3], &tint(&w, 3)[..3]), (&rgb(NEW)[..], &rgb(GONE)[..]));
    assert_eq!(w.legend.title, "Residents: change a year, 1750 to 1760");
    assert_eq!(w.legend.keys.iter().map(|k| k.1.as_str()).collect::<Vec<_>>(), ["new since 1750", "gone since 1750"]);
    assert!(w.legend.note.contains("1 square new since 1750, 1 gone"), "{}", w.legend.note);
    // the still middle of the scale is pale
    assert_eq!(change_tint(trend::Change::Rate(0.0), &Scale { lo: -2.0, hi: 2.0, log: false }), rgb(CALM));
}

#[test]
fn the_trend_is_named_on_the_command_line_and_greyed_where_it_means_nothing() {
    let r = strip();
    assert_eq!(parse("residents+trend10", &r).unwrap().trend, Some(Some(Span::Ten.into())));
    let c = parse("wages+trendoff+year", &r).unwrap();
    assert_eq!((c.trend, c.range), (Some(None), Some(Range::Year)));
    assert_eq!(parse("rent", &r).unwrap().trend, None);
    assert_eq!(parse("rent+trend7", &r), None);
    assert!(is_word("price:coal+30+trend5") && !is_word("rent+trend"));
    // the switch is one for every view, and kept while a view without a trend is on
    let mut ov = MapOverlay::new(None, 0);
    ov.choose(&parse("residents+trend30", &r).unwrap());
    assert_eq!(ov.trend_shown(), Some(Span::Thirty.into()));
    ov.choose(&parse("areas", &r).unwrap());
    assert_eq!((ov.trend, ov.trend_shown()), (Some(Span::Thirty.into()), None));
    // the change shows on every Colour with a figure at a square or a town: the five with a Trend
    // of their own, and the way to market and the workers on the land
    for kind in M::all() {
        assert_eq!(trend::trends(kind), matches!(kind, M::RESIDENTS | M::WAGES | M::RENT | M::PRICE | M::MADE | M::REACH | M::WORKERS | M::METHODS | M::DENSITY | M::MADE_KM2 | M::MADE_HEAD | M::COST | M::GAP | M::LIVING), "{kind:?}");
    }
    // a year held, and the change in the measure's own unit, on the command line
    let c = parse("wages+since1755+unit", &r).unwrap();
    assert_eq!((c.trend, c.own), (Some(Some(Since::year(5))), true));
    assert!(is_word("rent+since1800") && !is_word("rent+sincewhen"));
    ov.choose(&c);
    assert_eq!(ov.trend, Some(Since::year(5).in_own(true)));
}

#[test]
fn a_change_is_counted_since_a_year_held_in_either_unit() {
    let r = strip_years(20);
    // the clock at year 10: since year 4 is six years back, the same as the reckoning six years back
    let held = trend::trend_map(&r, 10, M::WAGES, 0, Since::year(4)).unwrap();
    assert_eq!(held.from, 4);
    // a year held at or after the clock's shows nothing, and says how to see it
    assert!(trend::trend_map(&r, 4, M::WAGES, 0, Since::year(4)).is_none());
    let w = trend_wash(&r, 3, M::WAGES, 0, Since::year(4), Scaling::reckon_trend(&r, 3, M::WAGES, 0, Range::Year, Some(Since::year(4))));
    assert!(w.legend.note.contains("once the clock is past 1754"), "{}", w.legend.note);
    // in its own unit a change is the difference, here of wages of 2 and 3 a month held still
    let own = trend::trend_map(&r, 10, M::WAGES, 0, Since::year(4).in_own(true)).unwrap();
    assert!(matches!(own.towns[1], trend::Change::Rate(v) if v.abs() < 1e-6), "{:?}", own.towns);
    assert_eq!(change_words(M::WAGES, true, 0.5), "+\u{00a3}0.50");
    assert_eq!(change_words(M::REACH, true, -12.0), "-12 km");
    assert_eq!(change_words(M::WAGES, false, 7.2), "+7.2% a year");
    // setting a year with Shift and a click shows the change since then; letting it go turns it off
    let mut ov = MapOverlay::new(stack::ready("wages"), 0);
    ov.set_since(Some(4));
    assert_eq!(ov.trend_shown(), Some(Since::year(4)));
    ov.set_since(None);
    assert_eq!(ov.trend, None);
    // a span chosen on the strip plays round and round at its speed
    let mut p = crate::graph::Play::default();
    p.span = Some((3, 5));
    p.speed = 10.0;
    p.start(1.0);
    assert_eq!([1.0, 1.15, 1.25, 1.35, 1.45].map(|t| p.year_at(t)), [Some(3), Some(4), Some(5), Some(3), Some(4)]);
    p.stop();
    assert!(!p.playing() && p.year_at(2.0).is_none());
}

#[test]
fn the_views_by_ratio_can_be_laid_evenly() {
    let r = strip_years(40);
    // the four views by ratio turn (Stella's note of 6 December), and the three rates of totals
    // of 18 December, the others do not
    let turn: Vec<M> = M::all().filter(|k| k.switches_scale()).collect();
    assert_eq!(turn.len(), 7);
    for kind in [M::RENT, M::RESIDENTS, M::MADE, M::TRAFFIC, M::DENSITY, M::MADE_KM2, M::MADE_HEAD] {
        assert!(turn.contains(&kind), "{kind:?}");
    }
    // laid evenly, the same figures take other tints, and the legend says which scale is in use
    for kind in [M::RENT, M::MADE, M::TRAFFIC] {
        let ratio = wash(&r, 39, kind, 0, None, Scaling::reckon(&r, 39, kind, 0, Range::Year));
        let even = wash(&r, 39, kind, 0, None, Scaling::reckon_even(&r, 39, kind, 0, Range::Year, true));
        assert_eq!((ratio.legend.ratio, even.legend.ratio), (Some(true), Some(false)), "{kind:?}");
        assert!(!even.legend.ramp.is_empty(), "{kind:?}: {}", even.legend.note);
    }
    // a figure between two others by ratio lies halfway on a scale by ratio, and short of it laid evenly
    let ends = Ends { lo: 10f32.ln(), hi: 1000f32.ln() };
    let (by_ratio, even) = (Scale::of(ends, true), Scale::of(Ends { lo: 10.0, hi: 1000.0 }, false));
    assert!((by_ratio.at(100.0) - 0.5).abs() < 1e-4 && (even.at(100.0) - 90.0 / 990.0).abs() < 1e-4);
    // and the even scale's round figures are even steps
    let v: Vec<f32> = ranges::ticks(10.0, 1000.0, false);
    assert!(v.len() >= 3 && v.windows(3).all(|w| ((w[1] - w[0]) - (w[2] - w[1])).abs() < 1e-3), "{v:?}");
    {
    }
    for kind in [M::PRICE, M::WAGES, M::DEPOSITS, M::REACH] {
        let w = wash(&r, 39, kind, 0, None, Scaling::reckon(&r, 39, kind, 0, Range::Year));
        assert_eq!(w.legend.ratio, None, "{kind:?}");
    }
    // the choice by word and by the chip, kept by view; nothing for a view that cannot turn
    let mut ov = MapOverlay::new(None, 0);
    assert_eq!(parse("traffic+even+year", &r).unwrap().even, Some(true));
    assert_eq!(parse("rent+ratio", &r).unwrap().even, Some(false));
    assert!(is_word("rent+even"));
    ov.choose(&parse("rent+even", &r).unwrap());
    assert!(!ov.log(M::RENT) && ov.log(M::TRAFFIC));
    ov.set_even(M::PRICE, true);
    assert!(!ov.even.contains(&M::PRICE));
    ov.choose(&parse("rent+ratio", &r).unwrap());
    assert!(ov.log(M::RENT));
    // under a trend the scale is the trend's own, never by ratio
    assert!(!Scaling::log_of(M::RENT, Some(Span::Ten.into()), true));
    // the Scale's tooltip keeps the glossary's rules (docs/designs/words.md)
    let s = crate::words::sentences(SCALE_SAYS);
    assert!((1..=3).contains(&s.len()));
    for sen in &s {
        assert!(sen.split_whitespace().count() <= 18 && sen.ends_with('.') && !sen.contains([':', ';', '(', ')']), "{sen}");
    }
    assert!(crate::words::kept_out_in(SCALE_SAYS).is_empty(), "{:?}", crate::words::kept_out_in(SCALE_SAYS));
}

#[test]
fn a_stack_kept_by_name_reads_back_as_it_was_and_a_broken_line_is_left_out() {
    let market = READY[stack::ready("market").unwrap()].stack;
    let kept = Kept { name: "Coal round Melbeck".into(), stack: market, good: Some("coal".into()) };
    assert_eq!(kept.line(), "Coal round Melbeck\tfaded\tprice,reach,areas,traffic,-,people,price\tcoal");
    assert_eq!(Kept::parse(&kept.line()), Some(kept));
    let plain = Kept { name: "Only the borders".into(), stack: Stack::PLAIN.with(Row::Borders, M::AREAS), good: None };
    assert_eq!(Kept::parse(&plain.line()), Some(plain));
    // a measure not known, a measure in a row it cannot lie in, a base not known, no name
    for bad in ["A\tfaded\trent,-,-,-,-,gold\t-", "A\tfaded\tpeople,-,-,-,-,-\t-", "A\tsepia\t-,-,-,-,-,-\t-", "\tpaper\t-,-,-,-,-,-\t-", "A\tpaper"] {
        assert_eq!(Kept::parse(bad), None, "{bad}");
    }
}

#[test]
fn a_rows_box_turns_it_off_and_on_again_with_the_measure_it_held() {
    let mut ov = MapOverlay::new(stack::ready("market"), 0);
    ov.toggle(Row::Towns);
    assert_eq!(ov.stack.get(Row::Towns), None);
    ov.toggle(Row::Towns);
    assert_eq!(ov.stack.get(Row::Towns), Some(M::PEOPLE));
    // a row never held takes the first measure that may lie in it
    let mut ov = MapOverlay::new(stack::ready("rent"), 0);
    ov.toggle(Row::Contours);
    assert_eq!(ov.stack.get(Row::Contours), Some(M::RENT));
    ov.toggle(Row::Labels);
    assert!(ov.stack.get(Row::Labels).is_some_and(|m| m.row().rows.contains(&Row::Labels)));
}

#[test]
fn the_contours_lie_between_the_round_figures_and_are_labelled_where_they_cross() {
    // a ramp of figures, 0 to 99 along a row of a hundred squares, ten rows deep
    let mut r = strip();
    (r.w, r.h, r.n) = (100, 10, 1000);
    let grid: Vec<f32> = (0..1000).map(|c| (c % 100) as f32).collect();
    let levels = [0.0, 25.0, 50.0, 75.0];
    let words: Vec<String> = levels.iter().map(|v| format!("{v}")).collect();
    let (cells, labels) = contour_band(&r, &grid, &levels, &words);
    // the field rises by one at each level, in sixteen bits, plus one
    let u = |c: usize| ((cells[c * 4] as u32) << 8 | cells[c * 4 + 1] as u32) as f32 / 256.0 - 1.0;
    assert!((u(1) - 0.04).abs() < 0.01 && (u(30) - 1.2).abs() < 0.01 && (u(60) - 2.4).abs() < 0.01, "{} {} {}", u(1), u(30), u(60));
    // a figure right on a level lies a little above it, so that a plateau there is not all line
    assert!(u(25) > 1.02 && u(25) < 1.05, "{}", u(25));
    assert_eq!(cells[3], 255);
    // the lines at 25, 50 and 75 are labelled, each where it crosses, nine squares apart at least
    let mut got: Vec<&str> = labels.iter().map(|l| l.1.as_str()).collect();
    got.dedup();
    assert_eq!(got, ["25", "50", "75"]);
    for (p, w) in &labels {
        let v: f32 = w.parse().unwrap();
        assert!((p.0 - 0.5 - v).abs() < 1.01, "{w} at {p:?}");
    }
    // a square with no figure has none in the band
    let mut holes = grid.clone();
    holes[5] = f32::NAN;
    let (cells, _) = contour_band(&r, &holes, &levels, &words);
    assert_eq!(cells[5 * 4 + 2], 0);
}

#[test]
fn a_towns_people_are_its_figure_and_the_widest_disc_stands_for_a_round_one() {
    let r = strip();
    // the people of Ashby and Brill
    assert_eq!(measure::people(&r, 0, 0, 0), Some(100.0));
    assert_eq!(measure::people(&r, 0, 0, 1), Some(50.0));
    assert_eq!(round_up(100.0), 100.0);
    assert_eq!(round_up(101.0), 200.0);
    assert_eq!(round_up(0.3), 0.5);
}

#[test]
fn an_areas_output_is_the_books_sum_over_its_towns_and_a_rate_their_mean_by_people() {
    use crate::graph::{self, Area, Place};
    let mut r = strip_years(150);
    r.town_pop = (0..150).flat_map(|_| [100.0, 50.0]).collect();
    // an area round Ashby's square alone, then round both towns
    let ashby = Area::of(&r, (0.2, 0.0), (2.2, 1.0));
    assert_eq!(ashby.cells, [0, 1]);
    let both = Area::of(&r, (0.0, 0.0), (4.0, 1.0));
    for k in [0, 75, 149] {
        let books = |cells: &[usize]| (0..2).filter(|&t| cells.contains(&r.header.towns[t].node)).map(|t| r.holds.made(k, t, 0, 2).unwrap_or(0.0)).sum::<f32>();
        assert_eq!(graph::area_value(&r, k, M::MADE, 0, &|c| ashby.cells.contains(&c)), Some(books(&ashby.cells)));
        assert_eq!(graph::area_value(&r, k, M::MADE, 0, &|c| both.cells.contains(&c)), Some(books(&both.cells)));
        assert_eq!(books(&both.cells), 42.0);
    }
    // grain's price, Ashby's 1.0 with 100 people and Brill's 1.5 with 50, is 1.17 over the region
    let mean = graph::area_value(&r, 0, M::PRICE, 0, &|_| true).unwrap();
    assert!((mean - 175.0 / 150.0).abs() < 1e-5, "{mean}");
    assert!(graph::how(M::PRICE).contains("weighted by their people") && graph::how(M::MADE).contains("sum of its towns"));
    // a town's 150 years are 150 figures, and the region's line the same length
    let line = graph::series(&r, M::PRICE, 0, &Place::Town(1), 150);
    assert_eq!((line.len(), line.iter().filter(|v| v.is_finite()).count()), (150, 150));
    assert_eq!(graph::series(&r, M::MADE, 0, &Place::Region, 150)[3], 42.0);
    // a square follows its own figure, or its market town's
    assert_eq!(graph::square_value(&r, 0, M::PRICE, 0, 2), measure::price(&r, 0, 0, 0));
}

/// The five views with no figure of their own at a square or a town each give the graph a line:
/// market areas and town ground in km², residents, how rich the ground is, and what passed
/// through a square; the other two say why they have none.
#[test]
fn market_areas_deposits_and_traffic_give_the_graph_a_line() {
    use crate::graph::{self, Place};
    let r = strip_years(3);
    for m in M::all() {
        // (since 21 December Trade's line is what a town received from other towns, and
        // Migration's who arrived)
        assert_eq!(graph::follows(m), !matches!(m, M::WORKS | M::ROUTES), "{}", m.row().word);
    }
    let km2 = measure::SQUARE_KM2;
    // Ashby's market holds squares 1 and 2, Brill's square 3; a square reads its market's
    assert_eq!(graph::series(&r, M::AREAS, 0, &Place::Town(0), 3), [2.0 * km2; 3]);
    assert_eq!(graph::series(&r, M::AREAS, 0, &Place::Square(2), 3)[1], 2.0 * km2);
    assert_eq!(graph::series(&r, M::AREAS, 0, &Place::Region, 3)[2], 3.0 * km2);
    // coal: square 1 is the richest, square 2 a fifth of it, Brill's square none
    let coal = KINDS.iter().position(|k| k.field == "coal").unwrap();
    assert_eq!(graph::series(&r, M::DEPOSITS, coal, &Place::Square(1), 3)[0], 1.0);
    assert!((graph::series(&r, M::DEPOSITS, coal, &Place::Town(0), 3)[0] - 0.6).abs() < 1e-6);
    assert!((graph::series(&r, M::DEPOSITS, coal, &Place::Region, 3)[0] - 0.4).abs() < 1e-6);
    // traffic: each way counted once over the region, half at each of its ends
    let t = &r.traffic;
    let (a, b) = (t.weight(r.n, 0, 1, 0), t.weight(r.n, 0, 2, 0));
    assert!(a > 0.0 && b > 0.0);
    assert_eq!(graph::series(&r, M::TRAFFIC, 0, &Place::Square(2), 3)[0], 0.5 * (a + b));
    assert_eq!(graph::series(&r, M::TRAFFIC, 0, &Place::Town(1), 3)[0], 0.5 * b);
    assert!((graph::series(&r, M::TRAFFIC, 0, &Place::Region, 3)[0] - (a + b)).abs() < 1e-3 * (a + b));
    // this record keeps no town ground, so town growth and residents have no figure, and say so
    assert!(graph::series(&r, M::GROWTH, 0, &Place::Region, 3).iter().all(|v| v.is_nan()));
    assert!(graph::series(&r, M::RESIDENTS, 0, &Place::Town(0), 3).iter().all(|v| v.is_nan()));
    assert!(graph::how(M::AREAS).contains("sum of its towns") && graph::how(M::DEPOSITS).contains("squares' mean"));
}

#[test]
fn two_pins_give_two_lines_and_two_marks_and_the_region_lies_under_them() {
    use crate::graph::{lines, Graph, Place, PINS};
    let mut g = Graph::default();
    g.pin(Place::Town(0));
    g.pin(Place::Town(1));
    g.pin(Place::Town(1));
    let l = lines(&g, None);
    assert_eq!(l.iter().map(|l| (l.place.clone(), l.pin)).collect::<Vec<_>>(), [(Place::Region, None), (Place::Town(0), Some(1)), (Place::Town(1), Some(2))]);
    assert!(l[0].alpha < 0.5, "the region's line is faint");
    // the held place and the one rested on come after, each once
    g.hover = Some(Place::Square(2));
    let l = lines(&g, Some(Place::Town(1)));
    assert_eq!(l.len(), 4);
    assert_eq!(l[3].place, Place::Square(2));
    // four at most
    for c in 0..6 {
        g.pin(Place::Square(c));
    }
    assert_eq!(g.pins.len(), PINS);
}

#[test]
fn every_number_of_a_page_goes_to_the_map() {
    let r = strip_years(2);
    // the terms of a town's page and of a square's name their measures, with the good named
    assert_eq!(measure::of_term(&r, "Market area"), Some((M::PEOPLE, None)));
    assert_eq!(measure::of_term(&r, "Town"), Some((M::URBAN, None)));
    assert_eq!(measure::of_term(&r, "Methods"), Some((M::METHODS, None)));
    assert_eq!(measure::of_term(&r, "Price of grain, March 1751"), Some((M::PRICE, Some(0))));
    assert_eq!(measure::of_term(&r, "Output of coal per km\u{00b2}"), Some((M::MADE_KM2, Some(1))));
    assert_eq!(measure::of_term(&r, "Founded"), None);
    assert!(!measure::sends_term("Founded") && !measure::sends_term("Land, 1900"));
    for term in ["Market area", "Town", "Market", "Rent", "Way to market", "Wage", "Workers on the land", "Residents", "Town ground", "Price of grain", "Output of coal", "Busiest way, east", "Coal"] {
        assert!(measure::sends_term(term) && measure::of_term(&r, term).is_some(), "{term}");
    }
    // a click puts it in the Colour row, or with Shift in Contours where it may lie there, and a
    // total of towns in its own row; the rest of the stack stays
    let mut ov = MapOverlay::new(stack::ready("market"), 0);
    ov.send(M::RENT, None, true);
    assert_eq!((ov.stack.get(Row::Contours), ov.stack.get(Row::Colour)), (Some(M::RENT), Some(M::PRICE)));
    ov.send(M::PRICE, Some(1), false);
    assert_eq!((ov.stack.get(Row::Colour), ov.good), (Some(M::PRICE), 1));
    let mut plain = MapOverlay::new(None, 0);
    plain.send(M::PEOPLE, None, false);
    assert_eq!(plain.stack, Stack::PLAIN.with(Row::Towns, M::PEOPLE));
    // per km² and per head: Ashby's 100 people on two squares of 4 km², Brill's 50 on one; Ashby
    // grows 30 grain
    assert_eq!(measure::area_km2(&r, 1, 0), 2.0 * measure::SQUARE_KM2);
    assert_eq!(measure::density(&r, 1, 0, 0), Some(100.0 / (2.0 * measure::SQUARE_KM2)));
    assert_eq!(measure::made_km2(&r, 1, 0, 0), Some(30.0 / (2.0 * measure::SQUARE_KM2)));
    assert_eq!(measure::made_head(&r, 1, 0, 0), Some(0.3));
    assert_eq!(measure::made_km2(&r, 1, 1, 0), None, "Ashby raises no coal");
    // each washes the towns' market areas on its scale
    let w = wash_year(&r, 1, M::DENSITY, 0, None);
    assert!(w.legend.title.starts_with("People per km\u{00b2} in 1751"), "{}", w.legend.title);
    let at = |c: usize| [w.cells[c * 4], w.cells[c * 4 + 1], w.cells[c * 4 + 2]];
    assert_eq!(at(1), at(2), "one town's area is one tint");
    // the books' prices are the map's: the record keeps no copy of them
    assert_eq!(measure::price(&r, 1, 1, 1), Some(0.8));
    assert_eq!(measure::price(&r, 1, 0, 1), None, "Ashby has no price for coal");
}

#[test]
fn trade_is_arcs_from_seller_to_buyer_and_works_a_row_of_their_own() {
    let mut r = strip_years(2);
    // Ashby sells Brill 6 of coal twice and Brill sells Ashby 2; grain goes nowhere
    r.holds.flows = vec![Vec::new(), vec![crate::arcs::Flow { from: 0, to: 1, good: 1, qty: 6.0 }, crate::arcs::Flow { from: 0, to: 1, good: 1, qty: 6.0 }, crate::arcs::Flow { from: 1, to: 0, good: 1, qty: 2.0 }]];
    assert_eq!(crate::arcs::arcs(&r, 1, 1), [(0, 1, 12.0), (1, 0, 2.0)]);
    assert_eq!(crate::arcs::sums(&r, 1, 1), [(12.0, 2.0), (2.0, 12.0)]);
    assert!(crate::arcs::arcs(&r, 1, 0).is_empty() && crate::arcs::arcs(&r, 0, 1).is_empty());
    // the record's tables read as the books keep them: a year's rows by `off`, self-trade left out
    let off = [0, 0, 3];
    let key = [0, 1, 1, 1, 0, 1, 1, 1, 1];
    let val = [6.0, 9.0, 0.1, 2.0, 3.0, 0.1, 5.0, 5.0, 0.0];
    let f = crate::arcs::flows_of_books(&off, &key, &val, 0, 3);
    assert_eq!(f[1], [crate::arcs::Flow { from: 0, to: 1, good: 1, qty: 6.0 }, crate::arcs::Flow { from: 1, to: 0, good: 1, qty: 2.0 }]);
    assert!(f[0].is_empty() && f[2].is_empty());
    // its legend counts the arcs; the arcs' mesh tapers from seller to buyer
    let w = wash_year(&r, 1, M::TRADE, 1, None);
    assert!(w.legend.title.starts_with("Trade in coal, 1751") && w.legend.ends.starts_with("2 arcs"), "{:?}", w.legend);
    // a stack kept before the Works row (six rows) still reads, and one of seven is written
    let old = Kept::parse("mine\tfaded\tprice,-,areas,traffic,people,-\tcoal").expect("a six-row stack");
    assert_eq!((old.stack.get(Row::Flows), old.stack.get(Row::Towns), old.stack.get(Row::Works)), (Some(M::TRAFFIC), Some(M::PEOPLE), None));
    assert_eq!(old.line(), "mine\tfaded\tprice,-,areas,traffic,-,people,-\tcoal");
    assert_eq!(Kept::parse(&old.line()), Some(old));
    assert_eq!(stack::ready("trade").map(|i| READY[i].stack.get(Row::Flows)), Some(Some(M::TRADE)));
}

#[test]
fn migration_draws_each_pairs_net_and_rings_the_rest_round_its_towns() {
    let mut r = strip_years(2);
    let sea = isostate_core::record::FROM_SEA;
    // Ashby sends Brill 30 and Brill sends Ashby 10; 4 land at Brill from the sea; and the year's sum
    r.holds.moves = vec![Vec::new(), vec![(0, 1, 30.0), (1, 0, 10.0), (sea, 1, 4.0), (sea, sea, 44.0)]];
    let all = crate::arcs::moves(&r, 1);
    // the two ways set against each other: one arc, from Ashby to Brill, of 20
    assert_eq!(crate::arcs::net_moves(&all), [(0, 1, 20.0)]);
    assert_eq!(crate::arcs::people_drawn(&all), [(0, 1, 20.0)]);
    // a pair that cancels draws nothing
    assert!(crate::arcs::net_moves(&[(Some(0), 1, 5.0), (Some(1), 0, 5.0)]).is_empty());
    // the rings: Brill gained 24 (the settlers among them), Ashby lost 20
    let rings = crate::arcs::rings(&r, 1);
    assert_eq!(rings.len(), 2);
    assert_eq!((rings[0].0, rings[0].2), (0, false));
    assert_eq!((rings[1].0, rings[1].1, rings[1].2), (1, crate::arcs::RING_MAX, true));
    assert!(rings[0].1 < rings[1].1 && rings[0].1 > 0.0);
}

/// A key that began at the twentieth town had the largest town's wage of £1.58 read as £4
/// (planet 7, 1849): the scale of a figure of towns begins at the lowest of them.
#[test]
fn the_wages_key_begins_at_its_lowest_town_and_leaves_an_odd_high_one_out() {
    let mut r = strip_years(1);
    // the sea, and a square to each of six towns
    (r.n, r.w) = (7, 7);
    (r.terrain, r.catch) = (vec![0, 1, 1, 1, 1, 1, 1], (0..7).collect());
    r.n_towns = 6;
    r.header.towns = (0..6).map(|i| replay::Town { name: format!("Town {i}"), node: 1 + i, founded: 1750 }).collect();
    r.town_active = vec![1; 6];
    r.town_pop = vec![100.0; 6];
    r.town_wage = vec![1.58, 5.0, 6.0, 7.0, 8.0, 60.0];
    r.town_living = vec![3.0, 2.0, 2.0, 2.0, 2.0, 0.5];
    let e = year_ends_as(&r, 0, M::WAGES, 0, false).unwrap();
    assert_eq!((e.lo, e.hi), (1.58, 8.0));
    assert_eq!(year_ends_as(&r, 0, M::LIVING, 0, false).unwrap().lo, 0.5);
}

/// The key gives the lowest town's figure only where the scale begins at that town.
#[test]
fn a_key_over_many_years_does_not_call_its_low_end_the_years_lowest_town() {
    let mut r = strip_years(2);
    let n = r.town_wage.len() / 2;
    for w in &mut r.town_wage[n..] {
        *w *= 3.0;
    }
    let low = |k: usize, range| wash(&r, k, M::WAGES, 0, None, Scaling::reckon(&r, k, M::WAGES, 0, range)).legend.low;
    assert_eq!(low(1, Range::Year), "lowest \u{00a3}6.00");
    assert_eq!(low(1, Range::Whole), "and below");
    assert_eq!(low(0, Range::Whole), "lowest \u{00a3}2.00");
}

#[test]
fn real_income_is_read_beside_the_regions_and_gives_migration_its_reason() {
    let mut r = strip_years(2);
    // 100 people at 3 and 50 at 2, and the people of the poorer town leave for the other
    assert!((measure::living_region(&r, 1).unwrap() - 8.0 / 3.0).abs() < 1e-5);
    r.holds.moves = vec![Vec::new(), vec![(1, 0, 30.0)]];
    let w = wash_year(&r, 1, M::MIGRATION, 0, None);
    assert_eq!(w.legend.ways, ("Real income".to_string(), vec![("Brill to Ashby".to_string(), "2.00\u{00d7} to 3.00\u{00d7}".to_string())]));
    assert!(w.legend.note.starts_with("People move toward towns where real income is higher"), "{}", w.legend.note);
    assert!(said(&r, 1, 1, M::MIGRATION, 0, None).unwrap().ends_with("\nReal income\t3.00\u{00d7} at Ashby"));
    // after 1900 the pull is the wage and new jobs (city.rs), and the key says that instead
    r.y0 = 1901;
    let w = wash_year(&r, 1, M::MIGRATION, 0, None);
    assert_eq!(w.legend.ways, ("Wage".to_string(), vec![("Brill to Ashby".to_string(), "\u{00a3}3.00 to \u{00a3}2.00".to_string())]));
    assert_eq!(measure::of_term(&r, "Real income"), Some((M::LIVING, None)));
}

#[test]
fn a_goods_parts_turn_on_and_off_and_its_discs_and_rings_lie_on_one_scale() {
    // the three parts: any of them alone or together, and none is the plain map
    assert_eq!(stack::good_parts(&stack::good_stack([true, false, true])), Some([true, false, true]));
    assert_eq!(stack::good_parts(&READY[stack::ready("market").unwrap()].stack), None);
    let mut ov = MapOverlay::new(stack::ready("good"), 0);
    ov.toggle_part(1);
    assert_eq!(stack::good_parts(&ov.stack), Some([true, false, true]));
    ov.toggle_part(0);
    ov.toggle_part(2);
    assert!(!ov.on());
    // from another view, a part comes alone
    ov.set(stack::ready("rent"));
    ov.toggle_part(0);
    assert_eq!(ov.ready(), stack::ready("makers"));
    // grain made 30 and 12 in the two towns, and used 20 and 22: one scale for the discs and the
    // rings, so a disc of 30 is sqrt(30 / 22) as wide as a ring of 22
    let mut r = strip_years(1);
    r.town_active = vec![1; r.ny * r.n_towns];
    r.holds.used = (0..r.ny).flat_map(|_| [20.0, 3.0, 22.0, 2.0]).collect();
    let gm = GoodMarks::of(&r, 0, 0, true, true, false).unwrap();
    let (_, per) = measure::good_unit(&r, 0);
    assert_eq!(gm.hi, round_up(30.0 * per));
    let (disc, ring) = (gm.discs.iter().find(|d| d.0 == 0).unwrap().1, gm.uses.iter().find(|d| d.0 == 1).unwrap().1);
    assert!((disc / ring - (30.0f32 / 22.0).sqrt()).abs() < 1e-4, "{disc} {ring}");
    assert!((gm.made - 42.0 * per).abs() < 1e-3 && (gm.used - 42.0 * per).abs() < 1e-3);
    // the legend's three discs, the greatest first, and its title says the unit and the year
    let l = gm.disc_legend(&r, 0);
    assert_eq!(l.shapes.len(), 3);
    assert!(l.shapes[0].1 > l.shapes[1].1 && l.shapes[1].1 > l.shapes[2].1);
    assert!(l.title.starts_with("Output \u{00b7} ") && l.title.ends_with(" /yr \u{00b7} 1750"), "{}", l.title);
    // a legend's smaller figures are round
    assert_eq!((round_down(2500.0), round_down(450.0), round_down(1.0)), (2000.0, 200.0, 1.0));
}
