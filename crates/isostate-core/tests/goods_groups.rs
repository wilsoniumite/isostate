//! Goods groups (goods_groups.rs, docs/designs/goods-ui.md): the content's key
//! holds every good once, the worlds keep the groups they can tell, and the
//! reader's figures for a played game add up as the books do. Nothing here
//! moves a number of the game: the key is read by no rule.
#![allow(non_snake_case)]

use isostate_core::goods_groups::{self, Figures, Key};
use isostate_core::*;

fn sentence_case(label: &str) -> bool {
    let words: Vec<&str> = label.split(' ').collect();
    (1..=3).contains(&words.len())
        && words.iter().all(|w| !w.is_empty())
        && words[0].chars().next().is_some_and(|c| c.is_uppercase())
        && words.iter().enumerate().all(|(i, w)| w.chars().skip(if i == 0 { 1 } else { 0 }).all(|c| !c.is_uppercase()))
}

#[test]
fn every_good_of_the_game_is_in_exactly_one_group_and_every_group_in_a_section() {
    // the game's content at its last stage, which has every good
    let C = tree::game_content_at(tree::GAME_STAGE);
    for g in 0..C.G {
        let n = C.goods_groups.iter().filter(|l| l.members.contains(&C.good_name[g])).count();
        assert_eq!(n, 1, "{} is named by {n} groups", C.good_name[g]);
    }
    // every member is a good of the game, and every group's section is one the content has
    for l in &C.goods_groups {
        assert!(C.goods_sections.iter().any(|s| s.name == l.section), "{}: no section {}", l.name, l.section);
        for m in &l.members {
            assert!(C.good_index.contains_key(m), "{}: no good {m}", l.name);
        }
    }
    // every label is one to three words in sentence case, every hue a colour
    for label in C.goods_sections.iter().map(|s| &s.label).chain(C.goods_groups.iter().map(|g| &g.label)) {
        assert!(sentence_case(label), "{label:?}");
    }
    for s in &C.goods_sections {
        assert!(s.hue.len() == 7 && s.hue.starts_with('#') && u32::from_str_radix(&s.hue[1..], 16).is_ok(), "{}: {}", s.name, s.hue);
    }
    // the key: nine sections, twenty groups, nothing under Other goods
    let key = Key::of(&C);
    assert_eq!(key.sections.len(), 9);
    assert_eq!(key.groups.len(), 20);
    assert!(key.sections.iter().all(|s| s.name != goods_groups::OTHER));
    // and every stage keeps the lines whole, its key holding the goods it has
    for stage in 0..=tree::GAME_STAGE {
        let c = tree::game_content_at(stage);
        assert_eq!(c.goods_groups, C.goods_groups, "stage {stage}");
        let k = Key::of(&c);
        assert!(k.sections.iter().all(|s| s.name != goods_groups::OTHER), "stage {stage}");
        assert_eq!(k.groups.iter().map(|g| g.goods.len()).sum::<usize>(), c.G);
    }
}

fn world_params(name: &str) -> Params {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut P = default_params().load_over(&root.join(format!("data/worlds/{name}/params.toml"))).unwrap();
    for p in [&mut P.tree.file, &mut P.tree.world, &mut P.tasks.file, &mut P.abroad.file, &mut P.state.book_file] {
        if !p.is_empty() {
            *p = root.join(&*p).to_string_lossy().into_owned();
        }
    }
    P
}

#[test]
fn a_world_without_some_goods_keeps_the_groups_it_can_tell() {
    let game = Key::of(&tree::game_content_at(tree::GAME_STAGE));
    for world in ["steampunk", "still"] {
        let C = tree::content(&world_params(world), default_content()).unwrap();
        let key = Key::of(&C);
        // every good of the world in a group of the game's, none under Other goods
        assert!(key.sections.iter().all(|s| s.name != goods_groups::OTHER), "{world}");
        // the groups lost are those with none of the world's goods, and no other
        let lost: Vec<&str> = game.groups.iter().filter(|g| !key.groups.iter().any(|k| k.name == g.name)).map(|g| g.name.as_str()).collect();
        for name in &lost {
            let line = C.goods_groups.iter().find(|l| l.name == *name).unwrap();
            assert!(line.members.iter().all(|m| !C.good_index.contains_key(m)), "{world} lost {name}, which it has goods of");
        }
        if world == "steampunk" {
            // its goods of the twentieth century are gone, and with them Electricity, Fertiliser and Electrical goods
            assert_eq!(lost, ["electricity", "fertiliser", "electrical_goods"], "{world}");
        }
    }
}

fn played(seed: u64, end: i64) -> RunResult {
    let mut P = Rules::Game.params();
    P.seed = seed;
    P.n_families = 6;
    P.end_year = Some(end);
    sim::run_with(&P, Rules::Game.content(), false, true).expect("a run")
}

/// Played under the game's rules, seed 7, six families, to 1760: the
/// figures of every year add up by good, group and section, unmet is never
/// netted, and the books' parts add up to output to within 0.001%.
#[test]
fn a_played_games_figures_add_up_as_the_books_do() {
    let r = played(7, 1760);
    let (C, h) = (&r.content, &r.state.acct.hist);
    let key = Key::of(C);
    assert!(h.n >= 10, "{} years of books", h.n);
    let mut worst: f64 = 0.0;
    for k in 0..h.n {
        let y = goods_groups::year_of_books(&key, C, h, k).expect("a year of books");
        let sum = |v: &[Figures]| v.iter().fold(Figures::default(), |mut a, f| {
            a.add(f);
            a
        });
        let (a, b, c) = (sum(&y.goods), sum(&y.groups), sum(&y.sections));
        for (x, z) in [(a, b), (b, c)] {
            for (u, v) in [(x.output, z.output), (x.demand, z.demand), (x.unmet, z.unmet), (x.own_use, z.own_use)] {
                assert!((u - v).abs() <= 1e-9 * u.abs().max(1.0), "year {k}: {u} against {v}");
            }
        }
        assert!(a.output > 0.0 && a.demand > 0.0);
        assert!(y.goods.iter().chain(&y.groups).all(|f| f.unmet >= 0.0 && f.unmet <= f.demand + 1e-6 && f.own_use >= 0.0));
        // the parts of the books add up to output less timber cleared, for every group
        let parts = goods_groups::with_books(C, h, k, |m, b| goods_groups::parts(&key, m, b, r.params.merchant_spread)).unwrap();
        for (gr, p) in parts.iter().enumerate() {
            let want = y.groups[gr].output - y.groups[gr].cleared;
            if want > 0.0 {
                let gap = (p.sum() - want).abs() / want;
                worst = worst.max(gap);
                assert!(gap <= 1e-5, "year {k}, {}: parts {} against output {want}", key.groups[gr].label, p.sum());
            }
        }
    }
    println!("the parts' worst gap to output: {:.2e}", worst);
}
