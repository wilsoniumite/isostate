//! Take an intermediate product out of the works that consume it. For
//! now each new trade adds one product and one known way of making it.
//! The row supplies the inputs and the size of the works comes from
//! the same bill as the materials used to put it up. A product that
//! used to share another's name may already have makers of its own.

use super::{GGood, GMethod, Game, Hand, HandGood, HandMethod, Matter, sig};
use serde::Deserialize;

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
}

/// A former joint market. Its principal product keeps the old key.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Separation {
    pub good: String,
    pub label: String,
}

impl Trade {
    pub(super) fn add(&self, mx: &Matter, game: &mut Game, hand: &mut Hand) -> Result<(), String> {
        let err = |why: &str| format!("trade {} ({}): {why}", self.good, self.method);
        let id = |s: &str| !s.is_empty() && s.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_');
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
        if rows.next().is_some() || row.outs.len() != 1 || row.in_of(row.main) != 0.0 || row.out_of(row.main) <= 0.0
            || mx.first_year(r).is_none_or(|y| y > 1750) || row.ins.iter().any(|&(g, _)| !mx.p.p[g].is_finite())
        {
            return Err(err("need one unambiguous single-product row available in 1750"));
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
            name: self.method.clone(), output: self.good.clone(), a0: 1.0, known: true, k0,
            ..Default::default()
        });
        hand.good.insert(self.good.clone(), HandGood { counterpart: (!kept).then_some(key), ..Default::default() });
        hand.method.insert(self.method.clone(), HandMethod { row: Some(self.row.clone()), ..Default::default() });
        Ok(())
    }
}
