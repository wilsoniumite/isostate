//! Inventory of the standard Matter compile. Run from the repository root.
//!
//! cargo run --locked --profile work -p isostate-matter --example catalogue -- [--out DIR] [--year 1750] [--good nat:coke]
//!
//! With no arguments this prints the decades and writes nothing. Supply is
//! possible at the compiler's prices in that decade, before local scarcity,
//! actual discoveries and demand. With --out, join goods.tsv and processes.tsv
//! through flows.tsv using the numeric ids, and find the rows actually used
//! in cards.tsv. Quantity is per run of the raw process, before any folding
//! or credit for another output. The world map is global, before card-specific
//! overrides. Empty dates mean not reached by 2050. kg_goods counts
//! goods the chemical menu measures by mass. Some products use a
//! functional unit, even if its later conversion is also one kilogram.
//! world.tsv includes goods with no menu counterpart. omissions.tsv
//! records inputs the existing compiler does not carry into its cards.

use isostate_matter::catalogue::{Catalogue, Role};
use isostate_matter::compile::{self, Arm, Game, Matter, Written};
use isostate_matter::history;
use std::fmt::Write;
use std::path::Path;

fn date(d: Option<i32>) -> String {
    d.map_or_else(String::new, |year| year.to_string())
}

fn list(ids: &[usize], cat: &Catalogue) -> String {
    ids.iter().map(|&g| cat.goods[g].key.as_str()).collect::<Vec<_>>().join(";")
}

fn tables(dir: &Path, year: i32, game: &Game, mx: &Matter, cat: &Catalogue, w: &Written, eras: &str) -> Result<(), String> {
    let m = mx.m();
    let mut world = String::from("world_good\tkg_per_unit\tmapped\tland\tcompiled\tkept\n");
    for g in &game.goods {
        let kg = game.unit_kg(&g.name).map(|k| k.to_string()).unwrap_or_default();
        let mapped = cat
            .goods
            .iter()
            .filter(|x| x.world.as_ref().is_some_and(|(key, _)| key == &g.name))
            .count();
        let land = w
            .land
            .iter()
            .filter(|s| s.good == g.name)
            .map(|s| s.sector.as_str())
            .collect::<Vec<_>>();
        let methods = w
            .cards
            .iter()
            .filter(|c| c.output == g.name)
            .map(|c| c.method.as_str())
            .collect::<Vec<_>>();
        let kept = game
            .methods
            .iter()
            .filter(|m| m.output == g.name && w.kept.iter().any(|(key, _)| key == &m.name))
            .map(|m| m.name.as_str())
            .collect::<Vec<_>>();
        writeln!(
            world,
            "{}\t{kg}\t{mapped}\t{}\t{}\t{}",
            g.name,
            land.join(";"),
            methods.join(";"),
            kept.join(";")
        )
        .unwrap();
    }
    let mut goods = String::from("good\tkey\tname\tunit\ttemplate\tfirst_supply\tworld_good\tunits_per_world_unit\tsuppliers\tusers\n");
    for (i, g) in cat.goods.iter().enumerate() {
        let (world, scale) = g.world.as_ref().map(|(k, q)| (k.as_str(), q.to_string())).unwrap_or_default();
        writeln!(
            goods,
            "{i}\t{}\t{}\t{}\t{}\t{}\t{world}\t{scale}\t{}\t{}",
            g.key,
            m.goods[i].name,
            g.unit,
            g.template.unwrap_or_default(),
            date(g.supplied),
            g.suppliers.len(),
            g.users.len()
        )
        .unwrap();
    }
    let mut rows = format!(
        "row\tdistinct_row\tclass\tname\tkeys\tmin_c\tengine_eff\tdepth_m\tdug\tfirst_allowed\tfirst_supply\tnet_output\tmissing_{year}\tunmapped_inputs\thand_hours\tplant_hours\tsites\n"
    );
    let mut flows = String::from("row\trole\tgood\tkey\tquantity\tunit\n");
    for (i, r) in m.rows.iter().enumerate() {
        let p = &cat.processes[i];
        let req = &r.req;
        let sites = r
            .sites
            .iter()
            .map(|&(s, q)| format!("{} {q} {}", m.sites[s].name, m.sites[s].unit))
            .collect::<Vec<_>>();
        writeln!(
            rows,
            "{i}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:?}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            p.distinct,
            r.class,
            r.name,
            req.keys.join(";"),
            req.t_c,
            req.engine,
            req.depth_m,
            req.dug,
            date(p.allowed),
            date(p.supplied),
            p.net_output,
            list(&cat.missing(m, i, year), cat),
            list(&cat.unmapped(m, i), cat),
            r.labour,
            r.plant,
            sites.join(";")
        )
        .unwrap();
        for (pairs, input) in [(&r.ins, true), (&r.outs, false)] {
            for &(g, q) in pairs {
                let role = if input {
                    "input"
                } else if g == r.main {
                    "main"
                } else {
                    "co-product"
                };
                writeln!(flows, "{i}\t{role}\t{g}\t{}\t{q}\t{}", cat.goods[g].key, cat.goods[g].unit).unwrap();
            }
        }
    }
    let mut cards = String::from("card\trole\trow\tgood\tkey\tworld_output\tshare_charged\tother_outputs_or_reason_kept\n");
    for u in &cat.uses {
        let (method, share, others) = if let Some(c) = w.cards.iter().find(|c| c.method == u.card) {
            if u.role == Role::Method {
                (c.output.clone(), c.share.to_string(), c.others.join("; "))
            } else {
                (c.output.clone(), String::new(), String::new())
            }
        } else {
            (
                w.land.iter().find(|s| s.sector == u.card).unwrap().good.clone(),
                String::new(),
                String::new(),
            )
        };
        writeln!(
            cards,
            "{}\t{:?}\t{}\t{}\t{}\t{method}\t{share}\t{others}",
            u.card, u.role, u.row, u.good, cat.goods[u.good].key
        )
        .unwrap();
    }
    for (card, why) in &w.kept {
        let output = &game.methods.iter().find(|m| m.name == *card).unwrap().output;
        writeln!(cards, "{card}\tKept\t\t\t\t{output}\t\t{why}").unwrap();
    }
    let mut omissions = String::from("card\tquantity\tinput_and_reason\n");
    for (name, acc) in w
        .cards
        .iter()
        .map(|c| (&c.method, &c.acc))
        .chain(w.land.iter().map(|s| (&s.sector, &s.acc)))
    {
        for (reason, amount) in &acc.dropped {
            writeln!(omissions, "{name}\t{amount}\t{reason}").unwrap();
        }
    }
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    for (file, body) in [
        ("eras", eras),
        ("goods", &goods),
        ("processes", &rows),
        ("flows", &flows),
        ("cards", &cards),
        ("world", &world),
        ("omissions", &omissions),
    ] {
        let path = dir.join(format!("{file}.tsv"));
        std::fs::write(&path, body).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let (mut out, mut year, mut key) = (None, 1750, None);
    while let Some(k) = args.next() {
        let value = args.next().ok_or_else(|| format!("{k} needs a value"))?;
        match k.as_str() {
            "--out" => out = Some(value),
            "--year" => year = value.parse().map_err(|_| format!("bad year {value}"))?,
            "--good" => key = Some(value),
            _ => return Err(format!("unknown option {k}")),
        }
    }
    if !history::decades().contains(&year) {
        return Err("give a decade from 1750 through 2050".into());
    }
    let read = |file: &str| std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"));
    let content = read("data/content.toml")?;
    let tasks = read("data/tasks.toml")?;
    let hand_text = read("crates/isostate-matter/data/hand.toml")?;
    let game = compile::read_game(&content)?;
    let hand = compile::read_hand(&hand_text)?;
    let mx = Matter::new();
    // Opening stocks do not change the menu or the cards.
    let world = compile::compile(&mx, &content, &tasks, &hand_text, &Arm::default(), "catalogue")?;
    let cat = Catalogue::new(&mx, &game, &hand, &world)?;
    println!(
        "Menu  {} goods, {} rows. World  {} goods, {} methods ({} kept), {} land sectors.",
        cat.goods.len(),
        cat.processes.len(),
        game.goods.len(),
        game.methods.len(),
        world.kept.len(),
        world.land.len()
    );
    let mut eras = String::from(
        "year\tsupplied_goods\tkg_goods\tallowed_processes\tsupplied_processes\tmapped_goods\tworld_names\tmethod_rows\tmethod_cards\n",
    );
    for y in history::decades() {
        let n = cat.counts(y);
        writeln!(
            eras,
            "{y}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            n.goods, n.kg_goods, n.allowed, n.supplied, n.mapped_goods, n.world_goods, n.method_rows, n.method_cards
        )
        .unwrap();
    }
    print!("{eras}");
    if let Some(k) = key {
        let g = mx.good(&k).ok_or_else(|| format!("no good {k:?}"))?;
        let item = &cat.goods[g];
        println!(
            "{}  {} ({})  Suppliers {}  Users {}",
            item.key,
            mx.m().goods[g].name,
            item.unit,
            item.suppliers.len(),
            item.users.len()
        );
        for (role, rows) in [("from", &item.suppliers), ("to", &item.users)] {
            for &i in rows {
                let r = &mx.m().rows[i];
                let p = &cat.processes[i];
                let cards: Vec<_> = cat.uses.iter().filter(|u| u.row == i).map(|u| u.card.as_str()).collect();
                println!(
                    "{role} {i}  {}  allowed {}  supply {}  missing [{}]  unmapped [{}]  cards [{}]",
                    r.name,
                    date(p.allowed),
                    date(p.supplied),
                    list(&cat.missing(mx.m(), i, year), &cat),
                    list(&cat.unmapped(mx.m(), i), &cat),
                    cards.join(", ")
                );
            }
        }
    }
    if let Some(dir) = out {
        tables(Path::new(&dir), year, &game, &mx, &cat, &world, &eras)?;
    }
    Ok(())
}
