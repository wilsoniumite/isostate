//! What a metre of a line costs, on the ground, above it and below it.
//!
//! This is where a viaduct, a tunnel and a cutting meet. At every place the line lies so
//! high above or below the ground, and each way of holding it there has its price: earth
//! by the cube, a viaduct by its height, a tunnel by the metre and no matter how deep. The
//! cheapest is taken. So a tunnel comes out where digging down has become dearer than
//! digging through, a viaduct where a bank has, and nobody is told when.

use crate::given::*;
use crate::kinds::{by_locks, goes_on_foot};
use crate::relief::{Look, MARSH, WET};
use crate::{LineAsk, LinePrices};
use base::*;
use facts::{Catalogue, Medium, WayKind};

/// Heights at which a crossing is asked for. Between them the price is read off a straight
/// line, and above the last it grows with the square, as a pier does.
const HIGHS: [f64; 6] = [4.0, 10.0, 20.0, 40.0, 80.0, 150.0];

#[derive(Clone, Copy, Debug)]
pub(crate) struct ByHeight([f64; 6]);

impl ByHeight {
    pub fn at(&self, high_m: f64) -> f64 {
        let h = high_m.max(0.0);
        let last = HIGHS.len() - 1;
        if h >= HIGHS[last] {
            let more = h / HIGHS[last];
            return self.0[last] * more * more;
        }
        let k = HIGHS.partition_point(|x| *x <= h);
        if k == 0 { return self.0[0]; }
        maths::lerp(self.0[k - 1], self.0[k], (h - HIGHS[k - 1]) / (HIGHS[k] - HIGHS[k - 1]))
    }
}

/// Depths at which a tunnel is asked for. Between them the price is read off a straight line,
/// and below the last it goes on as it went before.
const DEEPS: [f64; 8] = [10.0, 50.0, 100.0, 200.0, 300.0, 450.0, 700.0, 1100.0];

#[derive(Clone, Copy, Debug)]
pub(crate) struct ByDepth([f64; 8]);

impl ByDepth {
    pub fn at(&self, deep_m: f64) -> f64 {
        let k = DEEPS.partition_point(|x| *x <= deep_m).clamp(1, DEEPS.len() - 1);
        let t = (deep_m - DEEPS[k - 1]) / (DEEPS[k] - DEEPS[k - 1]);
        maths::lerp(self.0[k - 1], self.0[k], t.max(0.0))
    }
}

/// How the line is held up at a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Held { Earth, Over, Under }

/// A metre of line held by earth, or by something built.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Choices {
    /// Pounds, if nothing dug is of use elsewhere; and cubic metres of bank less those cut.
    pub earth: f64,
    pub net: f64,
    /// Pounds on piers or in a tunnel, whichever such a height allows.
    pub built: f64,
    pub held: Held,
}

/// Earth moved for one metre of line.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Earth {
    /// Cubic metres of loose ground and of rock, and of bank.
    pub soft: f64,
    pub hard: f64,
    pub bank: f64,
    /// Width of ground it takes, and the height of a wall where the hillside is too steep
    /// for a slope to end on it.
    pub wide: f64,
    pub wall: f64,
}

pub(crate) struct Bill<'a> {
    pub kind: &'a WayKind,
    pub ask: &'a LineAsk,
    prices: &'a dyn LinePrices,
    /// Pounds for a metre on the level, and for a cubic metre of rock by its kind.
    pub metre: f64,
    dig: Vec<f64>,
    soft: f64,
    pub soft_rock: RockId,
    /// Pounds for a cubic metre brought from elsewhere for a bank.
    pub fill: f64,
    pub bridge: Option<ByHeight>,
    pub viaduct: Option<ByHeight>,
    pub tunnel: Option<ByDepth>,
    pub lock: Option<f64>,
    pub ferry: Option<f64>,
    /// Can be waded.
    pub ford: bool,
    /// Pounds, over the life of the way, that a metre more of it costs those who use it, and
    /// a metre up or down between its two ends. Half of what passes goes each way.
    pub run: f64,
    pub up: f64,
    /// Climbs by locks.
    pub locks: bool,
    /// Pipes and wires are hung or buried and follow the ground: no earth is moved.
    pub drapes: bool,
    pub wide: f64,
    /// So many metres of that are bought.
    pub buys: f64,
    pub steepest: f64,
    pub tightest: f64,
    leans: f64,
    /// Of a canal: how deep its water stands, and how wide its bed is at the bottom.
    channel: Option<[f64; 2]>,
    /// Draining a square metre of marsh, as cubic metres of digging.
    drain: f64,
}

impl<'a> Bill<'a> {
    pub fn new(all: &'a Catalogue, ask: &'a LineAsk, prices: &'a dyn LinePrices) -> Option<Bill<'a>> {
        let kind = all.way_kinds.get(ask.kind)?;
        let metre = prices.metre(ask.kind);
        if !metre.is_finite() || metre < 0.0 { return None; }
        let usable = |p: f64| (p.is_finite() && p > 0.0).then_some(p);
        let known = |b: Option<BuildId>| b.filter(|b| ask.known.contains(b));
        let by_height = |b: Option<BuildId>| {
            let b = known(b)?;
            let mut out = [0.0; 6];
            for (o, h) in out.iter_mut().zip(HIGHS) { *o = usable(prices.crossing(b, h))?; }
            Some(ByHeight(out))
        };
        let by_depth = |b: Option<BuildId>| {
            let b = known(b)?;
            let mut out = [0.0; 8];
            for (o, deep) in out.iter_mut().zip(DEEPS) { *o = usable(prices.crossing(b, deep))?; }
            Some(ByDepth(out))
        };
        let dig: Vec<f64> = all.rocks.ids().map(|r| usable(prices.dig(r)).unwrap_or(f64::INFINITY)).collect();
        // What lies loose over the rock is dug like the loosest ground there is.
        let soft_rock = all.rocks.iter().min_by(|a, b| a.1.dig_hours_m3.total_cmp(&b.1.dig_hours_m3).then(a.0.cmp(&b.0))).map_or(RockId(0), |r| r.0);
        let soft = dig.get(soft_rock.index()).copied().unwrap_or(f64::INFINITY);
        let fill = usable(prices.fill()).unwrap_or(soft);
        let locks = by_locks(kind);
        Some(Bill {
            kind,
            ask,
            prices,
            metre,
            soft,
            soft_rock,
            dig,
            fill,
            bridge: by_height(kind.bridge),
            viaduct: by_height(kind.viaduct),
            tunnel: by_depth(kind.tunnel),
            // The list of what is known is about bridges and tunnels. Boats on a rope and gates of
            // timber everybody has seen; where they cannot be had they have no price.
            lock: kind.lock.filter(|_| locks).and_then(|b| usable(prices.crossing(b, LOCK_RISE_M.value))),
            ferry: kind.ferry.and_then(|b| usable(prices.crossing(b, 4.0))),
            ford: goes_on_foot(kind),
            run: ask.use_km.max(0.0) / 1000.0,
            up: ask.use_m_up.max(0.0) / 2.0,
            locks,
            drapes: matches!(kind.medium, Medium::Pipe | Medium::Wire),
            wide: kind.wide_m.max(0.5),
            buys: kind.wide_m.max(0.5) * if matches!(kind.medium, Medium::Pipe | Medium::Wire) { WAYLEAVE.value } else { 1.0 },
            // One lock after the other is the steepest a canal can climb.
            steepest: if locks { LOCK_RISE_M.value / FLIGHT_LONG_M.value } else { kind.steepest.max(0.001) },
            tightest: kind.tightest_m.max(0.5),
            leans: land::BATTER.value,
            channel: locks.then(|| [CHANNEL_DEEP_M.value, (kind.wide_m - CHANNEL_EDGE_M.value - 2.0 * land::BATTER.value * CHANNEL_DEEP_M.value).max(1.0)]),
            drain: land::DRAIN_HOURS.value / DIG_HOURS.value,
        })
    }

    pub fn ground(&self, at: Spot) -> Option<f64> { self.prices.ground(at).filter(|p| p.is_finite()).map(|p| p.max(0.0)) }

    /// Metres that earth goes sideways for each metre up. Past the depth that is usual for
    /// such a way it slips unless it lies flatter.
    fn lean(&self, high: f64) -> f64 { self.leans * (high / self.kind.deepest_cut_m.max(1.0)).max(1.0) }

    /// The earth for a metre of line that lies `off` metres above the ground, or below it.
    pub fn earth(&self, off: f64, side: f64, cover: f64) -> Earth {
        let w = self.wide;
        let mut e = Earth { wide: w, ..Earth::default() };
        if self.drapes { return e; }
        if off < 0.0 {
            let deep = -off;
            let rock = (deep - cover).max(0.0);
            let loose = deep - rock;
            let lean = self.lean(deep);
            let foot = w + 2.0 * ROCK_LEANS.value * rock;
            e.hard = rock * (w + ROCK_LEANS.value * rock);
            e.soft = loose * (foot + lean * loose);
            e.wide = foot + 2.0 * lean * loose;
        } else {
            let lean = self.lean(off);
            e.bank = off * (w + lean * off);
            e.wide = w + 2.0 * lean * off;
        }
        if let Some(channel) = self.channel { self.channel_dug(channel, off, cover, &mut e); }
        // Along a hillside the upper half is cut and the lower half filled. Where the slope
        // is nearly as steep as the earth can lie, a wall holds it.
        let across = side * self.leans;
        let bench = w * w * side / (8.0 * (1.0 - across.min(0.8)));
        let into_rock = (w * side / 2.0 - cover).max(0.0) > 0.0;
        if into_rock { e.hard += bench } else { e.soft += bench }
        e.bank += bench;
        if across > 0.8 { e.wall = w * side / 2.0; }
        e
    }

    /// The bed of a canal is dug: `off` is where its water stands. In a cutting all of it lies below what was dug already. Where the
    /// water stands above the ground, the bed is dug as far down as is lacking, and its sides are banks for which that is just what is wanted. So
    /// over level fields a canal lies half in the ground and half between its banks.
    fn channel_dug(&self, [deep, floor]: [f64; 2], off: f64, cover: f64, e: &mut Earth) {
        let holds = |d: f64| d * (floor + self.leans * d);
        let below = (deep - off.max(0.0)).max(0.0);
        let dug = holds(below);
        // What of it lies in rock.
        let over = (-off).max(0.0);
        let hard = if below > 0.0 { 1.0 - ((cover - over) / below).clamp(0.0, 1.0) } else { 0.0 };
        e.soft += dug * (1.0 - hard);
        e.hard += dug * hard;
        // Where a bank was reckoned as one piece the water stands now.
        if off > 0.0 { e.bank = (e.bank - (holds(deep) - dug)).max(0.0); }
    }

    pub fn dig_soft(&self) -> f64 { self.soft }
    pub fn dig(&self, rock: u8) -> f64 { self.dig.get(rock as usize).copied().unwrap_or(self.soft) }

    /// Pounds for that earth, a cubic metre of it being worth so much elsewhere on the line.
    pub fn earth_price(&self, e: &Earth, rock: u8, worth: f64) -> f64 {
        e.soft * self.soft + e.hard * self.dig(rock) + (e.bank - e.soft - e.hard) * worth + self.wall_price(e.wall)
    }

    /// Pounds a metre for a wall so high: twice as high, twice as thick at its foot. Stone
    /// laid is reckoned as rock dug, cut and laid again.
    fn wall_price(&self, high: f64) -> f64 {
        if high <= 0.0 { return 0.0; }
        let rock = self.dig.iter().copied().filter(|d| d.is_finite()).fold(self.soft, f64::max);
        high * (high * 0.4).max(0.5) * rock * 2.0
    }

    /// The two ways of holding a metre of line `off` metres above or below what one sees
    /// there. `land` is what a square metre costs.
    pub fn choices(&self, off: f64, side: f64, look: &Look, land: f64) -> Choices {
        const NO: f64 = f64::INFINITY;
        if self.drapes { return Choices { earth: land * self.buys, net: 0.0, built: NO, held: Held::Over }; }
        // A tunnel needs a roof, and nobody has to be bought out above it.
        let under = |deep: f64| self.tunnel.filter(|_| deep > 0.0).map_or(NO, |t| t.at(deep));
        if look.what & WET != 0 {
            // Over water on piers that go down to the bed, or under the bed.
            let over = look.deep + off.max(CLEAR_M.value);
            let piers = self.bridge.map_or(NO, |b| b.at(over)).min(self.viaduct.map_or(NO, |v| v.at(over)));
            let through = if off < 0.0 { under(-off - look.deep - 6.0) } else { NO };
            let (built, held) = if through < piers { (through, Held::Under) } else { (piers, Held::Over) };
            return Choices { earth: NO, net: 0.0, built, held };
        }
        let e = self.earth(off, side, look.cover);
        let marsh = if look.what & MARSH != 0 { e.wide * self.drain * self.soft } else { 0.0 };
        let earth = self.earth_price(&e, look.rock, 0.0) + e.wide * land + marsh;
        let (built, held) = if off < 0.0 {
            (under(-off - 6.0), Held::Under)
        } else {
            (self.viaduct.filter(|_| off > 2.0).map_or(NO, |v| v.at(off) + self.wide * land / 2.0), Held::Over)
        };
        Choices { earth, net: e.bank - e.soft - e.hard, built, held }
    }

    /// Pounds for a metre by the cheaper of the two, and which that is. `worth` is what a
    /// cubic metre from a cutting saves elsewhere on the line: digging pays for carrying it to
    /// a bank as well, so a bank costs only what has to be brought.
    pub fn metre_at(&self, off: f64, side: f64, look: &Look, land: f64, worth: f64) -> (f64, Held) {
        let c = self.choices(off, side, look, land);
        let earth = c.earth + c.net * worth;
        if c.built < earth { (c.built, c.held) } else { (earth, Held::Earth) }
    }

    /// Pounds to come over a river, and by what. `off` is how high the line lies above the
    /// bank. None where there is no way.
    pub fn over_river(&self, off: f64, wide: f64, deep: f64, wades: bool) -> Option<(f64, Cross)> {
        if self.kind.medium == Medium::Wire { return Some((0.0, Cross::Air)); }
        let mut best: Option<(f64, Cross)> = None;
        let mut take = |cost: f64, by: Cross| {
            if cost.is_finite() && best.is_none_or(|b| cost < b.0) { best = Some((cost, by)); }
        };
        if off < -(deep + 6.0) && self.tunnel.is_some() { return Some((0.0, Cross::Under)); }
        if off.abs() < 3.0 {
            if self.ford && wades { take(self.waits(Cross::Ford, wide), Cross::Ford); }
            if let Some(f) = self.ferry { take(f + self.waits(Cross::Ferry, wide), Cross::Ferry); }
        }
        let long = wide + 2.0 * ABUT_M.value;
        let high = deep + off.max(CLEAR_M.value);
        for b in [self.bridge, self.viaduct].into_iter().flatten() { take(long * b.at(high), Cross::Bridge); }
        best
    }

    /// Of what a river costs, the part that nobody builds: the time of all who will wade it or
    /// wait for the ferry.
    pub fn waits(&self, by: Cross, wide: f64) -> f64 {
        match by {
            Cross::Ford => self.run * FORD_KM.value * 1000.0,
            Cross::Ferry => self.run * (FERRY_KM.value * 1000.0 + wide),
            Cross::Bridge | Cross::Under | Cross::Air => 0.0,
        }
    }

    /// Pounds for so much rise or fall: its locks, if it climbs by them, and its use.
    pub fn climb(&self, rise: f64) -> f64 { self.locked(rise) + self.hauled(rise) }

    /// To build the locks for it.
    pub fn locked(&self, rise: f64) -> f64 {
        let high = rise.abs();
        if !self.locks || high < 0.05 { 0.0 } else { locks_for(high) * self.lock.unwrap_or(f64::INFINITY) }
    }

    /// What it costs all who will go up or down it.
    pub fn hauled(&self, rise: f64) -> f64 {
        let high = rise.abs();
        if !self.locks { return high * self.up; }
        // Each boat is locked up or down, whichever way it goes.
        if high < 0.05 { 0.0 } else { high * self.up * 2.0 }
    }

    /// Pounds that a turn costs those who go round it, however wide it is. A little for
    /// itself keeps a line nobody uses from wavering.
    pub fn turn(&self, radians: f64) -> f64 { radians * (self.up * 2.0 * BEND_M.value + self.run * 5.0 + self.metre * 0.5) }

    /// Pounds for a metre on a ferry, to those who use the way, and for the more boats and crews
    /// that it takes the wider the water is. Where the asker names no use, it counts like a metre
    /// on land: for next to nothing a line would sail about in a bay for as long as there is water.
    pub fn sails(&self) -> f64 { self.boats() + if self.run > 0.0 { self.run } else { self.metre } }
    /// Of that, what has to be bought.
    pub fn boats(&self) -> f64 { self.ferry.unwrap_or(0.0) / FERRY_SERVES_M.value }

    /// The least that a metre can cost, for guessing what is still to come.
    pub fn least(&self, free: bool) -> f64 { self.run + if free { 0.0 } else { self.metre } }
}

pub(crate) fn locks_for(high: f64) -> f64 { (high / LOCK_RISE_M.value).ceil().max(1.0) }

/// How a line comes over a river.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cross { Ford, Ferry, Bridge, Under, Air }
