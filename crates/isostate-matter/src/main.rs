//! isostate-matter: what matter writes for the game.
//!
//! ```text
//! cargo run -p isostate-matter -- compile [--check]
//! ```
//!
//! `compile` writes every file of `data/matter/` (`export.rs`); `--check` writes nothing and fails if the files in
//! the checkout differ from what it would write.

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        Some("compile") => {
            let check = args.iter().any(|a| a == "--check");
            let root = isostate_matter::export::root();
            let t = std::time::Instant::now();
            let e = match isostate_matter::export::export(&root) {
                Ok(e) => e,
                Err(e) => {
                    eprintln!("{e}");
                    std::process::exit(1);
                }
            };
            for n in &e.notes {
                println!("{n}");
            }
            let differ = isostate_matter::export::differ(&root, &e.files);
            if check {
                if differ.is_empty() {
                    println!("data/matter/ is what the export writes ({:.1} s)", t.elapsed().as_secs_f64());
                } else {
                    eprintln!("data/matter/ differs from what the export writes: {}. Run cargo run -p isostate-matter -- compile", differ.join(", "));
                    std::process::exit(1);
                }
            } else {
                for (name, text) in &e.files {
                    let p = root.join("data").join("matter").join(name);
                    std::fs::write(&p, text).unwrap_or_else(|err| panic!("{}: {err}", p.display()));
                }
                println!("wrote data/matter/ ({} files, {} changed, {:.1} s)", e.files.len(), differ.len(), t.elapsed().as_secs_f64());
            }
        }
        _ => {
            eprintln!("usage: isostate-matter compile [--check]   (writes every file of data/matter/)");
            std::process::exit(2);
        }
    }
}
