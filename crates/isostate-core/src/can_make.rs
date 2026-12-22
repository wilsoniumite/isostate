//! What a region can ever make: the goods its ground and its ways reach, and
//! for each ground it lacks, the goods that hang on it (never-made, 21
//! December 2026; docs/designs/made-when.md, "What a region can make").
//!
//! A reading, read by no rule. It plays no history: it starts from what the
//! region has before anybody works (each land sector whose field has any on
//! some square, and the goods the start holds a stock of, `stock0`), and adds
//! every good a method makes once all its inputs and its plant are had (a
//! method's own outputs do not count against it, and a method that burns
//! needs one fuel had), until nothing more is added. Every idea is taken as
//! found: a good counted here may still wait on its idea, its price or a
//! buyer in a history. A region is not given what it lacks (the manager's
//! decision of 18 December 2026, which Stella had left to it), and the game
//! warns at the pick (her wish of that day: "warn the player basically that
//! a region is missing an important ore"): this is the count the warning
//! reads.

use crate::content::Content;
use crate::state::State;

/// A good the region has none of, and what giving it would let the region make.
#[derive(Clone, Debug, PartialEq)]
pub struct Root {
    pub good: usize,
    /// The land sectors that would give it (none: no way and no sector is
    /// written for it, a hole in the data).
    pub sectors: Vec<usize>,
    /// The goods it alone would add, itself left out, in goods order.
    pub opens: Vec<usize>,
}

/// What a region can ever make.
#[derive(Clone, Debug, PartialEq)]
pub struct Reach {
    /// By good: whether the region can make it.
    pub can: Vec<bool>,
    /// How many it can make.
    pub count: usize,
    /// Each good it lacks that would add at least one other if it were had,
    /// the one adding most first: the grounds the region has none of, and the
    /// goods with no way written.
    pub roots: Vec<Root>,
}

/// Every good the ways reach from `had`.
pub fn closure(C: &Content, had: &[bool]) -> Vec<bool> {
    let mut can = had.to_vec();
    let mut used = vec![false; C.M];
    loop {
        let mut more = false;
        for m in 0..C.M {
            if used[m] {
                continue;
            }
            let own = |g: usize| C.method_outputs[m].iter().any(|&(o, _)| o == g);
            let wants = (0..C.G).all(|g| !(C.m_in[(m, g)] > 0.0 || C.m_cap[(m, g)] > 0.0) || can[g] || own(g));
            let fuel = !(C.m_heat[m] > 0.0) || C.fuel_goods.iter().any(|&f| can[f]);
            if wants && fuel {
                used[m] = true;
                for &(o, y) in &C.method_outputs[m] {
                    if y > 0.0 && !can[o] {
                        can[o] = true;
                        more = true;
                    }
                }
            }
        }
        if !more {
            return can;
        }
    }
}

/// What a region whose land sectors are `sector_has` can make: the start's
/// stocks, the sectors' goods and all the ways reach from them, and the roots.
pub fn reach(C: &Content, sector_has: &[bool]) -> Reach {
    let mut had: Vec<bool> = (0..C.G).map(|g| C.stock0.get(g).copied().flatten().is_some_and(|s| s > 0.0)).collect();
    for s in (0..C.NS).filter(|&s| sector_has.get(s).copied().unwrap_or(false)) {
        for &(o, y) in &C.sector_outputs[s] {
            if y > 0.0 {
                had[o] = true;
            }
        }
    }
    let can = closure(C, &had);
    let from_land = |g: usize| (0..C.NS).filter(|&s| C.sector_outputs[s].iter().any(|&(o, y)| o == g && y > 0.0)).collect::<Vec<_>>();
    let made_by_way = |g: usize| (0..C.M).any(|m| C.method_outputs[m].iter().any(|&(o, y)| o == g && y > 0.0));
    let mut roots = Vec::new();
    for g in (0..C.G).filter(|&g| !can[g]) {
        let sectors = from_land(g);
        if sectors.is_empty() && made_by_way(g) {
            continue; // made by a way: it hangs on something else
        }
        let mut more = had.clone();
        more[g] = true;
        let with = closure(C, &more);
        let opens: Vec<usize> = (0..C.G).filter(|&x| x != g && with[x] && !can[x]).collect();
        if !opens.is_empty() {
            roots.push(Root { good: g, sectors, opens });
        }
    }
    roots.sort_by(|a, b| b.opens.len().cmp(&a.opens.len()).then(a.good.cmp(&b.good)));
    Reach { count: can.iter().filter(|&&c| c).count(), can, roots }
}

/// By land sector: whether its field has any on some square of the region
/// (`land::sector_fields`; the woods as they stand).
pub fn sectors_in_ground(st: &State, C: &Content) -> Vec<bool> {
    crate::land::sector_fields(st, C).iter().map(|f| f.iter().any(|&x| x > 0.0)).collect()
}

/// By land sector: whether the region knows it has some at the start: for a
/// ground the survey reads (the mines' sectors), a square whose deposit shows
/// at the surface or is worked (`MarketNews::proved`); every other sector as
/// `sectors_in_ground`. What a survey proves later is more.
pub fn sectors_known(st: &State, C: &Content) -> Vec<bool> {
    let fields = crate::land::sector_fields(st, C);
    (0..C.NS)
        .map(|s| {
            let any = |c: usize| fields[s].get(c).copied().unwrap_or(0.0) > 0.0;
            match (st.mine_sectors.iter().position(|&x| x == s), st.market_news.as_ref()) {
                (Some(r), Some(news)) => (0..st.N).any(|c| any(c) && news.proved(r, c)),
                _ => (0..st.N).any(any),
            }
        })
        .collect()
}

/// What the region of a game can make, by its ground.
pub fn region(st: &State, C: &Content) -> Reach {
    reach(C, &sectors_in_ground(st, C))
}

/// What the region of a game can make by what it knows of its ground at the start.
pub fn region_known(st: &State, C: &Content) -> Reach {
    reach(C, &sectors_known(st, C))
}

/// By land sector: `sectors_in_ground` for a region laid and not yet begun
/// (`landcells::generate_land`), its woods their first cover (`World::forest0`,
/// which a start takes as its cover). No start is built, so the start page and
/// the globe read it in a second or two where a start takes fifteen.
pub fn sectors_in_world(w: &crate::world::World, C: &Content) -> Vec<bool> {
    let any = |f: &[f64]| f.iter().any(|&x| x > 0.0);
    C.sector_field.iter().map(|name| if name == crate::world::FOREST { any(&w.forest0) } else { w.field(name).is_some_and(any) }).collect()
}

/// What a region laid and not yet begun can make, by its ground (`region` with no start built).
pub fn of_world(w: &crate::world::World, C: &Content) -> Reach {
    reach(C, &sectors_in_world(w, C))
}

/// What a card says of a region: the goods it can ever make, of how many the
/// game has, and what it lacks (`lacks`).
#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    pub can: usize,
    pub of: usize,
    pub lacks: Vec<(String, usize)>,
}

/// What the region of planet `seed` under the island's settings `island` (its
/// globe's knobs and its place) can make, read from its land where that is
/// kept or carried (`globeland::cached`), with no start built; None where the
/// region is not made yet, which takes a minute or more and is not done here.
/// Some seconds: the start page and the globe call it on a thread of their own.
pub fn of_kept(seed: u64, island: &crate::island::Island) -> Result<Option<Said>, String> {
    let mut P = crate::save::params(crate::params::Rules::Game, seed);
    island.set(&mut P)?;
    of_kept_land(P)
}

/// `of_kept` for the globe's settings `g` as the globe has them, the region's
/// place among them (`GlobeParams::lat`, `lon`; none for the planet's own).
pub fn of_kept_globe(seed: u64, g: &crate::globeland::GlobeParams) -> Result<Option<Said>, String> {
    let mut P = crate::save::params(crate::params::Rules::Game, seed);
    P.land.globe = g.clone();
    of_kept_land(P)
}

fn of_kept_land(P: crate::params::Params) -> Result<Option<Said>, String> {
    let (rules, seed) = (crate::params::Rules::Game, P.seed);
    if !crate::globeland::cached(seed, &P.land.globe) {
        return Ok(None);
    }
    let w = crate::landcells::generate_land(P.seed, P.W, P.H, P.n_towns, &P.land);
    let C = crate::tree::content(&P, rules.content())?;
    let r = of_world(&w, &C);
    Ok(Some(Said { can: r.count, of: C.G, lacks: lacks(&r, &C) }))
}

/// The word for a root on a card: a root a land sector would give is named
/// by that sector's ground (`world::ground_of`), a placer by its metal (lode
/// tin and tin placer each open the same five goods: "tin" once), and any
/// other by its good's label.
fn root_word(root: &Root, C: &Content) -> String {
    match root.sectors.first() {
        Some(&s) => crate::world::ground_of(&C.sector_field[s]).trim_end_matches(" placer").to_string(),
        None => C.good_label[root.good].to_lowercase(),
    }
}

/// The roots by the word for what the ground lacks (`root_word`), each with
/// the goods that hang on it (those its roots open, each once, in goods
/// order), the most first: the Deposits view's "Missing". A good with two
/// roots is counted under each.
pub fn lacks_goods(r: &Reach, C: &Content) -> Vec<(String, Vec<usize>)> {
    let mut by: Vec<(String, Vec<usize>)> = Vec::new();
    for root in &r.roots {
        let word = root_word(root, C);
        match by.iter_mut().find(|(w, _)| *w == word) {
            Some((_, goods)) => goods.extend(&root.opens),
            None => by.push((word, root.opens.clone())),
        }
    }
    for (_, goods) in &mut by {
        goods.sort_unstable();
        goods.dedup();
    }
    // (a stable sort: two of a size keep the roots' order)
    by.sort_by(|a, b| b.1.len().cmp(&a.1.len()));
    by
}

/// `lacks_goods` counted, for a card: each word and how many goods hang on it.
pub fn lacks(r: &Reach, C: &Content) -> Vec<(String, usize)> {
    lacks_goods(r, C).into_iter().map(|(w, g)| (w, g.len())).collect()
}

/// Each good the region can never make, with the word for the ground it
/// waits on (`lacks`' word for the first root that opens it, the most
/// opening first): the line a good's card says. None for a good the region
/// can make, and for one no root opens alone (it waits on two at once).
pub fn wanting(r: &Reach, C: &Content) -> Vec<Option<String>> {
    (0..C.G)
        .map(|g| {
            if r.can[g] {
                return None;
            }
            // the good itself is a root: its own ground
            let own = r.roots.iter().find(|x| x.good == g);
            let root = own.or_else(|| r.roots.iter().find(|x| x.opens.contains(&g)))?;
            Some(root_word(root, C))
        })
        .collect()
}

/// What a game's window says of the grounds its region lacks: for the
/// Deposits view, `lacks_goods` by the goods' labels; for the goods' cards,
/// `wanting`.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize)]
pub struct Lacking {
    pub missing: Vec<(String, Vec<String>)>,
    pub wanting: Vec<Option<String>>,
}

/// `Lacking` of a game's region, by its ground as it stands.
pub fn lacking(st: &State, C: &Content) -> Lacking {
    let r = region(st, C);
    let missing = lacks_goods(&r, C).into_iter().map(|(ground, stops)| (ground, stops.iter().map(|&g| C.good_label[g].clone()).collect())).collect();
    Lacking { missing, wanting: wanting(&r, C) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ground_lacked_is_a_root_and_what_hangs_on_it_is_counted() {
        let C = crate::tree::test_content();
        let all = reach(&C, &vec![true; C.NS]);
        let none = reach(&C, &vec![false; C.NS]);
        assert!(none.count <= all.count);
        // every good the full ground reaches and the bare one does not hangs on some root
        for g in (0..C.G).filter(|&g| all.can[g] && !none.can[g]) {
            let land = (0..C.NS).any(|s| C.sector_outputs[s].iter().any(|&(o, _)| o == g));
            assert!(land || none.roots.iter().any(|r| r.opens.contains(&g)), "{} hangs on nothing", C.good_name[g]);
        }
        // a root is never one of the goods it opens, and the largest comes first
        for r in &none.roots {
            assert!(!r.opens.contains(&r.good));
        }
        assert!(none.roots.windows(2).all(|w| w[0].opens.len() >= w[1].opens.len()));
    }
}
