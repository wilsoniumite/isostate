//! The compile (docs/worlds/matter.md at v0.6.0): matter writes today's 30 goods, 7 land sectors and 51 methods as a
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
//! Try a later method with `--trades crates/isostate-matter/data/trades/spinning_mule.toml --out runs/wool`.
//! Try laundry soap with `--trades crates/isostate-matter/data/trades/hard_soap.toml --fixed-inputs soap_works --out runs/soap`.
//! Measure opening sales for that world before adding `--opening FILE`.
//! With `--keep-folded` the new works can still open but have no outside buyers.
//! Repeat `--trades FILE` to combine trades. To leave a single good with its
//! buyers, use `--fold GOOD` for that good instead of `--keep-folded`.
//! Repeat `--fixed-inputs METHOD` to keep those methods' material bills constant.
//! Repeat `--plant-bill FILE` for alternative construction bills for existing methods,
//! for example crates/isostate-matter/data/plant_trials/clay_shaft.toml.
//! With `--open-dear` a good without a land sector or known maker starts at
//! its ceiling price. Measure opening sales again for that comparison too.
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
    let mut mx = Matter::new();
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
        sizes: None,
    };
    let read = |p: &Path| std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e} (run from the repository's root)", p.display()));
    let content = read(&root.join("data").join("content.toml"));
    let tasks = read(&root.join("data").join("tasks.toml"));
    let mut hand = read(&get("--hand").map(PathBuf::from).unwrap_or_else(|| root.join("crates/isostate-matter/data/hand.toml")));
    let values = |flag: &str| {
        args.iter().enumerate().filter(|(_, key)| *key == flag).map(|(i, _)| {
            args.get(i + 1).filter(|s| !s.starts_with("--")).unwrap_or_else(|| panic!("{flag} expects a value")).clone()
        }).collect::<Vec<_>>()
    };
    let trades = values("--trades");
    let bills = values("--plant-bill");
    let folded = values("--fold");
    let fixed = values("--fixed-inputs");
    if !fixed.is_empty() {
        let names = toml::Value::try_from(&fixed).unwrap();
        hand.insert_str(0, &format!("fixed_inputs = {names}\n"));
    }
    let dear = args.iter().any(|k| k == "--open-dear");
    if dear {
        hand.insert_str(0, "open_dear = true\n");
    }
    let keep = args.iter().any(|k| k == "--keep-folded");
    if keep || !folded.is_empty() {
        assert!(!trades.is_empty(), "--keep-folded and --fold need --trades FILE");
        if keep {
            assert!(folded.is_empty(), "use --keep-folded or --fold GOOD");
            hand.insert_str(0, "keep_folded = true\n");
        } else {
            let names = toml::Value::try_from(&folded).unwrap();
            hand.insert_str(0, &format!("fold_good = {names}\n"));
        }
    }
    for file in &trades {
        let count = |s: &str| {
            let h = compile::read_hand(s).unwrap();
            h.trade.len() + h.technique.len()
        };
        let before = count(&hand);
        hand.push('\n');
        hand.push_str(&read(Path::new(file)));
        assert!(count(&hand) > before, "expected [[trade]] or [[technique]] in {file}");
    }
    if compile::read_hand(&hand).unwrap().trade.iter().any(|t| t.row == isostate_matter::soap::ROW) {
        isostate_matter::soap::add(&mut mx).unwrap();
    }
    for file in &bills {
        let before = compile::read_hand(&hand).unwrap().plant_bill.len();
        hand.push('\n');
        hand.push_str(&read(Path::new(file)));
        assert!(compile::read_hand(&hand).unwrap().plant_bill.len() > before, "expected [[plant_bill]] in {file}");
    }
    let commit = compile::tasks_commit(&root);
    let sales = match get("--opening").as_deref() {
        Some("game") => None,
        Some(file) => Some(read(Path::new(file))),
        None if args.iter().any(|k| k == "--opening") => panic!("--opening expects game or a file"),
        None if arm.methods && arm.land && arm.prices == Prices::Compiled && get("--hand").is_none() && trades.is_empty() && bills.is_empty() && fixed.is_empty() && !dear =>
            Some(read(&root.join("crates/isostate-matter/data/opening.toml"))),
        None => None,
    };
    let mut w = compile::compile_with_opening(&mx, &content, &tasks, &hand, &arm, &commit, sales.as_deref()).unwrap_or_else(|e| panic!("{e}"));
    if !trades.is_empty() || !bills.is_empty() || !fixed.is_empty() || dear {
        let dir = out.to_str().expect("expected an output path writable in TOML").replace('\\', "/");
        let flag = if keep { " --keep-folded" } else { "" };
        let files = trades.iter().map(|f| format!("--trades {f:?}")).collect::<Vec<_>>().join(" ");
        let folds = folded.iter().map(|g| format!(" --fold {g}")).collect::<String>();
        let open = if dear { " --open-dear" } else { "" };
        let methods = fixed.iter().map(|m| format!(" --fixed-inputs {m}")).collect::<String>();
        let plants = bills.iter().map(|f| format!(" --plant-bill {f:?}")).collect::<String>();
        let command = format!("{files}{flag}{folds}{methods}{plants}{open} --out {dir:?}").trim_start().to_string();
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
