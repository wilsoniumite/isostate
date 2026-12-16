//! The compile (docs/worlds/matter.md): matter writes today's 30 goods, 7 land sectors and 51 methods as a
//! world the game plays, `data/worlds/matter/`, from the hand file (`data/hand.toml`), matter's menu at
//! 1750 with its hand pass on, and the game's own content and tasks, read from the repository's root as they
//! stand when it runs.
//!
//!   cargo run --profile work -p isostate-matter --example compile -- --out data/worlds/matter \
//!       [--only methods|land] [--prices compiled|usual|today] [--gap FILE] [--hand FILE] [--opening game|FILE]
//!
//! Run from the repository's root. `--only methods` writes the methods alone (the land as today's), `--only
//! land` the land alone (the methods as today's); `--prices today` writes today's base prices by name in place
//! of the cards' own recursion. `--prices usual` includes the size premium at K0 in the recursion.
//! `--hand FILE` supplies an alternative hand file. `--gap FILE` saves the printed comparison.
//! The full world reads data/opening.toml. Use `--opening game` for the provisional world before
//! measuring a new table. Comparisons keep the game's stocks unless given their own table.
//!
//! Add a trade with `--trades crates/isostate-matter/data/trades/coke.toml --out runs/coke`.
//! Measure opening sales for that world before adding `--opening FILE`.
//! With `--keep-folded` the new works can still open but have no outside buyers.
//!
//! To look for a row by a piece of its name: `--rows PIECE` lists the menu's rows whose name holds it, with
//! their class, main output, hours and whether 1750 allows them, and writes nothing.

use std::path::{Path, PathBuf};

use isostate_matter::compile::{self, Arm, Matter, Prices};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let get = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
    let root = PathBuf::from(".");
    let t = std::time::Instant::now();
    let mx = Matter::new();
    eprintln!("matter at 1750 with its hand pass: {} goods, {} rows; {} rounds of the step's prices, {} ({:.1} s)", mx.m().goods.len(), mx.m().rows.len(),
        mx.rounds, if mx.settled { "settled" } else { "NOT settled" }, t.elapsed().as_secs_f64());
    if let Some(piece) = get("--rows") {
        print!("{}", mx.list_rows(&piece));
        return;
    }
    if let Some(piece) = get("--goods") {
        print!("{}", mx.list_goods(&piece));
        return;
    }
    let out = PathBuf::from(get("--out").expect("--out DIR (data/worlds/matter)"));
    let arm = Arm {
        methods: get("--only").as_deref() != Some("land"),
        land: get("--only").as_deref() != Some("methods"),
        prices: match get("--prices").as_deref() {
            None | Some("compiled") => Prices::Compiled,
            Some("usual") => Prices::Usual,
            Some("today") => Prices::Today,
            Some(x) => panic!("unknown price rule {x}, expected compiled, usual or today"),
        },
    };
    let read = |p: &Path| std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e} (run from the repository's root)", p.display()));
    let content = read(&root.join("data").join("content.toml"));
    let tasks = read(&root.join("data").join("tasks.toml"));
    let mut hand = read(&get("--hand").map(PathBuf::from).unwrap_or_else(|| root.join("crates/isostate-matter/data/hand.toml")));
    let trades = get("--trades");
    let keep = args.iter().any(|k| k == "--keep-folded");
    if keep {
        assert!(trades.is_some(), "--keep-folded needs --trades FILE");
        hand.insert_str(0, "keep_folded = true\n");
    }
    if args.iter().any(|k| k == "--trades") {
        let file = trades.as_deref().expect("--trades expects a file");
        hand.push('\n');
        hand.push_str(&read(Path::new(file)));
        assert!(!compile::read_hand(&hand).unwrap().trade.is_empty(), "expected [[trade]] in {file}");
    }
    let commit = compile::tasks_commit(&root);
    let sales = match get("--opening").as_deref() {
        Some("game") => None,
        Some(file) => Some(read(Path::new(file))),
        None if args.iter().any(|k| k == "--opening") => panic!("--opening expects game or a file"),
        None if arm.methods && arm.land && arm.prices == Prices::Compiled && get("--hand").is_none() && trades.is_none() =>
            Some(read(&root.join("crates/isostate-matter/data/opening.toml"))),
        None => None,
    };
    let mut w = compile::compile_with_opening(&mx, &content, &tasks, &hand, &arm, &commit, sales.as_deref()).unwrap_or_else(|e| panic!("{e}"));
    if let Some(file) = &trades {
        let dir = out.to_str().expect("expected an output path writable in TOML").replace('\\', "/");
        let flag = if keep { " --keep-folded" } else { "" };
        let command = format!("--trades {file:?}{flag} --out {dir:?}");
        let command = match get("--opening") {
            Some(path) => format!("{command} --opening {path:?}"),
            None => command,
        };
        for (name, text) in &mut w.files {
            if name == "params.toml" || name == "content.toml" {
                *text = text.replacen("--out data/worlds/matter", &command, 1);
            }
            if name == "params.toml" {
                for f in ["content.toml", "tasks.toml"] {
                    let path = toml::Value::String(format!("{dir}/{f}"));
                    *text = text.replace(&format!("\"data/worlds/matter/{f}\""), &path.to_string());
                }
                *text = text.replace("--params data/worlds/matter/params.toml --out runs/worlds/matter",
                    &format!("--params \"{dir}/params.toml\" --out \"{dir}/results\""));
            }
        }
    }
    std::fs::create_dir_all(&out).unwrap();
    for (name, text) in &w.files {
        std::fs::write(out.join(name), text).unwrap();
    }
    println!("{}", w.gap);
    if let Some(g) = get("--gap") {
        std::fs::write(g, &w.gap).unwrap();
    }
    eprintln!("written: {} ({} files, {:.1} s in all)", out.display(), w.files.len(), t.elapsed().as_secs_f64());
}
