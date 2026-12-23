//! A bed that never comes round to its beginning.
//!
//! It lies on a **ground**, a few takes of the same thing that follow each other in an order
//! drawn by lot, each growing out of the last. A second hearing of the same takes, at other
//! places in them, goes to the two ears with opposite sign: so the ground is wide, though
//! it is kept for one ear only. Over it single sounds are **strewn**: a bird sings from its
//! own tree, waits, and sings another take, and nobody keeps time with anybody.
//!
//! What swells and sinks slowly, a gust, a street, does so while it plays and not in the
//! takes, so they can be short and still nobody hears them come round. All of it is one byte a
//! sample in memory, and is laid together while it plays.

use crate::judge;
use crate::tape::{Tape, wander};
use base::Chance;
use kira::Frame;
use kira::info::Info;
use std::f32::consts::FRAC_PI_2;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

/// A single sound as it is kept: sixteen bits a sample, for one ear.
pub struct Wave { pub rate: u32, pub s: Vec<i16> }

impl Wave {
    pub(crate) fn of(tape: &Tape) -> Wave { Wave { rate: tape.rate as u32, s: tape.s.iter().map(|s| (s.clamp(-1.0, 1.0) * 32767.0).round() as i16).collect() } }
    pub fn seconds(&self) -> f32 { self.s.len() as f32 / self.rate as f32 }
    pub fn bytes(&self) -> usize { self.s.len() * 2 }
    pub fn samples(&self) -> Vec<f32> { self.s.iter().map(|s| *s as f32 / 32767.0).collect() }
}

/// A part of a bed as it is kept: one byte a sample, in steps that grow with the swing, as
/// telephones have it. What is lost by that lies 38 decibels under the sound, always, and
/// under a bed nobody finds it.
pub(crate) struct Thin { rate: u32, s: Vec<i8>, full: f32 }

/// How much finer the small steps are than the large ones.
const FINER: f32 = 255.0;

/// What each byte stands for, from -128 on.
static STEPS: std::sync::LazyLock<[f32; 256]> = std::sync::LazyLock::new(|| {
    std::array::from_fn(|i| { let x = (i as f32 - 128.0) / 127.0; x.signum() * ((1.0 + FINER).powf(x.abs()) - 1.0) / FINER })
});

impl Thin {
    pub fn of(tape: &Tape) -> Thin {
        let full = tape.peak().max(1e-6);
        let byte = |s: &f32| { let x = s / full; (x.signum() * (1.0 + FINER * x.abs()).ln() / (1.0 + FINER).ln() * 127.0).round() as i8 };
        Thin { rate: tape.rate as u32, s: tape.s.iter().map(byte).collect(), full }
    }
    fn bytes(&self) -> usize { self.s.len() }

    /// The air between two samples, along the curve through four of them.
    #[inline]
    fn at(&self, at: f64, steps: &[f32; 256]) -> f32 {
        let i = at as usize;
        let f = (at - i as f64) as f32;
        let p = |i: usize| self.s.get(i).map_or(0.0, |s| steps[(i32::from(*s) + 128) as usize]);
        let (a, b, c, d) = (if i == 0 { 0.0 } else { p(i - 1) }, p(i), p(i + 1), p(i + 2));
        let c1 = 0.5 * (c - a);
        let c2 = a - 2.5 * b + 2.0 * c - 0.5 * d;
        let c3 = 0.5 * (d - a) + 1.5 * (b - c);
        (((c3 * f + c2) * f + c1) * f + b) * self.full
    }
}

/// Seconds over which one take of the ground grows out of the last.
pub(crate) const GROWS: f32 = 1.0;
/// As loud as every bed is made, in LUFS, when it plays at its full. The mixing takes it
/// from there.
pub const BED_LOUD: f32 = -21.0;

pub(crate) struct Ground {
    pub takes: Vec<Thin>,
    pub loud: f32,
    /// How much of it is told to the two ears with opposite sign. Nought for what keeps
    /// time, because a second hearing would beat out of step.
    pub wide: f32,
    /// Its takes are alike to the last swing, as a hum is. Two such are twice as loud
    /// together and two noises only one and a half times, so they grow into each other by
    /// another rule.
    pub alike: bool,
    pub sways: Option<Sway>,
}

/// How a ground swells and sinks. All grounds of one bed do it together, so that a gust that
/// is louder can also be higher: the higher part of it is only steeper.
#[derive(Clone, Copy)]
pub(crate) struct Sway {
    /// So many turns a second.
    pub quick: f32,
    /// As loud at its lowest, against 1 at its highest.
    pub least: f32,
    pub steep: f32,
}

impl Ground {
    pub fn alike(mut self) -> Ground { self.alike = true; self }
    pub fn swaying(mut self, quick: f32, least: f32, steep: f32) -> Ground { self.sways = Some(Sway { quick, least, steep }); self }
}

pub(crate) struct Strewn {
    pub takes: Vec<Thin>,
    /// How many there are of it in the view, each at a place of its own.
    pub many: usize,
    /// Seconds from one beginning to the next, for each of them.
    pub every: f32,
    pub loud: [f32; 2],
    /// By how much of its pitch one differs from another.
    pub differ: f32,
}

pub struct Bed { grounds: Vec<Ground>, strewn: Vec<Strewn>, loud: f32, name: Chance }

impl Bed {
    /// Lays everything together and makes it as loud as all the others, by playing it for a
    /// while to nobody.
    pub(crate) fn of(name: Chance, grounds: Vec<Ground>, strewn: Vec<Strewn>) -> Bed {
        let mut bed = Bed { grounds, strewn, loud: 1.0, name };
        const RATE: f32 = 24_000.0;
        let bed_now = Arc::new(bed);
        let (left, right) = tried(&bed_now, 40.0, RATE);
        let is = judge::loudness(&left, RATE).max(judge::loudness(&right, RATE));
        bed = match Arc::try_unwrap(bed_now) { Ok(bed) => bed, Err(_) => unreachable!("nobody else plays it") };
        // A bed of single blows is made a little quieter than the others, so that not every
        // blow is rounded off at the top.
        let top = left.iter().chain(&right).fold(0.0f32, |m, s| m.max(s.abs())).max(1e-6);
        bed.loud = 10f32.powf((BED_LOUD - is) / 20.0).min(1.1 / top);
        bed
    }

    pub fn bytes(&self) -> usize { self.grounds.iter().flat_map(|g| &g.takes).chain(self.strewn.iter().flat_map(|s| &s.takes)).map(Thin::bytes).sum() }
    pub fn takes(&self) -> usize { self.grounds.iter().map(|g| g.takes.len()).chain(self.strewn.iter().map(|s| s.takes.len())).sum() }
}

/// What it sounds like for so many seconds, left and right.
pub fn tried(bed: &Arc<Bed>, seconds: f32, rate: f32) -> (Vec<f32>, Vec<f32>) {
    let (left, right, _) = tried_with_joins(bed, seconds, rate);
    (left, right)
}

/// The same, and where in it one take of a ground has begun or ended.
pub fn tried_with_joins(bed: &Arc<Bed>, seconds: f32, rate: f32) -> (Vec<f32>, Vec<f32>, Vec<usize>) {
    let mut playing = Playing::of(bed.clone(), bed.name.why("tried"));
    let mut block = [Frame::ZERO; 64];
    let mut joins = Vec::new();
    let (mut left, mut right) = (Vec::new(), Vec::new());
    while left.len() < (seconds * rate) as usize {
        let before = playing.joins;
        playing.fill(&mut block, f64::from(1.0 / rate));
        if playing.joins != before { joins.push(left.len() + 32); }
        left.extend(block.iter().map(|f| f.left));
        right.extend(block.iter().map(|f| f.right));
    }
    (left, right, joins)
}

// -------------------------------------------------------------------- while it plays

#[derive(Clone, Copy)]
struct Hearing { take: usize, at: f64, next: Option<(usize, f64)> }

#[derive(Clone, Copy)]
struct Sounding { take: usize, at: f64, step: f64, left: f32, right: f32 }

/// One of those that are strewn: a bird on its branch.
struct Singer {
    of: usize,
    aside: f32,
    near: f32,
    pitch: f64,
    /// Seconds until it is heard again.
    wait: f32,
    last: usize,
    now: [Option<Sounding>; 2],
}

/// A bed on its way through the loudspeaker. Nothing in here asks for memory while it plays.
pub(crate) struct Playing {
    bed: Arc<Bed>,
    luck: Chance,
    drawn: i64,
    hearings: Vec<[Hearing; 2]>,
    singers: Vec<Singer>,
    /// Seconds since it began, and how loud each ground was when the last block ended.
    played: f64,
    swayed: Vec<f32>,
    /// Counts the joins, for whoever looks for clicks.
    joins: u32,
}

impl Playing {
    pub fn of(bed: Arc<Bed>, luck: Chance) -> Playing {
        let mut p = Playing { luck, drawn: 0, hearings: Vec::new(), singers: Vec::new(), played: 0.0, swayed: Vec::new(), joins: 0, bed: bed.clone() };
        for g in &bed.grounds {
            // Each begins somewhere else, so that a town does not sound the same each time
            // one comes to it. What keeps time begins on the beat.
            let first = p.begins(g, g.wide == 0.0);
            let second = p.begins(g, false);
            p.hearings.push([first, second]);
            p.swayed.push(p.sway(g));
        }
        for (of, s) in bed.strewn.iter().enumerate() {
            for n in 0..s.many {
                // They are spread from left to right, and none sits where another does.
                let aside = ((n as f32 + p.unit() as f32) / s.many as f32) * 1.5 - 0.75;
                let near = s.loud[0] + (s.loud[1] - s.loud[0]) * p.unit() as f32;
                let pitch = 1.0 + (p.unit() * 2.0 - 1.0) * f64::from(s.differ);
                let wait = s.every * p.unit() as f32;
                let last = p.lot(s.takes.len());
                p.singers.push(Singer { of, aside, near, pitch, wait, last, now: [None; 2] });
            }
        }
        p
    }

    fn begins(&mut self, g: &Ground, keeps_time: bool) -> Hearing {
        let take = self.lot(g.takes.len());
        let w = &g.takes[take];
        let free = (w.s.len() as f64 - 2.0 * f64::from(GROWS) * f64::from(w.rate)).max(0.0);
        Hearing { take, at: if keeps_time { 0.0 } else { self.unit() * free }, next: None }
    }

    /// How loud a ground is now.
    fn sway(&self, g: &Ground) -> f32 {
        let Some(s) = &g.sways else { return 1.0 };
        let (slow, fast) = (wander(self.luck, "slow", s.quick), wander(self.luck, "fast", s.quick * 4.3));
        let x = 0.72 * slow.at(self.played as f32) + 0.28 * fast.at(self.played as f32);
        s.least + (1.0 - s.least) * x.powf(s.steep)
    }

    fn unit(&mut self) -> f64 { self.drawn += 1; self.luck.nth(self.drawn).unit() }
    fn lot(&mut self, of: usize) -> usize { ((self.unit() * of as f64) as usize).min(of.saturating_sub(1)) }
    /// Another than the last, where there is another.
    fn other(&mut self, of: usize, last: usize) -> usize {
        if of < 2 { return 0; }
        (last + 1 + self.lot(of - 1)) % of
    }

    pub fn fill(&mut self, out: &mut [Frame], dt: f64) {
        out.fill(Frame::ZERO);
        let bed = self.bed.clone();
        let steps = &*STEPS;
        self.played += dt * out.len() as f64;
        for (g, ground) in bed.grounds.iter().enumerate() {
            let was = self.swayed[g];
            self.swayed[g] = self.sway(ground);
            let more = (self.swayed[g] - was) / out.len() as f32;
            let even = ground.loud / (1.0 + ground.wide * ground.wide).sqrt();
            for ear in 0..if ground.wide > 0.0 { 2 } else { 1 } {
                let mut h = self.hearings[g][ear];
                let share = if ear == 0 { [even, even] } else { [even * ground.wide, -even * ground.wide] };
                for (i, frame) in out.iter_mut().enumerate() {
                    let w = &ground.takes[h.take];
                    let step = dt * f64::from(w.rate);
                    let grows = f64::from(GROWS) * f64::from(w.rate);
                    let left = w.s.len() as f64 - h.at;
                    if h.next.is_none() && left <= grows {
                        self.joins += 1;
                        // What was left of the moment is taken over, so that a beat stays a beat.
                        h.next = Some((self.other(ground.takes.len(), h.take), grows - left));
                    }
                    let mut s = w.at(h.at, steps);
                    if let Some((take, at)) = &mut h.next {
                        let t = (*at / grows).min(1.0) as f32;
                        let (go, come) = if ground.alike { (1.0 - t, t) } else { ((t * FRAC_PI_2).cos(), (t * FRAC_PI_2).sin()) };
                        s = s * go + ground.takes[*take].at(*at, steps) * come;
                        *at += step;
                    }
                    h.at += step;
                    if h.at >= w.s.len() as f64 {
                        self.joins += 1;
                        let (take, at) = h.next.unwrap_or((h.take, 0.0));
                        h = Hearing { take, at, next: None };
                    }
                    s *= was + more * i as f32;
                    frame.left += s * share[0];
                    frame.right += s * share[1];
                }
                self.hearings[g][ear] = h;
            }
        }
        for n in 0..self.singers.len() {
            let s = &bed.strewn[self.singers[n].of];
            self.singers[n].wait -= dt as f32 * out.len() as f32;
            if self.singers[n].wait <= 0.0 {
                self.singers[n].wait += s.every * (0.5 + self.unit() as f32);
                if let Some(free) = self.singers[n].now.iter().position(Option::is_none) {
                    let take = self.other(s.takes.len(), self.singers[n].last);
                    let singer = &self.singers[n];
                    let aside = (singer.aside + 1.0) / 2.0;
                    let loud = singer.near * (0.8 + 0.2 * self.luck.nth(self.drawn).why("loud").unit() as f32) * std::f32::consts::SQRT_2;
                    let step = singer.pitch * dt * f64::from(s.takes[take].rate);
                    let new = Sounding { take, at: 0.0, step, left: loud * (1.0 - aside).sqrt(), right: loud * aside.sqrt() };
                    self.singers[n].now[free] = Some(new);
                    self.singers[n].last = take;
                }
            }
            for now in &mut self.singers[n].now {
                let Some(sounding) = now else { continue };
                let w = &s.takes[sounding.take];
                for frame in out.iter_mut() {
                    let x = w.at(sounding.at, steps);
                    sounding.at += sounding.step;
                    frame.left += x * sounding.left;
                    frame.right += x * sounding.right;
                }
                if sounding.at >= w.s.len() as f64 { *now = None; }
            }
        }
        for frame in out.iter_mut() {
            frame.left = eased(frame.left * bed.loud);
            frame.right = eased(frame.right * bed.loud);
        }
    }
}

/// The rare tops that would go over the edge are rounded, and nothing below them is touched.
fn eased(x: f32) -> f32 {
    const FROM: f32 = 0.7;
    if x.abs() <= FROM { x } else { x.signum() * (FROM + (0.97 - FROM) * ((x.abs() - FROM) / (0.97 - FROM)).tanh()) }
}

// -------------------------------------------------------------------- for the loudspeaker

/// The one hand on a playing bed: how loud it is to be, and when it is to end.
#[derive(Default)]
pub(crate) struct Dial { loud: AtomicU32, over: AtomicBool }

impl Dial {
    pub fn turn(&self, swing: f32) { self.loud.store(swing.to_bits(), Ordering::Relaxed); }
    pub fn end(&self) { self.over.store(true, Ordering::Relaxed); }
}

/// A made bed, ready to be played.
pub(crate) struct Laid { pub bed: Arc<Bed>, pub luck: Chance }

impl kira::sound::SoundData for Laid {
    type Error = std::convert::Infallible;
    type Handle = Arc<Dial>;
    fn into_sound(self) -> Result<(Box<dyn kira::sound::Sound>, Arc<Dial>), Self::Error> {
        let dial = Arc::new(Dial::default());
        Ok((Box::new(Heard { playing: Playing::of(self.bed, self.luck), dial: dial.clone(), at: 0.0 }), dial))
    }
}

struct Heard { playing: Playing, dial: Arc<Dial>, at: f32 }

/// Seconds in which a bed goes two thirds of the way to a new loudness.
const GLIDES: f32 = 0.35;

impl Heard {
    fn is_over(&self) -> bool { self.dial.over.load(Ordering::Relaxed) || Arc::strong_count(&self.dial) == 1 }
}

impl kira::sound::Sound for Heard {
    fn process(&mut self, out: &mut [Frame], dt: f64, _: &Info) {
        let over = self.is_over();
        let to = if over { 0.0 } else { f32::from_bits(self.dial.loud.load(Ordering::Relaxed)) };
        let long = dt as f32 * out.len() as f32;
        let next = self.at + (to - self.at) * (1.0 - (-long / if over { 0.02 } else { GLIDES }).exp());
        if self.at < 1e-5 && next < 1e-5 {
            // Silent, and standing still: it costs nothing.
            self.at = if to == 0.0 { 0.0 } else { next };
            out.fill(Frame::ZERO);
            return;
        }
        self.playing.fill(out, dt);
        let n = out.len() as f32;
        for (i, frame) in out.iter_mut().enumerate() { *frame *= self.at + (next - self.at) * (i as f32 + 1.0) / n; }
        self.at = next;
    }

    fn finished(&self) -> bool { self.at < 1e-4 && self.is_over() }
}
