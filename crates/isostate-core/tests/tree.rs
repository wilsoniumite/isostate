//! The production tree (docs/rules/tree.md): an overlay laid over the port's
//! content by name, up to a stage. Off it lays nothing; on, the island has
//! builders, sawyers, brewers and the rest, the books stay straight and a run
//! is the same run twice.
#![allow(non_snake_case)]

use isostate_core::content::method_index;
use isostate_core::econ::{service_mix, service_mix_widths};
use isostate_core::trades::Trade;
use isostate_core::mat::Mat;
use isostate_core::sim::{self, RunResult};
use isostate_core::content::DEFAULT_CONTENT_TOML;
use isostate_core::tree::{self, TreeParams};
use isostate_core::{Content, Params, default_content, test_params, observer};

/// The content without its one table that has no order of its own.
fn printed(C: &Content) -> String {
    let mut C = C.clone();
    C.good_index.clear();
    format!("{C:?}")
}

fn game(seed: u64, end_year: i64) -> Params {
    let mut P = test_params();
    P.seed = seed;
    P.end_year = Some(end_year);
    P
}

#[test]
fn on_in_the_game_and_stage_nothing_lays_nothing() {
    // (until 3 December 2026 the port's rules had it off)
    assert_eq!(test_params().tree.stage, tree::GAME_STAGE);
    // at stage 0, the content a run is played on is the content given
    let mut P = test_params();
    P.tree = TreeParams::default();
    assert_eq!(printed(&tree::content(&P, default_content()).unwrap()), printed(&default_content()));
    // and params.json does not name it
    assert!(!serde_json::to_string(&P).unwrap().contains("\"tree\""));
    // the canals' clock is the canals' own without a stage, and for coal with one
    let (off, on) = (default_content(), tree::game_content_at(1));
    let P = test_params();
    assert_eq!(TreeParams::default().canal_stone, 1.0);
    assert_eq!((tree::canal_clock(&off, &P, "stone"), tree::canal_clock(&off, &P, "coal")), (1.0, 1.0));
    assert_eq!((tree::canal_clock(&on, &P, "stone"), tree::canal_clock(&on, &P, "coal")), (P.tree.canal_stone, 1.0));
    assert!(P.tree.canal_stone > 0.0 && P.tree.canal_stone < 1.0);
}

#[test]
fn stage_one_adds_to_the_port_and_moves_nothing_of_it() {
    let port = default_content();
    let C = tree::game_content_at(1);
    assert_eq!(C.stage, 1);
    assert_eq!((port.G, port.S, port.NS, port.M), (16, 6, 7, 16));
    assert_eq!((C.G, C.S, C.NS), (25, 8, 7));
    assert!(C.M > 40, "{} methods", C.M);
    // the port's goods, needs, sectors and methods keep their numbers
    assert_eq!(C.good_name[..port.G], port.good_name[..]);
    assert_eq!(C.service_name[..port.S], port.service_name[..]);
    assert_eq!(C.sector_name, port.sector_name);
    assert_eq!(C.method_name[..port.M], port.method_name[..]);
    // the inventions that are not works come after every method, old and new
    assert_eq!(C.tech_name[C.M..], port.tech_name[port.M..]);
    assert_eq!(C.tech_name[..C.M], C.method_name[..]);
    for g in ["building", "lumber", "lime", "beer", "pottery", "gas", "chemicals", "glass", "paper"] {
        let g = C.gi(g);
        assert!(g >= port.G && C.decay[g].is_some() && C.stock0[g].is_some());
        assert!((0..C.M).any(|m| C.method_out[m] == g && C.tech_known[m]) || C.good_name[g] == "gas", "{} is made in 1750", C.good_name[g]);
    }
    // a house is built where it stands and gas goes as far as its pipes
    assert!(!C.traded[C.gi("building")] && !C.traded[C.gi("gas")] && C.traded[C.gi("beer")] && C.traded[C.gi("grain")]);
    // every good of the port's says its decay and opening stock on its card, as the tree's do
    // (until 10 December 2026 the port's were in two tables of the code)
    let P = test_params();
    let decay = tree::decay(&C);
    for g in 0..port.G {
        assert!(C.decay[g].is_some() && C.stock0[g].is_some() && C.decay[g] == port.decay[g] && C.stock0[g] == port.stock0[g]);
    }
    assert_eq!((decay[C.gi("grain")], tree::stock0(&C, C.gi("grain")), decay[C.gi("services")]), (0.03, 1.3, 0.5));
    assert_eq!(decay[C.gi("building")], 0.1);
    // household goods are less alike than fuels
    let widths = tree::widths(&C, &P);
    assert_eq!(widths[C.service_name.iter().position(|n| n == "wares").unwrap()], 2.0);
    // food's number for variety is fitted to Allen and others (data/content.toml)
    assert_eq!(widths[0], 2.0);
    assert_eq!(tree::widths(&port, &P), vec![P.logit_theta; port.S]);
    // an entry that names a method of the port changes only what it writes
    let (old, new) = (method_index(&port, "smithy"), method_index(&C, "smithy"));
    assert_eq!((port.m_K0[old], C.m_K0[new]), (5.0, 10.0));
    assert_eq!(C.m_in.row(new)[..port.G], port.m_in.row(old)[..]);
    assert_eq!((C.m_labor[new], C.m_heat[new], C.method_label[new].as_str()), (port.m_labor[old], port.m_heat[old], port.method_label[old].as_str()));
    // a weight for every need, none under nothing
    assert!(C.weights.len() == C.S && C.weights.iter().all(|&w| w >= 0.0));
    // each new works says whose trade it is
    assert_eq!(Trade::of_method(&C, method_index(&C, "masons")), Some(Trade::Building));
    assert_eq!(Trade::of_method(&C, method_index(&C, "gasworks")), Some(Trade::CoalMining));
    assert_eq!(Trade::of_method(&C, method_index(&C, "brewhouse")), Some(Trade::Estates));
    assert_eq!(Trade::of_method(&C, method_index(&C, "emporium")), None, "shops belong to no trade");
    assert_eq!(Trade::of_method(&C, method_index(&C, "smithy")), Some(Trade::Engineering), "the port's own are as they were");
    for m in port.M..C.M {
        assert!(C.m_K0[m] > 0.0 && C.m_labor[m] > 0.0 && (0..C.G).any(|g| C.m_cap[(m, g)] > 0.0), "{}", C.method_name[m]);
        assert!(C.tech_known[m] || (0..C.G).any(|g| C.tech_disc[(m, g)] != 0.0), "{} can be found", C.method_name[m]);
    }
    // laying it twice is laying it once (with the game's ceiling at this stage: the
    // game's own, 6, lays the content after 1900 over it, docs/rules/tree.md)
    let mut P = P;
    P.tree.stage = 1;
    assert_eq!(printed(&tree::content(&P, C.clone()).unwrap()), printed(&C));
    assert_eq!(printed(&tree::lay(&C, DEFAULT_CONTENT_TOML, 1).unwrap()), printed(&C));
}

/// A small overlay with a good and a method at each of two stages.
const TWO_STAGES: &str = r##"
[meta]
goods = [
  { name = "ale", label = "Ale", weight = 2.0, price = 2.0, color = "#b8742a", decay = 0.06, stock0 = 0.07 },
  { name = "malt", label = "Malt", weight = 1.0, price = 1.5, color = "#c8a060", stage = 2 },
]

[services.props]
ale = { food = 0.5 }
malt = { food = 0.2 }

[[method]]
name = "alehouse"
label = "Alehouse"
output = "ale"
inputs = { grain = 1.2, malt = 0.1 }
labor = 0.1
capital = { timber = 3 }
K0 = 100.0
known = true
group = "estates"

[[method]]
name = "maltings"
label = "Maltings"
output = "malt"
inputs = { grain = 1.1 }
labor = 0.05
capital = { bricks = 2 }
K0 = 100.0
known = true
stage = 2

[[method]]
name = "brickworks"
labor = 0.123
stage = 2
"##;

#[test]
fn a_stage_is_a_ceiling_and_what_lies_above_it_is_not_there() {
    let port = default_content();
    let one = tree::lay(&port, TWO_STAGES, 1).unwrap();
    let two = tree::lay(&port, TWO_STAGES, 2).unwrap();
    assert_eq!((one.G, one.M, two.G, two.M), (port.G + 1, port.M + 1, port.G + 2, port.M + 2));
    // at stage 1 malt does not exist: the alehouse brews without it, and nothing serves food with it
    let ale = method_index(&one, "alehouse");
    assert!(!one.good_index.contains_key("malt"));
    assert_eq!(one.m_in.row(ale).iter().filter(|&&v| v > 0.0).count(), 1);
    assert_eq!(two.m_in[(method_index(&two, "alehouse"), two.gi("malt"))], 0.1);
    assert_eq!(two.props[(two.gi("malt"), 0)], 0.2);
    // a change to a method of the port waits for its stage too
    let brick = method_index(&port, "brickworks");
    assert_eq!(one.m_labor[brick], port.m_labor[brick]);
    assert_eq!(two.m_labor[brick], 0.123);
    assert_eq!(two.m_in.row(brick)[..port.G], port.m_in.row(brick)[..]);
    assert_eq!((one.stage, two.stage), (1, 2));
}

#[test]
fn an_overlay_that_is_wrong_says_so() {
    let port = default_content();
    let bad = |text: &str| tree::lay(&port, text, 1).err().unwrap_or_else(|| panic!("this should not load:\n{text}"));
    // a good nobody has
    assert!(bad("[[method]]\nname = \"smithy\"\ninputs = { mithril = 1.0 }\n").contains("mithril"));
    // a new good or method with half its numbers
    assert!(bad("[meta]\ngoods = [ { name = \"ale\", label = \"Ale\" } ]\n").contains("weight"));
    assert!(bad("[[method]]\nname = \"alehouse\"\noutput = \"grain\"\n").contains("label"));
    assert!(bad("[[method]]\nname = \"alehouse\"\nlabel = \"Alehouse\"\noutput = \"grain\"\n").contains("labor"));
    // needs that do not begin with the port's own, or lists of the wrong length
    assert!(bad("[services]\nnames = [\"warmth\", \"food\", \"shelter\", \"clothing\", \"implements\", \"comfort\"]\n").contains("needs"));
    assert!(bad("[services]\nnames = [\"food\", \"warmth\", \"shelter\", \"clothing\", \"implements\", \"comfort\", \"table\"]\n").contains("7 needs"));
    // a key the loader does not know, and a trade that is not one
    assert!(bad("[[method]]\nname = \"smithy\"\nlabour = 2.0\n").contains("labour"));
    assert!(bad("[[method]]\nname = \"smithy\"\ngroup = \"alchemy\"\n").contains("alchemy"));
    // the port's file itself is not an overlay of anything missing: it lays cleanly over itself
    assert!(tree::lay(&port, "", 3).is_ok());
}

#[test]
fn one_width_for_every_need_is_the_ports_mix() {
    let C = default_content();
    let mut price = Mat::zeros(3, C.G);
    for t in 0..3 {
        for g in 0..C.G {
            price[(t, g)] = C.base_price[g] * (0.6 + 0.31 * ((g * 5 + t * 3) % 7) as f64);
        }
    }
    let (a, b) = (service_mix(&price, &C.props, 0.25), service_mix_widths(&price, &C.props, &vec![0.25; C.S]));
    assert_eq!(a, b);
    // a wider logit leaves more of a need with the dearer goods
    let wide = service_mix_widths(&price, &C.props, &vec![2.0; C.S]);
    let (S, warmth) = (C.S, 1);
    let dearest = |share: &Mat| (0..C.G).filter(|&g| C.props[(g, warmth)] > 0.0).map(|g| share[(0, g * S + warmth)]).fold(1.0, f64::min);
    assert!(dearest(&wide.0) > dearest(&a.0));
}

fn run(P: &Params) -> RunResult {
    // run_with checks every month that money only changed by what was issued
    sim::run_with(P, default_content(), false, true).expect("money is conserved with the tree laid")
}

fn year_mean(r: &RunResult, name: &str, year: i64) -> f64 {
    observer::annual(r.state.series.get(name), r.content.start_year, year)
}

#[test]
fn the_island_opens_with_builders_and_they_take_the_quarries_work() {
    // stage 1 by name: the game's own ceiling, 6, adds the content after 1900;
    // and on the tests' land (the shares below were measured on the old island, which went
    // on 17 December 2026, and hold here too)
    let mut Pon = game(3, 1760);
    Pon.tree.stage = 1;
    isostate_core::params::test_land_on(&mut Pon);
    let on = run(&Pon);
    let mut P = game(3, 1760);
    P.tree.stage = 0;
    isostate_core::params::test_land_on(&mut P);
    let off = run(&P);
    assert_eq!((off.content.G, on.content.G), (16, 25));
    assert!(!off.state.series.index.contains_key("out_building"), "without the tree a run does not know of building work");
    // 1750 opens with the trades in place: builders, sawyers, lime burners, brewers, potters
    // (glass too, until 21 December 2026: a trade too small for a works of its least size
    // opens with none, `sim::seed_firms`, and on the tests' small land the towns' glass is
    // under a glasshouse of 30, its card's least works)
    let unmade: Vec<&str> = ["building", "lumber", "lime", "beer", "pottery", "chemicals", "paper"].into_iter().filter(|good| !(year_mean(&on, &format!("out_{good}"), 1750) > 0.0)).collect();
    assert!(unmade.is_empty(), "not made in 1750: {unmade:?}");
    assert_eq!(year_mean(&on, "out_gas", 1759), 0.0, "nobody knows how to make gas yet");
    // households buy their shelter from builders, and the island digs less stone for it
    // (over 0.8 until 21 December 2026; 0.78 with a made good at the cost of the last way
    // needed, docs/rules/prices.md, and 0.70 with a kiln burning the fuels its town gets,
    // "A burner burns what is to be had", so that lime and bricks cost the heat that is to
    // be had; a guard still, at three fifths)
    let share = year_mean(&on, "share_shelter_building", 1759);
    assert!(share > 0.6, "builders make {share:.2} of shelter in 1759");
    let (stone_on, stone_off) = (year_mean(&on, "out_stone", 1759), year_mean(&off, "out_stone", 1759));
    assert!(stone_on < 0.8 * stone_off, "stone dug a month in 1759: {stone_on:.0} with builders, {stone_off:.0} without");
    // and the builders are a town trade of some size (over 3% of the hands until 21
    // December 2026; 2.9% with the kilns burning the fuels their towns get, as above)
    let C = &on.content;
    let ms = &on.state.month_stats;
    let builders: f64 = (0..C.M).filter(|&m| C.method_out[m] == C.gi("building")).map(|m| ms.firm_labor_by_method[m]).sum();
    let hands: f64 = ms.employment.iter().sum();
    assert!(builders > 0.025 * hands, "{builders:.0} builders among {hands:.0} hands");
}

#[test]
fn money_is_conserved_and_runs_are_deterministic_with_the_tree_laid() {
    // forty years: the first inventions on the new goods are found and built,
    // and works are founded in the new trades
    let (a, b) = (run(&game(5, 1790)), run(&game(5, 1790)));
    assert_eq!(a.state.series.names, b.state.series.names);
    for (k, name) in a.state.series.names.iter().enumerate() {
        let (x, y) = (&a.state.series.data[k], &b.state.series.data[k]);
        assert!(x.iter().zip(y).all(|(p, q)| p.to_bits() == q.to_bits()), "series {name} differs between identical runs");
    }
    assert_eq!(a.events.len(), b.events.len());
    // no price of a good that is made stands at its floor at the end (the floor as
    // the run has it: under longrun it rides on the island's cost of living,
    // docs/rules/longrun.md). Of the land's goods alone since 21 December 2026: a
    // works' good costs what the last way needed costs (the month's line,
    // docs/rules/prices.md) and has no floor to stand at; iron ore stood at 0.083
    // against 0.092 in town 3.
    // (No town at all, until 21 December 2026. With burners counting each fuel by what
    // their town gets, iron ore ends at its floor in town 3, 0.140 against 0.144: the line
    // asks little of that town's furnaces, and a pit's good cannot answer a glut any more
    // than a dearth until the land's goods are on the line, supply.md, piece 4. So: few of
    // the towns' goods, a fiftieth at most, and each is named when there are more.)
    let (st, C) = (&a.state, &a.content);
    let of_the_line = isostate_core::line::made_goods(C);
    let (mut low, mut all) = (Vec::new(), 0usize);
    for g in (0..C.G).filter(|&g| st.month_stats.prod[g] > 0.0 && !of_the_line[g]) {
        let floor = isostate_core::longrun::floor(st, &a.params, C, g);
        for t in (0..st.T_max).filter(|&t| st.town_active[t]) {
            all += 1;
            if !(st.price[(t, g)] > 1.01 * floor) {
                low.push(format!("{} in town {t}: {} against a floor of {floor}", C.good_name[g], st.price[(t, g)]));
            }
        }
    }
    assert!(low.len() * 50 <= all, "{} of {all} at their floor: {low:?}", low.len());
}

#[test]
fn the_tree_alone_runs_under_the_ports_rules() {
    // the tree at stage 1 over stage 0 under the game's rules (until 3 December 2026 this
    // was `--rules port --set tree.stage=1`, the tree with no other mechanism)
    let mut P = test_params();
    P.seed = 2;
    P.end_year = Some(1775);
    P.tree.stage = 1;
    let r = sim::run_with(&P, default_content(), false, true).expect("money is conserved");
    assert_eq!(r.content.G, 25);
    assert!(year_mean(&r, "out_building", 1774) > 0.0);
}

#[test]
fn without_a_stage_plant_waiting_does_nothing() {
    // the game without the tree is `tree.stage = 0` and nothing more: plant
    // waiting acts only with a stage laid, the canals' stone clock stays where
    // the game's rules put it, and the run is the same run to the last bit with
    // it put back (to 1780, by when the first canal has been surveyed and dug)
    let mut with = game(4, 1780);
    with.tree.stage = 0;
    assert!(with.tree.canal_stone < 1.0);
    let mut without = with.clone();
    without.tree.canal_stone = 1.0;
    let (a, b) = (run(&with), run(&without));
    assert_eq!(a.content.G, 16);
    assert_eq!(a.state.series.names, b.state.series.names);
    for (k, name) in a.state.series.names.iter().enumerate() {
        let (x, y) = (&a.state.series.data[k], &b.state.series.data[k]);
        assert!(x.iter().zip(y).all(|(p, q)| p.to_bits() == q.to_bits()), "series {name} differs");
    }
    assert_eq!(a.events.len(), b.events.len());
}

/// No idea waits on a count of goods in the game, and every idea not known at the start has history's year
/// (docs/designs/schedule.md; crates/isostate-matter/data/choices.toml, `[[idea]]`, and the export's
/// `[history]`): the tree's counts were in the thirty goods' units, which the 300 goods' islands meet by the
/// size of their trades, and the region's own years of making in 1750 read its size again. Each waits on its
/// year, its parents and the goods of its practice in use, at the one chance.
#[test]
fn in_the_game_no_idea_waits_on_a_count_and_each_has_historys_year() {
    let P = isostate_core::params::Rules::Game.params();
    let C = tree::content(&P, isostate_core::params::Rules::Game.content()).unwrap();
    let tree: toml::Value = toml::from_str(DEFAULT_CONTENT_TOML).unwrap();
    let names: std::collections::BTreeSet<&str> = ["method", "tech"].iter().flat_map(|k| tree[k].as_array().unwrap()).filter_map(|e| e.get("name").and_then(|n| n.as_str())).collect();
    let mut laid = 0;
    for t in (0..C.NT).filter(|&t| !C.tech_known[t]) {
        laid += names.contains(C.tech_name[t].as_str()) as usize;
        let counts: Vec<&str> = (0..C.G).filter(|&g| C.tech_disc[(t, g)] != 0.0).map(|g| C.good_name[g].as_str()).collect();
        assert!(counts.is_empty(), "{} waits on a count of {counts:?}", C.tech_name[t]);
        assert!(C.tech_target[t] >= 1600 && C.tech_target[t] <= 2050, "{} has history's year, not {}", C.tech_name[t], C.tech_target[t]);
        assert!(!C.tech_needs[t].is_empty() || !C.tech_uses[t].is_empty(), "{} waits on its year alone", C.tech_name[t]);
    }
    assert!(laid > 70, "{laid} ideas of the tree in the game");
    // history's table wins where it has the idea
    let k = C.tech_name.iter().position(|n| n == "coal_power_station").unwrap();
    assert_eq!(C.tech_target[k], 1879);
    let engine = C.tech_name.iter().position(|n| n == "engine_works").unwrap();
    let uses: Vec<&str> = C.tech_uses[engine].iter().map(|&g| C.good_name[g].as_str()).collect();
    assert_eq!(uses, ["coal", "iron"]);
    // the floor moves with the world's pace, and the chance once ready is the one chance
    assert_eq!(isostate_core::tech::sought_from(&C, &P, k), 1879);
    let mut early = P.clone();
    early.tree.pace = -30;
    assert_eq!(isostate_core::tech::sought_from(&C, &early, k), 1849);
    assert_eq!(isostate_core::tech::chance(&P, 1.0), P.discovery_rate);
    assert_eq!(isostate_core::tech::chance(&P, 0.0), 0.0);
}
