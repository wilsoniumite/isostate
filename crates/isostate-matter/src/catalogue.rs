//! The compile's menu before it is collapsed into the world's goods. This
//! reader neither prices the game nor adds a good to it. See the catalogue
//! example for a tabular export. Indices always belong to the supplied menu.
//!
//! Dates are the first *decade* of the compiler's Earth ladder. A price in
//! the whole-cost recursion means there is a way to supply the good at
//! those capabilities. It says nothing about local deposits, demand or
//! which ideas and firms an island in a particular game actually has.

use crate::compile::{self, Acc, Game, Hand, Matter, Written};
use crate::history;
use crate::menu::{Kind, Menu};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq)]
pub struct Good {
    pub key: String,
    /// kg of matter, MJ of energy, or one of a product's own units.
    /// A ride or a machine is not necessarily a kilogram.
    pub unit: &'static str,
    /// Product template for quantities in functional units.
    pub template: Option<&'static str>,
    pub supplied: Option<i32>,
    /// Name in the world and menu units in one world unit. Several goods
    /// can be counted as one. Individual cards can override this map.
    pub world: Option<(String, f64)>,
    /// Processes giving a positive net amount, including as a co-product.
    pub suppliers: Vec<usize>,
    pub users: Vec<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Process {
    /// First row with this Menu::row_key after the compiler's labour pass.
    pub distinct: usize,
    pub allowed: Option<i32>,
    /// Some failed designs have no net output, even with every input.
    pub net_output: bool,
    /// Know-how, available inputs and at least one net output.
    pub supplied: Option<i32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Method,
    Finish,
    Land,
    Basket,
    Fold,
}

/// A named card can use several rows. For example, a glasshouse melts and
/// forms its glass, and the gasworks runs a row written mainly for coke.
#[derive(Clone, Debug, PartialEq)]
pub struct Use {
    pub card: String,
    pub role: Role,
    pub row: usize,
    /// What this card takes from this process. May differ from row.main.
    pub good: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Catalogue {
    pub goods: Vec<Good>,
    pub processes: Vec<Process>,
    pub uses: Vec<Use>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub goods: usize,
    pub kg_goods: usize,
    pub allowed: usize,
    pub supplied: usize,
    pub mapped_goods: usize,
    pub world_goods: usize,
    pub method_rows: usize,
    pub method_cards: usize,
}

fn by(date: Option<i32>, year: i32) -> bool {
    date.is_some_and(|d| d <= year)
}

impl Catalogue {
    /// Index the same menu, hand file and completed compile, retaining the
    /// compiler's own choices of rows, aliases, deposits and folded inputs.
    pub fn new(mx: &Matter, game: &Game, hand: &Hand, world: &Written) -> Result<Self, String> {
        let m = mx.m();
        let (mut map, _) = compile::build_map(mx, game, hand)?;
        let mut templates = vec![None; m.goods.len()];
        for product in &mx.e.pr.products {
            templates[product.good] = Some(product.template);
        }
        let mut goods: Vec<_> = m
            .goods
            .iter()
            .enumerate()
            .map(|(g, item)| Good {
                key: mx.key(g),
                unit: if item.is_energy() {
                    "MJ"
                } else if mx.kg(g) > 0.0 {
                    "kg"
                } else {
                    "unit"
                },
                template: templates[g],
                supplied: None,
                world: map.of.remove(&g),
                suppliers: Vec::new(),
                users: Vec::new(),
            })
            .collect();

        let mut seen = BTreeMap::new();
        let mut processes = Vec::with_capacity(m.rows.len());
        for (i, row) in m.rows.iter().enumerate() {
            let distinct = *seen.entry(Menu::row_key(row)).or_insert(i);
            let net_output = row.outs.iter().any(|&(g, q)| q > row.in_of(g));
            processes.push(Process {
                distinct,
                net_output,
                allowed: None,
                supplied: None,
            });
            for &(g, q) in &row.ins {
                if q > 0.0 {
                    goods[g].users.push(i);
                }
            }
            for &(g, q) in &row.outs {
                if q > row.in_of(g) {
                    goods[g].suppliers.push(i);
                }
            }
        }

        let cache = Default::default();
        for year in history::decades() {
            let prices = mx.prices_at(&cache, year);
            if !prices.converged {
                return Err(format!("the compiler's prices did not converge in {year}"));
            }
            for (g, item) in goods.iter_mut().enumerate() {
                if prices.p[g].is_finite() {
                    item.supplied.get_or_insert(year);
                }
            }
            let cap = history::capability(year, &mx.e.top);
            for (row, process) in m.rows.iter().zip(&mut processes) {
                if process.supplied.is_some() || !cap.allows(&row.req) {
                    continue;
                }
                process.allowed.get_or_insert(year);
                if process.net_output && row.ins.iter().all(|&(g, _)| prices.p[g].is_finite()) {
                    process.supplied = Some(year);
                }
            }
        }

        let uses = card_rows(mx, hand, world, &goods)?;
        Ok(Self { goods, processes, uses })
    }

    /// Inputs with no supply in the year, separately from any gap in
    /// know-how for the process itself. The menu records self-inputs gross.
    pub fn missing(&self, m: &Menu, row: usize, year: i32) -> Vec<usize> {
        m.rows[row]
            .ins
            .iter()
            .filter(|&&(g, q)| q > 0.0 && !by(self.goods[g].supplied, year))
            .map(|&(g, _)| g)
            .collect()
    }

    /// What would require a separate world good or a fold. The compiler
    /// already treats air, water and heat specially. Work and electricity
    /// must still have a source. This is before any method's overrides.
    pub fn unmapped(&self, m: &Menu, row: usize) -> Vec<usize> {
        m.rows[row]
            .ins
            .iter()
            .filter_map(|&(g, q)| {
                let good = &m.goods[g];
                (q > 0.0 && self.goods[g].world.is_none() && !good.is_free() && !matches!(good.kind, Kind::Heat(_))).then_some(g)
            })
            .collect()
    }

    /// Distinct processes are counted by the menu's identity, not the name
    /// printed on a row. A method needs both its main and forming rows.
    /// Land, folded rows and cards kept by hand are outside method_cards.
    pub fn counts(&self, year: i32) -> Counts {
        let mut n = Counts::default();
        let mut names = BTreeSet::new();
        for good in self.goods.iter().filter(|g| by(g.supplied, year)) {
            n.goods += 1;
            n.kg_goods += usize::from(good.unit == "kg");
            if let Some((name, _)) = &good.world {
                n.mapped_goods += 1;
                names.insert(name);
            }
        }
        n.world_goods = names.len();
        for (i, p) in self.processes.iter().enumerate() {
            if p.distinct != i {
                continue;
            }
            n.allowed += usize::from(by(p.allowed, year));
            n.supplied += usize::from(by(p.supplied, year));
        }

        let mut rows = BTreeSet::new();
        let mut methods = BTreeMap::new();
        for u in self.uses.iter().filter(|u| matches!(u.role, Role::Method | Role::Finish)) {
            let p = &self.processes[u.row];
            let ready = by(p.supplied, year);
            if ready {
                rows.insert(p.distinct);
            }
            *methods.entry(&u.card).or_insert(true) &= ready;
        }
        n.method_rows = rows.len();
        n.method_cards = methods.values().filter(|&&ready| ready).count();
        n
    }
}

fn card_rows(mx: &Matter, hand: &Hand, world: &Written, goods: &[Good]) -> Result<Vec<Use>, String> {
    let diet = compile::read_diet(compile::DIET)?;
    let mut uses = Vec::new();
    let row_id = |name: &str| mx.row(name).ok_or_else(|| format!("unknown row {name:?}"));
    let good_id = |key: &str| mx.good(key).ok_or_else(|| format!("unknown good {key:?}"));
    let folds = |uses: &mut Vec<Use>, card: &str, acc: &Acc| -> Result<(), String> {
        for (key, (name, _)) in &acc.folds {
            let good = good_id(key)?;
            // Different recipes can have the same display name. Check
            // that this particular output identifies the intended row.
            let mut rows = goods[good].suppliers.iter().copied().filter(|&i| mx.m().rows[i].name == *name);
            let row = rows.next().ok_or_else(|| format!("{card}: {name:?} does not supply {key}"))?;
            if rows.next().is_some() {
                return Err(format!("{card}: ambiguous fold {name:?} for {key}"));
            }
            uses.push(Use {
                card: card.to_string(),
                role: Role::Fold,
                row,
                good,
            });
        }
        Ok(())
    };
    for c in &world.cards {
        let row = row_id(&c.row)?;
        let hm = hand
            .method
            .get(&c.method)
            .ok_or_else(|| format!("missing hand method {}", c.method))?;
        let good = hm.main.as_deref().map(good_id).transpose()?.unwrap_or(mx.m().rows[row].main);
        uses.push(Use {
            card: c.method.clone(),
            role: Role::Method,
            row,
            good,
        });
        if let Some(name) = &c.finish {
            let row = row_id(name)?;
            uses.push(Use {
                card: c.method.clone(),
                role: Role::Finish,
                row,
                good: mx.m().rows[row].main,
            });
        }
        folds(&mut uses, &c.method, &c.acc)?;
    }
    for c in &world.land {
        if let Some(key) = hand.good.get(&c.good).and_then(|g| g.diet.as_ref()) {
            let basket = diet.basket.get(key).ok_or_else(|| format!("missing basket {key:?}"))?;
            for (part, _) in diet.shares(basket)? {
                uses.push(Use {
                    card: c.sector.clone(),
                    role: Role::Basket,
                    row: row_id(&part.row)?,
                    good: good_id(&part.good)?,
                });
            }
        } else {
            let row = row_id(&c.row)?;
            uses.push(Use {
                card: c.sector.clone(),
                role: Role::Land,
                row,
                good: mx.m().rows[row].main,
            });
        }
        folds(&mut uses, &c.sector, &c.acc)?;
    }
    Ok(uses)
}
