//! Read the process and output for each workshop from tools/market_tasks.py.
//! Keep the labour already priced into the recipe. Only divide its hours.
use isostate_matter::{compile::{self, Matter}, kinds, labour};
use std::io;

fn main() -> Result<(), String> {
    let mx = Matter::new();
    let rows = &mx.m().rows;
    for line in io::stdin().lines() {
        let line = line.map_err(|e| e.to_string())?;
        let fields: Vec<_> = line.split('\t').collect();
        let [id, r, key, name] = fields[..] else { return Err(line) };
        let g = mx.good(key).ok_or_else(|| format!("{id}: missing output {key}"))?;
        let r = r.parse::<usize>().map_err(|_| line.clone())?;
        // Never follow a changed index on its own. Process names can repeat.
        let row = rows.get(r).ok_or_else(|| format!("{id}: missing process {r}"))?;
        if row.name != name || row.out_of(g) <= 0.0 {
            return Err(format!("{id}: check process {r} ({name}) and its output {key}"));
        }
        let hours = &mx.split[r];
        let k = hours.kind.ok_or_else(|| format!("{id}: process {r} has no kind"))?;
        let kind = &kinds::all()[k];
        if !labour::through_rule(kind) {
            println!("{id}\tkeyed");
        } else if hours.split.iter().sum::<f64>() == 0.0 {
            println!("{id}\tno hours");
        } else {
            println!("{id}\t{}", compile::shares_text(&compile::shares(&hours.split)));
        }
    }
    Ok(())
}
