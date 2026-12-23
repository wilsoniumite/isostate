//! A strip of sound being put together, and the few tools all sounds are made with: noise
//! and filters, things that ring when they are struck, breath, notes that slide,
//! throats, and the air between a sound and the ear.
//!
//! Every tool takes its luck by name ([`Chance`]), so a sound comes out the same each time.

use base::Chance;
use std::f32::consts::{PI, TAU};

#[derive(Clone)]
pub(crate) struct Tape {
    /// Samples a second.
    pub rate: f32,
    pub s: Vec<f32>,
}

impl Tape {
    pub fn silent(rate: f32, seconds: f32) -> Tape { Tape { rate, s: vec![0.0; (rate * seconds) as usize] } }

    /// Written from left to right by whoever knows what stands at each second.
    pub fn written(rate: f32, seconds: f32, mut at: impl FnMut(f32) -> f32) -> Tape {
        Tape { rate, s: (0..(rate * seconds) as usize).map(|i| at(i as f32 / rate)).collect() }
    }

    /// White noise, as strong at every pitch.
    pub fn noise(rate: f32, seconds: f32, luck: Chance) -> Tape {
        Tape { rate, s: (0..(rate * seconds) as i64).map(|i| luck.nth(i).unit() as f32 * 2.0 - 1.0).collect() }
    }

    /// Noise that loses three decibels an octave upward, as most noise in nature does.
    pub fn pink(rate: f32, seconds: f32, luck: Chance) -> Tape {
        let mut tape = Tape::noise(rate, seconds, luck);
        // Three leaky sums of different patience (Paul Kellet's figures).
        let mut b = [0.0f32; 3];
        for s in &mut tape.s {
            let w = *s;
            b = [0.997_65 * b[0] + 0.099_046 * w, 0.963 * b[1] + 0.296_516_4 * w, 0.57 * b[2] + 1.052_691_3 * w];
            *s = (b[0] + b[1] + b[2] + 0.1848 * w) * 0.3;
        }
        tape
    }

    pub fn seconds(&self) -> f32 { self.s.len() as f32 / self.rate }

    /// Lays another tape over this one from this second on. What would hang over the end is
    /// cut, unless the tape is told to grow.
    pub fn lay(&mut self, other: &Tape, at: f32, loud: f32) {
        debug_assert_eq!(self.rate, other.rate);
        let from = (at.max(0.0) * self.rate) as usize;
        for (to, s) in self.s.iter_mut().skip(from).zip(&other.s) { *to += s * loud; }
    }

    pub fn lay_and_grow(&mut self, other: &Tape, at: f32, loud: f32) {
        let end = (at.max(0.0) * self.rate) as usize + other.s.len();
        if end > self.s.len() { self.s.resize(end, 0.0); }
        self.lay(other, at, loud);
    }

    pub fn with(mut self, other: &Tape, loud: f32) -> Tape { self.lay(other, 0.0, loud); self }

    pub fn times(mut self, by: f32) -> Tape { self.s.iter_mut().for_each(|s| *s *= by); self }

    /// Louder and quieter as time goes on.
    pub fn shaped(mut self, mut by: impl FnMut(f32) -> f32) -> Tape {
        let rate = self.rate;
        for (i, s) in self.s.iter_mut().enumerate() { *s *= by(i as f32 / rate); }
        self
    }

    /// Comes from nothing and goes to nothing, along half a wave.
    pub fn faded(mut self, come: f32, go: f32) -> Tape {
        let n = self.s.len();
        let edge = |i: usize, of: f32| { let of = of * self.rate; if of < 1.0 || i as f32 >= of { 1.0 } else { 0.5 - 0.5 * (PI * i as f32 / of).cos() } };
        let by: Vec<f32> = (0..n).map(|i| edge(i, come) * edge(n - 1 - i, go)).collect();
        self.s.iter_mut().zip(by).for_each(|(s, b)| *s *= b);
        self
    }

    pub fn grown(mut self, seconds: f32) -> Tape { self.s.resize(self.s.len() + (seconds * self.rate) as usize, 0.0); self }

    pub fn peak(&self) -> f32 { self.s.iter().fold(0.0, |m, s| m.max(s.abs())) }
    pub fn strength(&self) -> f32 { (self.s.iter().map(|s| s * s).sum::<f32>() / self.s.len().max(1) as f32).sqrt() }
    /// So that its greatest swing is this.
    pub fn to_peak(self, peak: f32) -> Tape { let is = self.peak().max(1e-9); self.times(peak / is) }
    /// So that its mean swing is this. For laying noises together in known shares.
    pub fn to_strength(self, strength: f32) -> Tape { let is = self.strength().max(1e-9); self.times(strength / is) }

    /// Rounds the tops off, as anything does that is driven hard: horns, throats, old
    /// loudspeakers. More overtones, no clipping.
    pub fn driven(mut self, hard: f32) -> Tape { self.s.iter_mut().for_each(|s| *s = (*s * hard).tanh() / hard.tanh()); self }

    // ---------------------------------------------------------------- filters

    pub fn low(self, hz: f32) -> Tape { let c = Cut::low(self.rate, hz, 0.707); self.cut(c) }
    pub fn high(self, hz: f32) -> Tape { let c = Cut::high(self.rate, hz, 0.707); self.cut(c) }
    /// Only what lies round a pitch. `narrow` is how many times its width goes into it.
    pub fn band(self, hz: f32, narrow: f32) -> Tape { let c = Cut::band(self.rate, hz, narrow); self.cut(c) }
    /// More or less of what lies round a pitch, in decibels.
    pub fn bump(self, hz: f32, narrow: f32, db: f32) -> Tape { let c = Cut::bump(self.rate, hz, narrow, db); self.cut(c) }
    /// Loses six decibels an octave above this pitch: a gentle dullness.
    pub fn dull(mut self, hz: f32) -> Tape {
        let k = 1.0 - (-TAU * hz / self.rate).exp();
        let mut y = 0.0;
        for s in &mut self.s { y += k * (*s - y); *s = y; }
        self
    }

    fn cut(mut self, c: Cut) -> Tape {
        let (mut a, mut b) = (0.0f32, 0.0f32);
        for s in &mut self.s {
            let x = *s;
            let y = c.b[0] * x + a;
            a = c.b[1] * x - c.a[0] * y + b;
            b = c.b[2] * x - c.a[1] * y;
            *s = y;
        }
        self
    }

    /// A band that moves: pitch and width by the second. Holds still where a fixed filter
    /// would, and can be swept as fast as one likes (after Andrew Simper).
    pub fn swept(mut self, mut hz: impl FnMut(f32) -> f32, narrow: f32) -> Tape {
        let (mut i1, mut i2) = (0.0f32, 0.0f32);
        let k = 1.0 / narrow;
        let mut g = 0.0;
        for i in 0..self.s.len() {
            // The pitch of a band is not looked up oftener than anybody could hear.
            if i % 16 == 0 { g = (PI * hz(i as f32 / self.rate).clamp(10.0, self.rate * 0.45) / self.rate).tan(); }
            let a1 = 1.0 / (1.0 + g * (g + k));
            let v3 = self.s[i] - i2;
            let v1 = a1 * i1 + a1 * g * v3;
            let v2 = i2 + g * v1;
            i1 = 2.0 * v1 - i1;
            i2 = 2.0 * v2 - i2;
            self.s[i] = v1 * k;
        }
        self
    }

    // ---------------------------------------------------------------- the air between

    /// Heard from so far off. Air swallows the high notes, by the square of the pitch: at a
    /// hundred metres three decibels are gone at 4,500 hertz. How much quieter it is stands
    /// with whoever lays it down.
    pub fn from_afar(self, metres: f32) -> Tape {
        let hz = (3.0 / (1.44e-6 * (metres / 1000.0).max(0.001))).sqrt();
        if hz > self.rate * 0.42 { self } else { self.low(hz) }
    }

    /// The same for something that has no end of its own: the echo is there, and the tape
    /// stays as long as it was, so that what keeps time still does.
    pub fn under_a_roof(self, long: f32, size: f32, dull: f32, wet: f32) -> Tape {
        let n = self.s.len();
        let mut out = self.echoing(long, size, dull, wet);
        out.s.truncate(n);
        out
    }

    /// What comes back from walls, trees or hills: eight long paths that feed each other.
    /// `long` is how many seconds it takes to die away by sixty decibels, `size` the length
    /// of the longest path in metres, `wet` how loud it is against the sound itself.
    pub fn echoing(self, long: f32, size: f32, dull: f32, wet: f32) -> Tape {
        const PATHS: [f32; 8] = [0.317, 0.389, 0.457, 0.571, 0.643, 0.769, 0.887, 1.0];
        let rate = self.rate;
        let mut out = self.grown(long * 0.8);
        let k = 1.0 - (-TAU * dull / rate).exp();
        let mut paths: Vec<(Vec<f32>, usize, f32, f32)> = PATHS
            .iter()
            .map(|p| {
                let n = ((p * size / 340.0 * rate) as usize).max(8);
                let keep = 10f32.powf(-3.0 * n as f32 / rate / long);
                (vec![0.0; n], 0, keep, 0.0)
            })
            .collect();
        for s in &mut out.s {
            let mut taps = [0.0f32; 8];
            for (tap, (line, at, keep, dulled)) in taps.iter_mut().zip(&mut paths) {
                *dulled += k * (line[*at] - *dulled);
                *tap = *dulled * *keep;
            }
            // Every path hands on to every other, and nothing is won on the way.
            let all: f32 = taps.iter().sum::<f32>() * 0.25;
            let mut back = 0.0;
            for (n, (line, at, _, _)) in paths.iter_mut().enumerate() {
                line[*at] = *s + taps[n] - all;
                *at = (*at + 1) % line.len();
                back += if n % 2 == 0 { taps[n] } else { -taps[n] };
            }
            *s += back * wet * 0.35;
        }
        let long = long.min(out.seconds() * 0.5);
        out.faded(0.0, long * 0.3)
    }
}

/// A filter of the second order (after Robert Bristow-Johnson).
struct Cut { b: [f32; 3], a: [f32; 2] }

impl Cut {
    fn of(b: [f32; 3], a: [f32; 3]) -> Cut { Cut { b: b.map(|b| b / a[0]), a: [a[1] / a[0], a[2] / a[0]] } }
    fn turn(rate: f32, hz: f32, narrow: f32) -> (f32, f32) {
        let w = TAU * hz.clamp(1.0, rate * 0.48) / rate;
        (w.cos(), w.sin() / (2.0 * narrow))
    }
    fn low(rate: f32, hz: f32, narrow: f32) -> Cut {
        let (c, a) = Cut::turn(rate, hz, narrow);
        Cut::of([(1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0], [1.0 + a, -2.0 * c, 1.0 - a])
    }
    fn high(rate: f32, hz: f32, narrow: f32) -> Cut {
        let (c, a) = Cut::turn(rate, hz, narrow);
        Cut::of([(1.0 + c) / 2.0, -1.0 - c, (1.0 + c) / 2.0], [1.0 + a, -2.0 * c, 1.0 - a])
    }
    fn band(rate: f32, hz: f32, narrow: f32) -> Cut {
        let (c, a) = Cut::turn(rate, hz, narrow);
        Cut::of([a, 0.0, -a], [1.0 + a, -2.0 * c, 1.0 - a])
    }
    fn bump(rate: f32, hz: f32, narrow: f32, db: f32) -> Cut {
        let (c, a) = Cut::turn(rate, hz, narrow);
        let up = 10f32.powf(db / 40.0);
        Cut::of([1.0 + a * up, -2.0 * c, 1.0 - a * up], [1.0 + a / up, -2.0 * c, 1.0 - a / up])
    }
}

// -------------------------------------------------------------------- what wanders

/// A line that wanders between 0 and 1 without ever repeating, turning so many times a
/// second: gusts, a crowd that swells, a hand that is not a machine.
#[derive(Clone, Copy)]
pub(crate) struct Wander { pub luck: Chance, pub a_second: f32 }

impl Wander {
    pub fn at(&self, t: f32) -> f32 {
        let x = t * self.a_second;
        let i = x.floor();
        let p = |n: i64| self.luck.nth(i as i64 + n).unit() as f32;
        let (a, b, f) = (p(0), p(1), x - i);
        a + (b - a) * (f * f * (3.0 - 2.0 * f))
    }
}

pub(crate) fn wander(luck: Chance, name: &str, a_second: f32) -> Wander { Wander { luck: luck.why(name), a_second } }

/// From `a` to `b` by the share `t`, in equal steps of the ear.
pub(crate) fn glide(a: f32, b: f32, t: f32) -> f32 { a * (b / a).powf(t.clamp(0.0, 1.0)) }

/// 0 before the first, 1 after the second, and round at both corners.
pub(crate) fn step(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Moments strewn over a stretch of time, on average so many a second.
pub(crate) fn strewn(luck: Chance, seconds: f32, a_second: f32) -> Vec<f32> {
    let mut at = 0.0;
    let mut out = Vec::new();
    for n in 0.. {
        at -= (1.0 - luck.nth(n).unit() as f32).max(1e-6).ln() / a_second.max(1e-3);
        if at >= seconds { break; }
        out.push(at);
    }
    out
}

pub(crate) fn between(luck: Chance, lo: f32, hi: f32) -> f32 { lo + (hi - lo) * luck.unit() as f32 }

// -------------------------------------------------------------------- what is struck

/// One way in which a thing rings: its pitch, the seconds until it has died away by sixty
/// decibels, and how loud it begins.
pub(crate) type Mode = (f32, f32, f32);

/// A thing with these ways of ringing is struck once. `touch` is how many seconds the
/// hammer stays on it: a hard hammer leaves at once and wakes the high notes, a soft one
/// stays and smothers them.
pub(crate) fn struck(rate: f32, modes: &[Mode], touch: f32) -> Tape {
    let long = modes.iter().map(|m| m.1).fold(0.02, f32::max);
    let mut out = Tape::silent(rate, long + touch + 0.01);
    let n = ((touch * rate) as usize).max(2);
    let blow: Vec<f32> = (0..n).map(|i| { let x = (PI * (i as f32 + 0.5) / n as f32).sin(); x * x }).collect();
    let whole: f32 = blow.iter().sum();
    for (hz, ring, loud) in modes {
        if *hz >= rate * 0.46 { continue; }
        let w = TAU * hz / rate;
        let r = 10f32.powf(-3.0 / (ring * rate));
        let (c, d) = (2.0 * r * w.cos(), r * r);
        // It is moved by the blow and not pressed aside for good, so what counts is how the
        // blow changes. Otherwise every tap would have a deep thump under it that is no way in
        // which the thing rings.
        let push = loud * (w * 0.5).cos() / whole;
        let (mut y1, mut y2) = (0.0f32, 0.0f32);
        for (i, s) in out.s.iter_mut().enumerate() {
            let of = |i: usize| blow.get(i).copied().unwrap_or(0.0);
            let x = (of(i) - if i == 0 { 0.0 } else { of(i - 1) }) * push;
            let y = x + c * y1 - d * y2;
            (y2, y1) = (y1, y);
            *s += y;
        }
    }
    out.faded(0.0, 0.008)
}

/// The ways a straight bar rings that lies free, as a dropped pole or a glockenspiel does.
pub(crate) const BAR: [f32; 5] = [1.0, 2.756, 5.404, 8.933, 13.34];
/// A tongue held at one end: a thumb piano, a tooth of a comb.
pub(crate) const TONGUE: [f32; 3] = [1.0, 6.267, 17.55];

/// A bar of this pitch. `ring` is how long its lowest note lasts; the higher ones die the
/// sooner, wood much sooner than iron, and `bright` is how loud each is against the last.
pub(crate) fn bar(ratios: &[f32], hz: f32, ring: f32, hold: f32, bright: f32) -> Vec<Mode> {
    ratios.iter().enumerate().map(|(n, r)| (hz * r, ring * r.powf(-hold), bright.powi(n as i32))).collect()
}

/// Sheet, lump or tool of iron: many notes in no order between two pitches.
pub(crate) fn iron(luck: Chance, lo: f32, hi: f32, many: usize, ring: f32) -> Vec<Mode> {
    (0..many as i64)
        .map(|n| {
            let l = luck.nth(n);
            // One in each stretch, so that none stand together in a heap by luck.
            let hz = glide(lo, hi, (n as f32 + l.nth(1).unit() as f32) / many as f32);
            (hz, ring * between(l.nth(2), 0.4, 1.0) * (lo / hz).powf(0.35), between(l.nth(3), 0.35, 1.0) * (lo / hz).powf(0.25))
        })
        .collect()
}

/// A bubble that comes up in water: it rings at the pitch its size gives it (Minnaert,
/// 3.26 metres a second over its radius), and higher as it nears the air.
pub(crate) fn bubble(out: &mut Tape, at: f32, radius_mm: f32, loud: f32, rising: f32) {
    let r = radius_mm / 1000.0;
    let hz = 3.26 / r;
    if hz > out.rate * 0.42 { return; }
    // Lost to the water as sound and as heat (Kees van den Doel, 2005).
    let fades = 0.13 / r + 0.0072 * r.powf(-1.5);
    let n = (6.0 / fades * out.rate) as usize;
    let from = (at * out.rate) as usize;
    let mut turned = 0.0f32;
    for i in 0..n {
        let Some(s) = out.s.get_mut(from + i) else { break };
        let t = i as f32 / out.rate;
        let come = (t * hz).min(1.0);
        *s += loud * come * (-fades * t).exp() * (TAU * turned).sin();
        turned = (turned + hz * (1.0 + rising * fades * t) / out.rate).fract();
    }
}

// -------------------------------------------------------------------- what sings

/// One note of a bird: when, how long, from which pitch over which to which, and how loud.
#[derive(Clone, Copy)]
pub(crate) struct Note {
    pub at: f32,
    pub long: f32,
    /// At its beginning, its middle and its end.
    pub hz: [f32; 3],
    pub loud: f32,
    /// Shakes so many times a second by this share of its pitch.
    pub shake: (f32, f32),
}

/// Sings notes with a nearly pure tone, as a bird does whose throat passes one pitch at a
/// time. `edge` is the seconds a note takes to come and to go, `over` how loud the octave
/// above is.
pub(crate) fn sung(rate: f32, notes: &[Note], edge: f32, over: f32) -> Tape {
    let end = notes.iter().map(|n| n.at + n.long).fold(0.0, f32::max);
    let mut out = Tape::silent(rate, end + 0.02);
    for note in notes {
        let from = (note.at * rate) as usize;
        let n = (note.long * rate) as usize;
        let edge = edge.min(note.long * 0.45);
        let mut turned = 0.0f32;
        for i in 0..n {
            let t = i as f32 / rate;
            let x = t / note.long;
            let hz = if x < 0.5 { glide(note.hz[0], note.hz[1], x * 2.0) } else { glide(note.hz[1], note.hz[2], x * 2.0 - 1.0) };
            let hz = hz * (1.0 + note.shake.1 * (TAU * note.shake.0 * t).sin());
            turned = (turned + hz / rate).fract();
            let loud = step(0.0, edge, t) * step(0.0, edge, note.long - t) * (0.75 + 0.25 * (PI * x).sin());
            let tone = (TAU * turned).sin() + if hz * 2.0 < rate * 0.45 { over * (2.0 * TAU * turned).sin() } else { 0.0 };
            if let Some(s) = out.s.get_mut(from + i) { *s += note.loud * loud * tone; }
        }
    }
    out
}

/// A note for a list: straight from one pitch to the other.
pub(crate) fn note(at: f32, long: f32, from: f32, to: f32, loud: f32) -> Note { Note { at, long, hz: [from, (from * to).sqrt(), to], loud, shake: (0.0, 0.0) } }

// -------------------------------------------------------------------- what has a throat

/// Something that buzzes behind a pipe that shapes it: a voice, a beast, a horn. The buzz
/// is a run of pulses with every overtone, and `rasp` tears it, from 0 to 1.
pub(crate) fn throat(rate: f32, seconds: f32, mut hz: impl FnMut(f32) -> f32, rasp: f32, luck: Chance) -> Tape {
    let mut turned = 0.0f32;
    let mut round = 0i64;
    let mut torn = 1.0;
    let (torn_loud, torn_long) = (luck.why("torn"), luck.why("long"));
    let mut slip = 1.0;
    Tape::written(rate, seconds, |t| {
        let step = hz(t) * slip / rate;
        turned += step;
        if turned >= 1.0 {
            turned -= 1.0;
            round += 1;
            torn = 1.0 - rasp * torn_loud.nth(round).unit() as f32;
            slip = 1.0 + rasp * 0.35 * (torn_long.nth(round).unit() as f32 - 0.5);
        }
        // A saw with its corner rounded, so that no overtone folds back from above.
        let mut y = 2.0 * turned - 1.0;
        if turned < step { let x = turned / step; y -= x + x - x * x - 1.0; } else if turned > 1.0 - step { let x = (turned - 1.0) / step; y -= x * x + x + x + 1.0; }
        y * torn
    })
}

/// What the pipe lets through: pitch, width and loudness of each resonance.
pub(crate) fn mouth(buzz: &Tape, rooms: &[(f32, f32, f32)]) -> Tape {
    let mut out = Tape::silent(buzz.rate, 0.0);
    out.s.resize(buzz.s.len(), 0.0);
    for (hz, wide, loud) in rooms {
        if *hz < buzz.rate * 0.45 { out.lay(&buzz.clone().band(*hz, hz / wide), 0.0, *loud); }
    }
    out
}
