//! What a year will take on this computer, said before anybody waits for one.
//!
//! What a year costs goes by the people in it, and by how long the country has been lived in: books, works and
//! plans pile up. How it goes with both was measured once ([`A_HEAD`]), in the time that a short sum takes which is
//! parted among threads as a day of the game is ([`the_sum`]). How quick this computer is, it says itself: every
//! game that was played has a line for each year with the seconds that a day took (`vitals`). As long as there is none,
//! the short sum is done here. It feels who else is at work on the computer as well.
//!
//! No rule of a game knows of this. It is for the page on which one begins, where somebody chooses between a
//! country that is quick and one that is large.

use crate::inside::{Hands, now};
use crate::{KeptGame, vitals};
use base::*;
use board::{Beginning, Start};
use rayon::prelude::*;
use std::time::Duration;

/// Short sums to a year for each head, by the years that a country has been lived in. Measured on 28 December
/// 2026: planets 1, 2, 3, 5 and 7, 170 by 238 km, to 1760. After four years a head costs no more from year to year (a
/// small country to 1781), and in Stella's large one of 1854 it cost some third more.
const A_HEAD: [(f64, f64); 4] = [(0.0, 0.015), (1.0, 0.019), (4.0, 0.025), (100.0, 0.0325)];
/// And for the land of a usual region with hardly anybody on it: woods, rivers and weather want their day too.
const THE_LAND: f64 = 750.0;
const ITS_KM2: f64 = 27_000.0;

/// People to a square kilometre of an old country as full as England was in 1750, by its first year. Whoever begins counts by the soil,
/// which is not known here: the usual regions of planets 1 to 12 begin half settled with 14 to 35, and with 22 in the mean. How it grows
/// with the first year was seen on planet 7.
const TO_A_KM2: [(f64, f64); 4] = [(1750.0, 40.0), (1800.0, 48.0), (1850.0, 64.0), (1950.0, 144.0)];
/// So much of them a half settled one has. Its empty half is the poorer one.
const HALF: f64 = 0.55;
/// Who has landed on new land, before anybody else comes.
const LANDED: f64 = 4_000.0;
/// So many times as many live there a hundred years on. Hers, the only one that has lived a century, had four times as many. Small
/// ones go the same way or a little faster (1.8 times as many after 35 years on planet 7, 2.1 after 45 on planet 5), and all
/// four of the usual size had a sixth more after nine years. On new land they were twice to three times as many after thirty.
const IN_A_CENTURY: [f64; 2] = [4.0, 14.0];

/// A country as it begins.
#[derive(Clone, Copy, Debug)]
pub struct Country { pub land_km2: f64, pub people: f64, in_a_century: f64 }

impl Country {
    pub fn begins(land_km2: f64, beginning: &Beginning) -> Country {
        let full = land_km2 * between(&TO_A_KM2, f64::from(beginning.year)) * beginning.full;
        let people = match beginning.start {
            Start::Settled => full,
            Start::HalfSettled => full * HALF,
            Start::NewLand => LANDED.min(full),
        };
        Country { land_km2, people, in_a_century: IN_A_CENTURY[usize::from(beginning.start == Start::NewLand)] }
    }
}

/// A year that was lived on this computer.
#[derive(Clone, Copy, Debug)]
struct Lived { people: f64, years: f64, seconds: f64 }

/// How quick this computer is: what years took on it, or else the seconds of the short sum.
#[derive(Clone, Debug)]
pub struct Pace { own: Vec<Lived>, sum_s: f64 }

/// Between points that were measured, by their logarithms: what grows here grows by shares.
fn between(points: &[(f64, f64)], x: f64) -> f64 {
    let n = points.iter().position(|p| p.0 >= x).unwrap_or(points.len() - 1).max(1);
    let (a, b) = (points[n - 1], points[n]);
    let t = ((x - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
    maths::exp(maths::lerp(maths::ln(a.1), maths::ln(b.1), t))
}

/// Short sums to a year of a country.
fn sums(land_km2: f64, people: f64, years: f64) -> f64 { THE_LAND * land_km2 / ITS_KM2 + people * between(&A_HEAD, years) }

impl Pace {
    /// Reads what the games that were kept took. Where there is none it does the sum, which takes two seconds: for a
    /// thread of its own.
    pub fn of(games: &[KeptGame]) -> Pace {
        let own: Vec<Lived> = games
            .iter()
            .flat_map(|g| {
                let years = vitals::days(&g.path.join(vitals::FILE));
                let first = years.iter().map(|y| y.0).min().unwrap_or(0);
                years.into_iter().map(move |(year, people, day_s)| Lived { people, years: f64::from(year - first), seconds: day_s * f64::from(calendar::DAYS_IN_YEAR) })
            })
            .filter(|l| l.people > 0.0 && l.seconds > 0.0)
            .collect();
        // Where years were lived they alone say how quick it is, and the sum would only be in the way.
        let sum_s = if own.is_empty() { a_sum_here() } else { 1.0 };
        Pace { own, sum_s }
    }

    /// Seconds by the clock for a year of a country that began so many years before, at the fastest speed. The very
    /// first is over before the books are full, and nobody should go by it.
    pub fn after(&self, country: &Country, years: i32) -> f64 {
        let years = f64::from(years.max(1));
        let people = country.people * maths::pow(country.in_a_century, years / 100.0);
        // Of the years that were lived here those of the same age and of as many people say most.
        let (mut sum, mut weight) = (0.0, 0.0);
        for l in &self.own {
            let near = maths::exp(-(l.years - years).abs() / 20.0 - maths::ln(l.people / people.max(1.0)).abs());
            sum += near * maths::ln(l.seconds / sums(ITS_KM2, l.people, l.years));
            weight += near;
        }
        sums(country.land_km2, people, years) * if weight > 0.0 { maths::exp(sum / weight) } else { self.sum_s }
    }

    /// And for so many years from the first on.
    pub fn years(&self, country: &Country, many: i32) -> f64 { (0..many).map(|n| self.after(country, n)).sum() }

    /// So many years of games were lived here. Without any it goes by the sum.
    pub fn lived(&self) -> usize { self.own.len() }
}

/// The seconds of the sum on this computer, with as many threads as a game gets.
fn a_sum_here() -> f64 {
    const ROUNDS: usize = 60;
    let hands = rayon::ThreadPoolBuilder::new().num_threads(Hands::many()).build();
    let lists: Vec<Vec<u64>> = (0..40_000u64).map(|i| (0..40).map(|k| (i * 2_654_435_761 + k * 40_503).wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 20).collect()).collect();
    // While it is done a page opens and a planet is looked at, and others may be at work on the computer: whoever is sent to sleep
    // with a piece in his hands stops all the others. So it is done many times, a few thousandths of a second each, and the
    // quicker tenth of them counts. On a computer that is more than full it still says up to twice too much; but there a year
    // on sixteen threads really takes twice as long as on one, and more.
    let mut took: Vec<f64> = (0..ROUNDS).map(|_| {
        std::thread::sleep(Duration::from_millis(20));
        match &hands { Ok(h) => h.install(|| the_sum(&lists)), Err(_) => the_sum(&lists) }
    }).collect();
    took.sort_unstable_by(f64::total_cmp);
    took[ROUNDS / 10]
}

/// The seconds of a sum that goes like a day: many steps one after another, of which each has a little that one thread
/// does by itself and much that is parted among all, and the next one waits until the last of them is done. What they do is
/// to look up short lists all over the memory, put them in order and go through them. Held against the year 1750 of a small
/// region it told the clock within a tenth on one, four and eight threads, and a quarter too little on sixteen.
fn the_sum(lists: &[Vec<u64>]) -> f64 {
    const STEPS: usize = 8;
    const PIECES: usize = 32;
    const LISTS: usize = 150;
    let begun = now();
    let piece = |from: usize, many: usize| -> f64 {
        let (mut at, mut sum) = (from * 7_919 % lists.len(), 0.0);
        for _ in 0..many {
            let mut list = lists[at].clone();
            list.sort_unstable();
            sum += list.iter().step_by(4).map(|x| maths::ln(maths::sqrt(*x as f64 + 1.0))).sum::<f64>();
            at = (list[7] % lists.len() as u64) as usize;
        }
        sum
    };
    let sum: f64 = (0..STEPS).map(|s| piece(s, LISTS * PIECES / 9) + (0..PIECES).into_par_iter().map(|p| piece(s * PIECES + p, LISTS)).collect::<Vec<_>>().iter().sum::<f64>()).sum();
    std::hint::black_box(sum);
    begun.elapsed().as_secs_f64()
}
