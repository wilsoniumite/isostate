//! Ground that families hold and work for themselves (design page 14, "Ground of one's own"; pages 8 and 10).
//!
//! Every tract has a part that its families hold ([`crate::plot::Farm::own`]) and a part that
//! belongs to the farm that hires. The same crops stand on both and the same weather passes
//! over them. What has to be done and what comes in is divided by that part, so the families of
//! a town have work, ricks and beasts of their own beside those of the great farm. Which of
//! them has how much is a short list for each town.
//!
//! What their fields bear goes into their own stores, and what becomes of it there is for them
//! to say. How many hours they give is theirs to say as well: this part tells them what there
//! is to do and what an hour of it bears (`Board::holdings`), and reads what they give
//! (`GroupLine::own_hours`).
//!
//! # Who gets more of it
//!
//! Once a year, on the day of the tract, it is asked what each side could pay for the ground
//! ([`would_hold`]). A family that hires nobody has nobody to watch, and reckons its own hour at
//! what it would bring elsewhere, which is little while half of all hands are idle. A great farm
//! needs fewer hours for the same field, and keeps teams and machines busy that a small one has
//! for a day and pays dearly for. So where
//! hands are many and the work is by hand the ground goes to families, and to the great farm
//! where they find better work or machines do most of it. Both happen a part at a time, as
//! leases run out.

use crate::Fields;
use crate::account::Way;
use crate::given::*;
use crate::grow::Side;
use crate::lay::*;
use crate::plot::*;
use crate::tools::*;
use crate::town::*;
use base::*;
use board::{HoldLine, LivesOn, Look, Tray};
use books::{BookAct, Deal, Leased, Terms, Why};
use serde::{Deserialize, Serialize};

/// The families' side of the farming of one town.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Small {
    /// Who holds how much, in the order of the groups.
    pub held: Vec<Held>,
    /// The first sharing out is done: until then neighbours do all the work between them.
    pub shared: bool,
    /// They have only just broken all this ground, each family its own, and nobody has inherited any.
    pub broken: bool,
    /// Pounds that a usual year brings all of them, for the first day: what comes of a field shows in the first purse only when it has
    /// been reaped, and until then a farmer's children thought that nobody could live from one.
    pub usual: f32,
    /// Hectares of theirs that nobody holds just now, and how many of them come free of rent.
    pub open: [f32; 2],
    /// What families hold on land that has come from another market, and since when: by the group
    /// that they were part of there, until it is known which one they are here.
    pub comes: Vec<(Day, Held)>,
    /// Hectares of a fenced common that are still to be hedged and are theirs then, for the cows
    /// they had on it.
    pub awards: f32,
    /// Hectares of fields and grass in their hands, over all tracts, and that part of the grass
    /// of theirs which is common.
    pub ha: f32,
    pub common: f32,
    /// Hectares of commons that their beasts graze.
    pub grazes: f32,

    pub need: [f32; JOBS],
    pub level: [f32; JOBS],
    pub got: [f32; JOBS],
    /// Hours of the threshing among them that cannot wait ([`TownFarm::bread`]).
    pub bread: f32,
    /// Hours that all of them give to it on a working day, and hours of hands that the last days
    /// have asked for, on the fields and with the beasts. A family looks at the field in the
    /// morning and not at a plan of the month.
    pub hands: f32,
    pub asks: [f32; 2],
    /// Tonnes that stand ripe, and that lie reaped and not threshed, by crop.
    pub ripe: Vec<f32>,
    pub ricks: Vec<f32>,
    /// By crop: tonnes of seed in their lofts, those that their fields still want, and the part of the
    /// fields that there is seed for. And million kilocalories of it that the hungry have eaten since
    /// anybody can remember.
    pub seed: Vec<f32>,
    pub sows: Vec<f32>,
    pub seeded: Vec<f32>,
    pub eaten: f32,
    /// How much it was when the town last talked of it.
    pub eaten_told: f32,
    /// Dry tonnes of hay and straw in their stacks. And corn that they keep for the beasts, in the order of [`Lay::corn`]: measures that lie in the bin, and those
    /// that the beasts eat out of it in a month. None of it ever leaves the farmyard, so the books do not know of it. Taken off it is what the books have as used and is
    /// no use of the town ([`Small::no_use`]). And tonnes of corn a day that they have to buy for horses and cows, if what lies there is to last until there is new.
    pub rough: f32,
    pub bin: Vec<[f32; 2]>,
    pub lacks: f32,
    /// Dry tonnes of corn that are spared by what is in the pigs' bucket: what went bad in their larders ([`scraps`]).
    pub slops: f32,
    pub fed: [f32; 3],
    /// Million kilocalories of corn in their houses and ricks beyond the bread and the seed that they need until there is new
    /// corn: what a pig may have. Reckoned once a week.
    pub over: f32,
    pub heads: Vec<f32>,
    pub pens: Vec<f32>,
    pub restock: Vec<f32>,
    /// What waits to be carried into the larders: from the fields, and from the beasts.
    pub barn: [Vec<f32>; 2],
    /// Pounds that they owe the great farm for the days of its teams.
    pub owes: f32,

    /// Once a week: pounds that an hour of the farm families brings elsewhere; what there is to
    /// do in the weeks to come, by what an hour bears; hours of hands that a hectare asks for in
    /// a year; hectares that those with idle hands would take.
    pub hour: f32,
    pub work: [(f32, f32); 5],
    pub a_hectare: f32,
    pub wish: f32,
    pub reaps: u16,
    /// Million kilocalories that those who live from it eat in a year, for each hectare of their
    /// ploughland; and hectares of wild ground in their country that would feed them as well.
    pub eats: f32,
    pub free: f32,
    /// Hectares that they are breaking: beside their fields, and those that somebody has staked out. And those that they have broken
    /// beside their fields in about a year, which do not show in their work yet.
    pub takes: [f32; 2],
    pub fresh: f32,
    /// Hours a day that those who live from the land have no use for, and those among them that they give to new ground: the mean of a
    /// year, for the winter is long and the harvest short. And pounds that one of them is worth to those who have them.
    pub idle: f32,
    pub over_at: f32,
    /// Hectares more than they have that they could keep with those hours, when what they have is well kept.
    pub keeps: f32,

    /// Once a week, pounds for which all that they have in one sum would go: their beasts, their ricks, the seed and the work in what stands on their fields, and the seed in their
    /// lofts. And for the seed that a hectare takes in a year ([`crate::takes`]).
    pub worth: [f32; 4],
    pub seeds: f32,
    /// Pounds of those beasts that came with ground of the great farm and that nobody has paid for yet: they are still its own. Below nought what the farm owes them for beasts that
    /// went to it with a field.
    pub turned: f32,
    /// Hectares that stood full and have found somebody who took them over, in about a year.
    pub given: f32,
}

/// What one group has of it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Held {
    pub group: GroupId,
    pub ha: f32,
    pub owned: f32,
    /// Its part of all the families' beasts: its own, that it has bought or bred.
    pub beasts: f32,
    /// Its part of what lies in their ricks, and hectares of what stands on their fields that it has sown. Both are its own, whoever holds the ground today.
    pub ricks: f32,
    pub stands: f32,
    /// How much of what its ground asked for it has done, over some months. It gets as much less
    /// of what the ground bears.
    pub care: f32,
    /// The part of the seed for its ground that it has and has not eaten. It sows as much less.
    pub seed: f32,
    /// Hours of grubbing, hedging and marling that it still has before it.
    pub clears: f32,
    /// Hectares of the waste that it has staked out and not broken yet, and hours a working day that it means to give this week to
    /// ground that is being broken, its own or the neighbours' ([`crate::breaks`]).
    pub claims: f32,
    pub breaks: f32,
    /// Pounds that have come of it in about a year.
    pub brings: f32,
    /// Hours that it gives today to what it has, beside those for ground that is being broken.
    pub gives: f32,
}

impl Small {
    pub fn new(lay: &Lay) -> Small {
        Small {
            got: [1.0; JOBS],
            fed: [1.0; 3],
            ripe: vec![0.0; lay.crops.len()],
            ricks: vec![0.0; lay.crops.len()],
            seed: vec![0.0; lay.crops.len()],
            sows: vec![0.0; lay.crops.len()],
            seeded: vec![1.0; lay.crops.len()],
            heads: vec![0.0; lay.herds.len()],
            pens: vec![0.0; lay.herds.len()],
            restock: vec![0.0; lay.herds.len()],
            barn: [vec![0.0; lay.goods.len()], vec![0.0; lay.goods.len()]],
            bin: vec![[0.0; 2]; lay.corn.len()],
            reaps: NONE,
            ..Small::default()
        }
    }
    pub fn row(&mut self, group: GroupId) -> &mut Held {
        let at = match self.held.binary_search_by_key(&group, |h| h.group) {
            Ok(at) => at,
            Err(at) => {
                self.held.insert(at, Held { group, ha: 0.0, owned: 0.0, beasts: 0.0, ricks: 0.0, stands: 0.0, care: 1.0, seed: 0.0, clears: 0.0, claims: 0.0, breaks: 0.0, brings: 0.0, gives: 0.0 });
                at
            }
        };
        &mut self.held[at]
    }
    pub fn owned(&self) -> f32 { self.held.iter().chain(self.comes.iter().map(|c| &c.1)).map(|h| h.owned).sum::<f32>() + self.open[1] }
    /// Somebody takes up what a row says, beside what he has.
    pub(crate) fn enters(&mut self, group: GroupId, more: &Held) {
        let had = self.held.binary_search_by_key(&group, |h| h.group).is_ok();
        let h = self.row(group);
        if !had {
            *h = Held { group, ..*more };
            return;
        }
        let part = if h.ha + more.ha > 0.0 { more.ha / (h.ha + more.ha) } else { 0.0 };
        for (mine, theirs) in [(&mut h.care, more.care), (&mut h.seed, more.seed)] { *mine += (theirs - *mine) * part; }
        for (mine, theirs) in [(&mut h.ha, more.ha), (&mut h.owned, more.owned), (&mut h.beasts, more.beasts), (&mut h.ricks, more.ricks), (&mut h.stands, more.stands), (&mut h.clears, more.clears), (&mut h.claims, more.claims), (&mut h.brings, more.brings)] { *mine += theirs; }
    }
    /// So many hours of work on the ground itself fall to all of them, by what each holds.
    pub fn falls_to(&mut self, hours: f32) {
        let ha = self.holds().max(1e-6);
        for h in &mut self.held { h.clears += hours * h.ha / ha; }
    }
    /// Dry tonnes of corn that lie in the bin.
    pub fn in_bin(&self, lay: &Lay) -> f32 { self.bin.iter().zip(&lay.corn).map(|(b, (_, dry))| b[0] * dry).sum() }
    /// So much of a good has left the great farm's store and stands in the books as used: for the bin, out of which it will be eaten, or for seed, which is off what the fields bear already
    /// ([`CropLay::leaves`]). Neither counts a second time in what goes in a year.
    pub fn no_use(&mut self, lay: &Lay, k: u16, n: f32) { if let Some(at) = lay.corn.iter().position(|r| r.0 == k) { self.bin[at][1] -= n; } }
    /// Measures of a good that lie in the bin, and those that go out of it in a month beside what the books know.
    pub fn bin_of(&self, lay: &Lay, k: u16) -> [f32; 2] { lay.corn.iter().position(|r| r.0 == k).and_then(|n| self.bin.get(n)).copied().unwrap_or_default() }
    /// The beasts want so many dry tonnes out of the bin, and eat of each kind by how much there is of it. Tells which part of it they get.
    fn eats_of_bin(&mut self, lay: &Lay, wanted: f32) -> f32 {
        if wanted <= 1e-6 { return 1.0; }
        let there = self.in_bin(lay);
        // Of each the same part, and all of it at the most: a bin that is below nought by a rounding would be further below it every day.
        let part = if there > wanted { wanted / there } else { 1.0 };
        for b in &mut self.bin {
            let n = b[0] * part;
            *b = [b[0] - n, b[1] + n];
        }
        (there / wanted).min(1.0)
    }
    fn holds(&self) -> f32 { self.held.iter().map(|h| h.ha).sum() }
    /// So many hectares fewer are in the hands of families. What nobody holds goes first, then what they have on lease, and what is their own only when all of
    /// that is gone. It once went by all that each held: leases run out somewhere every week, and with them went the families' own fields, unpaid.
    fn loses(&mut self, ha: f32) {
        let open = [(self.open[0] - self.open[1]).max(0.0), self.open[1]];
        let of_let = ha.min(open[0]);
        let of_own = (ha - of_let).min(open[1]);
        self.open = [(self.open[0] - of_let - of_own).max(0.0), open[1] - of_own];
        let ha = ha - of_let - of_own;
        let rows = || self.held.iter().chain(self.comes.iter().map(|c| &c.1));
        let lets: f32 = rows().map(|h| (h.ha - h.owned).max(0.0)).sum();
        let owns: f32 = rows().map(|h| h.owned.min(h.ha)).sum();
        let left = |goes: f32, of: f32| if of > 0.0 { (1.0 - goes / of).max(0.0) } else { 1.0 };
        let (lets, owns) = (left(ha, lets), left((ha - lets).max(0.0), owns));
        for h in self.held.iter_mut().chain(self.comes.iter_mut().map(|c| &mut c.1)) {
            let own = h.owned.min(h.ha) * owns;
            (h.ha, h.owned) = ((h.ha - h.owned).max(0.0) * lets + own, own);
        }
    }
}

impl Held {
    /// So large a part of all that somebody has is taken out of it.
    fn parts(&mut self, share: f32) -> Held {
        let goes = Held {
            ha: self.ha * share, owned: self.owned * share, beasts: self.beasts * share, ricks: self.ricks * share, stands: self.stands * share, clears: self.clears * share, claims: self.claims * share,
            brings: self.brings * share, gives: 0.0, breaks: 0.0, ..*self
        };
        for (mine, went) in [
            (&mut self.ha, goes.ha), (&mut self.owned, goes.owned), (&mut self.beasts, goes.beasts), (&mut self.ricks, goes.ricks), (&mut self.stands, goes.stands), (&mut self.clears, goes.clears),
            (&mut self.claims, goes.claims), (&mut self.brings, goes.brings),
        ] { *mine = (*mine - went).max(0.0); }
        goes
    }
}

/// The ground of a tract that families can hold: fields and grass. Woods belong to the great
/// farm, and a common to nobody alone.
pub fn fields_of(g: &Ground) -> f32 { g[PLOUGH] + g[MEADOW] + g[PASTURE] + g[ORCHARD] }

/// Which part of the beasts on a tract is the families': as much as they have of its grass.
pub fn part_of_beasts(own: f32, g: &Ground, common: f32) -> f32 {
    let grass = g[PASTURE] + 0.35 * g[PLOUGH] + 0.6 * g[MEADOW];
    let all = grass + g[COMMON];
    if all <= 0.0 { own } else { (own * grass + common * g[COMMON]) / all }
}

/// The part of an open common that the beasts of families graze.
pub fn on_common(look: &Look, tf: &TownFarm) -> f32 { if tf.common_open { look.given(&COMMON_TO_ALL) as f32 } else { 0.0 } }

// ---------------------------------------------------------------- a day

/// How well each of them has kept its ground. `asked` holds the hours of hands that their
/// fields and their beasts wanted today.
pub fn keeps(look: &Look, s: &mut Small, asked: [f32; 2], in_the_woods: f32) {
    let ha = s.holds().max(1e-6);
    for (mean, now) in s.asks.iter_mut().zip(asked) { *mean += (now - *mean) * 0.25; }
    // A tree that nobody has felled yet is no field that is badly kept.
    let fields = (asked[0] - in_the_woods).max(0.0);
    for h in &mut s.held {
        let wants = fields * h.ha / ha + asked[1] * h.beasts;
        if wants < 1.0 { continue; }
        h.care += ((h.gives * WORKING / wants).min(1.0) - h.care) / look.given(&CARE_DAYS) as f32;
    }
}

/// Hours that the families of a town give today, when their fields and their beasts want so many
/// this morning.
///
/// Each gives what it meant to give when it last sat down over its week. If the field asks for more
/// today, because the corn has turned or the hay is dry, those go out too whom nobody has a use for,
/// as far as an hour there bears more than rest. Without that they went on for a fortnight as if
/// nothing were ripe, and stood idle beside their own uncut hay.
///
/// The second figure is what of it goes to ground that they are breaking. A tree can wait: that comes after all that has its week, of which there
/// is so much today (`first`), and before hoeing, as far as they have said that they would give hours to it. When an hour of it went by what
/// a hired man would ask, settlers in a new country, where hands are dear, felled trees in the weeks of sowing. Those hours are none that
/// he gave to his fields, and whoever left his own unhoed for them has kept them no better than one who stayed in bed ([`keeps`]).
pub fn hands(look: &Look, s: &mut Small, wants: [f32; 2], first: [f32; 2]) -> [f32; 2] {
    let ha = s.holds().max(1e-6);
    let all: f32 = s.work.iter().map(|w| w.1).sum();
    let mut sum = [0.0; 2];
    for h in &mut s.held {
        let Some(g) = look.board.groups.get(h.group) else {
            h.gives = 0.0;
            continue;
        };
        let pays = if all > 0.0 { s.work.iter().filter(|w| w.0 > g.rest).map(|w| w.1).sum::<f32>() / all } else { 1.0 };
        let [wants, first] = [wants, first].map(|n| (n[0] * h.ha / ha + n[1] * h.beasts) / WORKING);
        let gives = g.own_hours.max((wants * pays).min(g.own_hours + g.spare_hours));
        let on_new = (gives - first).min(h.breaks).max(0.0);
        h.gives = gives - on_new;
        sum = [sum[0] + gives, sum[1] + on_new];
    }
    sum
}

/// What came off their fields today goes into their ricks and stacks, their beasts are fed from
/// those, and what is threshed, milked or killed is carried home.
pub(crate) fn barn(look: &Look, lay: &Lay, town: TownId, tf: &mut TownFarm, d: &Side, out: &mut Tray) {
    let mut s = std::mem::take(&mut tf.small);
    let year = DAYS as f32;
    (s.need, s.level) = (d.need, d.level);
    s.ripe.clone_from(&d.ripe);
    crate::seed::rations_of_families(look, lay, &mut s, d, &mut tf.account);
    let mut from = [vec![0.0f32; lay.goods.len()], vec![0.0f32; lay.goods.len()]];
    let work = |s: &mut Small, job: usize, hours: f32, level: f32| {
        s.need[job] += hours;
        s.level[job] += hours * level;
    };

    // Until there is corn again the beasts want so much of it, those that are worth it. Of what is threshed they get as large a part as that is of all that
    // lies in the ricks, and the tail corn in any case.
    let until = until_new_corn(look, &s) as f32;
    let bin = d.corn * until;
    for b in &mut s.bin { b[1] *= 1.0 - 1.0 / rate::MONTH as f32; }
    let ricks: f32 = lay.crops.iter().enumerate().map(|(c, crop)| (s.ricks[c] + d.reaped[c]) * crop.gives.iter().filter_map(|(k, n)| Some(n * lay.corn.iter().find(|r| r.0 == *k)?.1)).sum::<f32>()).sum();
    let to_bin = ((bin - s.in_bin(lay)) / ricks.max(1e-6)).clamp(look.given(&TAIL_CORN) as f32, 1.0);
    let more = 1.0 + look.given(&SMALL_HOURS) as f32;
    let thresh_days = look.given(&THRESH_DAYS) as f32 / 2.0;
    s.bread = 0.0;
    let sheaves = |t: &[f32]| lay.crops.iter().zip(t).filter(|(_, t)| **t > 0.0).map(|(c, t)| t * c.gives.iter().map(|(k, n)| n * tf.price(*k) as f32).sum::<f32>()).sum::<f32>();
    let (lie, come) = (sheaves(&s.ricks), sheaves(&d.reaped));
    if come > 0.0 { s.reaps(come / (lie + come)); }
    for (c, crop) in lay.crops.iter().enumerate() {
        s.ricks[c] += d.reaped[c];
        for (k, n) in &crop.gives { tf.account.add(Way::ReapedOwn, *k as usize, d.reaped[c] * n); }
        if s.ricks[c] <= 0.0 { continue; }
        let hours_t = crop.hours[THRESHING] / crop.yields.max(1e-6);
        let done = if hours_t > 0.0 {
            let pace = (s.ricks[c] / thresh_days + 0.01f32.min(s.ricks[c])).min(s.ricks[c]);
            work(&mut s, THRESHING, pace * hours_t * more, 1.0);
            s.bread += s.ricks[c] / crate::town::until_new(&tf.comes, crop.gives[0].0, look.day) * hours_t * more;
            pace * s.got[THRESHING]
        } else {
            s.ricks[c]
        };
        s.ricks[c] -= done;
        for (k, n) in &crop.gives {
            let mut n = done * n;
            // First of all what is to be sown.
            if *k == crop.seed.0 { n -= crate::seed::puts_by(lay, &mut s, c, n); }
            if let Some((_, dry)) = lay.rough.iter().find(|r| r.0 == *k) {
                s.rough += n * dry;
                continue;
            }
            // The tail corn is for the pig, when the house has its bread, and more than that for a horse and a cow. In a dear spring it goes into the pot, and the pig
            // lives on scraps and bran or goes to the butcher early.
            //
            // They got nothing but the tail once, a third at the most of what was threshed on a day: horses worth a hundred times their feed starved in the yards
            // of families who had corn for years.
            if let Some((at, (_, dry))) = lay.corn.iter().enumerate().find(|(_, r)| r.0 == *k && r.1 > 0.0) {
                let feeds = lay.eaten[*k as usize];
                let spare = if feeds > 0.0 { s.over.max(0.0) / feeds } else { f32::INFINITY };
                let keeps = (n * to_bin).min((bin - s.in_bin(lay)).max(0.0) / dry).min(spare);
                s.bin[at][0] += keeps;
                s.over -= keeps * feeds;
                tf.account.add(Way::Bin, *k as usize, keeps);
                n -= keeps;
            }
            from[0][*k as usize] += n;
        }
    }

    let eats = d.hay.min(s.rough);
    s.rough -= eats;
    let hay = if d.hay > 1e-6 { eats / d.hay } else { 1.0 };
    // Horses and cows first. Whoever has less corn than they need until there is new, with what will still go into the bin from the ricks, buys for them. But nobody
    // buys corn for a beast while his own bread will not last until then: a cow lives on grass alone and gives a little less. And for a pig nobody does at all:
    // pigs and hens live on what is over, and one that this does not feed goes to the butcher.
    let theirs = in_ricks(lay, &s);
    let comes = if theirs > 0.0 { ricks * (s.over / theirs).clamp(0.0, 1.0) } else { 0.0 };
    let (graze, days) = ((d.corn - d.door).max(0.0), until.max(1.0));
    // Before all corn what has gone bad, and the pig and the hens have it first.
    let fed = s.slops.min(d.corn);
    s.slops -= fed;
    let part = |n: f32, of: f32| if of > 1e-6 { (n / of).min(1.0) } else { 0.0 };
    let [pigs, cows] = [part(fed, d.door), part((fed - d.door).max(0.0), graze)];
    let (graze, wants_door) = (graze * (1.0 - cows), d.door * (1.0 - pigs));
    let beyond = ((s.in_bin(lay) + comes) / days - graze).max(0.0);
    let corn = cows + (1.0 - cows) * s.eats_of_bin(lay, graze);
    let door = pigs + (1.0 - pigs) * if wants_door > 1e-6 { s.eats_of_bin(lay, wants_door.min(beyond)) * wants_door.min(beyond) / wants_door } else { 1.0 };
    s.fed = [hay, corn, door];
    let lies = s.in_bin(lay);
    s.lacks = if s.over > 0.0 { (graze - (lies + comes) / days).max(graze - lies).max(0.0) } else { 0.0 };
    // Old hay rots, and what is more than all the beasts could eat in a winter goes to market.
    s.rough *= 1.0 - 1.0 / (4.0 * year);
    let winter: f32 = lay.herds.iter().zip(&d.heads).map(|(k, n)| n * k.eats * k.grass).sum::<f32>() * 0.8;
    if let Some(k) = lay.ids.hay.filter(|_| s.rough > winter) {
        let sold = (s.rough - winter) / 60.0;
        s.rough -= sold;
        from[0][k as usize] += sold;
    }

    for (h, herd) in lay.herds.iter().enumerate() {
        let heads = d.heads[h];
        s.heads[h] = heads;
        if heads > 0.0 {
            work(&mut s, BEASTS, heads * herd.hours / year, if herd.milked { 1.0 } else { 0.0 });
            let fed = hay * herd.grass + if herd.shed { door } else { corn * tf.feeds[h] } * (1.0 - herd.grass);
            let gives = heads * tf.gives[h] / year * maths::lerp(crate::feed::GIVES_THIN, 1.0, fed as f64) as f32 * (0.3 + 0.7 * s.got[BEASTS]);
            for (k, n) in &herd.gives { from[1][*k as usize] += gives * n; }
            // The calf that is not kept is Sunday's dinner, or goes to the butcher.
            if d.calves[h] > 0.0 {
                let tonnes: f32 = herd.calf.iter().map(|(k, n)| n * look.facts.goods[lay.goods[*k as usize]].weight_t as f32).sum();
                work(&mut s, BEASTS, d.calves[h] * tonnes * DEAD_WEIGHT as f32 * look.given(&KILL_HOURS) as f32, 0.0);
                for (k, n) in &herd.calf { from[1][*k as usize] += d.calves[h] * n * tf.meat[h]; }
            }
        }
        s.pens[h] = (s.pens[h] + d.off[h] - d.placed[h]).max(0.0);
        s.restock[h] = if d.short[h] > 0.0 { s.pens[h].min(d.short[h]) / d.short[h] * 0.1 } else { 0.0 };
        let sold = (s.pens[h] - d.short[h]).max(0.0) * 0.2;
        s.pens[h] -= sold;
        // Better bred they count for more, as those of the great farm on the same grass do.
        let [walks, killed] = crate::breed::past_it(lay, tf, h, d.aged[h], tf.short[h] > tf.pens[h] && tf.breed[h].buys());
        let sold = (sold + d.sale[h]) * tf.meat[h] + walks;
        from[1][herd.good as usize] += sold * tf.on_foot[h];
        let killed = sold * (1.0 - tf.on_foot[h]) + killed;
        if killed > 0.0 {
            work(&mut s, BEASTS, killed * herd.weight * look.given(&KILL_HOURS) as f32, 0.0);
            for (k, n) in &herd.killed { from[1][*k as usize] += killed * n; }
        }
    }

    // Milk that nobody drinks on the day is churned at home, and what the kitchen has no salt for is
    // eaten first.
    for (k, n) in from[1].iter().enumerate() { tf.account.add(Way::HerdsOwn, k, *n); }
    let fresh = from[1].clone();
    let hours = crate::dairy::at_home(lay, tf, &mut from[1]);
    if hours > 0.0 { work(&mut s, BEASTS, hours, 0.0); }
    for (k, (n, t)) in from[1].iter().zip(&fresh).enumerate() { tf.account.add(Way::ChurnedOwn, k, n - t); }
    let churned = from[1].clone();

    // Whoever has no field to go to on a morning takes a gun and a dog, or looks to his snares. What
    // lives in nobody's wood is anybody's.
    if tf.game > 0.0 && s.shared {
        work(&mut s, OTHER, tf.game * look.given(&GAME_HOURS) as f32, 0.0);
        let done = tf.game * s.got[OTHER];
        if let Some(k) = lay.ids.meat { from[1][k as usize] += done; }
        if let Some(k) = lay.ids.hides { from[1][k as usize] += done * look.given(&GAME_HIDES) as f32; }
    }

    // And what the farms have marked in the woods and have no hands to fell ([`crate::gather::felled`]).
    if s.shared && tf.felling + tf.cords > 0.0 {
        let left = (1.0 - tf.got[FELLING]).max(0.0);
        let hours = left * (tf.felling * look.given(&FELL_HOURS) as f32 + tf.cord_hours);
        if hours > 0.0 {
            work(&mut s, FELLING, hours, 0.8);
            let done = left * s.got[FELLING];
            if let Some(k) = lay.ids.timber { from[0][k as usize] += tf.felling * done; }
            if let Some(k) = lay.ids.firewood { from[0][k as usize] += (tf.cords + tf.felling * look.given(&BRANCHES_T) as f32) * done; }
            if let Some(k) = lay.ids.bark { from[0][k as usize] += tf.felling * look.given(&BARK_T) as f32 * done; }
            let over = (tf.fell_pays - tf.wage).max(0.0);
            s.owes += hours * s.got[FELLING] * over * look.given(&STUMPAGE) as f32;
        }
    }
    for (k, (n, t)) in from[1].iter().zip(&churned).enumerate() { tf.account.add(Way::HerdsOwn, k, n - t); }

    // Clearing goes on in whatever weeks leave a hand free.
    let clears: f32 = s.held.iter().map(|h| h.clears).sum();
    if clears > 0.0 {
        let pace = clears / 40.0;
        work(&mut s, OTHER, pace, 0.5);
        let left = 1.0 - (pace * s.got[OTHER] / clears).min(1.0);
        for h in &mut s.held { h.clears *= left; }
    }

    // The farm whose oxen ploughed for them has its part of the sheaves.
    let worth: f32 = from[0].iter().zip(&tf.prices).map(|(n, p)| n * p).sum();
    if s.owes > 0.0 && worth > 0.0 {
        let pays = s.owes.min(worth * 0.5);
        s.owes -= pays;
        for (k, n) in from[0].iter_mut().enumerate() {
            let goes = *n * pays / worth;
            *n -= goes;
            tf.gate[k] += goes;
        }
    }
    for (barn, from) in s.barn.iter_mut().zip(&from) { barn.iter_mut().zip(from).for_each(|(a, b)| *a += b); }
    for h in &mut s.held { h.brings *= 1.0 - 1.0 / year; }
    home(look, lay, town, tf, &mut s, out);
    scraps(look, lay, town, tf, &mut s, d);
    tf.small = s;
}

/// What went bad in the larders of those who keep beasts goes into the bucket ([`crate::feed::gone_bad`]): apples that rot, cabbages that wilt. Theirs had only corn before.
fn scraps(look: &Look, lay: &Lay, town: TownId, tf: &mut TownFarm, s: &mut Small, d: &Side) {
    let room = d.corn * 7.0 - s.slops;
    if room <= 0.0 { return; }
    let mut bucket: Vec<(usize, f32)> = Vec::new();
    for h in s.held.iter().filter(|h| h.beasts > 0.0) {
        let Some(store) = look.books.store_at(Party::Group(h.group), town) else { continue };
        s.slops += crate::feed::gone_bad(look, lay, tf, store, room * h.beasts, false, |k, _, n, _| bucket.push((k, n)));
    }
    for (k, n) in bucket { tf.account.add(Way::Bucket, k, n); }
}

/// Carries what the ground has borne into the stores of those who hold it: milk on the day, the
/// rest once a week.
fn home(look: &Look, lay: &Lay, town: TownId, tf: &mut TownFarm, s: &mut Small, out: &mut Tray) {
    if !s.shared { return; }
    let round = (look.day.0 + (tf.key.0 % 7) as i32 + 3).rem_euclid(7) == 0;
    let soon = look.given(&CARRIED_SOON);
    let goes: Vec<bool> = lay.goods.iter().map(|g| round || look.facts.goods[*g].spoils_a_day > soon).collect();
    if !s.barn.iter().any(|b| b.iter().zip(&goes).any(|(n, g)| *g && *n > 0.0)) { return; }
    // Whose it is shows in a day or two.
    if s.held.is_empty() && !s.comes.is_empty() { return; }
    let stores: Vec<Option<StoreId>> = s.held.iter().map(|h| look.books.store_at(Party::Group(h.group), town)).collect();
    let parts = |h: &Held| [h.ricks, h.beasts * h.care];
    let mut all = [0.0f32; 2];
    for (h, _) in s.held.iter().zip(&stores).filter(|x| x.1.is_some()) { for (a, p) in all.iter_mut().zip(parts(h)) { *a += p; } }
    for (h, store) in s.held.iter_mut().zip(&stores) {
        let Some(store) = store else { continue };
        let mine = parts(h);
        let mut gives: Vec<(GoodId, Amount)> = Vec::new();
        for (k, good) in lay.goods.iter().enumerate().filter(|(k, _)| goes[*k]) {
            let n: f32 = (0..2).filter(|side| all[*side] > 0.0).map(|side| s.barn[side][k] * mine[side] / all[side]).sum();
            let n = Amount::from_f64(n as f64);
            if n.is_none() { continue; }
            h.brings += (n.to_f64() * tf.price(k as u16)) as f32;
            gives.push((*good, n));
        }
        if !gives.is_empty() { out.book(Party::Group(h.group), TAG_DAILY, BookAct::Run { store: *store, takes: Vec::new(), gives, why: Why::Grown, rest: books::Rest::Usual }); }
    }
    for side in 0..2 {
        for (k, n) in s.barn[side].iter_mut().enumerate().filter(|(k, _)| goes[*k]) {
            // Where nobody has a claim to it, the great farm carts it in.
            if all[side] <= 0.0 { tf.gate[k] += *n; }
            *n = 0.0;
        }
    }
}

// ---------------------------------------------------------------- once a week

/// The families' ground of this week, who holds it, what is to be done on it. `coming` is the
/// work of the next four weeks on their part of the fields: what an hour bears, and hours a day.
pub(crate) fn week(look: &Look, rows: &crate::week::Rows, town: TownId, tf: &mut TownFarm, list: &[u32], mut coming: Vec<(f32, f32)>, hours_a_year: f32, monthly: bool, notary: &mut crate::owners::Notary, out: &mut Tray) {
    let lay = rows.lay;
    let mut s = std::mem::take(&mut tf.small);
    let on_common = on_common(look, tf);
    let (mut ha, mut grass, mut common, mut plough) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    let (mut feeds, mut free) = (0.0f32, 0.0f32);
    for i in list.iter().map(|i| *i as usize) {
        let own = rows.farms[i].own;
        plough += own * rows.ground[i][PLOUGH];
        feeds += own * rows.ground[i][PLOUGH] * lay.food_hours[i];
    }
    let as_good = 0.7 * feeds / plough.max(1e-6);
    for i in list.iter().map(|i| *i as usize) {
        let g = &rows.ground[i];
        let own = rows.farms[i].own;
        if lay.food_hours[i] > as_good { free += g[WILD]; }
        ha += own * fields_of(g);
        grass += own * (g[PASTURE] + 0.35 * g[PLOUGH] + 0.6 * g[MEADOW]);
        common += on_common * g[COMMON];
    }
    s.grazes = common;
    (s.ha, s.common) = (ha, if grass + common > 0.0 { common / (grass + common) } else { 0.0 });
    let cows: f32 = lay.herds.iter().enumerate().map(|(h, k)| s.heads[h] * k.hours).sum::<f32>();
    s.a_hectare = if ha > 0.0 { (hours_a_year + cows * (1.0 - s.common)) / ha } else { 0.0 };
    s.reaps = reaps(rows, list, &s, &tf.comes);
    s.free = free;
    crate::takes::reckon(look, rows, town, tf, list, &mut s);
    let mut dues = crate::takes::Dues::default();
    let lets = share_out(look, lay, town, tf, &mut s, &mut dues);
    dues.settle(out);
    // What was a family's own and is too much for it, it lets to the farms like any landlord: it works it no longer, and has the rent.
    for (who, ha) in lets {
        let Some(purse) = look.books.purse_at(Party::Group(who), town) else { continue };
        notary.more(look, Party::Group(who), purse, (ha as f64 * 10_000.0) as i64);
        tf.let_share = (tf.let_share + ha / tf.farmed_ha.max(1.0)).min(1.0);
    }
    tf.could[1] = crate::breaks::week(look, town, tf, &mut s);
    let heads: u32 = s.held.iter().filter_map(|h| look.board.groups.get(h.group)).filter(|g| g.lives_on == LivesOn::Land).map(|g| g.women + g.men + g.children).sum();
    s.eats = if plough > 0.1 { heads as f32 * look.given(&cost::EATS) as f32 / plough } else { 0.0 };

    crate::seed::eaten(look, lay, town, &mut s, out);
    s.over = over(look, lay, town, &s, heads as f32);
    // From the most pressing work down, in four parts of about the same length.
    for (c, crop) in lay.crops.iter().enumerate() {
        let hours = crop.hours[THRESHING] / crop.yields.max(1e-6) * (1.0 + look.given(&SMALL_HOURS) as f32);
        if s.ricks[c] <= 0.0 || hours <= 0.0 { continue; }
        coming.push((crate::week::net(look, lay, tf, crop.gives[0].0, tf.road) as f32 / hours, s.ricks[c] * hours / look.given(&THRESH_DAYS) as f32 * 2.0));
    }
    // What a morning in the woods brings home, for each hour of it.
    if let Some(meat) = lay.ids.meat.filter(|_| tf.game > 0.0) {
        let hours = look.given(&GAME_HOURS) as f32;
        let hides = lay.ids.hides.map_or(0.0, |k| tf.price(k) * look.given(&GAME_HIDES));
        coming.push(((tf.price(meat) + hides) as f32 / hours, tf.game * hours));
    }
    // A day in the woods brings what the hired hands would have for it and a part of what is left over.
    if tf.fell_pays > 0.0 && s.shared {
        let over = (tf.fell_pays - tf.wage).max(0.0);
        let hours = (1.0 - tf.got[FELLING]).max(0.0) * (tf.felling * look.given(&FELL_HOURS) as f32 + tf.cord_hours);
        coming.push((tf.fell_pays - over * look.given(&STUMPAGE) as f32, hours));
    }
    // Grubbing and hedging are worth what somebody hired for them would ask.
    let clears: f32 = s.held.iter().map(|h| h.clears).sum();
    coming.push((tf.wage, clears / 40.0));
    coming.retain(|c| c.1 > 0.0 && c.0.is_finite() && c.0 > 0.0);
    coming.sort_by(|a, b| b.0.total_cmp(&a.0).then(b.1.total_cmp(&a.1)));
    let whole: f32 = coming.iter().map(|c| c.1).sum();
    let mut steps = [(0.0f32, 0.0f32); 5];
    let mut n = 0;
    // What the month brings says what an hour bears; how many are wanted this week the last days
    // have shown. On the evening on which an old country is laid out there were no last days, and the month
    // itself has to say it: else no family would lift a hand on its own fields until the second week.
    let now = if whole <= 0.0 { 0.0 } else if s.asks == [0.0; 2] { 1.0 } else { s.asks[0] / whole };
    for (pays, hours) in &coming {
        steps[n].0 = if steps[n].1 == 0.0 { *pays } else { steps[n].0.min(*pays) };
        steps[n].1 += hours * now / WORKING;
        if steps[n].1 * WORKING >= whole * now / 4.0 && n < 3 { n += 1; }
    }
    // The beasts want somebody every day. They are worth what all of them give.
    let (mut worth, mut hours) = (0.0f64, 0.0f64);
    for (h, herd) in lay.herds.iter().enumerate().filter(|(h, _)| s.heads[*h] > 0.0) {
        let gives: f64 = herd.gives.iter().map(|(k, n)| *n as f64 * tf.gives[h] as f64 * tf.price(*k)).sum::<f64>() + (herd.young * look.given(&YOUNG_LIVE) as f32 * tf.meat[h]) as f64 * tf.price(herd.good);
        worth += gives * s.heads[h] as f64;
        hours += (s.heads[h] * herd.hours) as f64;
    }
    if hours > 0.0 { steps[4] = ((worth / hours) as f32, s.asks[1].max((hours / DAYS as f64) as f32 * 0.5) / WORKING); }
    s.work = steps;
    if monthly {
        rents(look, town, tf, &mut s, out);
        sales(look, lay, town, tf, &mut s, notary, out);
    }
    tf.small = s;
}

/// The day of the year on which most of what they eat comes in.
fn reaps(rows: &crate::week::Rows, list: &[u32], s: &Small, comes: &[u16]) -> u16 {
    let mut most = (0.0f32, s.reaps);
    let mut tonnes = vec![0.0f32; rows.lay.goods.len()];
    for i in list.iter().map(|i| *i as usize) {
        let own = rows.farms[i].own;
        for slot in rows.slots[i][..FIELDS_KEPT].iter().filter(|x| !x.is_free()) {
            let crop = &rows.lay.crops[slot.crop as usize];
            let (k, n) = crop.gives[0];
            tonnes[k as usize] += own * slot.ha * crop.yields * n;
        }
    }
    for (k, _) in rows.lay.corn.iter() {
        let t = tonnes[*k as usize];
        if t > most.0 && comes.get(*k as usize).is_some_and(|c| *c != NONE) { most = (t, comes[*k as usize]); }
    }
    most.1
}

/// Days until new corn is reaped and threshed.
fn until_new_corn(look: &Look, s: &Small) -> i32 { if s.reaps == NONE { DAYS } else { (s.reaps as i32 - look.day.of_year()).rem_euclid(DAYS) + 30 } }

/// Million kilocalories of corn that the families of a town have beyond their own bread until there is new corn, and beyond the
/// seed that still has to go up into the loft. Below nought where they have not enough. `heads` live from the land here.
fn over(look: &Look, lay: &Lay, town: TownId, s: &Small, heads: f32) -> f32 {
    let at_home: f32 = s.held.iter().filter_map(|h| look.books.store_at(Party::Group(h.group), town)).map(|store| lay.corn.iter().map(|(k, _)| look.books.has(store, lay.goods[*k as usize]).to_f64() as f32 * lay.eaten[*k as usize]).sum::<f32>()).sum();
    at_home + in_ricks(lay, s) - heads * look.given(&cost::EATS) as f32 * until_new_corn(look, s) as f32 / DAYS as f32
}

/// Million kilocalories in their ricks, less what of it is still to go up into the loft for seed.
pub(crate) fn in_ricks(lay: &Lay, s: &Small) -> f32 { (0..s.ricks.len()).map(|c| (s.ricks[c] - (s.sows[c] - s.seed[c]).max(0.0)).max(0.0) * lay.feeds[c]).sum() }

/// Days within which everybody has heard whose land it is that came from another market.
const CLAIMED_WITHIN: i32 = 10;

/// Who holds what: brings the list in line with the ground there is, lets those with idle hands have what is free if they can pay for what stands on it, and takes what
/// somebody cannot keep. Says who lets hectares of his own that he cannot work any longer.
fn share_out(look: &Look, lay: &Lay, town: TownId, tf: &TownFarm, s: &mut Small, dues: &mut crate::takes::Dues) -> Vec<(GroupId, f32)> {
    let here: Vec<(GroupId, &board::GroupLine)> = look.board.groups_in(town).collect();
    let mut lets = Vec::new();
    if here.is_empty() { return lets; }
    let out = look.board.towns.get(town).map_or([1.0; board::LIVINGS.len()], |t| t.out);
    let heads = |g: &board::GroupLine| (g.women + g.men + g.children) as f32;
    let age = |g: &board::GroupLine| g.age(calendar::FIRST_YEAR as f64 + look.day.0 as f64 / DAYS as f64);

    // Families who have come along with their land work what they worked. What nobody has claimed by
    // now is free.
    let (mut left, mut left_own) = (0.0f32, 0.0f32);
    let mut waits = s.waits();
    for (since, row) in std::mem::take(&mut s.comes) {
        if here.binary_search_by_key(&row.group, |x| x.0).is_ok() {
            waits = [waits[0] - row.beasts, waits[1] - row.ricks];
            s.comes_in(row.group, &row, waits);
        } else if look.day - since > CLAIMED_WITHIN {
            (left, left_own) = (left + row.ha, left_own + row.owned);
        } else {
            s.comes.push((since, row));
        }
    }

    // Whoever is no longer here has left it to whoever is.
    s.held.retain(|h| {
        let stays = here.binary_search_by_key(&h.group, |x| x.0).is_ok();
        if !stays { (left, left_own) = (left + h.ha, left_own + h.owned); }
        stays
    });
    s.open = [s.open[0] + left, s.open[1] + left_own];

    // A street, a pit or another market has some of it now, or the great farm has given up more.
    let coming: f32 = s.comes.iter().map(|c| c.1.ha).sum();
    let there = s.holds() + coming + s.open[0];
    if s.ha >= there {
        s.open[0] += s.ha - there;
        let own = s.awards.min(s.ha - there);
        (s.awards, s.open[1]) = (s.awards - own, s.open[1] + own);
        // Laid out for the first time: what no landlord has is their own.
        if !s.shared { s.open[1] = s.open[0] * (1.0 - tf.let_share); }
    } else if there > 0.0 {
        s.loses(there - s.ha);
    }

    // Ground asks for hands. Whoever has not come to more than a part of it lets some go.
    // The beasts on it are still his, and so is what he has sown there.
    let (gives, strip) = (look.given(&LETS_GO) as f32, look.given(&A_STRIP_HA) as f32);
    // His own only where the rent can be paid from purse to purse.
    let lets_own = |g: GroupId| tf.purse.is_some() && look.books.purse_at(Party::Group(g), town).is_some();
    for h in s.held.iter_mut().filter(|h| h.care < WELL_KEPT && h.ha > 0.0) {
        let share = (WELL_KEPT - h.care) * gives;
        let own = if h.owned * share >= strip && lets_own(h.group) { h.owned * share } else { 0.0 };
        let goes = (h.ha - h.owned).max(0.0) * share + own;
        s.open[0] += goes;
        (h.ha, h.owned) = (h.ha - goes, h.owned - own);
        if own > 0.0 { lets.push((h.group, own)); }
    }

    // Those who live from a farm have most of it; those who live from hire on the land some, or a
    // garden. Where nobody is told apart yet, all of them share alike.
    let farmers = here.iter().any(|(_, g)| g.lives_on == LivesOn::Land && g.trade.is_none());
    let some = look.given(&SOME_GROUND) as f32;
    let garden = look.given(&GARDEN_HA) as f32;
    let year = cost::WORK_DAYS as f32;
    let wishes: Vec<f32> = here
        .iter()
        .map(|(id, g)| {
            let has = s.held.binary_search_by_key(id, |h| h.group).ok().map_or(0.0, |n| s.held[n].ha);
            if g.lives_on == LivesOn::Land {
                if !s.shared && s.broken { return (g.women + g.men) as f32; }
                if !s.shared {
                    // It came to them when they married and when their parents died, and they keep
                    // it as long as they can hold a plough.
                    return if farmers && g.trade.is_some() { some } else { 1.0 } * (g.women + g.men) as f32 * maths::ease(20.0, 40.0, age(g)) as f32 * (1.0 - maths::ease(64.0, 86.0, age(g))) as f32;
                }
                // As much as its idle hours would keep.
                return g.spare_hours.max(0.0) * year * 0.8 / s.a_hectare.max(20.0);
            }
            // Smiths and weavers have the ground behind the house.
            (heads(g) * out[g.lives_on as usize] * garden - has).max(0.0) * matches!(g.lives_on, LivesOn::Shopwork | LivesOn::Office | LivesOn::Savings) as u8 as f32
        })
        .collect();
    let gardens = |g: &board::GroupLine| g.lives_on != LivesOn::Land;
    if !s.shared {
        // Gardens first; the rest among those who live from it.
        let small: f32 = here.iter().zip(&wishes).filter(|(x, _)| gardens(x.1)).map(|(_, w)| w).sum();
        let by = if small > s.open[0] * 0.2 { s.open[0] * 0.2 / small } else { 1.0 };
        let rest = s.open[0] - small * by;
        let hands: f32 = here.iter().zip(&wishes).filter(|(x, _)| !gardens(x.1)).map(|(_, w)| w).sum();
        let own = if s.open[0] > 0.0 { s.open[1] / s.open[0] } else { 0.0 };
        let brings = s.usual / s.open[0].max(1e-6);
        for ((id, g), w) in here.iter().zip(&wishes).filter(|x| *x.1 > 0.0) {
            let ha = if gardens(g) { w * by } else { rest * w / hands.max(1e-6) };
            let h = s.row(*id);
            (h.ha, h.owned, h.brings) = (h.ha + ha, h.owned + ha * own, h.brings + ha * brings);
            (h.stands, h.seed) = (h.stands + ha, 1.0);
        }
        if s.holds() > 0.0 { (s.open, s.shared) = ([0.0; 2], true); }
        // And so has what stands, lies and grazes there: each has as many beasts as he has grass for.
        s.given = look.given(&LEASES_END) as f32 * s.ha;
        let room = crate::takes::room_for(look, town, s, &here);
        for h in &mut s.held { h.ricks = h.ha; }
        for ((id, _), room) in here.iter().zip(room).filter(|x| x.1 > 0.0) { s.row(*id).beasts = room; }
        s.evens();
    } else {
        s.evens();
        // Ground that families have broken together, or that the law has given them, has nothing on it yet. Whoever has idle hands has it, and it is his own.
        let mut left = wishes;
        let idle: f32 = left.iter().sum();
        let bare = s.open[1].min(s.open[0]).min(idle);
        if bare > 0.01 {
            for ((id, _), w) in here.iter().zip(&mut left).filter(|x| *x.1 > 0.0) {
                let ha = bare * *w / idle;
                *w -= ha;
                let h = s.row(*id);
                h.seed *= h.ha / (h.ha + ha).max(1e-6);
                (h.ha, h.owned) = (h.ha + ha, h.owned + ha);
            }
            s.open = [s.open[0] - bare, s.open[1] - bare];
        }
        // The rest has been worked until yesterday, and somebody's cows stand on it. It goes to those who can pay for them.
        for (w, can) in left.iter_mut().zip(crate::takes::could_stock(look, lay, town, tf, s, &here)) { *w = w.min(can); }
        s.wish = left.iter().sum();
        let gives = s.wish.min(s.open[0] - s.open[1]);
        let mut new = vec![0.0; here.len()];
        if gives > 0.01 {
            for (((id, _), w), new) in here.iter().zip(&left).zip(&mut new).filter(|x| *x.0.1 > 0.0) {
                *new = gives * w / s.wish;
                s.row(*id).ha += *new;
            }
            s.open[0] -= gives;
            s.given += gives;
        }
        let spent = crate::takes::buys_seed(look, town, s, &here, &new, dues);
        crate::takes::market(look, lay, town, tf, s, &here, &spent, dues);
    }
    s.held.retain(|h| h.ha > 1e-3 || h.beasts > 1e-5 || h.ricks > 1e-5 || h.stands > 1e-3 || h.clears > 0.0 || h.claims > 1e-3);

    // What one hour more brings those who could farm.
    let (mut sum, mut hands) = (0.0f32, 0.0f32);
    for (_, g) in here.iter().filter(|(_, g)| g.lives_on == LivesOn::Land) {
        let n = (g.women + g.men) as f32;
        (sum, hands) = (sum + g.hour * n, hands + n);
    }
    let now = if hands > 0.0 { sum / hands } else { tf.wage };
    s.hour = if s.hour <= 0.0 { now } else { s.hour + (now - s.hour) * 0.1 };
    lets
}

/// Which part of a tract would be in the hands of families, if every lease on it ran out today:
/// by what they could pay for it beside what the great farm can. `work` is all that is paid for
/// work on a hectare in a year, `machines` the part of it that teams and machines cost, `wage`
/// what an hour of a hired hand costs and `hour` what one of a family's own brings elsewhere.
///
/// Farmers differ, and so does the ground within a tract, so it is a part and not all or nothing.
pub fn would_hold(look: &Look, work: f64, machines: f64, wage: f64, hour: f64) -> f64 {
    let hours = (work - machines).max(0.0) / wage.max(1e-9);
    let more = hours * (wage * (1.0 + look.given(&WATCHES)) - hour * (1.0 + look.given(&SMALL_HOURS))) - machines * look.given(&SMALL_DEARER);
    let spread = work.max(1e-6) * look.given(&FARMERS_DIFFER);
    1.0 / (1.0 + maths::exp((-more / spread).clamp(-30.0, 30.0)))
}

/// Whoever does so much of what his ground asks for keeps all of it.
pub(crate) const WELL_KEPT: f32 = 0.8;

/// The families' part of a tract after its yearly day.
///
/// Only leases run out. What is a family's own stays its own until it sells it or can no longer keep it: when every field was counted as
/// let, a sixth of what settlers had cleared for themselves went to a farm that hires each year, on land where nobody is for hire.
pub fn drifts(look: &Look, tf: &TownFarm, own: f32, would: f64) -> f32 {
    let s = &tf.small;
    let let_part = 1.0 - (s.owned() / s.holds().max(1e-6)).clamp(0.0, 1.0);
    let asked = s.wish > s.open[0];
    let pace = look.given(&LEASES_END) as f32;
    let would = would as f32;
    let own = if would > own {
        // Only as far as there are families who ask for it.
        if asked { own + (would - own) * pace } else { own }
    } else {
        own - (own - would).min(own * let_part) * pace
    };
    // A farm that finds no hands for its fields lets them go to those who ask, at the pace at which
    // a family lets go of what it cannot keep. It does not wait for the leases to run out while
    // people starve beside its fallow.
    let undone = ((WELL_KEPT - tf.kept).max(0.0) * look.given(&LETS_GO) as f32 * rate::WEEKS_IN_YEAR as f32).min(1.0);
    let own = if asked { own + (1.0 - own) * undone } else { own };
    // Ground that no family takes goes back to whoever hires.
    let waste = if s.ha > 0.0 { (s.open[0] / s.ha).clamp(0.0, 1.0) } else { 0.0 };
    (own * (1.0 - waste)).clamp(0.0, 1.0)
}

// ---------------------------------------------------------------- rent

/// What each of them pays for the ground that is not its own, and to whom: the purse of the
/// farms, out of which landlords and part owners have theirs. It is agreed anew once a year, on
/// a day of its own, and let down in between if there is not the coin for it.
fn rents(look: &Look, town: TownId, tf: &TownFarm, s: &mut Small, out: &mut Tray) {
    let Some(to_purse) = tf.purse else { return };
    let to = Party::Farms(town);
    // Nobody pays more for a field than it would take him to make one as good out of the wild, while
    // there is enough of that for all who look for ground.
    let clearing = clears(look, 1.0).iter().sum::<f32>() as f64 * s.hour.max(tf.wage * 0.2) as f64 * look.given(&cost::WAITING) / 10_000.0;
    // Their ground is in `s` and not in `tf` while their week is reckoned.
    let fair = crate::owners::leaves_beside(tf, s);
    let fair = if s.free > s.wish { fair.min(clearing) } else { fair };
    let Some(tract) = crate::owners::home_tract(look, town) else { return };
    for h in &mut s.held {
        let who = Party::Group(h.group);
        let Some(from_purse) = look.books.purse_at(who, town) else { continue };
        let m2 = ((h.ha - h.owned).max(0.0) as f64 * 10_000.0) as i64;
        let lease = look.books.owes(who).into_iter().map(|id| (id, look.books.deal(id))).find(|(_, d)| d.to == to && matches!(d.terms, Terms::Lease { what: Leased::Farm { .. }, .. }));
        let terms = |a_m2: f64| Terms::Lease { what: Leased::Farm { tract, m2 }, a_month: ByYear::of(a_m2 * m2 as f64).a_month().kept() };
        let Some((id, d)) = lease else {
            if m2 < 500 { continue; }
            let key = tf.key.and(key_of("holds").0).and(h.group.0 as u64).and(look.day.0 as i64 as u64);
            let deal = Deal { key, from: who, from_purse, to, to_purse, terms: terms(fair), since: look.day, until: None, every: 91, behind: Coin::NONE, missed: 0, ended: None };
            out.book(who, TAG_DEAL, BookAct::Agree(deal));
            continue;
        };
        let Terms::Lease { what: Leased::Farm { m2: had, .. }, a_month } = d.terms else { continue };
        if m2 < 500 {
            out.book(who, TAG_DEAL, BookAct::End { deal: id });
            continue;
        }
        let each = a_month.a_year().0 / had.max(1) as f64;
        let turn = look.chance.who(d.key).why("rent day").below(13) as i32 == look.day.0.div_euclid(28).rem_euclid(13);
        let short = d.missed > 0 || look.books.can_pay(from_purse) < a_month.0.times(3.0);
        let next = if turn || (short && each > fair) { fair } else { each };
        if next != each || (had - m2).abs() * 20 > had { out.book(who, TAG_DEAL, BookAct::Alter { deal: id, terms: terms(next), until: None }); }
        // Behind with it, and with nothing left to sell: the farm has the ground back.
        if d.missed > 2 && h.owned <= 0.01 && h.ha > 0.0 {
            let gone = h.ha * 0.25;
            h.ha -= gone;
            s.open[0] += gone;
        }
    }
}

/// Hectares: nobody buys less than this.
const LEAST_SOLD: f64 = 0.05;

/// Families who go hungry sell ground of their own, a part at a time, to whoever in the town lives
/// from rents or a business and has coin to put into it. They stay on it and pay rent from then on.
/// Once a month.
fn sales(look: &Look, lay: &Lay, town: TownId, tf: &mut TownFarm, s: &mut Small, notary: &mut crate::owners::Notary, out: &mut Tray) {
    // The same for a hectare as whoever sells for another reason has for it (`estates`).
    let price = tf.land_m2() * 10_000.0;
    if price <= 0.0 { return; }
    let ware = look.facts.ware(facts::Ware::Ground(facts::GroundKind::Farm));
    let mut rich: Vec<(f64, GroupId, PurseId)> = look
        .board
        .groups_in(town)
        .filter(|(_, g)| matches!(g.lives_on, LivesOn::Property | LivesOn::Business) && g.hungry_months <= 0.0)
        .filter_map(|(id, _)| look.books.purse_at(Party::Group(id), town).map(|p| (look.books.can_pay(p).to_f64() * look.given(&INTO_GROUND), id, p)))
        .collect();
    rich.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut next = 0;
    // Pounds for a million kilocalories of the cheapest corn.
    let food = cost::eaten_at_home(look.facts);
    let bread = lay.corn.iter().map(|(k, _)| tf.price(*k) / food[lay.goods[*k as usize].index()]).filter(|p| *p > 0.0 && p.is_finite()).fold(f64::INFINITY, f64::min);
    if !bread.is_finite() { return; }
    for h in s.held.iter_mut().filter(|h| h.owned > 0.1) {
        let Some(g) = look.board.groups.get(h.group).filter(|g| g.hungry_months > 1.0) else { continue };
        let Some(purse) = look.books.purse_at(Party::Group(h.group), town) else { continue };
        // As much as would feed them for some months, of one buyer after the other until they have it: whoever came to one that had laid out all his coin went home with none.
        let mut wants = (look.given(&cost::EATS) * (g.women + g.men + g.children) as f64 * 0.25 * bread / price).min(h.owned as f64 * 0.25);
        while wants >= LEAST_SOLD && let Some((spare, lord, from)) = rich.get_mut(next) {
            let ha = wants.min(*spare / price);
            if ha < LEAST_SOLD {
                next += 1;
                continue;
            }
            wants -= ha;
            *spare -= ha * price;
            out.book(Party::Group(*lord), TAG_PAY, BookAct::Pay { from: *from, to: purse, most: Coin::from_f64(ha * price), why: Why::Bought(ware) });
            h.owned -= ha as f32;
            // No more than all of it, as where a field is let or sold: hectares change by the week and the share does not. Without this a country stopped
            // in May 1816, with a share of 1.009.
            tf.let_share = (tf.let_share + ha as f32 / tf.farmed_ha.max(1.0)).min(1.0);
            // The new landlord has a lease from the farms like the others, for so much more.
            notary.more(look, Party::Group(*lord), *from, (ha * 10_000.0) as i64);
        }
    }
}

// ---------------------------------------------------------------- passing on

/// A part of what one group holds goes to another.
pub(crate) fn passes(f: &mut Fields, from: GroupId, to: GroupId, share: f32) {
    let share = share.clamp(0.0, 1.0);
    for t in f.towns.iter_mut().filter(|t| t.alive) {
        let s = &mut t.small;
        // Theirs too that has not been claimed yet on land that went elsewhere.
        if share >= 1.0 { for (_, h) in s.comes.iter_mut().filter(|c| c.1.group == from) { h.group = to; } }
        let Ok(at) = s.held.binary_search_by_key(&from, |h| h.group) else { continue };
        // They have moved in with others, and nobody carries milk to an empty house tomorrow.
        if share >= 1.0 {
            let old = s.held.remove(at);
            s.enters(to, &old);
            continue;
        }
        // With the ground goes all that is theirs on it: beasts, sheaves and what they have sown.
        let old = &mut s.held[at];
        let goes = old.parts(share);
        s.enters(to, &goes);
    }
}

/// So large a part of what the families of one town have goes to another town with their land:
/// ground, ricks and stacks. The same families work it as before ([`along`]).
pub(crate) fn hand_over(old: &mut Small, new: &mut Small, share: f32, today: Day) {
    let share = share.clamp(0.0, 1.0);
    if share <= 0.0 { return; }
    let (beasts, ricks) = ((old.worth[0] - old.of_the_farm()).max(0.0) * share, old.worth[1] * share);
    for h in &mut old.held {
        // Each has as large a part of what is left as he had. What goes he has in pounds until it is known what all of it is there ([`Small::comes_in`]).
        let part = (h.beasts, h.ricks);
        let goes = Held { beasts: h.beasts * beasts, ricks: h.ricks * ricks, ..h.parts(share) };
        (h.beasts, h.ricks) = part;
        if goes.ha <= 0.0 && goes.beasts <= 0.0 && goes.stands <= 0.0 && goes.clears <= 0.0 && goes.claims <= 0.0 { continue; }
        match new.comes.iter_mut().find(|c| c.1.group == h.group) {
            Some((_, c)) => (c.ha, c.owned, c.beasts, c.ricks, c.stands, c.clears, c.claims, c.brings) =
                (c.ha + goes.ha, c.owned + goes.owned, c.beasts + goes.beasts, c.ricks + goes.ricks, c.stands + goes.stands, c.clears + goes.clears, c.claims + goes.claims, c.brings + goes.brings),
            None => new.comes.push((today, goes)),
        }
    }
    let open = old.open.map(|x| x * share);
    old.open = [old.open[0] - open[0], old.open[1] - open[1]];
    new.open = [new.open[0] + open[0], new.open[1] + open[1]];
    new.shared |= old.shared;
    new.ha += old.ha * share;
    old.ha *= 1.0 - share;
    if new.hour <= 0.0 { new.hour = old.hour; }
    if new.a_hectare <= 0.0 { new.a_hectare = old.a_hectare; }
    if new.reaps == NONE { new.reaps = old.reaps; }
    let part = |a: &mut f32, b: &mut f32| {
        let n = *a * share;
        (*a, *b) = (*a - n, *b + n);
    };
    part(&mut old.rough, &mut new.rough);
    for (from, to) in old.bin.iter_mut().flatten().zip(new.bin.iter_mut().flatten()) { part(from, to); }
    part(&mut old.slops, &mut new.slops);
    part(&mut old.over, &mut new.over);
    part(&mut old.owes, &mut new.owes);
    part(&mut old.turned, &mut new.turned);
    for (from, to) in old.worth.iter_mut().zip(&mut new.worth) { part(from, to); }
    part(&mut old.given, &mut new.given);
    let [a, b] = &mut old.barn;
    let [c, d] = &mut new.barn;
    for (from, to) in [(&mut old.ricks, &mut new.ricks), (&mut old.seed, &mut new.seed), (&mut old.pens, &mut new.pens), (a, c), (b, d)] {
        for (x, y) in from.iter_mut().zip(to.iter_mut()) { part(x, y); }
    }
}

/// So large a part of a group has come along with the land on which it lives, and is the group `to` of another town now.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Goes { pub from: GroupId, pub to: GroupId, pub town: TownId, pub share: f32 }

/// Those who have come along with their land have what is on it, and those who live elsewhere what is elsewhere.
///
/// All that the families of a town have on its land is kept in one sum, and each knows how large a part of it is his, but not on which field that lies. When some of
/// the land went, every one of them gave of his by the same measure ([`hand_over`]). Tonight it is known who lived there: it is his ground and his beasts that went, and nobody's who
/// lives at the other end of the country. So what came is parted among those who came with it, by what they had, and what stayed among those who stayed.
pub(crate) fn along(f: &mut Fields, look: &Look, goes: &[Goes]) {
    let home = |g: GroupId| look.board.groups.get(g).map(|g| g.town);
    let mut ways: Vec<(TownId, TownId)> = goes.iter().filter_map(|g| Some((home(g.from)?, g.town))).collect();
    ways.sort_unstable();
    ways.dedup();
    for (from, to) in ways {
        let these: Vec<&Goes> = goes.iter().filter(|g| g.town == to && home(g.from) == Some(from)).collect();
        let part = |g: GroupId| these.iter().find(|x| x.from == g).map_or(0.0, |x| x.share.clamp(0.0, 1.0));
        let Some(s) = f.towns.get_mut(to.index()).filter(|t| t.alive).map(|t| &mut t.small) else { continue };
        let (came, others): (Vec<_>, Vec<_>) = std::mem::take(&mut s.comes).into_iter().partition(|c| home(c.1.group) == Some(from));
        s.comes = others;
        if came.is_empty() { continue; }
        let mut rows: Vec<Held> = came.iter().map(|c| c.1).collect();
        // Where nobody has come who had a field it waits as it did, and whoever wants it may have it.
        if rows.iter().map(|r| r.ha * part(r.group)).sum::<f32>() <= 0.0 { s.comes.extend(came); continue; }
        parts_anew(&mut rows, |r| part(r.group));
        rows.retain(|r| part(r.group) > 0.0);
        let mut waits = s.waits();
        for r in &rows { waits = [waits[0] + r.beasts, waits[1] + r.ricks]; }
        for r in &rows {
            waits = [waits[0] - r.beasts, waits[1] - r.ricks];
            if let Some(g) = these.iter().find(|x| x.from == r.group) { s.comes_in(g.to, r, waits); }
        }
        let Some(s) = f.towns.get_mut(from.index()).filter(|t| t.alive).map(|t| &mut t.small) else { continue };
        parts_anew(&mut s.held, |r| 1.0 - part(r.group));
    }
}

/// Of all that is parted anew, a part so small is no part: whoever multiplied by its reverse would make a mountain of a rounding.
const CRUMB_OF_ALL: f32 = 1e-6;

/// Parts what some of them have together anew: to each so large a part of what he has, and what is left over then to all in the same measure. The whole is as large as it was.
fn parts_anew(rows: &mut [Held], keeps: impl Fn(&Held) -> f32) {
    let of: [fn(&mut Held) -> &mut f32; 8] = [|h| &mut h.ha, |h| &mut h.owned, |h| &mut h.beasts, |h| &mut h.ricks, |h| &mut h.stands, |h| &mut h.clears, |h| &mut h.claims, |h| &mut h.brings];
    let parts: Vec<f32> = rows.iter().map(&keeps).collect();
    if rows.iter().zip(&parts).map(|(r, p)| r.ha * p).sum::<f32>() <= 0.0 { return; }
    for of in of {
        let whole: f32 = rows.iter_mut().map(|r| *of(r)).sum();
        let theirs: f32 = rows.iter_mut().zip(&parts).map(|(r, p)| *of(r) * p).sum();
        if whole <= 0.0 { continue; }
        if theirs > whole * CRUMB_OF_ALL {
            for (r, p) in rows.iter_mut().zip(&parts) { *of(r) *= p * whole / theirs; }
        } else {
            // None of them had any of it, or no more than a rounding had left: they have it by the ground that each has now. In September 1755 three hundredths of a hectare was staked out and those who stayed had 3e-45 of it, and
            // what each had then was no number.
            let ha: f32 = rows.iter().map(|r| r.ha).sum();
            for r in rows.iter_mut() { let n = whole * r.ha / ha; *of(r) = n; }
        }
    }
    // Nobody owns more ground than he holds.
    for r in rows.iter_mut() { r.owned = r.owned.min(r.ha); }
}

// ---------------------------------------------------------------- free ground

/// As many of the hectares that somebody holds as his hands have been too few for, over some months.
pub(crate) fn badly_kept(h: &Held) -> f32 { (WELL_KEPT - h.care).max(0.0) * h.ha }

/// Families who mean to live from ground that nobody uses. They look for the place where an hour
/// of work feeds them best, not the one from which most could be sold, and rather near a farm or
/// a road than far from everybody. What they clear is theirs.
pub(crate) fn claim(f: &mut Fields, look: &Look, by: GroupId, town: TownId, hours: ByYear<f32>, tray: &mut Tray) {
    let hours = hours.0;
    let Some(tf) = f.towns.get(town.index()).filter(|t| t.alive && t.small.shared) else { return };
    // As much as those hours would keep, and no more than they can clear in the first year beside
    // it: nobody is fed for longer. Primack's settlers never cleared more than two hectares.
    let a_hectare = tf.small.a_hectare.clamp(60.0, 600.0);
    let least = look.given(&A_CLAIM_HA) as f32;
    if hours / a_hectare < least { return; }
    // Behind a herd, if grass feeds them better than corn and somebody has beasts to sell, for as many hours as those take.
    let over = crate::over_sea::crossings(f, look, by, town);
    let mut left = hours - crate::range::take_up(f, look, by, town, hours, &over, tray);
    // What he has comes first. In a new country families had five hectares each that lay unhoed and half unsown, staked out three more every year, and starved among
    // them.
    let row = f.towns.get(town.index()).and_then(|t| t.small.held.iter().find(|h| h.group == by)).copied();
    let mut wants = left / a_hectare - row.map_or(0.0, |h| badly_kept(&h) + h.claims);
    let Some(tf) = f.towns.get(town.index()) else { return };
    let mut found: Vec<(f32, u32)> = Vec::new();
    for i in 0..f.farms.len() {
        let (farm, p) = (&f.farms[i], &f.lay.place[i]);
        if farm.gone || p.water || nobodys(f, i) < least || !(f.town_of[i] == town.0 || f.town_of[i] == NOWHERE) { continue; }
        let reach = crate::choose::reach(look, TractId(i as u32));
        let Some(km) = reach.near.filter(|n| n.0 == town).map(|_| reach.km).or((f.town_of[i] == town.0).then_some(farm.road.km)) else { continue };
        // A day's walk to the next house is worth much corn.
        let alone = if farmed(&f.ground[i]) > 1.0 { 1.0 } else { 0.8 };
        let worth = match crate::over_sea::to(f, &over, i) {
            None => draws(look, f, i, km) * alone,
            Some((_, c)) if c.can > 0.0 => draws(look, f, i, (km - c.km).max(0.0)) * alone * c.leaves,
            Some(_) => 0.0,
        };
        if worth > 0.0 { found.push((worth, i as u32)); }
    }
    found.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    // Nobody goes to the best place alone: others have heard of it too.
    let luck = look.luck(tf.key.and(by.0 as u64), "which ground");
    found.truncate(12);
    // Hours of those who could pay the passage, by land.
    let mut sails: Vec<f32> = over.iter().map(|c| c.can * left).collect();
    let mut n = 0;
    while wants >= least && !found.is_empty() {
        let weights: Vec<f64> = found.iter().map(|x| (x.0 as f64) * (x.0 as f64) * crate::over_sea::to(f, &over, x.1 as usize).map_or(1.0, |c| c.1.can as f64)).collect();
        let Some(at) = luck.nth(n).pick(&weights) else { break };
        n += 1;
        let (_, i) = found.swap_remove(at);
        let i = i as usize;
        let each = clears(look, thick(f, i))[0];
        let mut ha = (nobodys(f, i) * OF_A_TRACT).min(wants).min(left / each);
        // Of a year's work so much goes there: to keep it or to clear it, whichever is more.
        let keeps = a_hectare.max(each);
        let sea = crate::over_sea::to(f, &over, i);
        if let Some((k, _)) = sea { ha = ha.min(sails[k] / keeps); }
        if ha < least { continue; }
        if let Some((k, c)) = sea {
            sails[k] -= ha * keeps;
            crate::over_sea::sail(look, c, by, town, (ha * keeps) as f64, tray);
        }
        (wants, left) = (wants - ha, left - ha * each);
        settle(f, look, i, by, town, ha, tray);
    }
}

/// Hectares of the waste on a tract that nobody has spoken for.
pub(crate) fn nobodys(f: &Fields, i: usize) -> f32 { (f.ground[i][WILD] - crate::breaks::staked(f, i, None)).max(0.0) }

/// The most of the wild ground of a tract that is claimed at one time.
pub(crate) const OF_A_TRACT: f32 = 0.4;

/// How a tract so far from its market draws whoever means to live from it: what an hour of work there feeds, and less the farther
/// it is from everybody.
pub(crate) fn draws(look: &Look, f: &Fields, i: usize, km: f32) -> f32 { f.lay.food_hours[i] * maths::exp(-(km as f64 / look.given(&HEARD_OF_KM))) as f32 }

/// The part of a claim that is left in grass for a cow.
pub(crate) fn grass_of_a_claim(lay: &Lay, i: usize) -> f32 { if lay.place[i].grass > 1.0 { 0.3 } else { 0.0 } }

/// The trees on so many hectares are burnt where they fall, but for the logs of the cabin, and their stumps rot in the ground for some years.
pub(crate) fn burns(f: &mut Fields, look: &Look, i: usize, wooded_ha: f32) {
    let trees: f32 = f.woods[i].ages.iter().sum::<f32>();
    let left = 1.0 - (wooded_ha / trees.max(1e-3)).clamp(0.0, 1.0);
    for a in &mut f.woods[i].ages { *a *= left; }
    crate::afield::cleared(f, i, wooded_ha);
    f.farms[i].stumps += wooded_ha * clears(look, 1.0)[1];
}

/// Million kilocalories that an hour on the best food crop of each tract brings in. It follows from
/// how the land lies, so it is worked out once for each ([`Lay::food_hours`]).
pub(crate) fn food_hour(lay: &Lay, i: usize) -> f32 { best_food(lay, i).first().map_or(0.0, |c| c.0) }

/// Food crops that do well on a tract, the best for an hour's work first.
pub(crate) fn best_food(lay: &Lay, i: usize) -> Vec<(f32, u16)> {
    let good = 0.35 + 1.1 * lay.place[i].good;
    let mut list: Vec<(f32, u16)> = lay
        .crops
        .iter()
        .enumerate()
        .filter(|(c, crop)| crop.cover == PLOUGH && lay.feeds.get(*c).is_some_and(|x| *x > 0.0))
        .map(|(c, crop)| (lay.crop_at(i, c).0[0] as f32 / 255.0 * good * lay.feeds[c] * crop.yields / crop.hours.iter().sum::<f32>().max(50.0), c as u16))
        .filter(|x| lay.crop_at(i, x.1 as usize).0[0] > 60)
        .collect();
    list.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    list
}

/// How much of a tract's free ground lies under trees.
pub(crate) fn thick(f: &Fields, i: usize) -> f32 {
    let g = &f.ground[i];
    (f.woods[i].ages.iter().sum::<f32>() / (g[WILD] + g[IDLE] + g[WOOD]).max(0.1)).min(1.0)
}
/// Hours that a hectare takes before the first corn is sown on it, and those for its stumps, some
/// years later.
pub fn clears(look: &Look, thick: f32) -> [f32; 2] {
    let [grass, forest, stumps] = [&cost::given::CLEAR_GRASS, &cost::given::CLEAR_FOREST, &cost::given::CLEAR_STUMPS].map(|x| look.given(x) as f32);
    [grass + (forest - grass) * thick, stumps * thick]
}

/// Every year some of the stumps on a tract have rotted far enough to be grubbed out. Whoever holds
/// the ground has the work of it.
pub(crate) fn stumps(f: &mut Fields, look: &Look, i: usize) {
    let due = f.farms[i].stumps / look.given(&cost::given::STUMPS_ROT) as f32;
    if due <= 0.1 { return; }
    f.farms[i].stumps -= due;
    let own = due * f.farms[i].own;
    let Some(tf) = f.towns.get_mut(f.town_of[i] as usize) else { return };
    tf.backlog += due - own;
    tf.small.falls_to(own);
}

/// Whoever goes out to live on a tract that sold nowhere sells in the town he came from.
pub(crate) fn sells_here(f: &mut Fields, look: &Look, i: usize, town: TownId, tray: &mut Tray) {
    if f.town_of[i] != NOWHERE { return; }
    tray.call(crate::choose::moved(i, None, town));
    f.town_of[i] = town.0;
    f.farms[i].sells_since = look.day;
    let r = crate::choose::reach(look, TractId(i as u32));
    f.farms[i].road = r.near.filter(|n| n.0 == town).map_or_else(|| crate::choose::crow(f, look, i, town), |n| Road { tonne: n.1, km: r.km });
}

/// Stakes out so much wild ground of a tract for a holding: most of it for the spade, some grass
/// for a cow. It is theirs, and a field when they have broken it ([`crate::breaks`]).
fn settle(f: &mut Fields, look: &Look, i: usize, by: GroupId, town: TownId, ha: f32, tray: &mut Tray) {
    let each = clears(look, thick(f, i))[0];
    sells_here(f, look, i, town, tray);
    let grass = grass_of_a_claim(&f.lay, i);
    crate::breaks::stake(f, i, PLOUGH, ha * (1.0 - grass), each);
    crate::breaks::stake(f, i, PASTURE, ha * grass, each);
    let s = &mut f.towns[town.index()].small;
    s.takes[1] += ha;
    s.row(by).claims += ha;
}

/// What a family sows where nothing would pay for its way to market: what feeds it best, three or
/// four kinds of it so that no one bad summer takes everything.
pub(crate) fn eats_first(f: &Fields, i: usize) -> [(u16, f32); FIELDS_KEPT] {
    let mut plan = [(NONE, 0.0); FIELDS_KEPT];
    for (n, (_, c)) in best_food(&f.lay, i).into_iter().take(FIELDS_KEPT).enumerate() { plan[n] = (c, [0.3, 0.2, 0.12, 0.08][n]); }
    plan
}

/// The part of all the ploughland of a tract that the families who hold so much of it have to sow for their own table, when theirs has to feed
/// so many million kilocalories a hectare.
fn bread(f: &Fields, i: usize, own: f32, eats: f32, list: &[(f32, u16)]) -> f32 {
    let Some(&(_, best)) = list.first().filter(|_| own > 0.02 && eats > 0.0) else { return 0.0 };
    let crop = &f.lay.crops[best as usize];
    let bears = f.lay.crop_at(i, best as usize).0[0] as f32 / 255.0 * f.lay.feeds[best as usize] * crop.yields * (0.35 + 1.1 * f.lay.place[i].good) * 0.7;
    own * (eats / bears.max(0.05)).min(FED_FROM)
}

/// The part of the ploughland of a tract that can go over to something else without anybody going short of his bread. With all of it at the
/// plough's disposal settlers laid down a sixth of their corn to tea and to grass in the winter before the dearth.
pub(crate) fn to_spare(f: &Fields, i: usize, own: f32, eats: f32) -> f64 { (1.0 - bread(f, i, own, eats, &best_food(&f.lay, i)) / FED_FROM).clamp(0.0, 1.0) as f64 }

/// Sees to it that so much of a tract's plan is food as the families on it eat. Whoever lives from
/// a field sows his bread first and tobacco on what is left: he cannot wait to see what the market
/// will have for him in March.
pub(crate) fn bread_first(f: &Fields, i: usize, own: f32, eats: f32, plan: &mut [(u16, f32); FIELDS_KEPT]) {
    let list = best_food(&f.lay, i);
    let wants = bread(f, i, own, eats, &list);
    if wants <= 0.0 { return; }
    let is_food = |c: u16| c != NONE && f.lay.feeds.get(c as usize).is_some_and(|x| *x > 0.0);
    let has: f32 = plan.iter().filter(|p| is_food(p.0)).map(|p| p.1).sum();
    let sown: f32 = plan.iter().filter(|p| p.0 != NONE).map(|p| p.1).sum();
    let mut lacks = wants - has;
    if lacks <= 0.02 { return; }
    // First ground that would have lain bare, then that of everything else.
    let bare = (FED_FROM - sown).max(0.0).min(lacks);
    let others = sown - has;
    let less = if others > 0.0 { (1.0 - (lacks - bare) / others).max(0.0) } else { 1.0 };
    lacks = bare + others * (1.0 - less);
    for p in plan.iter_mut().filter(|p| p.0 != NONE && !is_food(p.0)) {
        p.1 *= less;
        if p.1 < 0.02 { *p = (NONE, 0.0); }
    }
    // Two kinds of it, so that no one bad summer takes everything.
    let mut kinds: Vec<u16> = plan.iter().map(|p| p.0).filter(|c| is_food(*c)).collect();
    for (_, c) in &list { if kinds.len() < 2 && !kinds.contains(c) { kinds.push(*c); } }
    let each = lacks / kinds.len().max(1) as f32;
    for c in kinds {
        if let Some(p) = plan.iter_mut().find(|p| p.0 == c) { p.1 += each; continue; }
        let at = plan.iter().position(|p| p.0 == NONE).or_else(|| (0..plan.len()).filter(|n| !is_food(plan[*n].0)).min_by(|a, b| plan[*a].1.total_cmp(&plan[*b].1)));
        if let Some(at) = at { plan[at] = (c, each + if plan[at].0 == NONE { 0.0 } else { plan[at].1 }); }
    }
}
/// The most of a field that bears food in a year: the rest has to lie fallow.
pub(crate) const FED_FROM: f32 = 0.7;

/// Million kilocalories in a tonne of each crop, as it can be eaten by whoever grows it: what a kitchen makes of it, and
/// nothing that has to go to a press first.
pub(crate) fn feeds(look: &Look, lay: &Lay) -> Vec<f32> {
    let food = cost::fills_at_home(look.facts);
    lay.crops
        .iter()
        .map(|c| {
            let known = crate::prices::knows(look, TownId(0), &look.facts.crops[c.id].knows);
            let keeps = look.facts.goods[lay.goods[c.gives[0].0 as usize]].spoils_a_day < look.given(&SPOILS_SOON);
            if !known || !keeps { return 0.0; }
            c.gives.iter().map(|(k, n)| food[lay.goods[*k as usize].index()] as f32 * n).sum::<f32>() * (c.leaves_main(c.yields as f64, 1.0) as f32 / c.yields.max(1e-6))
        })
        .collect()
}

// ---------------------------------------------------------------- the board

/// What everybody in a town knows of what comes off the land, with what lies there by tonight's prices.
pub(crate) fn off_land(f: &Fields, night: &board::Night, wares: &Cross<TownId, WareId, board::WareLine>) -> Table<TownId, Vec<board::OffLand>> {
    let a_week = rate::WEEK_IN_YEARS;
    Table::from_vec(f.towns.iter().enumerate().map(|(t, tf)| {
        let line = |good: GoodId| (t < wares.rows()).then(|| &wares[(TownId(t as u32), night.facts.find.good_ware[good])]);
        let mut list: Vec<board::OffLand> = f.lay.goods.iter().zip(&tf.least).zip(&tf.lies).enumerate().filter(|(_, ((_, least), lies))| **least > 0.0 || lies.weeks > 0.0).map(|(k, ((g, least), lies))| {
            // Where nobody uses any there is no telling for how many weeks it is, and there is what lies in the stores.
            let much = if lies.weeks.is_finite() { lies.weeks * tf.goes.get(k).map_or(0.0, |x| x.max(0.0) as f64) * a_week } else { 0.0 };
            let much = much.max(line(*g).map_or(0.0, |l| l.stored.to_f64()));
            board::OffLand { good: *g, least: *least, weeks: lies.weeks as f32, lies: much as f32, until: lies.until as f32, every: lies.every as f32, grows: lies.grows as f32, lacks: lies.lacks as f32 }
        }).collect();
        list.sort_unstable_by_key(|x| x.good);
        list
    }).collect())
}

pub(crate) fn post(f: &Fields, night: &board::Night, mine: &mut board::FieldsPages) {
    mine.holdings.clear();
    *mine.to_farm = Table::from_vec(f.towns.iter().map(crate::takes::to_farm).collect());
    for (t, tf) in f.towns.iter().enumerate().filter(|(_, t)| t.alive) {
        let s = &tf.small;
        let ha = s.holds().max(1e-6);
        let ricks = in_ricks(&f.lay, s);
        // As [`barn`] has them threshed.
        let a_week = (7.0 * 2.0 / night.givens.get(&THRESH_DAYS) as f32).min(1.0) * s.got[THRESHING].clamp(0.0, 1.0);
        let kept: f32 = s.held.iter().map(|h| h.ricks).sum::<f32>().max(1e-6);
        let ground = tf.land_m2() * 10_000.0;
        mine.holdings.extend(s.held.iter().map(|h| {
            let mut work = [(tf.wage, h.breaks); board::HOLD_WORK];
            work[..5].copy_from_slice(&s.work);
            for w in &mut work[..4] { w.1 *= h.ha / ha; }
            work[4].1 *= h.beasts;
            HoldLine { group: h.group, town: TownId(t as u32), ha: h.ha, owned: h.owned, stakes: h.claims, beasts: h.beasts, worth: crate::takes::worth(s, h, ground), work, care: h.care, brings: ByYear::of(h.brings), reaps: s.reaps, due: ricks * h.ricks / kept, threshed: ByWeek::of(ricks * a_week * h.ricks / kept) }
        }));
    }
    mine.board_wages.clear();
    mine.board_wages.extend(f.towns.iter().filter(|t| t.alive).flat_map(|t| t.in_corn.iter().map(|p| (p.deal, p.in_kind as f32))));
    mine.board_wages.sort_by_key(|b| b.0);
    mine.holdings.sort_by_key(|h| h.group);
    mine.holdings.dedup_by_key(|h| h.group);
}

/// Every number of it is one, and nobody holds more than there is.
pub(crate) fn check(t: usize, tf: &TownFarm, out: &mut Vec<String>) {
    let s = &tf.small;
    let sound = s.held.iter().flat_map(|h| [h.ha, h.owned, h.beasts, h.ricks, h.stands, h.care, h.seed, h.clears, h.claims, h.breaks, h.brings]).chain(s.open).chain(s.bin.iter().map(|b| b[0])).chain([s.rough, s.slops, s.owes, s.hour, s.idle, s.over_at, s.fresh, s.given]).chain(s.worth).chain(s.comes.iter().flat_map(|c| [c.1.ha, c.1.owned, c.1.clears])).chain(s.ricks.iter().chain(&s.seed).copied()).chain(s.barn.iter().flatten().copied()).all(|x| x.is_finite() && x >= -0.01) && s.bin.iter().all(|b| b[1].is_finite());
    if !sound { out.push(format!("fields: the families of town {t} hold a number that is none")); }
    if !s.turned.is_finite() { out.push(format!("fields: what town {t}'s families and its great farm owe one another for beasts is no number")); }
    if s.held.windows(2).any(|w| w[0].group >= w[1].group) { out.push(format!("fields: the holdings of town {t} are out of order")); }
    if let Some(h) = s.held.iter().find(|h| h.owned > h.ha * 1.001 + 0.01) { out.push(format!("fields: group {} of town {t} owns {} ha of the {} it holds", h.group.0, h.owned, h.ha)); }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A bin that the beasts have emptied is empty, and not below nought by a rounding.
    #[test]
    fn a_bin_runs_empty() {
        let mut lay = Lay::default();
        lay.corn = vec![(0, 0.9), (1, 0.87), (2, 0.25)];
        let mut s = Small { bin: vec![[554.5, 0.0], [322.1, 0.0], [1939.9, 0.0]], ..Small::default() };
        let parts = [5000.0, 5000.0, 5000.0].map(|wants| s.eats_of_bin(&lay, wants));
        assert!(parts[0] > 0.2 && parts[0] < 1.0 && parts[1..] == [0.0; 2], "{parts:?}");
        assert!(s.bin.iter().all(|b| b[0] == 0.0) && (s.bin[2][1] - 1939.9).abs() < 0.01, "{:?}", s.bin);
    }

    /// When leases run out what nobody holds goes first, and then what is let, and nobody loses a field of his own.
    #[test]
    fn only_leases_run_out() {
        let mut s = Small { open: [3.0, 1.0], ..Small::default() };
        for (group, ha, owned) in [(0, 60.0, 50.0), (1, 40.0, 0.0)] { (s.row(GroupId(group)).ha, s.row(GroupId(group)).owned) = (ha, owned); }
        s.loses(13.0);
        assert_eq!((s.open, s.held[0].ha, s.held[0].owned, s.held[1].ha), ([0.0, 0.0], 58.0, 50.0, 32.0));
        // A street is built over more than is let.
        s.loses(65.0);
        assert_eq!((s.held[0].ha, s.held[0].owned, s.held[1].ha), (25.0, 25.0, 0.0));
    }
}
