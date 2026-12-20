//! How often the key grounds a region lacks, as its planet's globe says them
//! at the pick (`Globe::grounds`, `isostate_planet::key_grounds_of`: no planet
//! in hand), are the ones the game's world lacks when the region is laid flat
//! and built (`globeland::key_grounds_lacking`). For each planet named,
//! regions picked all over it as a player might click them, each moved where
//! the game would move it (`globeland::chosen_by`).
//!
//! Each region is printed with the globe's fields against the hand-over's, so
//! that one near its floor can be told from one far off; and the hand-over's
//! own nodes put through the same square rule (`globeland::key_nodes_of`) say
//! how much of a parting is the rule's and how much the globe's reading of the
//! nodes. The last lines count what the region card says of each ground
//! (`isostate_planet::grounds_words`: lacks, little, or nothing) against what
//! the game finds.
//!
//! cargo run -p isostate-planet --profile work --example grounds_agree -- 7 1 2 3 --regions 40

#![allow(non_snake_case)]

use std::time::Instant;

use isostate_core::globeland::{self, GlobeParams, KEY_GROUNDS, KEY_N};
use isostate_planet::globe::Globe;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mut seeds, mut per) = (Vec::new(), 40usize);
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--regions" {
            per = args.get(i + 1).and_then(|n| n.parse().ok()).expect("--regions N");
            i += 2;
            continue;
        }
        seeds.push(args[i].parse::<u64>().expect("a planet's number"));
        i += 1;
    }
    if seeds.is_empty() {
        seeds.push(7);
    }
    let P = isostate_core::params::default_params();
    let floors = KEY_GROUNDS.map(|(_, g)| isostate_core::prospect::floor_of(g));
    let (mut regions, mut same, mut rule_same) = (0usize, 0usize, 0usize);
    let (mut parted, mut near) = ([0usize; KEY_N], [0usize; KEY_N]);
    let mut lacking = [0usize; KEY_N];
    // what the card says of a ground (lacks, little, holds) against the game (lacks, holds)
    let mut card = [[0usize; 2]; 3];
    let mut ms = Vec::new();
    for seed in seeds {
        let t = Instant::now();
        let s = GlobeParams::game().settings().expect("the game's settings");
        let p = isostate_globe::make(seed, &s);
        let w = isostate_globe::wear(&p);
        eprintln!("planet {seed}: made in {:.0} s", t.elapsed().as_secs_f64());
        let t = Instant::now();
        let g = Globe::of(&p, &w, None);
        eprintln!("planet {seed}: its globe read in {:.1} s", t.elapsed().as_secs_f64());
        let lg = g.land_grid();
        let land = |q: isostate_globe::grid::V3| g.land.get(lg.cell_of(q));
        let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        let mut uniform = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 11) as f64 / (1u64 << 53) as f64
        };
        let (mut n, mut tries) = (0, 0);
        while n < per && tries < 50 * per {
            tries += 1;
            let la = (2.0 * uniform() - 1.0).asin().to_degrees();
            let lo = 360.0 * uniform() - 180.0;
            let Some(a) = globeland::chosen_by(&land, g.radius_km, (la, lo)) else { continue };
            n += 1;
            regions += 1;
            let t = Instant::now();
            let est = isostate_planet::key_grounds_of(&g, &a);
            ms.push(t.elapsed().as_secs_f64() * 1000.0);
            let f = isostate_globe::flat::hand_over(&p, &w, &a, &isostate_globe::flat::Frame::CORE_GLOBE);
            let area = globeland::Area::from_flat(&p, &w, &f);
            let rule = globeland::key_fields(&globeland::key_nodes_of(&area));
            let world = globeland::build(&area, seed, P.W, P.H, P.n_towns, &P.land);
            let game = globeland::key_grounds_lacking(&world);
            let (e, r) = (globeland::key_lacking(&est), globeland::key_lacking(&rule));
            let (says_lacks, says_little) = isostate_planet::grounds_words(&est);
            same += (e == game) as usize;
            rule_same += (r == game) as usize;
            for (k, (word, _)) in KEY_GROUNDS.iter().enumerate() {
                let (in_e, in_g) = (e.contains(word), game.contains(word));
                lacking[k] += in_g as usize;
                let said = if says_lacks.contains(word) { 0 } else if says_little.contains(word) { 1 } else { 2 };
                card[said][in_g as usize ^ 1] += 1;
                if in_e != in_g {
                    parted[k] += 1;
                    near[k] += ((est[k] / floors[k]) - 1.0).abs().lt(&0.5) as usize;
                }
            }
            let fields: Vec<String> = KEY_GROUNDS.iter().enumerate().map(|(k, (w, _))| format!("{w} {:.2}/{:.2}", est[k], rule[k])).collect();
            println!(
                "planet {seed} at {:6.1} {:7.1}: the game lacks {:?}, the globe says {:?}{}; fields (globe/hand-over) {}",
                a.lat.to_degrees(),
                a.lon.to_degrees(),
                game,
                e,
                if r != game { format!(", the hand-over's nodes {r:?}") } else { String::new() },
                fields.join(", ")
            );
        }
    }
    ms.sort_by(|a, b| a.total_cmp(b));
    println!(
        "{regions} regions: the globe says what the game finds at {same} ({:.0}%), the hand-over's nodes through the same rule at {rule_same}; the globe's reading took {:.1} ms at the median",
        100.0 * same as f64 / regions.max(1) as f64,
        ms.get(ms.len() / 2).copied().unwrap_or(0.0)
    );
    for (k, (w, _)) in KEY_GROUNDS.iter().enumerate() {
        println!("  {w}: the game lacks it in {} regions; the globe parts from it in {} ({} of them with its field within half its floor of the floor)", lacking[k], parted[k], near[k]);
    }
    let (lo, hi) = isostate_planet::LITTLE;
    println!("the card, a ground at a time (lacks below {lo} of its floor, little to {hi} of it):");
    for (said, word) in ["lacks", "little", "holds (said by no word)"].iter().enumerate() {
        println!("  {word}: {} where the game lacks it, {} where it holds it", card[said][0], card[said][1]);
    }
}
