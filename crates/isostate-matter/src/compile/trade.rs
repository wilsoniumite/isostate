//! Take an intermediate product out of the works that consume it. For
//! now each new trade adds one product and one way of making it. With
//! parents the trade starts only after the method has been learned.
//! A technique adds a later process for a good already on sale.
//! The row supplies the inputs and the size of the works comes from
//! the same bill as the materials used to put it up. A product that
//! used to share another's name may already have makers of its own.

use super::{GGood, GMethod, Game, Hand, HandGood, HandMethod, Matter, sig};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trade {
    pub good: String,
    pub label: String,
    pub color: String,
    pub decay: f64,
    pub kg: f64,
    pub method: String,
    pub works: String,
    pub group: String,
    pub row: String,
    pub separate_from: Option<Separation>,
    /// No parents means the trade must be possible in 1750.
    #[serde(default)]
    pub needs: Vec<String>,
    /// A named way to make an input within the works, as on a hand card.
    #[serde(default)]
    pub fold: BTreeMap<String, String>,
    /// Household use of a unit of the new good, if any.
    pub wares: Option<Wares>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wares {
    pub value: f64,
    /// Do not offer this product in the household basket before discovery.
    #[serde(default)]
    pub shop_when_known: bool,
    /// Remove this older good's household use. Its industrial uses stay.
    pub replaces: Option<String>,
}

/// A former joint market. Its principal product keeps the old key.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Separation {
    pub good: String,
    pub label: String,
}

fn id(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
}

fn parents_ok(game: &Game, parents: &[String]) -> bool {
    parents.iter().enumerate().all(|(i, p)| id(p) && game.methods.iter().any(|m| m.name == *p) && !parents[..i].contains(p))
}

/// An extra way to supply an existing market, learned by making that good.
/// Its plant sets the scale. The discovery is the hand choice in this file.
/// The date of the row in matter is only a comparison for the reader.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Technique {
    pub method: String,
    pub works: String,
    pub row: String,
    pub good: String,
    pub group: String,
    /// Years of the island's own opening output of the good.
    pub experience: Option<f64>,
    /// Or an amount of the good, even if none was made in the warm-up.
    pub loads: Option<f64>,
    /// Parents must already be in the world. File order rules out cycles.
    #[serde(default)]
    pub needs: Vec<String>,
}

impl Technique {
    pub(super) fn measure(&self) -> String {
        match self.loads {
            Some(n) => format!("{n} loads"),
            None => format!("{} years of opening output", self.experience.unwrap()),
        }
    }

    pub(super) fn threshold(&self) -> String {
        match self.loads {
            Some(n) => format!("{n:?}"),
            None => format!("\"x{}\"", self.experience.unwrap()),
        }
    }

    pub(super) fn add(&self, mx: &Matter, game: &mut Game, hand: &mut Hand) -> Result<(), String> {
        let err = |why: &str| format!("technique {} ({}): {why}", self.method, self.good);
        if !id(&self.method) || !id(&self.group) || !id(&self.good)
            || self.works.trim().is_empty() || self.works.chars().any(char::is_control)
            || !self.experience.xor(self.loads).is_some_and(|x| x.is_finite() && x > 0.0)
        {
            return Err(err("check the names and give either positive years of experience or positive loads"));
        }
        let method = |name: &str| game.methods.iter().any(|m| m.name == name);
        // A hand breaker uses only the material part of the crushing
        // row. The first mill can take the row's drive and plant back.
        // The breaker must be an explicit parent, and no other works
        // may already be using the same process.
        let mut same = hand.method.iter().filter(|(_, h)| h.row.as_ref() == Some(&self.row));
        let earlier = same.next().map(|(name, _)| name);
        let powered = earlier.is_some_and(|name| self.needs.contains(name)
            && game.methods.iter().any(|m| m.name == *name && m.output == self.good && m.known)
            && hand.plant_bill.iter().any(|p| p.method == *name && p.hand_breaking_h_t.is_some())
            && !hand.plant_bill.iter().any(|p| p.method == self.method));
        if method(&self.method) || hand.method.contains_key(&self.method)
            || earlier.is_some() && (!powered || same.next().is_some())
        {
            return Err(err("duplicate method or process"));
        }
        if !parents_ok(game, &self.needs) {
            return Err(err("needs must name earlier methods once each"));
        }
        let mut rows = mx.hm.rows.iter().enumerate().filter(|(_, row)| row.name == self.row);
        let (r, row) = rows.next().ok_or_else(|| err("no such row"))?;
        if rows.next().is_some() || row.outs.len() != 1 || row.in_of(row.main) != 0.0 || row.out_of(row.main) <= 0.0
            || mx.first_year(r).is_none_or(|y| y <= 1750 && !powered) || row.ins.iter().any(|&(g, _)| !mx.p.p[g].is_finite())
        {
            return Err(err("need one later single-product row whose inputs can be supplied in 1750"));
        }
        let key = mx.key(row.main);
        if !hand.good.get(&self.good).is_some_and(|h| h.counterpart.iter().chain(&h.also).any(|s| s == &key))
            || !game.methods.iter().any(|m| m.output == self.good && m.known)
        {
            return Err(err("need the product of a market with a known maker"));
        }
        game.methods.push(GMethod {
            name: self.method.clone(), output: self.good.clone(), a0: 1.0, known: false,
            ..Default::default()
        });
        hand.method.insert(self.method.clone(), HandMethod { row: Some(self.row.clone()), ..Default::default() });
        Ok(())
    }

    pub(super) fn size(&self, mx: &Matter, card: &super::Card) -> Result<f64, String> {
        let r = mx.row(&self.row).unwrap();
        let err = || format!("technique {} needs a complete bill and a positive least plant", self.method);
        let b = crate::plant_bills::bill_for(&mx.e.m, &mx.e.d, &mx.e.pr, r).ok_or_else(err)?;
        let k0 = b.least / (12.0 * card.per_unit);
        if !k0.is_finite() || k0 <= 0.0 || !card.acc.dropped.is_empty() || card.inputs.contains_key(&self.good)
            || card.capital.as_ref().is_none_or(|k| k.is_empty())
        {
            return Err(err());
        }
        Ok(k0)
    }
}

impl Trade {
    pub(super) fn add(&self, mx: &Matter, game: &mut Game, hand: &mut Hand) -> Result<(), String> {
        let err = |why: &str| format!("trade {} ({}): {why}", self.good, self.method);
        if !id(&self.good) || !id(&self.method) || !id(&self.group)
            || [self.label.as_str(), self.works.as_str()].iter().any(|s| s.trim().is_empty() || s.chars().any(char::is_control))
            || self.color.strip_prefix('#').is_none_or(|s| s.len() != 6 || !s.bytes().all(|c| c.is_ascii_hexdigit()))
            || !(self.kg.is_finite() && self.kg > 0.0 && (0.0..=1.0).contains(&self.decay))
        {
            return Err(err("check the names, colour, decay and mass per unit"));
        }
        if game.good(&self.good).is_some() || hand.good.contains_key(&self.good)
            || game.methods.iter().any(|m| m.name == self.method) || hand.method.contains_key(&self.method)
        {
            return Err(err("duplicate good or method"));
        }
        let mut rows = mx.hm.rows.iter().enumerate().filter(|(_, row)| row.name == self.row);
        let (r, row) = rows.next().ok_or_else(|| err("no such row"))?;
        if rows.next().is_some() || row.outs.len() != 1 || row.in_of(row.main) != 0.0 || row.out_of(row.main) <= 0.0 {
            return Err(err("need one unambiguous single-product row"));
        }
        let known = self.needs.is_empty();
        if known {
            if mx.first_year(r).is_none_or(|y| y > 1750) || row.ins.iter().any(|&(g, _)| !mx.p.p[g].is_finite()) {
                return Err(err("a trade known at the opening must be available in 1750"));
            }
        } else if !parents_ok(game, &self.needs) || mx.first_year(r).is_none() || self.separate_from.is_some() {
            return Err(err("a learned trade needs a process and distinct earlier methods, without splitting another market"));
        }
        for (k, name) in &self.fold {
            let g = mx.good(k).ok_or_else(|| err("no such input to fold"))?;
            let r = mx.row(name).ok_or_else(|| err("no such process to fold"))?;
            let f = &mx.hm.rows[r];
            if f.out_of(g) <= f.in_of(g) || mx.first_year(r).is_none_or(|y| y > 1750) {
                return Err(err("a fold must supply that ingredient at the opening"));
            }
        }
        if let Some(w) = &self.wares {
            if known && w.shop_when_known {
                return Err(err("shop_when_known needs a learned trade"));
            }
            if !w.value.is_finite() || w.value <= 0.0 || w.replaces.as_ref().is_some_and(|s| !id(s) || game.good(s).is_none()) {
                return Err(err("expected a positive wares value and an existing good to replace"));
            }
        }
        let key = mx.key(row.main);
        let folded = hand.keep_folded || hand.fold_good.contains(&self.good);
        if let Some(old) = &self.separate_from {
            // Only a secondary name can leave. Keep the primary mapping,
            // and every hand-written use of the old key, on the old good.
            let Some(h) = hand.good.get_mut(&old.good) else { return Err(err("no such former market")) };
            if old.label.trim().is_empty() || old.label.chars().any(char::is_control)
                || h.counterpart.is_none() || h.counterpart.as_ref() == Some(&key)
                || !h.also.contains(&key) || h.per_unit.is_some() || !h.deposits.is_empty()
                || game.unit_kg(&old.good).is_none_or(|m| (m - self.kg).abs() > 1e-10)
            {
                return Err(err("separate_from needs a second product of the same mass per unit"));
            }
            if !folded {
                h.also.retain(|s| s != &key);
                for m in game.methods.iter_mut().filter(|m| m.output == old.good) {
                    let Some(hm) = hand.method.get(&m.name) else { continue };
                    let Some(r) = hm.row.as_deref().and_then(|name| mx.row(name)) else { continue };
                    let main = hm.main.as_deref().and_then(|s| mx.good(s)).unwrap_or(mx.hm.rows[r].main);
                    if main == row.main && hm.finish.is_none() {
                        m.output = self.good.clone();
                    }
                }
            }
        }
        let kept = self.separate_from.is_some() && folded;
        if !kept && hand.good.values().any(|g| g.counterpart.iter().chain(&g.also).any(|s| s == &key)) {
            return Err(err("the product is already represented by another good"));
        }
        let kg = mx.row_mass(r, row.main, 0).ok_or_else(|| err("the output needs a mass"))?;
        let bill = crate::plant_bills::bill_for(&mx.e.m, &mx.e.d, &mx.e.pr, r).ok_or_else(|| err("no plant bill"))?;
        // The least plant is in units of the row's product per year.
        let k0 = bill.least * kg / (12.0 * self.kg);
        if !(k0.is_finite() && k0 > 0.0) {
            return Err(err("need positive capacity"));
        }
        game.goods.push(GGood {
            name: self.good.clone(), weight: sig(self.kg / 18.1, 2), unit_t: Some(self.kg / 1000.0),
            ..Default::default()
        });
        game.methods.push(GMethod {
            name: self.method.clone(), output: self.good.clone(), a0: 1.0, known, k0,
            ..Default::default()
        });
        hand.good.insert(self.good.clone(), HandGood { counterpart: (!kept).then_some(key), ..Default::default() });
        hand.method.insert(self.method.clone(), HandMethod { row: Some(self.row.clone()), fold: self.fold.clone(), ..Default::default() });
        Ok(())
    }
}
