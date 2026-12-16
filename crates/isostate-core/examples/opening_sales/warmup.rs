//! Optional experiment. Replay the warm-up with the single pooled opening card
//! each town will actually get. This happens after the measurement is complete.
use super::{World, gate_area};
use isostate_core::{econ, globeland, init_state, landfall, step_year};
use serde::Deserialize;
use std::fmt::Write;

#[derive(Deserialize)]
struct Report {
    sale: Vec<Sale>,
}

#[derive(Deserialize)]
struct Sale {
    good: String,
    per_head: f64,
    target_months: f64,
}

pub fn run(world: &World, measured: &str) -> Result<String, String> {
    let report: Report = toml::from_str(measured).map_err(|e| format!("measured sales: {e}"))?;
    // sim::init_before_firms puts twice stock0 on the shelves.
    let stocks = report.sale.into_iter().map(|s| (s.good, s.per_head * s.target_months / 2.0)).collect();
    let mut csv = String::from("start,seed,month,good,inventory,sold,asked,outflow\n");
    for start in landfall::STARTS {
        let (p, c) = world.prepare(start, &stocks)?;
        for (seed, words, _) in globeland::GATE_AREAS {
            let area = gate_area(&p, seed, words)?;
            let (mut st, mut rngs) = init_state(&area, &c);
            // sim::start_from, keeping the month's ledger and closing stocks.
            for y in 0..area.warmup_years {
                for m in 1..=12 {
                    let ledger = econ::month_ledger(&mut st, &c, &area);
                    if m == 12 {
                        step_year(&mut st, &c, &area, &mut rngs, c.start_year - area.warmup_years + y, &mut Vec::new(), true);
                    }
                    if y * 12 + m == 1 || y + 1 == area.warmup_years {
                        let residents = st.pop.iter().sum::<f64>();
                        for (g, name) in c.good_name.iter().enumerate() {
                            write!(csv, "{start},{seed},{},{name}", y * 12 + m).unwrap();
                            for source in [&st.inv, &ledger.sold, &ledger.asked, &st.outflow] {
                                let each = (0..st.T_max).map(|t| source[(t, g)]).sum::<f64>() / residents;
                                if !each.is_finite() {
                                    return Err(format!("non-finite warm-up value for {name} on area {seed}, {start}"));
                                }
                                write!(csv, ",{each}").unwrap();
                            }
                            csv.push('\n');
                        }
                    }
                }
            }
        }
    }
    Ok(csv)
}
