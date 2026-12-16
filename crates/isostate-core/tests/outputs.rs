//! A method or a sector carries a list of outputs (docs/designs/core-interfaces.md,
//! interface 1): each good it makes and its yield a run, the named output first.
//! Every run is valued through one function, `content::revenue`. In the game
//! every list has one entry at a yield of 1, so nothing moves: these tests hold
//! the type, the refusal of a content in which anything makes two goods (its
//! market is step 5's), the revenue of one output to the last bit, and that the
//! game's content and the other worlds' have one output everywhere.
//!
//! The sheep's content is the game's with a good `mutton` (and `slag`) added,
//! the pasture's card saying `outputs = { wool = 1.0, mutton = 0.5 }` and the
//! coke furnace's `outputs = { iron = 1.0, slag = 0.3 }`. These yields are test
//! values chosen for the arithmetic, not the game's or history's.

#![allow(non_snake_case)]

use isostate_core::content::{self, DEFAULT_CONTENT_TOML, Content, default_content_of};
use isostate_core::{default_content, default_params, params, sim, tree};

/// The game's content as text with the test goods and the two cards' lists.
fn sheep_text() -> String {
    let goods = "\n  { name = \"mutton\", label = \"Mutton\", weight = 1.0, price = 2.0, color = \"#777777\", decay = 0.002, stock0 = 0.0 },\
                 \n  { name = \"slag\", label = \"Slag\", weight = 1.0, price = 0.5, color = \"#777777\", decay = 0.002, stock0 = 0.0 },";
    let text = DEFAULT_CONTENT_TOML.replace("\r\n", "\n");
    let start = text.find("goods = [").expect("a list of goods");
    let close = start + text[start..].find("\n]").expect("the list's end");
    let text = format!("{}{}{}", &text[..close], goods, &text[close..]);
    let pasture = text.find("name = \"pasture\"").expect("the pasture's card");
    let wool = pasture + text[pasture..].find("good = \"wool\"\n").expect("its good");
    let text = format!("{}good = \"wool\"\noutputs = {{ wool = 1.0, mutton = 0.5 }}\n{}", &text[..wool], &text[wool + "good = \"wool\"\n".len()..]);
    let furnace = text.find("name = \"coke_furnace\"").expect("the coke furnace's card");
    let iron = furnace + text[furnace..].find("output = \"iron\"\n").expect("its output");
    format!("{}output = \"iron\"\noutputs = {{ iron = 1.0, slag = 0.3 }}\n{}", &text[..iron], &text[iron + "output = \"iron\"\n".len()..])
}

/// The sheep's content at the game's stage of the tree.
fn sheep() -> Content {
    let text = sheep_text();
    tree::lay(&default_content_of(&text).unwrap(), &text, tree::GAME_STAGE).unwrap()
}

fn sector(C: &Content, name: &str) -> usize {
    C.sector_name.iter().position(|n| n == name).unwrap()
}

fn method(C: &Content, name: &str) -> usize {
    C.method_name.iter().position(|n| n == name).unwrap()
}

#[test]
fn the_sheep_gives_wool_and_mutton() {
    let C = sheep();
    let (s, m) = (sector(&C, "pasture"), method(&C, "coke_furnace"));
    let (wool, mutton, iron, slag) = (C.gi("wool"), C.gi("mutton"), C.gi("iron"), C.gi("slag"));
    // the lists, the named output first
    assert_eq!(C.sector_outputs[s], vec![(wool, 1.0), (mutton, 0.5)]);
    assert_eq!(C.sector_good[s], wool);
    assert_eq!(C.method_outputs[m], vec![(iron, 1.0), (slag, 0.3)]);
    assert_eq!(C.method_out[m], iron);
    assert!(C.sector_makes(s, mutton) && C.method_makes(m, slag) && !C.sector_makes(s, iron));
    // a run's revenue at prices set here: wool's price and half of mutton's
    let price = |g: usize| if g == wool { 3.0 } else if g == mutton { 2.0 } else { 100.0 };
    assert_eq!(content::revenue(&C.sector_outputs[s], price), 3.0 + 0.5 * 2.0);
    // what the books count of 40 runs: 40 of wool and 20 of mutton
    assert_eq!(content::made(&C.sector_outputs[s], 40.0).collect::<Vec<_>>(), vec![(wool, 40.0), (mutton, 20.0)]);
    // the rest of the content as the game's
    let game = tree::lay(&default_content(), DEFAULT_CONTENT_TOML, tree::GAME_STAGE).unwrap();
    for x in (0..C.NS).filter(|&x| x != s) {
        assert_eq!(C.sector_outputs[x], game.sector_outputs[x], "{}", C.sector_name[x]);
    }
}

#[test]
fn a_game_of_two_outputs_is_refused_and_says_why() {
    let mut P = default_params();
    params::test_island_land(&mut P);
    let e = sim::try_start(&P, sheep()).err().expect("a content with two outputs on a card is refused");
    for word in ["pasture", "wool", "mutton", "interface 2"] {
        assert!(e.contains(word), "{word:?} is not in {e:?}");
    }
}

#[test]
fn a_card_with_a_list_that_is_wrong_is_refused_when_read() {
    let text = sheep_text();
    let without = text.replace("outputs = { wool = 1.0, mutton = 0.5 }", "outputs = { mutton = 0.5 }");
    let e = default_content_of(&without).err().unwrap();
    assert!(e.contains("pasture") && e.contains("named output"), "{e}");
    let nought = text.replace("outputs = { wool = 1.0, mutton = 0.5 }", "outputs = { wool = 1.0, mutton = 0.0 }");
    let e = default_content_of(&nought).err().unwrap();
    assert!(e.contains("pasture") && e.contains("yield"), "{e}");
}

#[test]
fn with_one_output_the_revenue_is_todays_number_to_the_bit() {
    // the game's content and its first prices, on the tests' island
    let mut P = default_params();
    params::test_island_land(&mut P);
    let C = tree::content(&P, default_content()).unwrap();
    let (st, _) = sim::init_state(&P, &C);
    let towns: Vec<usize> = (0..st.T_max).filter(|&t| st.town_active[t]).collect();
    assert!(!towns.is_empty());
    let cells: Vec<usize> = (0..st.N).filter(|&c| st.catch[c] >= 0 && st.dcatch[c].is_finite()).step_by(97).collect();
    assert!(!cells.is_empty());
    for &t in &towns {
        for s in 0..C.NS {
            let today = st.price[(t, C.sector_good[s])];
            assert_eq!(isostate_core::econ::sector_revenue(&C, s, t, &st.price).to_bits(), today.to_bits(), "{}", C.sector_name[s]);
        }
        for m in 0..C.M {
            let out = C.method_out[m];
            let at_price = st.price[(t, out)];
            assert_eq!(content::revenue(&C.method_outputs[m], |g| st.price[(t, g)]).to_bits(), at_price.to_bits(), "{}", C.method_name[m]);
            for &c in &cells {
                let fr = isostate_core::carriage::freight_at(&st, &P, t);
                let today = st.price[(t, out)] - fr * C.weight[out] * st.dcatch[c];
                let now = content::revenue(&C.method_outputs[m], |g| st.price[(t, g)] - fr * C.weight[g] * st.dcatch[c]);
                assert_eq!(now.to_bits(), today.to_bits(), "{} on cell {c}", C.method_name[m]);
            }
        }
    }
    // a negative nought stays one: the sum begins with the first term, not with nought
    assert_eq!(content::revenue(&[(0, 1.0)], |_| -0.0).to_bits(), (-0.0f64).to_bits());
}

/// Every list of `C` is its named output alone at a yield of 1.
fn one_each(C: &Content, what: &str) {
    for s in 0..C.NS {
        assert_eq!(C.sector_outputs[s], vec![(C.sector_good[s], 1.0)], "{what}: sector {}", C.sector_name[s]);
    }
    for m in 0..C.M {
        assert_eq!(C.method_outputs[m], vec![(C.method_out[m], 1.0)], "{what}: method {}", C.method_name[m]);
    }
    content::one_output_each(C).unwrap();
}

#[test]
fn nothing_in_the_game_or_the_other_worlds_has_two() {
    for stage in 0..=tree::GAME_STAGE {
        one_each(&tree::game_content_at(stage), &format!("stage {stage}"));
    }
    // the steam world: its tree laid over the game's, with what it leaves out, the
    // ideas of medicine laid as the game's people are played
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/worlds/");
    let world = std::fs::read_to_string(format!("{root}steampunk/tree.toml")).unwrap();
    let leave: Vec<String> = ["electricity", "electricals", "oil", "fertiliser"].iter().map(|s| s.to_string()).collect();
    let steam = tree::lay_world(&default_content(), DEFAULT_CONTENT_TOML, tree::GAME_STAGE, true, &leave, Some(&world)).unwrap();
    one_each(&steam, "the steam world");
    // the matter world (docs/worlds/matter.md): its overlay laid over the game's tree, as its params lay it
    let matter = std::fs::read_to_string(format!("{root}matter/content.toml")).unwrap();
    let laid = tree::lay_world(&default_content(), DEFAULT_CONTENT_TOML, tree::GAME_STAGE, true, &[], Some(&matter)).unwrap();
    one_each(&laid, "the matter world");
    // the still world changes rules and no content: it plays the game's
    let still = std::fs::read_to_string(format!("{root}still/params.toml")).unwrap();
    assert!(!still.contains("[tree]"), "the still world lays no tree of its own");
}

#[test]
fn an_overlay_keeps_the_list() {
    let C = sheep();
    // laid again with nothing in the overlay: the content written out by name
    // (`raw_of`) and read back
    let again = tree::lay(&C, "", tree::GAME_STAGE).unwrap();
    assert_eq!(again.sector_outputs, C.sector_outputs);
    assert_eq!(again.method_outputs, C.method_outputs);
    // and an overlay that names a new output without a list leaves it alone
    let over = "[[method]]\nname = \"coke_furnace\"\noutput = \"slag\"\n";
    let moved = tree::lay(&C, over, tree::GAME_STAGE).unwrap();
    let m = method(&moved, "coke_furnace");
    assert_eq!(moved.method_outputs[m], vec![(moved.gi("slag"), 1.0)]);
}
