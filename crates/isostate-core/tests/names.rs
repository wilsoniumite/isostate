//! Names given by hand (Lexi's notes 22 and 25, on her branch `contrib/lexi`):
//! a town renamed, a family renamed, and the town ordered by hand named before
//! it is founded. Each is an edit like any other: carried out at once, kept in
//! the save, and the same island when the save is loaded.
#![allow(non_snake_case)]

use isostate_core::edits::{name_ok, Edit};
use isostate_core::save::{self, Game, Order, Save};

fn played(years: usize) -> Game {
    let mut g = Game::small(7, 6, 1_000);
    for _ in 0..years {
        g.year().unwrap();
        g.turn();
    }
    g
}

fn by_hand(edit: Edit) -> Order {
    Order::ByHand { edit }
}

fn open_ground(g: &Game) -> usize {
    let st = &g.sim.st;
    let W = st.world.W;
    let nodes: Vec<usize> = (0..st.T_max).filter(|&t| st.town_active[t]).map(|t| st.town_node[t]).collect();
    let apart = |a: usize, b: usize| ((a % W) as f64 - (b % W) as f64).hypot((a / W) as f64 - (b / W) as f64);
    (0..st.N)
        .filter(|&c| st.world.land[c] && !st.world.coast[c] && st.world.terrain[c] < 3 && st.catch[c] >= 0 && !nodes.contains(&c))
        .max_by(|&a, &b| {
            let near = |c: usize| nodes.iter().map(|&n| apart(c, n)).fold(f64::INFINITY, f64::min);
            near(a).total_cmp(&near(b))
        })
        .expect("open ground")
}

#[test]
fn a_name_is_letters_and_no_longer_than_thirty_two() {
    assert_eq!(name_ok("  New   Haven ").unwrap(), "New Haven");
    assert_eq!(name_ok("Saint-Ives").unwrap(), "Saint-Ives");
    assert_eq!(name_ok("O'Brien").unwrap(), "O'Brien");
    assert!(name_ok("").is_err());
    assert!(name_ok("123").is_err());
    assert!(name_ok("Town 2").is_err());
    assert!(name_ok(&"a".repeat(33)).is_err());
}

#[test]
fn a_town_and_a_family_renamed_and_a_town_named_as_ordered_keep_their_names_through_a_save() {
    let mut a = played(3);
    assert!(a.sim.params.people.enabled, "a town is founded by hand under the game's rule of people");
    let town = (0..a.sim.st.T_max).find(|&t| a.sim.st.town_active[t]).unwrap();
    let old = a.sim.st.town_name[town].clone();

    // a town renamed: at once, with its news
    a.give(by_hand(Edit::RenameTown { town, name: "Newhaven".into() })).unwrap();
    assert_eq!(a.sim.st.town_name[town], "Newhaven");
    let news = a.sim.events.last().unwrap();
    assert_eq!((news.kind.as_str(), news.title.clone()), ("hand", format!("By hand: {old} is now called Newhaven")));
    // a name another town has, or one already its own, is refused
    let other = (0..a.sim.st.T_max).find(|&t| a.sim.st.town_active[t] && t != town).unwrap();
    let theirs = a.sim.st.town_name[other].clone();
    assert!(a.give(by_hand(Edit::RenameTown { town, name: theirs })).is_err());
    assert!(a.give(by_hand(Edit::RenameTown { town, name: "Newhaven".into() })).is_err());

    // a family renamed
    let surname = a.sim.st.families[1].surname.clone();
    a.give(by_hand(Edit::RenameFamily { family: 1, name: "Ashcombe".into() })).unwrap();
    assert_eq!(a.sim.st.families[1].surname, "Ashcombe");
    assert!(a.sim.events.last().unwrap().title.contains(&surname));
    let first = a.sim.st.families[0].surname.clone();
    assert!(a.give(by_hand(Edit::RenameFamily { family: 1, name: first })).is_err(), "two families of one name");

    // nothing ordered: nothing to name
    assert!(a.give(by_hand(Edit::NameOrderedTown { name: "Fairhope".into() })).is_err());
    // a town ordered and named: founded at the year's end under the name
    let site = open_ground(&a);
    a.give(by_hand(Edit::FoundTown { cell: site })).unwrap();
    a.give(by_hand(Edit::NameOrderedTown { name: "Fairhope".into() })).unwrap();
    let before = (0..a.sim.st.T_max).filter(|&t| a.sim.st.town_active[t]).count();
    a.year().unwrap();
    a.turn();
    let founded: Vec<usize> = (0..a.sim.st.T_max).filter(|&t| a.sim.st.town_active[t] && a.sim.st.town_node[t] == site).collect();
    assert_eq!(founded.len(), 1, "the town ordered stands ({} towns before)", before);
    assert_eq!(a.sim.st.town_name[founded[0]], "Fairhope");

    // saved and loaded: the same names, and the same island to the bit
    let text = a.save(2_000).to_text();
    for what in ["rename_town", "rename_family", "name_ordered_town"] {
        assert!(text.contains(&format!(r#""what":"{what}""#)), "{what} in the save");
    }
    let b = save::load_on_test_island(&Save::from_text(&text).unwrap(), |_| {}).unwrap();
    assert!(b.refused.is_empty(), "{:?}", b.refused);
    let b = b.game;
    assert_eq!(b.sim.st.town_name, a.sim.st.town_name);
    assert_eq!(b.sim.st.families.iter().map(|f| f.surname.clone()).collect::<Vec<_>>(), a.sim.st.families.iter().map(|f| f.surname.clone()).collect::<Vec<_>>());
    assert_eq!(save::check(&b.sim), save::check(&a.sim));
}

#[test]
fn no_town_is_named_after_a_real_city_and_the_draws_are_as_they_were() {
    // The 0.4.0 trial on a Mac named its first town Melbourne. A name the
    // lists put together that is a real place of about 100,000 people or more
    // is made up instead (names::REAL_PLACES), with an ending no list has, so
    // that a made name is never drawn as it is and every draw, and every
    // number of a run, is as before.
    use isostate_core::names::{suffixes, PREFIXES, REAL_PLACES};
    use std::collections::BTreeSet;
    let mut put: BTreeSet<String> = BTreeSet::new();
    for context in ["plain", "coast", "river", "hills", "mine"] {
        for p in PREFIXES {
            for s in suffixes(context) {
                put.insert(format!("{p}{s}"));
            }
        }
    }
    let mut made = BTreeSet::new();
    for (real, instead) in REAL_PLACES {
        assert!(put.contains(*real), "{real} cannot be put together, so needs no stand-in");
        assert!(!put.contains(*instead), "{instead}, in {real}'s place, can be put together too");
        assert!(made.insert(*instead), "{instead} stands in for two places");
        assert_eq!(real.chars().take(3).collect::<String>(), instead.chars().take(3).collect::<String>(), "{instead} keeps {real}'s prefix");
    }
    // and the names drawn are the made ones, never the real
    let mut rng = isostate_core::rng::Rng::from_seed([7; 32]);
    let mut used = BTreeSet::new();
    for _ in 0..3000 {
        let name = isostate_core::names::town_name(&mut rng, "river", &mut used);
        assert!(!REAL_PLACES.iter().any(|(real, _)| name.ends_with(real)), "{name}");
    }
}
