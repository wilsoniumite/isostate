//! Goods groups: every good in one goods group, by what it is, and every group
//! in one section (`data/content.toml`, `[[goods_section]]` and
//! `[[goods_group]]`; docs/designs/goods-ui.md). A reader of the books, as
//! `linked.rs` is a measure: no run calls it, it reads no `State`, and no number
//! of the game moves by it. The viewer's Markets panel lists the goods by it,
//! and the group's card and the Making chart by group read the same figures.
//!
//! Three things are here:
//!
//! - [`Key`]: the sections, the groups and each good's group, for a content or
//!   for a recording's goods against a content's lines. A good no group names
//!   goes into a group of its own under "Other goods".
//! - [`year`]: one year's figures from that year's tables in the record's form
//!   (`acct_goods`, `acct_methods`, `acct_land` and the uses), by good, by
//!   group and by section. Output is the books' own value: each method's and
//!   each land use's `value`, month by month at the town's price, and timber
//!   cleared at the year's end at the year's price. Demand is what buyers asked
//!   for at the town's price, and unmet what they asked for and did not get,
//!   counted town by town so that one town's plenty never hides another's lack.
//!   [`parts`] splits each group's output into the books' parts, which add up to
//!   it to the pound.
//! - [`index`]: each group's and section's price index, chained as `linked.rs`
//!   chains its cost of living: a basket of output held for `link` years, made
//!   of the means of the `window` years before each link, and joined to the old
//!   link over its window so that the series has no step there; and output at
//!   each link's prices, for the change at constant prices.

use serde::{Deserialize, Serialize};

use crate::accounts::{GOODS_FIELDS, KG, KL, KM, LAND_FIELDS, METHOD_FIELDS};
use crate::content::Content;

// ---------------------------------------------------------------- the content's lines

/// A section as the content writes it (`[[goods_section]]`).
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SectionLine {
    pub name: String,
    pub label: String,
    /// `#rrggbb`: the colour of its leading good, from which its groups are shaded.
    pub hue: String,
}

/// A goods group as the content writes it (`[[goods_group]]`).
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GroupLine {
    pub name: String,
    pub label: String,
    /// The section's name.
    pub section: String,
    /// Goods by name, in the order shown.
    pub members: Vec<String>,
}

/// The section a good no group names goes under.
pub const OTHER: &str = "other";
pub const OTHER_LABEL: &str = "Other goods";
pub const OTHER_HUE: &str = "#8a8a8a";

// ---------------------------------------------------------------- the key

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Section {
    pub name: String,
    pub label: String,
    pub hue: String,
    /// Its groups, in the content's order.
    pub groups: Vec<usize>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Group {
    pub name: String,
    pub label: String,
    pub section: usize,
    /// Its goods, in the order shown.
    pub goods: Vec<usize>,
}

/// The sections, the groups and each good's group, over one list of goods.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Key {
    pub sections: Vec<Section>,
    pub groups: Vec<Group>,
    /// Each good's group.
    pub group_of: Vec<usize>,
}

impl Key {
    /// The content's key over its own goods.
    pub fn of(C: &Content) -> Key {
        Key::over(&C.good_name, &C.good_label, &C.goods_sections, &C.goods_groups)
    }

    /// The key the lines give over a list of goods (`names`, with their
    /// `labels`): a member the list does not have is skipped, a group left with
    /// none is dropped, and so is a section left with no group. A good named by
    /// two groups is the first's. A good no group names goes into a group of its
    /// own, under a section "Other goods" at the end; so does a group whose
    /// section no line names.
    pub fn over(names: &[String], labels: &[String], sections: &[SectionLine], groups: &[GroupLine]) -> Key {
        let G = names.len();
        let mut key = Key { sections: Vec::new(), groups: Vec::new(), group_of: vec![usize::MAX; G] };
        let mut placed: Vec<(usize, Group)> = Vec::new();
        for line in groups {
            let goods: Vec<usize> = line.members.iter().filter_map(|m| names.iter().position(|n| n == m)).filter(|&g| key.group_of[g] == usize::MAX).collect();
            if goods.is_empty() {
                continue;
            }
            for &g in &goods {
                key.group_of[g] = placed.len();
            }
            let section = sections.iter().position(|s| s.name == line.section).unwrap_or(usize::MAX);
            placed.push((section, Group { name: line.name.clone(), label: line.label.clone(), section, goods }));
        }
        for g in 0..G {
            if key.group_of[g] == usize::MAX {
                key.group_of[g] = placed.len();
                let label = labels.get(g).cloned().unwrap_or_else(|| names[g].clone());
                placed.push((usize::MAX, Group { name: names[g].clone(), label, section: usize::MAX, goods: vec![g] }));
            }
        }
        // the sections in the content's order, each with its groups in theirs; the others last
        let mut new_index = vec![0; placed.len()];
        let mut order: Vec<(usize, Option<&SectionLine>)> = sections.iter().enumerate().map(|(i, s)| (i, Some(s))).collect();
        order.push((usize::MAX, None));
        for (si, line) in order {
            let members: Vec<usize> = (0..placed.len()).filter(|&i| placed[i].0 == si).collect();
            if members.is_empty() {
                continue;
            }
            let s = key.sections.len();
            let (name, label, hue) = match line {
                Some(l) => (l.name.clone(), l.label.clone(), l.hue.clone()),
                None => (OTHER.to_string(), OTHER_LABEL.to_string(), OTHER_HUE.to_string()),
            };
            let mut section = Section { name, label, hue, groups: Vec::new() };
            for i in members {
                new_index[i] = key.groups.len();
                section.groups.push(key.groups.len());
                let mut group = placed[i].1.clone();
                group.section = s;
                key.groups.push(group);
            }
            key.sections.push(section);
        }
        for g in key.group_of.iter_mut() {
            *g = new_index[*g];
        }
        key
    }

    /// The lines of this key, by the goods' names, as the record's header
    /// carries them (`record.rs`, `goods_sections` and `goods_groups`).
    pub fn lines(&self, names: &[String]) -> (Vec<SectionLine>, Vec<GroupLine>) {
        let sections = self.sections.iter().map(|s| SectionLine { name: s.name.clone(), label: s.label.clone(), hue: s.hue.clone() }).collect();
        let groups = self
            .groups
            .iter()
            .map(|g| GroupLine { name: g.name.clone(), label: g.label.clone(), section: self.sections[g.section].name.clone(), members: g.goods.iter().map(|&i| names[i].clone()).collect() })
            .collect();
        (sections, groups)
    }

    /// A good's section.
    pub fn section_of(&self, g: usize) -> usize {
        self.groups[self.group_of[g]].section
    }

    /// The group's place among its section's groups (0 for the first), by which
    /// its shade of the section's hue is chosen.
    pub fn order_in_section(&self, group: usize) -> usize {
        let s = &self.sections[self.groups[group].section];
        s.groups.iter().position(|&x| x == group).unwrap_or(0)
    }
}

// ---------------------------------------------------------------- one year's figures

/// One good's, group's or section's figures for a year, in money of that year.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Figures {
    /// The books' value of what was made: the methods' and the land's, and
    /// timber cleared at the year's price.
    pub output: f64,
    /// Of that, timber cleared.
    pub cleared: f64,
    /// What buyers asked for, at the town's price.
    pub demand: f64,
    /// What they asked for and did not get, town by town, at the town's price.
    pub unmet: f64,
    /// What the group's own works used of the group's goods, as materials and
    /// fuel, at the town's price (by good: what the good's group's works used of it).
    pub own_use: f64,
}

impl Figures {
    /// Output less own use.
    pub fn net(&self) -> f64 {
        self.output - self.own_use
    }

    /// The share of demand's value not filled; 0 where nothing was asked.
    pub fn unmet_share(&self) -> f64 {
        if self.demand > 0.0 { self.unmet / self.demand } else { 0.0 }
    }

    pub fn add(&mut self, o: &Figures) {
        self.output += o.output;
        self.cleared += o.cleared;
        self.demand += o.demand;
        self.unmet += o.unmet;
        self.own_use += o.own_use;
    }
}

/// The three towns with the most unmet value: (town, value), largest first; a
/// place with no town is (`u16::MAX`, 0).
pub type Towns = [(u16, f32); 3];

/// One year's figures by good, by group and by section, in the key's order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Year {
    pub goods: Vec<Figures>,
    pub groups: Vec<Figures>,
    pub sections: Vec<Figures>,
    pub good_towns: Vec<Towns>,
    pub group_towns: Vec<Towns>,
    pub section_towns: Vec<Towns>,
}

impl Year {
    /// The bytes it holds, for the viewer's account of what it keeps.
    pub fn bytes(&self) -> usize {
        let n = self.goods.len() + self.groups.len() + self.sections.len();
        std::mem::size_of::<Year>() + n * (std::mem::size_of::<Figures>() + std::mem::size_of::<Towns>())
    }
}

/// One year's tables in the record's form: `goods` is `[towns][G][KG]`,
/// `methods` `[towns][M][KM]`, `land` `[towns][NS][KL]`, and `uses` the year's
/// rows of the uses table, (town, method, good, used, burnt).
pub struct Books<'a> {
    pub towns: usize,
    pub goods: &'a [f32],
    pub methods: &'a [f32],
    pub land: &'a [f32],
    pub uses: &'a [(u32, u32, u32, f32, f32)],
}

/// What each method and each land use makes: its output good.
pub struct Makers<'a> {
    pub method_out: &'a [usize],
    pub sector_good: &'a [usize],
}

fn column(fields: &[&str], name: &str) -> usize {
    fields.iter().position(|&c| c == name).expect("a column the books have")
}

/// The columns of `acct_goods` of what buyers bought: the eight kinds of buyer.
pub const BUYERS: [&str; 8] = ["households", "landlords", "families", "works_inputs", "works_fuel", "land", "building", "projects"];

/// Keep the three largest.
fn top3(towns: &mut Towns, town: usize, v: f64) {
    if !(v > 0.0) {
        return;
    }
    let v = v as f32;
    if let Some(i) = towns.iter().position(|&(_, x)| v > x) {
        for j in (i + 1..3).rev() {
            towns[j] = towns[j - 1];
        }
        towns[i] = (town.min(u16::MAX as usize - 1) as u16, v);
    }
}

const NO_TOWNS: Towns = [(u16::MAX, 0.0); 3];

/// One year's figures by good, group and section (the module's header says
/// what each is). Tables of the wrong size give an empty year.
pub fn year(key: &Key, makers: &Makers, b: &Books) -> Year {
    let G = key.group_of.len();
    let (M, NS) = (makers.method_out.len(), makers.sector_good.len());
    let (nt, ng, nr) = (key.groups.len(), G, key.sections.len());
    if b.goods.len() != b.towns * G * KG || b.methods.len() != b.towns * M * KM || b.land.len() != b.towns * NS * KL {
        return Year::default();
    }
    let gc = |n: &str| column(&GOODS_FIELDS, n);
    let (c_price, c_asked, c_cleared) = (gc("price"), gc("asked"), gc("cleared"));
    let buyers: Vec<usize> = BUYERS.iter().map(|n| gc(n)).collect();
    let m_value = column(&METHOD_FIELDS, "value");
    let l_value = column(&LAND_FIELDS, "value");
    let price = |t: usize, g: usize| -> f64 {
        let p = b.goods[(t * G + g) * KG + c_price] as f64;
        if p.is_finite() && p > 0.0 { p } else { 0.0 }
    };
    let mut y = Year { goods: vec![Figures::default(); ng], groups: vec![Figures::default(); nt], sections: vec![Figures::default(); nr], good_towns: vec![NO_TOWNS; ng], group_towns: vec![NO_TOWNS; nt], section_towns: vec![NO_TOWNS; nr] };
    // own use, town by town: what a works whose output is in a group used of that group's goods
    let mut own = vec![0.0; b.towns * G];
    for &(t, m, g, used, burnt) in b.uses {
        let (t, m, g) = (t as usize, m as usize, g as usize);
        if t < b.towns && m < M && g < G && makers.method_out[m] < G && key.group_of[makers.method_out[m]] == key.group_of[g] {
            own[t * G + g] += (used as f64 + burnt as f64) * price(t, g);
        }
    }
    let mut unmet_group = vec![0.0; nt];
    let mut unmet_section = vec![0.0; nr];
    for t in 0..b.towns {
        unmet_group.iter_mut().for_each(|v| *v = 0.0);
        unmet_section.iter_mut().for_each(|v| *v = 0.0);
        let mut f = vec![Figures::default(); G];
        for m in 0..M {
            let g = makers.method_out[m];
            if g < G {
                f[g].output += b.methods[(t * M + m) * KM + m_value] as f64;
            }
        }
        for s in 0..NS {
            let g = makers.sector_good[s];
            if g < G {
                f[g].output += b.land[(t * NS + s) * KL + l_value] as f64;
            }
        }
        for g in 0..G {
            let row = &b.goods[(t * G + g) * KG..(t * G + g + 1) * KG];
            let p = price(t, g);
            let cleared = row[c_cleared] as f64 * p;
            let asked = row[c_asked] as f64;
            let bought: f64 = buyers.iter().map(|&c| row[c] as f64).sum();
            let fig = &mut f[g];
            fig.output += cleared;
            fig.cleared = cleared;
            fig.demand = asked * p;
            fig.unmet = (asked - bought).max(0.0) * p;
            fig.own_use = own[t * G + g];
            let (gr, se) = (key.group_of[g], key.section_of(g));
            y.goods[g].add(fig);
            y.groups[gr].add(fig);
            y.sections[se].add(fig);
            top3(&mut y.good_towns[g], t, fig.unmet);
            unmet_group[gr] += fig.unmet;
            unmet_section[se] += fig.unmet;
        }
        for gr in 0..nt {
            top3(&mut y.group_towns[gr], t, unmet_group[gr]);
        }
        for se in 0..nr {
            top3(&mut y.section_towns[se], t, unmet_section[se]);
        }
    }
    y
}

/// A group's output split into the books' parts (`accounts.rs`): the methods'
/// materials, fuel, carting in and out, wages, rent, managers and profit, the
/// land's inputs, carting, wages and rent, and the merchants' cut (the spread
/// on the value of both). They add up to the group's output less timber
/// cleared.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Parts {
    pub materials: f64,
    pub fuel: f64,
    /// The land's machinery and rails.
    pub land_inputs: f64,
    /// Carting of materials and fuel in, of output out, and of the land's produce.
    pub transport: f64,
    pub wages: f64,
    pub rent: f64,
    pub managers: f64,
    pub profit: f64,
    pub merchants: f64,
}

impl Parts {
    pub fn sum(&self) -> f64 {
        self.materials + self.fuel + self.land_inputs + self.transport + self.wages + self.rent + self.managers + self.profit + self.merchants
    }
}

/// Each group's parts for a year (`Parts`), `spread` being the merchants'
/// (`Params::merchant_spread`).
pub fn parts(key: &Key, makers: &Makers, b: &Books, spread: f64) -> Vec<Parts> {
    let G = key.group_of.len();
    let (M, NS) = (makers.method_out.len(), makers.sector_good.len());
    let mut out = vec![Parts::default(); key.groups.len()];
    if b.methods.len() != b.towns * M * KM || b.land.len() != b.towns * NS * KL {
        return out;
    }
    let mc = |n: &str| column(&METHOD_FIELDS, n);
    let lc = |n: &str| column(&LAND_FIELDS, n);
    for t in 0..b.towns {
        for m in 0..M {
            let g = makers.method_out[m];
            if g >= G {
                continue;
            }
            let row = &b.methods[(t * M + m) * KM..(t * M + m + 1) * KM];
            let v = |n: &str| row[mc(n)] as f64;
            let p = &mut out[key.group_of[g]];
            p.materials += v("inputs");
            p.fuel += v("fuel");
            p.transport += v("cart_in") + v("cart_out");
            p.wages += v("wages");
            p.rent += v("rent");
            p.managers += v("managers");
            p.profit += v("profit");
            p.merchants += spread * v("value");
        }
        for s in 0..NS {
            let g = makers.sector_good[s];
            if g >= G {
                continue;
            }
            let row = &b.land[(t * NS + s) * KL..(t * NS + s + 1) * KL];
            let v = |n: &str| row[lc(n)] as f64;
            let p = &mut out[key.group_of[g]];
            p.land_inputs += v("inputs");
            p.transport += v("carting");
            p.wages += v("wages");
            p.rent += v("rent");
            p.merchants += spread * v("value");
        }
    }
    out
}

/// Year `k` of the books a run keeps (`accounts::Hist`, every town slot) as
/// `Books`, with what each method and land use of `C` makes, given to `f`;
/// None if the run keeps no such year.
pub fn with_books<R>(C: &Content, h: &crate::accounts::Hist, k: usize, f: impl FnOnce(&Makers, &Books) -> R) -> Option<R> {
    let (G, M, NS) = (C.G, C.M, C.NS);
    if k >= h.n || G == 0 || h.goods.len() % (h.n * G * KG) != 0 {
        return None;
    }
    let slots = h.goods.len() / (h.n * G * KG);
    let cut = |v: &[f32], row: usize| v.get(k * slots * row..(k + 1) * slots * row).map(|s| s.to_vec());
    let (goods, methods, land) = (cut(&h.goods, G * KG)?, cut(&h.methods, M * KM)?, cut(&h.land, NS * KL)?);
    let (a, b) = (*h.use_off.get(k)? as usize, *h.use_off.get(k + 1)? as usize);
    let uses: Vec<(u32, u32, u32, f32, f32)> = h.uses.get(a..b)?.iter().map(|u| (u.town as u32, u.method as u32, u.good as u32, u.used, u.burnt)).collect();
    let makers = Makers { method_out: &C.method_out, sector_good: &C.sector_good };
    Some(f(&makers, &Books { towns: slots, goods: &goods, methods: &methods, land: &land, uses: &uses }))
}

/// Year `k`'s figures from the books a run keeps (`with_books`, `year`).
pub fn year_of_books(key: &Key, C: &Content, h: &crate::accounts::Hist, k: usize) -> Option<Year> {
    with_books(C, h, k, |m, b| year(key, m, b))
}

// ---------------------------------------------------------------- the price index

/// One link of a chained index: its basket (goods and their weights, the
/// window's mean output), the window's mean prices, the index's level as the
/// link begins, and the money of its prices in money of the first link's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Basket {
    /// The year (its place in the run) the link begins.
    pub from: usize,
    /// (good, weight, the link's price)
    pub goods: Vec<(usize, f64, f64)>,
    pub level: f64,
    /// The link's prices of every good of the chain that had one in its window,
    /// for output at constant prices.
    pub prices: Vec<(usize, f64)>,
    pub scale: f64,
}

impl Basket {
    fn den(&self) -> f64 {
        self.goods.iter().map(|&(_, q, p)| q * p).sum()
    }
}

/// A chained index over a set of goods: its links, oldest first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Chain {
    pub links: Vec<Basket>,
}

impl Chain {
    /// The link in force in year `k`.
    pub fn link(&self, k: usize) -> Option<&Basket> {
        let i = self.links.partition_point(|l| l.from <= k);
        (i > 0).then(|| &self.links[i - 1])
    }

    /// The index in year `k` at the prices `price(g)` (a year's, or a
    /// month's): NaN before the chain begins. A good whose price is not known
    /// counts at the link's.
    pub fn at(&self, k: usize, price: impl Fn(usize) -> f64) -> f64 {
        let Some(l) = self.link(k) else { return f64::NAN };
        let num: f64 = l.goods.iter().map(|&(g, q, p0)| q * Some(price(g)).filter(|p| p.is_finite() && *p > 0.0).unwrap_or(p0)).sum();
        l.level * num / l.den()
    }

    /// Output in year `k` (`out(g)`) at the link's prices, in money of the first
    /// link's: NaN before the chain begins.
    pub fn constant(&self, k: usize, out: impl Fn(usize) -> f64) -> f64 {
        let Some(l) = self.link(k) else { return f64::NAN };
        l.scale * l.prices.iter().map(|&(g, p)| p * Some(out(g)).filter(|q| q.is_finite()).unwrap_or(0.0)).sum::<f64>()
    }

    /// The year the chain begins.
    pub fn begins(&self) -> Option<usize> {
        self.links.first().map(|l| l.from)
    }
}

/// The chained index over the goods `goods`, from each good's yearly price
/// `price[g][k]` and output `out[g][k]` (NaN where not known), a link every
/// `link` years from the first year and a basket of the `window` years before
/// each. A chain begins the first year one of its goods has output, with that
/// year's output for its basket. A good with no output in a link's window has
/// no weight and enters at the next link; a link whose window made none of the
/// goods keeps the basket before it.
pub fn chain(goods: &[usize], price: &[Vec<f64>], out: &[Vec<f64>], years: usize, link: usize, window: usize) -> Chain {
    let (link, window) = (link.max(1), window.max(1));
    let ok = |v: f64| v.is_finite() && v > 0.0;
    let first: Vec<Option<usize>> = goods.iter().map(|&g| (0..years).find(|&k| out[g].get(k).is_some_and(|&q| ok(q)))).collect();
    let mut c = Chain::default();
    for k in 0..years {
        let begin = c.links.is_empty() && first.iter().any(|f| *f == Some(k));
        let due = !c.links.is_empty() && k % link == 0;
        if !begin && !due {
            continue;
        }
        let span = if begin { k..k + 1 } else { k.saturating_sub(window)..k };
        // the window's mean output (over every year of it) and its mean price (over the years from the good's first output)
        let mut basket = Vec::new();
        let mut prices = Vec::new();
        for (i, &g) in goods.iter().enumerate() {
            let Some(f) = first[i] else { continue };
            let ps: Vec<f64> = span.clone().filter(|&y| y >= f).filter_map(|y| price[g].get(y).copied()).filter(|&p| ok(p)).collect();
            if ps.is_empty() {
                continue;
            }
            let p = ps.iter().sum::<f64>() / ps.len() as f64;
            prices.push((g, p));
            let q = span.clone().filter_map(|y| out[g].get(y).copied()).filter(|&q| ok(q)).sum::<f64>() / span.len() as f64;
            if q > 0.0 {
                basket.push((g, q, p));
            }
        }
        if basket.is_empty() {
            continue;
        }
        let (level, scale) = match c.links.last() {
            None => (1.0, 1.0),
            Some(old) => {
                // the old basket at the window's prices, against its own: the old link's mean over the window
                let p_new = |g: usize, p0: f64| prices.iter().find(|x| x.0 == g).map_or(p0, |x| x.1);
                let at_new: f64 = old.goods.iter().map(|&(g, q, p0)| q * p_new(g, p0)).sum();
                let level = old.level * at_new / old.den();
                // the window's output at the old link's prices, over the same at the new
                let q_w = |g: usize| span.clone().filter_map(|y| out[g].get(y).copied()).filter(|&q| ok(q)).sum::<f64>();
                let (mut a, mut b) = (0.0, 0.0);
                for &(g, p_old) in &old.prices {
                    if let Some(&(_, p)) = prices.iter().find(|x| x.0 == g) {
                        a += p_old * q_w(g);
                        b += p * q_w(g);
                    }
                }
                let scale = if a > 0.0 && b > 0.0 { old.scale * a / b } else { old.scale };
                (if level.is_finite() && level > 0.0 { level } else { old.level }, scale)
            }
        };
        c.links.push(Basket { from: k, goods: basket, level, prices, scale });
    }
    c
}

/// Every good's, group's and section's chain (`chain`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Index {
    pub goods: Vec<Chain>,
    pub groups: Vec<Chain>,
    pub sections: Vec<Chain>,
}

/// The index of every good, group and section of `key`, from each good's
/// yearly price and output (`chain`).
pub fn index(key: &Key, price: &[Vec<f64>], out: &[Vec<f64>], years: usize, link: usize, window: usize) -> Index {
    let G = key.group_of.len();
    Index {
        goods: (0..G).map(|g| chain(&[g], price, out, years, link, window)).collect(),
        groups: key.groups.iter().map(|gr| chain(&gr.goods, price, out, years, link, window)).collect(),
        sections: key.sections.iter().map(|s| chain(&s.groups.iter().flat_map(|&gr| key.groups[gr].goods.iter().copied()).collect::<Vec<_>>(), price, out, years, link, window)).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    fn line(name: &str, section: &str, members: &[&str]) -> GroupLine {
        GroupLine { name: name.into(), label: name.into(), section: section.into(), members: names(members) }
    }

    #[test]
    fn a_key_keeps_what_the_goods_have_and_puts_the_rest_under_other_goods() {
        let sections = vec![SectionLine { name: "a".into(), label: "A".into(), hue: "#000000".into() }, SectionLine { name: "b".into(), label: "B".into(), hue: "#ffffff".into() }];
        let groups = vec![line("x", "b", &["p", "q", "gone"]), line("y", "a", &["r"]), line("z", "a", &["none"]), line("w", "nowhere", &["s"])];
        let goods = names(&["q", "r", "p", "s", "t"]);
        let key = Key::over(&goods, &names(&["Q", "R", "P", "S", "T"]), &sections, &groups);
        // the sections in their order, the empty group dropped, the unplaced good and the group of no section under Other
        let secs: Vec<&str> = key.sections.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(secs, ["a", "b", OTHER]);
        let grs: Vec<&str> = key.groups.iter().map(|g| g.name.as_str()).collect();
        assert_eq!(grs, ["y", "x", "w", "t"]);
        assert_eq!(key.groups[1].goods, [2, 0]);
        assert_eq!(key.groups[3].label, "T");
        for g in 0..goods.len() {
            assert!(key.groups[key.group_of[g]].goods.contains(&g));
        }
        // its lines read back give the same key
        let (s, gl) = key.lines(&goods);
        assert_eq!(Key::over(&goods, &names(&["Q", "R", "P", "S", "T"]), &s, &gl), key);
    }

    #[test]
    fn a_group_of_one_gives_its_goods_change_and_a_group_lies_between_its_goods() {
        // three goods over twenty years; prices that wander, output that grows
        let years = 20;
        let price: Vec<Vec<f64>> = (0..3).map(|g| (0..years).map(|k| 1.0 + g as f64 + 0.3 * isostate_globe::m::sin((k * (g + 2)) as f64)).collect()).collect();
        let out: Vec<Vec<f64>> = (0..3).map(|g| (0..years).map(|k| if g == 2 && k < 7 { 0.0 } else { 10.0 + k as f64 * (g + 1) as f64 }).collect()).collect();
        let one = chain(&[0], &price, &out, years, 5, 5);
        for k in 0..years {
            assert!((one.at(k, |g| price[g][k]) / one.at(0, |g| price[g][0]) - price[0][k] / price[0][0]).abs() < 1e-12);
        }
        let all = chain(&[0, 1, 2], &price, &out, years, 5, 5);
        // within one link the group's change lies between its goods'
        for l in &all.links {
            let to = l.from + 4;
            if to >= years {
                continue;
            }
            let ch = all.at(to, |g| price[g][to]) / all.at(l.from, |g| price[g][l.from]);
            let goods: Vec<f64> = l.goods.iter().map(|&(g, _, _)| price[g][to] / price[g][l.from]).collect();
            let (lo, hi) = goods.iter().fold((f64::MAX, f64::MIN), |(a, b), &x| (a.min(x), b.max(x)));
            assert!(ch >= lo - 1e-12 && ch <= hi + 1e-12, "{ch} not within {lo}..{hi}");
        }
        // the third good, first made in year 7, enters at the link of year 10
        assert!(all.link(9).unwrap().goods.iter().all(|x| x.0 != 2));
        assert!(all.link(10).unwrap().goods.iter().any(|x| x.0 == 2));
    }

    #[test]
    fn the_join_leaves_no_step() {
        // prices still across a link: the index does not move there
        let years = 12;
        let price: Vec<Vec<f64>> = vec![vec![2.0; years], vec![5.0; years]];
        let out: Vec<Vec<f64>> = vec![(0..years).map(|k| 1.0 + k as f64).collect(), (0..years).map(|k| 9.0 - 0.5 * k as f64).collect()];
        let c = chain(&[0, 1], &price, &out, years, 5, 5);
        for k in 0..years {
            assert!((c.at(k, |g| price[g][k]) - 1.0).abs() < 1e-12, "{k}");
        }
        // and with prices that move, the new link's mean over its window is the old one's
        let price: Vec<Vec<f64>> = vec![(0..years).map(|k| 2.0 + 0.1 * k as f64).collect(), (0..years).map(|k| 5.0 - 0.2 * k as f64).collect()];
        let c = chain(&[0, 1], &price, &out, years, 5, 5);
        let (old, new) = (&c.links[0], &c.links[1]);
        let mean = |b: &Basket| -> f64 { (0..5).map(|k| b.level * b.goods.iter().map(|&(g, q, _)| q * price[g][k]).sum::<f64>() / b.den()).sum::<f64>() / 5.0 };
        assert!((mean(old) - mean(new)).abs() < 1e-12, "{} against {}", mean(old), mean(new));
        // the group's chain begins the first year one of its goods has output
        let late: Vec<Vec<f64>> = vec![(0..years).map(|k| if k < 3 { 0.0 } else { 1.0 }).collect(), vec![0.0; years]];
        let c = chain(&[0, 1], &price, &late, years, 5, 5);
        assert_eq!(c.begins(), Some(3));
        assert!(c.at(2, |g| price[g][2]).is_nan());
        assert_eq!(chain(&[1], &price, &late, years, 5, 5).begins(), None);
    }

    /// Two towns, three goods in two groups under one section, one method
    /// making each of goods 1 and 2, and a land use giving good 0.
    fn small() -> (Key, Vec<usize>, Vec<usize>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<(u32, u32, u32, f32, f32)>) {
        let sections = vec![SectionLine { name: "s".into(), label: "S".into(), hue: "#123456".into() }];
        let groups = vec![line("raw", "s", &["ore"]), line("made", "s", &["iron", "steel"])];
        let goods = names(&["ore", "iron", "steel"]);
        let key = Key::over(&goods, &goods, &sections, &groups);
        let (towns, G, M, NS) = (2, 3, 2, 1);
        let mut g = vec![0.0f32; towns * G * KG];
        let gc = |n: &str| column(&GOODS_FIELDS, n);
        let set = |t: &mut Vec<f32>, town: usize, good: usize, col: &str, v: f32| t[(town * G + good) * KG + gc(col)] = v;
        for town in 0..towns {
            for good in 0..G {
                set(&mut g, town, good, "price", 1.0 + good as f32 + town as f32);
            }
        }
        // town 0 short of iron (asked 10, bought 6), town 1 has plenty of it (asked 4, bought 9 into works)
        set(&mut g, 0, 1, "asked", 10.0);
        set(&mut g, 0, 1, "households", 6.0);
        set(&mut g, 1, 1, "asked", 4.0);
        set(&mut g, 1, 1, "works_inputs", 9.0);
        set(&mut g, 0, 0, "asked", 3.0);
        set(&mut g, 0, 0, "works_inputs", 1.0);
        set(&mut g, 1, 2, "asked", 2.0);
        set(&mut g, 1, 2, "households", 2.0);
        set(&mut g, 0, 0, "cleared", 0.5);
        let mut m = vec![0.0f32; towns * M * KM];
        let mut l = vec![0.0f32; towns * NS * KL];
        let mc = |n: &str| column(&METHOD_FIELDS, n);
        let lc = |n: &str| column(&LAND_FIELDS, n);
        // a method's parts add to its value less the merchants' 6%: value 100, parts 94
        for (town, method, value) in [(0, 0, 100.0f32), (1, 1, 50.0)] {
            let row = &mut m[(town * M + method) * KM..(town * M + method + 1) * KM];
            row[mc("value")] = value;
            let rest = value * 0.94;
            for (col, share) in [("inputs", 0.3), ("fuel", 0.1), ("cart_in", 0.05), ("cart_out", 0.05), ("wages", 0.3), ("rent", 0.05), ("managers", 0.05), ("profit", 0.1)] {
                row[mc(col)] = rest * share;
            }
        }
        let row = &mut l[0..KL];
        row[lc("value")] = 20.0;
        for (col, v) in [("wages", 10.0), ("carting", 2.0), ("inputs", 1.0), ("rent", 20.0 * 0.94 - 13.0)] {
            row[lc(col)] = v;
        }
        let uses = vec![(1u32, 1u32, 1u32, 9.0f32, 0.0f32), (0, 0, 0, 1.0, 0.0)];
        (key, vec![1, 2], vec![0], g, m, l, uses)
    }

    #[test]
    fn the_sums_agree_unmet_is_never_netted_and_the_parts_add_up() {
        let (key, method_out, sector_good, g, m, l, uses) = small();
        let makers = Makers { method_out: &method_out, sector_good: &sector_good };
        let b = Books { towns: 2, goods: &g, methods: &m, land: &l, uses: &uses };
        let y = year(&key, &makers, &b);
        let sum = |v: &[Figures]| v.iter().fold(Figures::default(), |mut a, f| {
            a.add(f);
            a
        });
        let (a, b_, c) = (sum(&y.goods), sum(&y.groups), sum(&y.sections));
        for (x, z) in [(a, b_), (b_, c)] {
            assert!((x.output - z.output).abs() < 1e-9 && (x.demand - z.demand).abs() < 1e-9 && (x.unmet - z.unmet).abs() < 1e-9);
        }
        // iron: town 0 is 4 short at price 2; town 1's surplus does not hide it
        assert!((y.goods[1].unmet - 8.0).abs() < 1e-9);
        assert!(y.goods.iter().all(|f| f.unmet >= 0.0));
        // and the region's netted shortfall (asked 14, bought 15) is less
        assert!(y.goods[1].unmet >= 0.0f64.max(14.0 - 15.0));
        assert_eq!(y.good_towns[1][0], (0, 8.0));
        // ore: 2 of 3 asked not filled at price 1, timber cleared 0.5 at 1, own use none (iron's works are another group)
        assert!((y.goods[0].unmet - 2.0).abs() < 1e-9);
        assert!((y.goods[0].output - 20.5).abs() < 1e-9);
        // iron's works used 9 of iron in town 1 at price 3: the made group's own use
        assert!((y.groups[1].own_use - 27.0).abs() < 1e-9);
        assert!((y.groups[0].own_use - 0.0).abs() < 1e-9);
        // the parts add up to output less timber cleared
        for (gr, p) in parts(&key, &makers, &b, 0.06).iter().enumerate() {
            let want = y.groups[gr].output - y.groups[gr].cleared;
            assert!((p.sum() - want).abs() <= 1e-5 * want, "group {gr}: {} against {want}", p.sum());
        }
    }
}
