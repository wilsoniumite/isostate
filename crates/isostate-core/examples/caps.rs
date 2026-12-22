//! Which of the rules' caps, guards and paces are reached in play, and how far
//! beyond the unbounded value stood (docs/designs/caps.md). Opens saved games,
//! plays a year on from each with the tally of `src/caps.rs` counting, and
//! writes a row a site.
//!
//!     cargo run --profile work -p isostate-core --features caps-count --example caps -- \
//!         --out DIR SAVE [SAVE ...]
//!
//! `DIR/<save>.tsv` holds a row for each site: its kind, how often it was
//! passed and reached, how often it was reached and moved the quantity by more
//! than a tenth, the same shares by weight, the median, nine-in-ten and
//! largest ratio of the unbounded value to the bounded, and the goods, towns
//! or trades it was reached at most. `DIR/<save>-over.tsv` holds the prices at
//! the ceiling and how far the year's shortages would have pushed each past it.
//! It writes nothing to the save it opens.
#![allow(non_snake_case)]
use std::io::Write;
use std::path::{Path, PathBuf};

use isostate_core::caps::{self, SITES, Site};
use isostate_core::save::{self, Game};
use isostate_core::state_file::Packed;
use isostate_globe::m;

fn main() {
    let mut out = PathBuf::new();
    let mut saves: Vec<String> = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if a == "--out" {
            out = PathBuf::from(args.next().expect("--out DIR"));
        } else {
            saves.push(a);
        }
    }
    assert!(out.is_dir(), "--out DIR, a folder that stands");
    for path in &saves {
        one(Path::new(path), &out);
    }
}

fn one(path: &Path, out: &Path) {
    let (_, mut g, _): (_, Game, Packed) = save::open_file(path).expect("the save");
    let name = path.file_stem().unwrap().to_string_lossy().into_owned();
    let from = g.last_year();
    caps::count(true);
    g.year().expect("a year");
    g.turn();
    caps::count(false);
    let (st, C) = (&g.sim.st, &g.sim.content);
    let towns = st.town_active.iter().filter(|&&a| a).count();
    let works = (0..st.F_count).filter(|&f| st.f_alive[f]).count();
    let people: f64 = (0..st.pop.len()).filter(|&t| st.town_active[t]).map(|t| st.pop[t]).sum();
    println!("{name}: {} to {}, {towns} towns, {works} works, {people:.0} people", from, g.last_year());

    // December's asking at its prices: all of it, and what stands at a ceiling
    let P = &g.sim.params;
    let at_top = |t: usize, k: usize| st.price[(t, k)] >= isostate_core::longrun::ceiling_at(st, P, C, t, k) * (1.0 - 1e-9);
    let (mut asked, mut top) = (0.0, 0.0);
    let old: std::collections::BTreeSet<(usize, usize)> = caps::pushes().into_keys().collect();
    for t in (0..st.T_max).filter(|&t| st.town_active[t]) {
        for k in (0..C.G).filter(|&k| isostate_core::prices::has_price(st, t, k)) {
            let v = st.requests[(t, k)] * st.price[(t, k)];
            asked += v;
            if old.contains(&(t, k)) && at_top(t, k) {
                top += v;
            }
        }
    }
    println!("  asked in December, at its prices: {asked:.0}, of it at a ceiling {top:.0} ({:.1}%)", 100.0 * top / asked);

    let all = caps::tallies();
    let mut file = std::io::BufWriter::new(std::fs::File::create(out.join(format!("{name}.tsv"))).expect("the table"));
    writeln!(file, "site\tkind\tplace\tpassed\thit\tfar\tshare\tfar_share\tweight_share\tweight_far\tmedian\tninety\tmost\tendless\tup\tbite\ttags\ttags_hit\ttop").unwrap();
    for &(site, id, kind, place, _) in SITES {
        let Some(t) = all.get(&site) else {
            writeln!(file, "{id}\t{kind}\t{place}\t0").unwrap();
            continue;
        };
        let share = |a: f64, b: f64| if b > 0.0 { a / b } else { 0.0 };
        let mut by: Vec<(usize, (u64, u64, f64))> = t.by.iter().map(|(&k, &v)| (k, v)).filter(|x| x.1.1 > 0).collect();
        by.sort_by(|a, b| b.1.1.cmp(&a.1.1).then(a.0.cmp(&b.0)));
        let top: Vec<String> = by.iter().take(8).map(|&(k, (p, h, _))| format!("{} {h}/{p}", tag(site, k, st, C))).collect();
        writeln!(
            file,
            "{id}\t{kind}\t{place}\t{}\t{}\t{}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.3}\t{:.3}\t{:.4e}\t{}\t{:.4}\t{:.4}\t{}\t{}\t{}",
            t.passed,
            t.hit,
            t.far,
            share(t.hit as f64, t.passed as f64),
            share(t.far as f64, t.passed as f64),
            share(t.weight_hit, t.weight),
            share(t.weight_far, t.weight),
            t.ratio(0.5),
            t.ratio(0.9),
            t.most,
            t.endless,
            share(t.up as f64, t.hit as f64),
            share(t.bite, t.weight),
            t.by.len(),
            by.len(),
            top.join(", ")
        )
        .unwrap();
    }
    let mut file = std::io::BufWriter::new(std::fs::File::create(out.join(format!("{name}-over.tsv"))).expect("the table"));
    writeln!(file, "good\ttown\tprice\tbases\tasked\ttimes_over_in_a_year").unwrap();
    for ((t, k), log) in caps::pushes() {
        writeln!(file, "{}\t{t}\t{:.4}\t{:.2}\t{:.3}\t{:.3}", C.good_name[k], st.price[(t, k)], st.price[(t, k)] / C.base_price[k], st.requests[(t, k)], m::exp(log)).unwrap();
    }
}

/// What a site is broken down by, by name.
fn tag(site: Site, k: usize, st: &isostate_core::state::State, C: &isostate_core::content::Content) -> String {
    use Site::*;
    match site {
        PriceTop | HeldUnpriced | ShortAtTop | PriceBottom | AnchorStep | PriceStep | OpenAt | DistrictPrice | ExpectPace | LineFull | KitchenShort | LandReach | HandInputs | BasisPace | LandLearn
        | PinFloor | TradeCap | ImportRoom | Crumb | PitTake | PitRoom | PitGlut | PitMemory | LineSearch => C.good_name[k].clone(),
        SmallShop | FillFloor | PaidHands | LineHands | HireWorks | SiteRent | Candidates | FoundSize | GrowthStep | GrowthCash | MostSize | IdleYears | IdleCut | LearnTop => {
            C.method_name[k].clone()
        }
        HireLand | LandPace | LandCrumb | LandAdopt => C.sector_name.get(k).cloned().unwrap_or_else(|| k.to_string()),
        IdeaYear => C.tech_name[k].clone(),
        _ if k < st.town_name.len() => format!("#{k}"),
        _ => k.to_string(),
    }
}
