//! How much of the books' history is nought (books-sparse, 21 December 2026):
//! each large table's rows and numbers, those not nought, and those of the
//! town slots not yet in use.
//!
//!     cargo run --profile work -p isostate-core --example books_sparsity -- SAVE
#![allow(non_snake_case)]
use isostate_core::accounts::{KG, KL, KM};
use isostate_core::save;

fn main() {
    let path = std::env::args().nth(1).expect("a save");
    let (_, g, _) = save::open_file(std::path::Path::new(&path)).expect("the save");
    let st = &g.sim.st;
    let C = &g.sim.content;
    let b = &st.acct;
    let n = b.hist.n;
    let T = st.T_max;
    println!("{path}: {n} years, {T} town slots, {} named, {} active now", st.town_name.len(), st.town_active.iter().filter(|&&a| a).count());
    for (name, width, per_town) in [("goods", KG, C.G), ("methods", KM, C.M), ("land", KL, C.NS)] {
        let (mut rows, mut live_rows, mut cells, mut live, mut empty_slot_live) = (0usize, 0usize, 0usize, 0usize, 0usize);
        let (mut changed, mut changed_rows) = (0usize, 0usize);
        let (mut since, mut since_rows) = (0usize, 0usize);
        let mut before: Vec<f32> = Vec::new();
        let first: Vec<f32> = match name {
            "goods" => b.year(0).unwrap().goods.to_vec(),
            "methods" => b.year(0).unwrap().methods.to_vec(),
            _ => b.year(0).unwrap().land.to_vec(),
        };
        for k in 0..n {
            let rec = b.year(k).unwrap();
            let table: &[f32] = match name {
                "goods" => &rec.goods,
                "methods" => &rec.methods,
                _ => &rec.land,
            };
            let towns = &rec.towns;
            let this = table.to_vec();
            for t in 0..T {
                let pop = towns[t * isostate_core::accounts::KT];
                for x in 0..per_town {
                    let row = &table[(t * per_town + x) * width..][..width];
                    let nz = row.iter().filter(|v| v.to_bits() != 0).count();
                    let base = &first[(t * per_town + x) * width..][..width];
                    let ch = row.iter().zip(base).filter(|(a, b)| a.to_bits() != b.to_bits()).count();
                    changed += ch;
                    changed_rows += (ch > 0) as usize;
                    if k > 0 {
                        let prev = &before[(t * per_town + x) * width..][..width];
                        let ch = row.iter().zip(prev).filter(|(a, b)| a.to_bits() != b.to_bits()).count();
                        since += ch;
                        since_rows += (ch > 0) as usize;
                    }
                    rows += 1;
                    cells += width;
                    live += nz;
                    if nz > 0 {
                        live_rows += 1;
                        if pop == 0.0 {
                            empty_slot_live += nz;
                        }
                    }
                }
            }
            before = this;
        }
        println!("    against the year before: rows changed {since_rows}, numbers changed {since}; kept so about {:.1} MB", (since_rows * 8 + since * 4) as f64 * 1e-6);
        println!(
            "  {name}: {:.1} MB dense; rows {rows}, not nought {live_rows} ({:.1}%); numbers {cells}, not nought {live} ({:.1}%), {empty_slot_live} of them in slots of no people; sparse about {:.1} MB",
            cells as f64 * 4e-6,
            100.0 * live_rows as f64 / rows.max(1) as f64,
            100.0 * live as f64 / cells.max(1) as f64,
            (live_rows * 8 + live * 4) as f64 * 1e-6
        );
        println!("    against the first year: rows changed {changed_rows}, numbers changed {changed}; kept so about {:.1} MB", (changed_rows * 8 + changed * 4) as f64 * 1e-6);
    }
}
