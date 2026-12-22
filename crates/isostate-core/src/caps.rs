//! How often each cap, floor, guard and pace of the rules is reached
//! (docs/designs/caps.md): a tally a probe reads (`examples/caps.rs`), and
//! nothing the game reads.
//!
//! The tally exists only under the cargo feature `caps-count`. Without it
//! every `caps!` line in the rules is compiled to nothing, so the game holds
//! no test, no lock and no table for it. A feature, and not a table switched
//! on by the example, because some sites are passed a hundred million times in
//! a year (each square of land and use, each works' hands) and even an
//! unswitched test there would be paid by every game.
//!
//! A line reads what the rule has already worked out and writes it here:
//! `caps!(Site, tag, weight, wanted, got)`, `wanted` being the quantity with
//! no bound, `got` what the rule let it be, `tag` the good, the town or the
//! method it is broken down by, and `weight` what the passing counts for in
//! the share by weight (people, hands, money), 1 where nothing better is at
//! hand. It changes nothing it reads.

/// Tallies one passing of a bound. Nothing without the feature `caps-count`.
#[macro_export]
macro_rules! caps {
    ($site:ident, $tag:expr, $weight:expr, $wanted:expr, $got:expr) => {
        #[cfg(feature = "caps-count")]
        {
            $crate::caps::note($crate::caps::Site::$site, $tag as usize, $weight as f64, $wanted as f64, $got as f64);
        }
    };
}

#[cfg(feature = "caps-count")]
pub use on::*;

#[cfg(feature = "caps-count")]
mod on {
    use std::collections::BTreeMap;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicBool, Ordering};

    use isostate_globe::m;

    macro_rules! sites {
        ($($name:ident $kind:literal $place:literal $what:literal;)*) => {
            /// The sites counted, by the page's name for each.
            #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
            pub enum Site { $($name),* }
            /// Each site: its name, its kind (`cap`, `pace`, `safeguard`), where it is, what it holds.
            pub const SITES: &[(Site, &str, &str, &str, &str)] = &[$((Site::$name, stringify!($name), $kind, $place, $what)),*];
        };
    }

    sites! {
        PriceTop "cap" "longrun.rs ceiling_at, prices.rs mark" "price of a good on the old rule: at most 40 bases (or its reckoned cost)";
        ShortAtTop "cap" "prices.rs mark" "of the prices at the top: asked over sold";
        HeldUnpriced "cap" "prices.rs hold_unpriced" "a good with no price in a town stands at its ceiling (still asked for there)";
        PriceBottom "cap" "longrun.rs floor, prices.rs mark" "price of a good on the old rule: at least 0.05 bases";
        AnchorStep "pace" "prices.rs MAX_STEP (anchor)" "the anchor moves at most 12% a month";
        PriceStep "pace" "prices.rs MAX_STEP (price)" "the price moves at most 12% a month";
        OpenAt "cap" "prices.rs open_new" "a good's first price held within floor and ceiling";
        DistrictPrice "cap" "peopling.rs move_with_cells" "a town's price after a change of market within floor and ceiling";
        ExpectPace "pace" "econ.rs, expect_rate 0.3" "the price the land expects follows the price by 0.3 a month";
        LineFull "cap" "line.rs solve" "every way full: priced at the next works' or the dearest way's cost (asked over given)";
        KitchenShort "cap" "line.rs solve, shelf" "a short shelf's price is the kitchens' alone (theirs over the town's)";
        LandReach "cap" "line/land.rs steps" "the land's price climbs at most a month's keeping a month (the kitchens' price over it)";
        HandInputs "cap" "line/sweep.rs find" "the hand's making capped by what came of its inputs last month";
        HomeHours "cap" "line.rs take_hands" "making at home cut to the hours the town has";
        HomeFloor "cap" "line/sweep.rs, home_floor" "an hour at home is never under the wage's worth (floor over what the hours asked would set)";
        HomeReach "safeguard" "line.rs HOME_REACH" "an hour at home at most 1,000 floors";
        HomePace "pace" "line/sweep.rs HOME_STEP" "an hour at home's price moves 0.15 of the way a month";
        BasisPace "pace" "line/sweep.rs BASIS" "a works' reckoned price of a made good moves a third of the way a month";
        LandLearn "pace" "line.rs LAND_LEARN" "what works expect to get of the land's goods moves 0.3 of the way a month";
        LineHands "pace" "line.rs run_of" "a works' capacity on the line held to the hands that come this month";
        WageTop "cap" "econ.rs bracket, hands.rs" "the wage at most doubles in a month, then the hands are rationed (hands asked over had)";
        WageBottom "cap" "econ.rs bracket" "the wage at most halves in a month (hands for hire over asked)";
        WageBounds "safeguard" "longrun.rs WAGE_LO, WAGE_HI" "the wage within 0.02 and 500 of 1750's";
        HireLand "pace" "econ.rs labor_adjust_ex" "the land's hands move 0.15 of the way a month";
        HireWorks "pace" "econ.rs labor_adjust_firm" "a works' hands move 0.35 of the way a month";
        FillFloor "safeguard" "econ.rs, 0.05" "a works reckons on at least a twentieth of its inputs";
        PaidHands "safeguard" "econ.rs, 1.5" "a works pays at most one and a half times the hands its make took";
        SmallShop "safeguard" "econ.rs unit_factors, 10" "a small shop's penalty stops at a hundredth of the usual size";
        PinFloor "cap" "econ.rs Pin" "a delivered price is at least a quarter of the town's";
        PaidShare "cap" "econ.rs paid_share, money.rs" "merchants pay the makers no more than they hold and may borrow (owed over paid)";
        HandsPaid "cap" "econ.rs hands_paid" "the land's hands are paid short past what the landlords can bear";
        ImportPurse "cap" "econ.rs trade" "merchants bring in no more than they can pay for";
        Borrow "cap" "money.rs room" "borrowing held to stock worth 8 months' sales and what lenders spare";
        TradeCap "cap" "agents.rs, trade_cap 0.3" "a town ships at most 0.3 of its stock of a good a month";
        ImportRoom "cap" "agents.rs accept_imports" "a town takes in no more than a month's asking and its target stock";
        WoodShare "safeguard" "econ.rs, 0.05" "a wood's felling is read on at least a twentieth of its square";
        Crumb "safeguard" "prices.rs UNIT_CRUMB" "under a hundredth of a unit asked, sold or brought, the price stands still";
        MovesOut "cap" "people.rs migration" "at most 5% of a town leaves in a year";
        MovesIn "cap" "peopling.rs limit_arrivals" "a town takes in at most a tenth of its people a year";
        FoundPeople "cap" "peopling.rs found_people" "a new town's district holds at least 3,000 people (worth founding, too few)";
        FoundRest "cap" "peopling.rs donor_rest, donor_max" "a town gives at most a fifth, and rests 8 years (worth founding, refused)";
        CarterCap "cap" "carting.rs max_share" "carters are at most half the hands";
        CarterPace "pace" "carting.rs adjust" "carters move a quarter of the way a month";
        NavvyCap "cap" "canals.rs NAVVY_MAX_SHARE" "navvies are at most a fifth of the hands";
        NavvyPace "pace" "canals.rs NAVVY_ADJUST" "navvies move a quarter of the way a month";
        MenderCap "cap" "crossings.rs MENDER_MAX_SHARE" "road menders are at most a tenth of the hands";
        MenderPace "pace" "crossings.rs MENDER_ADJUST" "road menders move a quarter of the way a month";
        TeacherCap "cap" "purse.rs TEACHERS_MOST" "teachers are at most a quarter of the hands";
        StaffCap "cap" "university.rs HANDS_MOST" "a university's staff is at most a quarter of the hands";
        SinkerCap "safeguard" "mines.rs take_crews, 0.1" "sinkers are at most a tenth of the hands";
        PitTake "cap" "mines.rs merchants_take" "pits raise only what the merchants take (could raise over taken)";
        PitRoom "cap" "mines.rs year_room" "new pits add at most 0.15 of a month's market a year (one may always open)";
        PitGlut "cap" "mines.rs glutted" "no pit is sunk where the shelves hold 4 months";
        PitSurface "cap" "mines.rs CELL_LIMIT" "pit heads take at most half a square";
        PitMemory "pace" "mines.rs memory" "a prospect is believed 0.3 of the way a year";
        RentHalf "cap" "ground.rs month" "house rent is at most half a budget";
        RentPace "pace" "ground.rs month" "house rent moves a third of the way a month";
        DensTop "cap" "ground.rs, floors" "a square's floors stop at 1.5, or 3 with the frame";
        DensPace "pace" "ground.rs dens_rate" "a square's building moves at most 2% a year";
        TownShare "cap" "towns.rs year" "townsfolk are 4% and 0.8 of the works' share, held between 6 and 95%";
        LandPace "pace" "land.rs land_adjust" "a square's use moves 0.2 of the way a year";
        LandCrumb "safeguard" "land.rs, 0.01" "a use under a hundredth of a square is none";
        PlantWorth "cap" "firms.rs plant_worth" "a plant is reckoned at no less than a year of its run's cost (a year's cost over its bill)";
        SiteRent "safeguard" "firms.rs, 0.01" "a site's rent bid is at least 0.01 a month";
        Candidates "cap" "firms.rs, entry.rs candidates" "a founder looks at 32 squares";
        Pool "cap" "firms.rs town_pool" "a town's founders put up at most a quarter of the owners' cash (cost over pool)";
        FoundSize "cap" "firms.rs entry" "a new works' size cut by its square or the town's purse";
        GrowthStep "pace" "firms.rs review" "a works grows at most half its size a year";
        GrowthCash "cap" "firms.rs review" "a works grows only on its own cash, half the cost";
        MostSize "cap" "works.rs max_K" "a works outside the blocks takes at most 0.8 of its square";
        IdleYears "pace" "firms.rs IDLE_YEARS" "a works nobody needs closes after three years (years of loss, not closed)";
        IdleCut "pace" "firms.rs review, 0.85" "a works that runs under a quarter sheds 15% a year";
        LearnTop "cap" "firms.rs learn_cap" "a method's learning stops at 4";
        LandAdopt "pace" "machines.rs life_months" "the land's machines move 1/96 of the way a month";
        TaskUp "pace" "tasks.rs toward, adopt_years" "machines for tasks move 1/96 of the way a month";
        TaskDown "pace" "tasks.rs toward, wear" "machines for tasks leave no faster than they wear";
        TaskReach "cap" "tasks.rs reach" "a machine takes no task past its reach (share it would pay to take over reach)";
        Subscribe "cap" "ways.rs subscribe" "a line raises at most 35% of its landlords' cash and 8% of its households'";
        LineCall "cap" "ways.rs progress" "a line short of cash calls a tenth of its landlords' cash a month";
        LineMeans "cap" "ways.rs within_means" "a line orders no more than its cash pays for";
        LinesMost "safeguard" "railways.rs, canals.rs MAX_PROJECTS" "40 railways and 12 canals building at once";
        QuayBudget "cap" "ports.rs budget" "a quay costs at most what the harbour's rate pays off";
        RoadBudget "cap" "highways.rs WORKS_SHARE" "the state's roads cost at most 1% of last year's pay";
        IdeaYear "cap" "tech.rs sought_from" "no idea before history's year (its causes met, waiting on the year)";
        KnowReach "cap" "tech.rs diffusion" "contact with other towns counts at most as one town at the door";
        RateCap "cap" "purse.rs rate_cap" "the state takes at most half of pay";
        SchoolPace "pace" "purse.rs year_room" "schools grow by 0.15 of the law a year";
        PayGrowth "safeguard" "purse.rs close_year" "the budget reckons on pay growing between -5 and 10%";
        CareCap "cap" "care.rs cap" "care takes at most half of the richer wants";
        JobsPull "cap" "city.rs pull" "new works' pull on movers stops at half the hands";
        Hazard "safeguard" "ages.rs hazards" "at most nine in ten of an age die in a year";
        FishLeast "cap" "fish.rs LEAST_STOCK" "a fished water keeps a fiftieth of its fish";
        ReckonPasses "safeguard" "reckoning.rs PASSES" "the year's reckoning stops at 200 passes";
        WageRoot "safeguard" "econ.rs excess_demand_root" "the wage's search gives up after 100 steps and halves instead";
        LineSearch "safeguard" "line/land.rs hold" "the search for the price that keeps the land's hands stops at 60 steps";
    }

    /// One site's tally.
    #[derive(Clone, Debug, Default)]
    pub struct Tally {
        /// Times the site was passed, and times the bound moved the quantity.
        pub passed: u64,
        pub hit: u64,
        /// Of the hits, those that moved it by more than a tenth.
        pub far: u64,
        /// The same by weight.
        pub weight: f64,
        pub weight_hit: f64,
        pub weight_far: f64,
        /// How far the unbounded value stood beyond, as a ratio of one or more:
        /// hits by the ratio's log in hundredths, and the largest. A quantity
        /// with nought on one side has no ratio and is counted in `endless`.
        pub logs: BTreeMap<i64, u64>,
        pub most: f64,
        pub endless: u64,
        /// Hits whose unbounded value was the larger.
        pub up: u64,
        /// The passings' logs of the ratio, each held to ln 10, weighed and added up.
        pub bite: f64,
        /// Passed and hit by tag.
        pub by: BTreeMap<usize, (u64, u64, f64)>,
    }

    impl Tally {
        /// The ratio a share `q` of the hits stood under.
        pub fn ratio(&self, q: f64) -> f64 {
            let n: u64 = self.logs.values().sum();
            if n == 0 {
                return f64::NAN;
            }
            let at = ((n - 1) as f64 * q) as u64;
            let mut seen = 0;
            for (&k, &c) in &self.logs {
                seen += c;
                if seen > at {
                    return m::exp(k as f64 / 100.0);
                }
            }
            self.most
        }
    }

    static ON: AtomicBool = AtomicBool::new(false);
    static TALLIES: Mutex<BTreeMap<Site, Tally>> = Mutex::new(BTreeMap::new());
    static PUSHED: Mutex<BTreeMap<(usize, usize), f64>> = Mutex::new(BTreeMap::new());

    /// Empties the tallies and starts counting, or stops.
    pub fn count(on: bool) {
        if on {
            TALLIES.lock().unwrap().clear();
            PUSHED.lock().unwrap().clear();
        }
        ON.store(on, Ordering::SeqCst);
    }

    /// The tallies as they stand.
    pub fn tallies() -> BTreeMap<Site, Tally> {
        TALLIES.lock().unwrap().clone()
    }

    pub fn note(site: Site, tag: usize, weight: f64, wanted: f64, got: f64) {
        if !ON.load(Ordering::Relaxed) || wanted.is_nan() || got.is_nan() {
            return;
        }
        let weight = if weight.is_finite() { weight.max(0.0) } else { 0.0 };
        let hit = (wanted - got).abs() > 1e-9 * wanted.abs().max(got.abs());
        let ratio = if wanted > 0.0 && got > 0.0 && wanted.is_finite() && got.is_finite() { (wanted / got).max(got / wanted) } else { f64::INFINITY };
        let mut all = TALLIES.lock().unwrap();
        let t = all.entry(site).or_default();
        t.passed += 1;
        t.weight += weight;
        let by = t.by.entry(tag).or_default();
        by.0 += 1;
        if !hit {
            return;
        }
        by.1 += 1;
        by.2 += weight;
        t.hit += 1;
        t.up += (wanted > got) as u64;
        t.bite += weight * m::ln(ratio.min(10.0));
        t.weight_hit += weight;
        if ratio > 1.1 {
            t.far += 1;
            t.weight_far += weight;
        }
        if ratio.is_finite() {
            *t.logs.entry((100.0 * m::ln(ratio)) as i64).or_default() += 1;
            t.most = t.most.max(ratio);
        } else {
            t.endless += 1;
        }
    }

    /// The push past the ceiling a month's shortage gave an anchor held there
    /// (`prices::mark`), in logs, added up over the months counted: how far
    /// over the ceiling the price would stand had nothing answered it.
    pub fn push(t: usize, g: usize, over: f64) {
        if ON.load(Ordering::Relaxed) && over > 0.0 {
            *PUSHED.lock().unwrap().entry((t, g)).or_default() += over;
        }
    }

    /// The pushes by town and good.
    pub fn pushes() -> BTreeMap<(usize, usize), f64> {
        PUSHED.lock().unwrap().clone()
    }
}
