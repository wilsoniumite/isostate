//! Whether the year's cost graph and the towns' paths moved since the year
//! before, played on from a save: what `land::update_transport` would find
//! the same if it kept last year's (year-fast, 21 December 2026).
//!
//!     cargo run --profile work -p isostate-core --example graph_moves -- SAVE --years 5
use isostate_core::save::{self, Game};
use isostate_core::state_file::Packed;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let (_, mut g, _): (_, Game, Packed) = save::open_file(std::path::Path::new(&args[0])).expect("the save");
    let years: usize = arg("--years").map_or(5, |s| s.parse().unwrap());
    let snap = |g: &Game| {
        let st = &g.sim.st;
        (st.graph.w.clone(), st.graph.boat.clone(), st.graph.railed.clone(), st.town_active.clone(), st.dist.data.clone())
    };
    let mut was = snap(&g);
    for _ in 0..years {
        g.year().expect("a year");
        g.turn();
        let now = snap(&g);
        let edges = now.0.iter().zip(&was.0).filter(|(a, b)| a.to_bits() != b.to_bits()).count();
        let paths = now.4.iter().zip(&was.4).filter(|(a, b)| a.to_bits() != b.to_bits()).count();
        println!(
            "{}: {} of {} edges moved, boats the same {}, rails the same {}, towns the same {}, {} of {} town-to-square costs moved",
            g.last_year(),
            edges,
            now.0.len(),
            now.1 == was.1,
            now.2 == was.2,
            now.3 == was.3,
            paths,
            now.4.len()
        );
        was = now;
    }
}
