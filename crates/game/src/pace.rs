//! What a year will take on this computer, said before anybody waits for one.
//!
//! What a year costs goes by the people in it, and by how long the country has been lived in: books, works and
//! plans pile up. How it goes with both was measured once ([`A_HEAD`]). How quick this computer is, it says
//! itself: every game that was played has a line for each year with the seconds that a day took (`vitals`). As long
//! as there is none, a short sum that wanders about in the memory as the game does is done here and there, and the two
//! are held against each other ([`quickness`]).
//!
//! No rule of a game knows of this. It is for the page on which one begins, where somebody chooses between a
//! country that is quick and one that is large.

use crate::inside::now;
use crate::{KeptGame, vitals};
use base::*;
use board::{Beginning, Start};

/// Seconds of one thread that a year asked for each head, by the years that a country had been lived in. Measured on
/// 28 December 2026 with the program of that day: planets 2, 3, 5 and 7, 170 by 238 km, and Stella's country of 1854.
const A_HEAD: [(f64, f64); 5] = [(0.0, 0.00023), (2.0, 0.00031), (5.0, 0.00036), (10.0, 0.00041), (100.0, 0.00072)];
/// So many times as many people live in a country after a hundred years. Her country had four times as many, a small one twice as many after fifty.
const IN_A_CENTURY: f64 = 3.0;
/// Of a day's work, the part that waits for one thread. Eight threads that nobody disturbs are four and a half times as quick as one.
const ALONE: f64 = 0.11;
/// What the short sum took on the computer on which all this was measured, in seconds.
const SUM_THERE: f64 = 0.0125;

/// People to a square kilometre in an old country as full as England in 1750, and by later first years.
const TO_A_KM2: [(f64, f64); 4] = [(1750.0, 34.0), (1850.0, 45.0), (1950.0, 100.0), (2020.0, 110.0)];
/// Of a half settled region they have so much. The empty half is the poorer one.
const HALF: f64 = 0.53;
/// Who has landed on new land, and how many there are after some years.
const LANDED: f64 = 8_000.0;

/// A year that was lived on this computer.
#[derive(Clone, Copy, Debug)]
struct Lived { people: f64, years: f64, seconds: f64 }

/// How quick this computer is.
#[derive(Clone, Debug)]
pub struct Pace { own: Vec<Lived>, quick: f64, threads: f64 }

/// Between points that were measured, by their logarithms: what grows here grows by shares.
fn between(points: &[(f64, f64)], x: f64) -> f64 {
    let n = points.iter().position(|p| p.0 >= x).unwrap_or(points.len() - 1).max(1);
    let (a, b) = (points[n - 1], points[n]);
    let t = ((x - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
    maths::exp(maths::lerp(maths::ln(a.1), maths::ln(b.1), t))
}

/// About how many people a country begins with.
pub fn people(land_km2: f64, beginning: &Beginning) -> f64 {
    let full = land_km2 * between(&TO_A_KM2, f64::from(beginning.year)) * beginning.full;
    match beginning.start {
        Start::Settled => full,
        Start::HalfSettled => full * HALF,
        Start::NewLand => LANDED.min(full),
    }
}

impl Pace {
    /// Reads what the games that were kept took, and does the sum. Takes a twentieth of a second: for a thread of its own.
    pub fn of(games: &[KeptGame]) -> Pace {
        let own = games
            .iter()
            .flat_map(|g| {
                let years = vitals::days(&g.path.join(vitals::FILE));
                let first = years.first().map_or(0, |y| y.0);
                years.into_iter().map(move |(year, people, day_s)| Lived { people, years: f64::from(year - first), seconds: day_s * f64::from(calendar::DAYS_IN_YEAR) })
            })
            .filter(|l| l.people > 0.0 && l.seconds > 0.0)
            .collect();
        Pace { own, quick: quickness(), threads: crate::inside::Hands::many() as f64 }
    }

    /// Seconds by the clock for a year of so many people, so many years after the first, at the fastest speed.
    pub fn year(&self, people: f64, years: f64) -> f64 {
        let there = |people: f64, years: f64| people * between(&A_HEAD, years) * (ALONE + (1.0 - ALONE) / self.threads) / self.quick;
        // What was lived here says by how much that is wrong. Years of the same age and of as many people say most.
        let (mut sum, mut weight) = (0.0, 0.0);
        for l in &self.own {
            let near = maths::exp(-(l.years - years).abs() / 20.0 - maths::ln(l.people / people.max(1.0)).abs());
            sum += near * maths::ln(l.seconds / there(l.people, l.years));
            weight += near;
        }
        // A handful of years counts for more than the sum.
        there(people, years) * maths::exp(sum / (weight + 0.02))
    }

    /// Seconds for a year of a country that began with so many people so many years before. The first of all is over
    /// before the books are full, so that nobody should go by it.
    pub fn after(&self, began_with: f64, years: i32) -> f64 {
        let years = f64::from(years.max(1));
        self.year(began_with * maths::pow(IN_A_CENTURY, years / 100.0), years)
    }

    /// And for so many years from the first on.
    pub fn years(&self, began_with: f64, many: i32) -> f64 { (0..many).map(|n| self.after(began_with, n)).sum() }

    /// So many years of games were lived here. Without any it goes by the sum alone.
    pub fn lived(&self) -> usize { self.own.len() }
}

/// How quick one thread of this computer is beside one of those on which a year was measured.
fn quickness() -> f64 { (SUM_THERE / (0..5).map(|_| the_sum()).fold(f64::MAX, f64::min)).clamp(0.05, 20.0) }

/// The seconds of a sum that is like a day of the game: many short lists, each looked up in another place of the
/// memory, put in order, and gone through with a root and a logarithm.
fn the_sum() -> f64 {
    let begun = now();
    let lists: Vec<Vec<u64>> = (0..6_000u64).map(|i| (0..40).map(|k| (i * 2_654_435_761 + k * 40_503).wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 20).collect()).collect();
    let (mut at, mut sum) = (0usize, 0.0f64);
    for _ in 0..lists.len() {
        let mut list = lists[at].clone();
        list.sort_unstable();
        sum += list.iter().step_by(4).map(|x| maths::ln(maths::sqrt(*x as f64 + 1.0))).sum::<f64>();
        at = (list[7] % lists.len() as u64) as usize;
    }
    std::hint::black_box(sum);
    begun.elapsed().as_secs_f64()
}
