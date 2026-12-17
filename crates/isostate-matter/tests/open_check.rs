//! The source check against open data as a test (docs/designs/matter-sources.md, "The second check: open data, run by anyone"): it runs
//! `examples/open_check.rs` on the snapshots committed in `data/open/` and prints the report (run
//! with `-- --nocapture` to read it).
//!
//!   cargo test --profile work -p isostate-matter --test open_check -- --nocapture
//!
//! It reads files only: Rust's standard library has no network, and nothing here fetches. The
//! snapshots are fetched again, when wanted, by `tools/open_fetch.py`. A report, never a gate: the
//! test fails only if a file will not parse, a snapshot lacks its source, licence or date line,
//! or a row of the five tables in scope is neither compared nor counted as not covered. It never
//! fails on a disagreement.

#[path = "../examples/open_check.rs"]
#[allow(dead_code)]
mod open_check;

#[test]
fn the_snapshots_are_read_offline_and_every_row_is_counted() {
    let c = open_check::run(&[]).unwrap_or_else(|e| panic!("the check did not run: {e}"));
    println!("{}", c.text);
    for s in open_check::SNAPSHOTS {
        let head = c.heads.get(s).unwrap_or_else(|| panic!("{s}: not read"));
        for key in ["source", "licence", "fetched"] {
            assert!(head.iter().any(|(k, v)| k == key && !v.is_empty()), "{s}: no '# {key}:' line");
        }
    }
    for f in open_check::FILES {
        let (rows, covered) = c.rows[f];
        let in_table = c.items.iter().filter(|i| i.file == f).map(|i| i.row.as_str()).collect::<std::collections::BTreeSet<_>>().len();
        assert_eq!(rows, in_table, "{f}: rows counted twice or missed");
        assert!(covered <= rows, "{f}: more rows covered than it has");
        // every property of every row is one cell, compared, not comparable or not covered
        let props: std::collections::BTreeSet<&str> = c.items.iter().filter(|i| i.file == f).map(|i| i.prop.as_str()).collect();
        for p in props {
            let n = c.items.iter().filter(|i| i.file == f && i.prop == p).count();
            assert_eq!(n, rows, "{f} {p}: {n} cells for {rows} rows");
        }
    }
    // the table's own count of rows, read apart, agrees
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
    for f in ["elements.csv", "compounds.csv", "minerals.csv", "prices.csv"] {
        let t = isostate_matter::csv::Table::parse(&std::fs::read_to_string(data.join(f)).unwrap());
        assert_eq!(t.rows.len(), c.rows[f].0, "{f}: the check saw {} rows, the table has {}", c.rows[f].0, t.rows.len());
    }
    let deposits = std::fs::read_to_string(data.join("deposits.toml")).unwrap();
    assert_eq!(deposits.matches("[[deposit]]").count(), c.rows["deposits.toml"].0, "deposits.toml: rows");
}
