//! Short sounds, dropped on the beds at measured intervals.
//!
//! Each kind has a clock of its own that runs faster the more there is of the thing in
//! view. When it is round the sound comes, and the next interval is drawn a little longer
//! or shorter, so that nothing ticks. The view can swing from woods to town and back
//! without setting everything off at once.

use crate::mix::between;
use scene::Heard;

struct Kind {
    name: &'static str,
    /// Seconds from one to the next where there is as much of it as can be, and where
    /// there is hardly any.
    often: f32,
    seldom: f32,
    loud: f32,
    /// Up to which height of the camera it is heard.
    up_to: f32,
    much: fn(&Heard) -> f32,
}

const MANY: usize = 10;
static KINDS: [Kind; MANY] = [
    // Hammers come in strokes, so one file holds a few of them.
    Kind { name: "hammer", often: 1.6, seldom: 9.0, loud: 0.5, up_to: 0.45, much: |h| h.building },
    Kind { name: "saw", often: 6.0, seldom: 25.0, loud: 0.35, up_to: 0.35, much: |h| h.building },
    Kind { name: "whistle", often: 14.0, seldom: 60.0, loud: 0.55, up_to: 0.8, much: |h| h.trains * between(h.year, 1825, 1835) },
    Kind { name: "wheels_on_rails", often: 9.0, seldom: 40.0, loud: 0.45, up_to: 0.4, much: |h| h.trains },
    Kind { name: "gulls", often: 5.0, seldom: 30.0, loud: 0.4, up_to: 0.6, much: |h| h.harbour.max(h.sea * 0.5) },
    Kind { name: "ship_horn", often: 25.0, seldom: 90.0, loud: 0.5, up_to: 0.9, much: |h| h.harbour * between(h.year, 1840, 1870) },
    Kind { name: "ship_bell", often: 20.0, seldom: 80.0, loud: 0.35, up_to: 0.5, much: |h| h.harbour * (1.0 - between(h.year, 1880, 1920)) },
    Kind { name: "hooter", often: 45.0, seldom: 150.0, loud: 0.45, up_to: 0.8, much: |h| works(h) * between(h.year, 1840, 1870) * (1.0 - between(h.year, 1965, 1985)) },
    Kind { name: "hooves", often: 7.0, seldom: 35.0, loud: 0.4, up_to: 0.25, much: |h| h.town.max(h.fields * 0.4) * (1.0 - between(h.year, 1905, 1940)) },
    Kind { name: "dog", often: 22.0, seldom: 90.0, loud: 0.3, up_to: 0.25, much: |h| h.town.max(h.fields * 0.5) },
];

/// Two of them never fall together.
const APART: f32 = 0.35;
/// A bell for every year is pleasant while a year takes a minute, and an alarm when it
/// takes three seconds.
const BELL_APART: f32 = 14.0;
const FALL_APART: f32 = 5.0;

pub(crate) struct Due { pub name: &'static str, pub loud: f32, pub aside: f32 }

#[derive(Default)]
pub(crate) struct Events {
    /// How far each clock is round, and how far round is this time.
    clocks: [(f32, f32); MANY],
    drawn: i64,
    since_any: f32,
    since_bell: f32,
    since_fall: f32,
    before: Option<Heard>,
}

impl Events {
    /// From 0 up to but not 1, by the number of the lot.
    pub fn lot(&self, n: i64) -> f32 { (crate::lots().nth(n).unit() as f32).min(0.999_999) }

    fn draw(&mut self) -> f32 {
        self.drawn += 1;
        self.lot(self.drawn ^ 0x3a5)
    }

    pub fn due(&mut self, h: &Heard, seconds: f32) -> Vec<Due> {
        let mut out = Vec::new();
        self.since_any += seconds;
        self.since_bell += seconds;
        self.since_fall += seconds;
        self.turning_points(h, &mut out);
        for i in 0..MANY {
            let kind = &KINDS[i];
            let much = (kind.much)(h).clamp(0.0, 1.0);
            let near = 1.0 - (h.height / kind.up_to).clamp(0.0, 1.0);
            if self.clocks[i].1 == 0.0 {
                // A clock that has never run begins somewhere on its way.
                self.clocks[i] = (self.draw() * 0.8, 0.6 + 0.8 * self.draw());
            }
            if much < 0.02 || near <= 0.0 { continue; }
            // Ten times as many of a thing: the interval goes by the ratio.
            let gap = kind.seldom * (kind.often / kind.seldom).powf(much.sqrt());
            self.clocks[i].0 += seconds / gap;
            if self.clocks[i].0 < self.clocks[i].1 || self.since_any < APART { continue; }
            self.clocks[i] = (0.0, 0.6 + 0.8 * self.draw());
            self.since_any = 0.0;
            let loud = kind.loud * near.sqrt() * (0.7 + 0.3 * self.draw());
            out.push(Due { name: kind.name, loud, aside: self.draw() * 1.2 - 0.6 });
        }
        self.before = Some(h.clone());
        out
    }

    /// What is told by a change: the turn of a year, and a scaffold that has come down.
    fn turning_points(&mut self, h: &Heard, out: &mut Vec<Due>) {
        let Some(before) = &self.before else { return };
        // One year on. A jump is somebody pulling the timeline.
        if h.year == before.year + 1 && self.since_bell > BELL_APART {
            self.since_bell = 0.0;
            out.push(Due { name: "bell_of_the_year", loud: 0.5, aside: 0.0 });
        }
        // Less is being built than a moment ago, while the view stood still: something is
        // finished. If the view moved, it has only gone out of sight.
        let still = (h.height - before.height).abs() < 0.001 && (h.town - before.town).abs() < 0.01 && (h.woods - before.woods).abs() < 0.01 && (h.sea - before.sea).abs() < 0.005;
        if still && before.building - h.building > 0.01 && self.since_fall > FALL_APART {
            self.since_fall = 0.0;
            out.push(Due { name: "scaffold_down", loud: 0.6 * (1.0 - h.height).max(0.2), aside: 0.0 });
        }
    }
}

fn works(h: &Heard) -> f32 { h.works.iter().map(|w| w.1.max(0.0)).sum::<f32>().min(1.0) }

pub(crate) fn names() -> Vec<String> {
    KINDS.iter().map(|k| k.name).chain(["bell_of_the_year", "scaffold_down"]).map(|n| format!("events/{n}")).collect()
}
