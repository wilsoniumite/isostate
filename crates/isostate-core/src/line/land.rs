//! The land's month up its slope (docs/rules/prices.md, "What the land grows:
//! on the line").
//!
//! A works is a step on the line: so much, at a run's cost. The land is a
//! slope: each further load from the same squares takes more hands than the
//! last, and the hands must be bid from the town's other land
//! (`econ::month_ledger`: a unit makes `A f lam (work / lam)^(1 - alpha)` and
//! wants the hands whose last load is worth their pay, and one wage clears the
//! town's hands). What a town's land brings to market in a month at a price
//! is read here off the terms the land's month will hire on, before it hires:
//!
//! - what a run nets is its revenue at the prices expected, the one good's at
//!   the price asked about, less the merchants' spread (they keep it of what
//!   they pay the land), its carriage and the goods it buys;
//! - a unit's hands move `labor_adjust_ex` of the way from what it had to what
//!   it wants, as the month moves them: a price cannot empty the fields in a
//!   month, nor fill them. Below the price that keeps its hands the land's
//!   ways carry what it brings this month all the same; above it they carry
//!   what it gives once the hands that price calls have come, at that price
//!   (`Slope::steps`), as a works' way is its run at its cost;
//! - the town's wage is found as the month finds it, between half and twice
//!   last month's: where the hands its growing land wants are the hands it
//!   has for it, those it had there and those the town had idle. The works'
//!   hands and the pits' are left as they were (the month moves them too: the
//!   slope is reckoned a little steeper than it is). Where the highest wage
//!   still leaves more wanted, every unit is cut alike (`hands::ration`).
//!
//! The line reads it as ways, a step for each small rise of the price, from
//! the price at which the land would keep just the hands it has (`hold`). So
//! the price the line finds for a good the land grows is the cost of the last
//! load its buyers need, and the land, hiring at that price the same month,
//! brings in about that load. It is the line's reckoning of the land and not
//! a command to it: where the month's wage or the weather part from what was
//! reckoned the land brings more or less, every town it was to send to has
//! its share of it (`econ::month_ledger`, the trade), and the next month's
//! line reads the shelf.

use super::*;

/// One unit of the land (a use on a square) as the month will hire it.
struct Unit {
    /// what a run nets at the prices expected: its revenue less the merchants'
    /// spread, its carriage to market and the goods it buys
    net: f64,
    /// what a hand's last load is worth for a unit of net: `(1 - alpha) A f`,
    /// and what was foreseen of the year's weather
    worth: f64,
    inv_alpha: f64,
    one_less: f64,
    /// the hands it wants at last month's wage are this times `(worth x
    /// net)^(1 / alpha)`: its share of the square, the far cost's factor on
    /// hands and the mixture's hands an hour of work, over the cost of an
    /// hour's work to the same power
    want: f64,
    /// the hands it had last month
    had: f64,
    /// hands for a unit of work done here: the mixture's, and the far cost
    per_work: f64,
    lam: f64,
    /// `A f lam`, and the year's weather
    make: f64,
    /// which of its town's uses (`Slope::uses`) it is
    of_use: u32,
}

/// One of the land's uses in a town, all its units together.
struct Use {
    /// the hands its units want at the prices expected and last month's wage
    want: f64,
    /// the hands they had
    had: f64,
    inv_alpha: f64,
    /// where machines hold part of its work: the mixture's hands an hour of
    /// work and what the rest of the hour costs (`tasks::Mix`)
    mix: Option<(f64, f64)>,
}

impl Use {
    /// What its units want at the wage `w` over what they want at `w0`.
    fn at(&self, w0: f64, w: f64) -> f64 {
        let r = match self.mix {
            Some((h, c)) => (h * w + c) / (h * w0 + c),
            None => w / w0,
        };
        crate::util::pow_ln(r, -self.inv_alpha)
    }
}

/// Every town's growing land as the month's line reads it.
pub(super) struct Slope {
    units: Vec<Unit>,
    /// by town and good (`t * G + g`): the units that give the good there, and
    /// what a unit of its price adds to what a run nets (its yield, at the
    /// merchants' take of it and less their spread)
    of: Vec<Vec<(u32, f64)>>,
    /// by town: its growing uses
    uses: Vec<Vec<Use>>,
    /// by town: last month's wage, the least and the most this month's can be,
    /// and the hands its growing land can have
    wage: Vec<[f64; 4]>,
    /// the share of the way to what it wants that a unit's hands move in a month
    pace: f64,
    G: usize,
}

/// How far the price rises from one step of a town's slope to the next while
/// it stands within the first of each pair over the price at which the land
/// keeps its hands. A search's fineness, not a rule: between two steps the
/// answer is the buyers' (`solve`).
const RISE: [(f64, f64); 3] = [(1.25, 1.02), (2.0, 1.06), (f64::INFINITY, 1.25)];

/// The prices, over the one at which the land keeps its hands, at which what
/// it brings is reckoned unit by unit; the steps between are read off a
/// straight line in logs. A search's fineness again.
const AT: [f64; 8] = [1.05, 1.12, 1.25, 1.5, 2.0, 3.0, 6.0, 20.0];

/// Where the slope is a wall: a price that doubles brings under this share
/// more, and the steps end. The bound is the land's own (its hands are all on
/// it); this is how finely the search reads it, picked by hand.
const WALL: f64 = 0.01;

/// The months of a glut the shelf's ladder tells apart: a load that would
/// wait longer is offered with the last of them. A step's fineness, picked by
/// hand as `RISE` and `AT` are: two years of keeping is two fifths off grain.
pub(super) const LADDER: usize = 24;

/// A shelf's surplus, load by load (`Slope::ladder`): `over` months of asking
/// held past next month's, drawn month by month as the hands that made the
/// good leave at `pace` a month and their make falls with them (to the power
/// `one_less`, the hands' share), what is kept spoiling the while (`keep` a
/// month is left). `out[n - 1]` is what of today's loads the `n`th month
/// draws: the loads that would wait `n` months, and are worth that many
/// months' keeping less. They sum to `over`. With `pace` 1 the town has no
/// land for the good and every month draws a month's asking.
pub(super) fn ladder(over: f64, keep: f64, pace: f64, one_less: f64, out: &mut Vec<f64>) {
    out.clear();
    if !(over > 0.0) || !over.is_finite() {
        return;
    }
    let keep = keep.clamp(0.0, 1.0);
    // (`worth`: what a load of today is of a load in month n)
    let (mut left, mut hands, mut worth) = (over, 1.0f64, 1.0f64);
    while left > 0.0 && out.len() < LADDER {
        hands *= (1.0 - pace).clamp(0.0, 1.0);
        worth *= keep;
        // what the month's make leaves short of its asking
        let short = if hands > 0.0 { 1.0 - crate::util::pow_ln(hands, one_less) } else { 1.0 };
        let draw = if worth > 0.0 { (short / worth).min(left) } else { left };
        out.push(draw);
        left -= draw;
    }
    if left > 0.0 {
        if let Some(x) = out.last_mut() {
            *x += left;
        }
    }
}

impl Slope {
    /// The growing land of every town, for the goods `land` (G) the line prices.
    pub(super) fn lay(st: &State, C: &Content, P: &Params, land: &[bool]) -> Slope {
        let (T, G, NS) = (st.T_max.min(st.price.rows), C.G, C.NS);
        let mut slope = Slope { units: Vec::new(), of: vec![Vec::new(); T * G], uses: (0..T).map(|_| Vec::new()).collect(), wage: vec![[0.0; 4]; T], pace: P.labor_adjust_ex.clamp(0.0, 1.0), G };
        let on: Vec<bool> = (0..NS).map(|s| C.sector_outputs[s].iter().any(|&(g, y)| y > 0.0 && g < G && land[g])).collect();
        if !on.iter().any(|&x| x) {
            return slope;
        }
        let pe = &st.pexp;
        let (ex, sec, et) = (&st.ex_cell, &st.ex_sector, &st.ex_town);
        let NE = ex.len();
        let lt = crate::tasks::land_month_read(st, C, P, pe, sec, et);
        let alpha: Vec<f64> = (0..NE).map(|u| C.sector_alpha[sec[u]]).collect();
        let far = crate::far::hiring(st, P, ex, et, sec, &alpha, lt.as_ref(), NS);
        let tau = crate::joint::land_tau(st, C, P, ex, sec);
        let weather = P.harvest.enabled && !st.harvest_mult.data.is_empty();
        let foreseen = P.harvest.foreseen.clamp(0.0, 1.0);
        // what the land has of a sale: the merchants keep their spread of what they pay it
        let kept_of_sale = 1.0 - P.merchant_spread;
        // by town and sector: the machines' lift, what a run's bought goods cost, a
        // run's revenue; and which of the town's uses it is
        let mut terms: Vec<Option<(f64, f64, f64)>> = vec![None; T * NS];
        let mut use_of = vec![u32::MAX; T * NS];
        let mut had = vec![0.0; T];
        for u in 0..NE {
            let (s, t, c) = (sec[u], et[u], ex[u]);
            let a = alpha[u];
            if !on[s] || t >= T || !st.town_active[t] || !(a > 0.0 && a < 1.0) {
                continue;
            }
            let (mult, bill, revenue) = *terms[t * NS + s].get_or_insert_with(|| {
                let (mult, bill) = crate::econ::sector_tfp(st, C, P, s, t, pe);
                (mult, bill.cost, crate::joint::sector_revenue(st, C, s, t, pe))
            });
            let mix = lt.as_ref().and_then(|l| l.mix_of(t, s, NS)).map(|m| (m.hands, m.cost));
            if use_of[t * NS + s] == u32::MAX {
                use_of[t * NS + s] = slope.uses[t].len() as u32;
                slope.uses[t].push(Use { want: 0.0, had: 0.0, inv_alpha: 1.0 / a, mix });
            }
            let of_use = use_of[t * NS + s];
            // (a unit that can make nothing this month still has last month's hands to shed)
            let was = st.ex_Lprev.get(u).copied().unwrap_or(0.0).max(0.0);
            had[t] += was;
            slope.uses[t][of_use as usize].had += was;
            let f = if s == st.forestry_sector { st.cover[c] } else { st.ex_field[u] };
            let (lam, w) = (st.ex_lam[u], st.wage[t]);
            let net = kept_of_sale * revenue - tau.as_ref().map_or(st.ex_tau[u], |v| v[u]) - bill;
            if !(f > 0.0 && lam > 0.0 && w > 0.0 && net.is_finite() && mult > 0.0) {
                continue;
            }
            let A = C.sector_A[s] * mult;
            let sky = if weather { st.harvest_mult[(s, c)] } else { 1.0 };
            let seen = if weather && foreseen > 0.0 && sky != 1.0 { m::powf(sky, foreseen) } else { 1.0 };
            let (cl, mix_hands) = mix.map_or((w, 1.0), |(h, c)| (h * w + c, h));
            let (far_hands, far_work) = far.as_ref().map_or((1.0, 1.0), |h| (h.hands[u], h.far[u]));
            let unit_hands = lt.as_ref().map_or(1.0, |l| l.hands[u]);
            let unit = Unit {
                net,
                worth: (1.0 - a) * A * f * seen,
                inv_alpha: 1.0 / a,
                one_less: 1.0 - a,
                want: lam * far_hands * mix_hands * crate::util::pow_ln(cl, -1.0 / a),
                had: was,
                per_work: (unit_hands * far_work).max(1e-12),
                lam,
                // (what is foreseen of the crop, as the hiring itself reckons: the line's
                // price forms as the month opens, and the weather not yet seen must not
                // reach the hands through it. What the sky then gives or withholds parts
                // from the reckoning, and is short for all alike or stays on the shelf)
                make: A * f * lam * seen,
                of_use,
            };
            let i = slope.units.len() as u32;
            if net > 0.0 {
                slope.uses[t][of_use as usize].want += unit.want * crate::util::pow_ln(unit.worth * net, unit.inv_alpha);
            }
            slope.units.push(unit);
            let outs = &C.sector_outputs[s];
            for &(g, y) in outs.iter().filter(|o| o.1 > 0.0 && o.0 < G && land[o.0]) {
                // (a run's revenue is a sum over its goods, each at the merchants' take of it)
                let more = crate::joint::revenue(st, outs, t, |k| if k == g { pe[(t, k)] + 1.0 } else { pe[(t, k)] }) - revenue;
                let more = if more.is_finite() && more > 0.0 { more } else { y };
                slope.of[t * G + g].push((i, kept_of_sale * more));
            }
        }
        // the town's wage as the month will seek it, and the hands its growing land
        // can have: those it had, and those the town had idle last month
        let (w_lo, w_hi) = crate::longrun::wage_bounds(st, P);
        let ms = &st.month_stats;
        for t in (0..T).filter(|&t| st.town_active[t]) {
            let w = st.wage[t];
            if !(w > 0.0) {
                continue;
            }
            let idle = match (ms.supply.get(t), ms.employment.get(t)) {
                (Some(&s), Some(&e)) if s.is_finite() && e.is_finite() => (s - e).max(0.0),
                _ => 0.0,
            };
            slope.wage[t] = [w, (w / 2.0).max(w_lo), (w * 2.0).min(w_hi), had[t] + idle];
        }
        slope
    }

    /// Whether town `t`'s land gives good `g` at all this month.
    pub(super) fn has(&self, t: usize, g: usize) -> bool {
        self.of.get(t * self.G + g).is_some_and(|l| !l.is_empty())
    }

    /// The hands a unit wants at last month's wage where its good stands `over`
    /// above the price expected.
    fn wants(&self, u: u32, more: f64, over: f64) -> f64 {
        let x = &self.units[u as usize];
        let net = x.net + more * over;
        if net > 0.0 { x.want * crate::util::pow_ln(x.worth * net, x.inv_alpha) } else { 0.0 }
    }

    /// What town `t`'s land brings to market of good `g`, hiring at the price
    /// `p` for it (`pe` the price it expected, every other good's as expected),
    /// at the wage that clears the town's hands on its growing land, with each
    /// unit's hands moved `pace` of the way from those it had to those it
    /// wants: the month's own pace (`Slope::pace`) for what it brings this
    /// month, 1 for what it brings once its hands have come. `buf` is the
    /// caller's, to keep the units' wants in.
    pub(super) fn gives(&self, t: usize, g: usize, p: f64, pe: f64, pace: f64, buf: &mut Vec<f64>) -> f64 {
        let list = &self.of[t * self.G + g];
        let uses = &self.uses[t];
        let [w0, lo, hi, room] = self.wage[t];
        if list.is_empty() || !(w0 > 0.0) {
            return 0.0;
        }
        // what each use wants at last month's wage: the good's own at the price, the rest as expected
        let mut want: Vec<f64> = uses.iter().map(|x| x.want).collect();
        let mut own = vec![false; uses.len()];
        buf.clear();
        for &(u, more) in list {
            let v = self.wants(u, more, p - pe);
            buf.push(v);
            let k = self.units[u as usize].of_use as usize;
            if !own[k] {
                own[k] = true;
                want[k] = 0.0;
            }
            want[k] += v;
        }
        let mut hands = |w: f64| uses.iter().zip(&want).map(|(x, &v)| x.had + pace * (v * x.at(w0, w) - x.had)).sum::<f64>();
        // the wage: the least while hands are idle at it, the most (and every unit
        // cut alike) where more are wanted even there, and between where they meet
        let (w, share) = if !(hands(lo) > room) {
            (lo, 1.0)
        } else {
            let most = hands(hi);
            if most >= room {
                (hi, if most > 0.0 { room / most } else { 0.0 })
            } else {
                (root(lo, hi, room, &mut hands), 1.0)
            }
        };
        let at: Vec<f64> = uses.iter().map(|x| x.at(w0, w)).collect();
        list.iter()
            .zip(buf.iter())
            .map(|(&(u, more), &v)| {
                let x = &self.units[u as usize];
                let work = (x.had + pace * (v * at[x.of_use as usize] - x.had)).max(0.0) * share / x.per_work;
                if work > 0.0 { more * x.make * crate::util::pow_ln(work / x.lam, x.one_less) } else { 0.0 }
            })
            .sum()
    }

    /// The price of good `g` at which town `t`'s land would keep just the
    /// hands it has at last month's wage: what the last load of last month's
    /// hands costs. None where no unit gives the good.
    pub(super) fn hold(&self, t: usize, g: usize, pe: f64) -> Option<f64> {
        let list = &self.of[t * self.G + g];
        if list.is_empty() || !pe.is_finite() || !(pe > 0.0) {
            return None;
        }
        let had: f64 = list.iter().map(|&(u, _)| self.units[u as usize].had).sum();
        // the least price at which any unit's run nets anything
        let none = list.iter().map(|&(u, more)| pe - self.units[u as usize].net / more).fold(f64::INFINITY, f64::min);
        let least = none.max(1e-9 * pe).max(1e-12);
        if !(had > 0.0) {
            // no hands yet: a little over the price at which the first would be worth his pay
            return Some(least * 1.02);
        }
        // the hands wanted at `p` and how fast they rise with its log
        let wanted = |p: f64| {
            let (mut v, mut dv) = (0.0, 0.0);
            for &(u, more) in list {
                let x = &self.units[u as usize];
                let net = x.net + more * (p - pe);
                if net > 0.0 {
                    let w = x.want * crate::util::pow_ln(x.worth * net, x.inv_alpha);
                    v += w;
                    dv += w * x.inv_alpha * more * p / net;
                }
            }
            (v, dv)
        };
        // Newton's steps on the hands' log against the price's log, kept between a
        // price too low and one too high. The hands wanted are near a power of
        // what a run nets, so in logs they are near a straight line. (Until the
        // evening of 21 December 2026 the step was taken on the hands themselves:
        // where the land wanted a millionth of the hands it had, as it does the
        // month after a price falls to a tenth, the step from below was the hands
        // over a slope of nearly nothing, the price's log went up by 1e32, and
        // the land's first way stood at 1e34: flax on the game's content, the
        // third month of the warm-up.)
        let (mut lo, mut hi) = (m::ln(least), f64::INFINITY);
        let mut x = m::ln(pe.max(least * 1.02));
        for _step in 0..60 {
            crate::caps!(LineSearch, g, 1.0, if _step == 59 { 2.0 } else { 1.0 }, 1.0);
            let (v, dv) = wanted(m::exp(x));
            if (v - had).abs() <= 1e-6 * had {
                break;
            }
            if v > had {
                hi = x;
            } else {
                lo = x;
            }
            // (d ln v / d ln p is dv / v)
            let step = if dv > 0.0 && v > 0.0 { x + m::ln(had / v) * v / dv } else { f64::NAN };
            x = if step.is_finite() && step > lo && step < hi {
                step
            } else if hi.is_finite() {
                0.5 * (lo + hi)
            } else {
                x + m::ln(2.0)
            };
        }
        let p = m::exp(x);
        (p.is_finite() && p > 0.0).then_some(p)
    }

    /// A glut, load by load: the shelf holds `over` months of asking past next
    /// month's, hands leave the land at the hiring's pace, what they make falls
    /// with them, and what is kept spoils (`keep` a month is left). `out[n - 1]`
    /// is what of today's surplus the glut's `n`th month draws, in months of
    /// asking: the loads that would wait `n` months (`ladder`).
    pub(super) fn ladder(&self, t: usize, g: usize, over: f64, keep: f64, out: &mut Vec<f64>) {
        let one_less = self.of[t * self.G + g].first().map_or(0.75, |&(u, _)| self.units[u as usize].one_less);
        ladder(over, keep, self.pace, one_less, out)
    }

    /// Town `t`'s ways of good `g` from its land this month, cheapest first,
    /// each `(price, load)`: the first at the least anybody sells at, the price
    /// that keeps its hands (a month's keeping less in a `glut`, where the shelf
    /// already holds next month's asking and more: `kept` a month is what does
    /// not spoil, less a month's interest), and a step for each small
    /// rise from there, until the town has no more hands to give, and none
    /// dearer than `reach` (or than the keeping price, where that is dearer):
    /// what a load kept from last month is worth this month. The land's price
    /// climbs no faster than that. A dearth that asks more is the kitchens' to
    /// pay for on the shelf (`Line::shelf_price`), and an ask that reads no
    /// price is short and learns it; neither moves what the land hires on by
    /// more than a month's keeping. (Without it one month's asks could take the
    /// land's price to the top of its slope, twenty times, the land would hire
    /// on that at once, as hands wanted go with the price to the power of four
    /// or five, and the town's wage would double month after month behind it.)
    /// It answers the price that keeps the land's hands (none where the land
    /// gives none of the good), and whether the reach ended the steps: false
    /// where the land itself did, with every hand on it.
    ///
    /// (Until the night of 21 December 2026 a glut's whole make stood at the
    /// keeping price less every month the glut would last, beside the whole of
    /// the shelf's surplus: one block at one price, 14% under the month before's
    /// where the shelf held under three months. Every town fetched it or shunned
    /// it in the same month: an exporter sent nothing one month and 1.4 million
    /// loads the next, and its price went up and down with them. The surplus is
    /// now a ladder by depth (`ladder`), and the month's make stands a month's
    /// keeping under at most.)
    #[allow(clippy::too_many_arguments)]
    pub(super) fn steps(&self, t: usize, g: usize, pe: f64, kept: f64, glut: bool, reach: f64, out: &mut Vec<(f64, f64)>, buf: &mut Vec<f64>) -> Option<(f64, bool)> {
        out.clear();
        let hold = self.hold(t, g, pe)?;
        let floor = if glut { hold * kept.clamp(0.0, 1.0) } else { hold };
        if !(floor > 0.0 && floor.is_finite()) {
            return None;
        }
        // what the land brings this month at the floor and at the price that keeps
        // its hands: the hands are there, and leave only at the hiring's pace
        let mut pts: Vec<(f64, f64)> = vec![(floor, self.gives(t, g, floor, pe, self.pace, buf))];
        if floor < hold {
            let y = self.gives(t, g, hold, pe, self.pace, buf);
            pts.push((hold, y.max(pts[0].1)));
        }
        // above it, what the land gives at each price once its hands have come. A
        // dearer price calls hands that come at the hiring's pace, a share a month,
        // so this month's own slope above the keeping price is a wall: read off it,
        // the last tenth of a load costs twenty times the rest, an ask that reads
        // no price (a maker's for its input) pays that, and with nothing carried
        // over but last month's price the next month begins from there: a ratchet
        // (fodder on the game's content, a warm-up year from the start: 6e7 against
        // 0.04, 21 December 2026). A way's cost is what the load costs to bring, as
        // a works' run is: so the steps are the land's with its hands come, and
        // what the month's hands leave short of them is short for all who were to
        // have it (`econ::month_ledger`, the trade), not priced.
        let reach = if reach > hold { reach } else { hold };
        let mut cut = false;
        for k in AT {
            // (the last step stands at the reach itself)
            let (p, ends) = if hold * k >= reach { (reach, true) } else { (hold * k, false) };
            let (pl, last) = pts[pts.len() - 1];
            if !(p > pl) {
                cut = ends;
                break;
            }
            let y = self.gives(t, g, p, pe, 1.0, buf);
            // (the steps end where the land itself ends them: every hand the town
            // has for it is on it, and a price that doubles brings under a
            // hundredth more)
            if last > 0.0 && !(y > last * (1.0 + WALL * m::ln(p / pl) / std::f64::consts::LN_2)) {
                break;
            }
            pts.push((p, y.max(last)));
            if ends {
                cut = true;
                break;
            }
        }
        if pts[0].1 > 0.0 {
            out.push(pts[0]);
        }
        for pair in pts.windows(2) {
            let ((pa, ya), (pb, yb)) = (pair[0], pair[1]);
            if !(yb > ya && pb > pa) {
                continue;
            }
            let rise = RISE.iter().find(|r| pa / hold < r.0).map_or(1.25, |r| r.1);
            let n = (m::ln(pb / pa) / m::ln(rise)).ceil().max(1.0);
            let mut given = ya;
            for j in 1..=n as u32 {
                let s = j as f64 / n;
                let p = pa * crate::util::pow_ln(pb / pa, s);
                // (a straight line in logs between the two, or in the load where the lower brings none)
                let y = if ya > 0.0 { ya * crate::util::pow_ln(yb / ya, s) } else { yb * s };
                if y > given {
                    out.push((p, y - given));
                    given = y;
                }
            }
        }
        Some((hold, cut))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A small game played a year and some months, for a town's land to read.
    fn played() -> crate::sim::Sim {
        let mut P = crate::test_params();
        P.end_year = Some(1756);
        let mut s = crate::sim::start(&P, crate::tree::test_content());
        for month in 0..12 {
            crate::sim::run_month(&mut s, month).expect("money is conserved");
        }
        crate::sim::end_year(&mut s);
        for month in 0..5 {
            crate::sim::run_month(&mut s, month).expect("money is conserved");
        }
        s
    }

    /// The land's slope is a slope: a dearer price brings more of the good, the
    /// price that keeps the land's hands brings about what they made, the
    /// steps the line reads rise in price and add up to what the dearest
    /// brings, and no price brings more than the town's hands can make.
    #[test]
    fn a_dearer_price_brings_more_and_no_more_than_the_hands() {
        let s = played();
        let (st, C, P) = (&s.st, &s.content, &s.params);
        let land = land_goods(C);
        let grain = C.gi("grain");
        assert!(land[grain], "grain is a good the land grows");
        let slope = Slope::lay(st, C, P, &land);
        let (mut buf, mut steps) = (Vec::new(), Vec::new());
        let mut towns = 0;
        for t in (0..st.T_max).filter(|&t| st.town_active[t] && slope.has(t, grain)) {
            let pe = st.pexp[(t, grain)];
            let Some(hold) = slope.hold(t, grain, pe) else { continue };
            // this month, at the hiring's pace; and once the hands have come
            let at = |x: f64, buf: &mut Vec<f64>| slope.gives(t, grain, hold * x, pe, slope.pace, buf);
            let come = |x: f64, buf: &mut Vec<f64>| slope.gives(t, grain, hold * x, pe, 1.0, buf);
            let (less, same, more, most) = (at(0.9, &mut buf), at(1.0, &mut buf), at(1.1, &mut buf), at(1e6, &mut buf));
            // (with its hands come a dearer price still brings no less. Against the month's own
            // pace nothing is promised: with every use's hands come the town's other growing
            // land has taken its hands too, and can leave the good fewer than the month does)
            let (c9, c10, c11) = (come(0.9, &mut buf), come(1.0, &mut buf), come(1.1, &mut buf));
            assert!(c9 <= c10 * (1.0 + 1e-9) && c10 <= c11 * (1.0 + 1e-9), "town {t}: with its hands come a dearer price brings less ({c9} {c10} {c11})");
            let wall = come(1e6, &mut buf);
            if !(same > 0.0) {
                continue;
            }
            towns += 1;
            assert!(less <= same && same <= more && more <= most, "town {t}: {less} {same} {more} {most}");
            assert!(more > same * 1.001, "town {t}: a tenth on the price brings no more ({same} to {more})");
            // a price cannot empty the fields in a month: the hands leave at the hiring's pace
            let none = at(1e-6, &mut buf);
            assert!(none > 0.5 * same, "town {t}: at no price at all the land brings {none} against {same}");
            // nor fill them past the hands the town has for its growing land
            let hands: f64 = slope.uses[t].iter().map(|x| x.had).sum();
            assert!(slope.wage[t][3] >= hands * (1.0 - 1e-12), "town {t}: fewer hands for the land than it had");
            slope.steps(t, grain, pe, 0.96, false, f64::INFINITY, &mut steps, &mut buf);
            assert!(!steps.is_empty(), "town {t}: no way from the land");
            assert!(steps.windows(2).all(|w| w[1].0 > w[0].0), "town {t}: the steps do not rise");
            assert!(steps.iter().all(|x| x.1 > 0.0 && x.0 > 0.0));
            assert!((steps[0].0 / hold - 1.0).abs() < 1e-9, "town {t}: the first step stands at the price that keeps the hands");
            let all: f64 = steps.iter().map(|x| x.1).sum();
            assert!(all <= wall * (1.0 + 1e-9) && all >= same * (1.0 - 1e-9), "town {t}: the steps give {all}, the dearest price {wall} with its hands come, the keeping price {same}");
            // a glut's floor: a kept load's worth beneath
            slope.steps(t, grain, pe, 0.96, true, f64::INFINITY, &mut steps, &mut buf);
            assert!((steps[0].0 / (hold * 0.96) - 1.0).abs() < 1e-9, "town {t}: a month's keeping beneath in a glut");
            // no step dearer than the reach: the land's price climbs by a month's keeping
            slope.steps(t, grain, pe, 0.96, false, hold * 1.03, &mut steps, &mut buf);
            assert!(steps.iter().all(|x| x.0 <= hold * 1.03 * (1.0 + 1e-12)), "town {t}: a step past the reach");
            slope.steps(t, grain, pe, 0.96, false, hold * 0.5, &mut steps, &mut buf);
            assert!(steps.len() == 1 && (steps[0].0 / hold - 1.0).abs() < 1e-9, "town {t}: the keeping price is always to be had");
            // the reach ended them, unless the land did first with every hand on the good
            let cut = slope.steps(t, grain, pe, 0.96, false, hold * 1.03, &mut steps, &mut buf).map(|x| x.1);
            let top = steps.last().map_or(0.0, |x| x.0);
            assert_eq!(cut, Some(top >= hold * 1.03 * (1.0 - 1e-12)), "town {t}: the reach ended the steps where the top step stands at it ({top} of {})", hold * 1.03);
            // the keeping price is found from far off: the price a tenth of it, and ten times it
            for far in [0.1, 10.0] {
                let again = slope.hold(t, grain, pe * far).expect("a keeping price");
                let wanted_at = |p: f64| slope.of[t * slope.G + grain].iter().map(|&(u, more)| slope.wants(u, more, p - pe * far)).sum::<f64>();
                let had: f64 = slope.of[t * slope.G + grain].iter().map(|&(u, _)| slope.units[u as usize].had).sum();
                assert!(again.is_finite() && again > 0.0 && (wanted_at(again) / had - 1.0).abs() < 1e-3, "town {t}: from a price {far} times off the land keeps {} of its hands at {again}", wanted_at(again) / had);
            }
        }
        assert!(towns > 0, "no town's land gives grain");
    }

    /// A shelf's surplus is a ladder by depth: every load of it on a rung, more
    /// rungs where more is held, later months drawing more as the hands leave,
    /// and a town with no land for the good drawing a month's asking a month.
    #[test]
    fn a_surplus_is_a_ladder_by_the_months_its_loads_would_wait() {
        let s = played();
        let land = land_goods(&s.content);
        let grain = s.content.gi("grain");
        let slope = Slope::lay(&s.st, &s.content, &s.params, &land);
        let t = (0..s.st.T_max).find(|&t| slope.has(t, grain)).expect("a town whose land gives grain");
        let (mut few, mut more, mut many) = (Vec::new(), Vec::new(), Vec::new());
        slope.ladder(t, grain, 0.05, 0.97, &mut few);
        slope.ladder(t, grain, 0.5, 0.97, &mut more);
        slope.ladder(t, grain, 3.0, 0.97, &mut many);
        assert!(!few.is_empty() && few.len() <= more.len() && more.len() <= many.len() && many.len() < LADDER, "{} {} {}", few.len(), more.len(), many.len());
        for (v, over) in [(&few, 0.05), (&more, 0.5), (&many, 3.0)] {
            assert!((v.iter().sum::<f64>() / over - 1.0).abs() < 1e-12 && v.iter().all(|&x| x >= 0.0), "{v:?} is not {over}");
        }
        // (but for the last, which takes what is left)
        assert!(many[..many.len() - 1].windows(2).all(|w| w[1] > w[0]), "a later month draws more: {many:?}");
        let mut none = Vec::new();
        ladder(0.0, 0.97, slope.pace, 0.75, &mut none);
        assert!(none.is_empty());
        // no land for it: a month's asking a month, spoilage counted
        ladder(2.5, 0.9, 1.0, 1.0, &mut none);
        assert_eq!(none.len(), 3);
        assert!((none[0] - 1.0 / 0.9).abs() < 1e-12 && (none[1] - 1.0 / 0.81).abs() < 1e-12 && (none.iter().sum::<f64>() - 2.5).abs() < 1e-12, "{none:?}");
        // a pile no ladder reaches the end of: the rest with the last rung
        ladder(1e6, 0.97, slope.pace, 0.75, &mut none);
        assert!(none.len() == LADDER && (none.iter().sum::<f64>() / 1e6 - 1.0).abs() < 1e-12);
    }
}
