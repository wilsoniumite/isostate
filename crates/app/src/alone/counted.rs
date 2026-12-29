//! What every command here does beside its own business that lives a country for years: it takes each month down in a record, writes one line of counts for
//! each year (`game::vitals`, as a game does that is played), and says at the end what the years came to.
//!
//! The figures that would have shown prices running away, coin lying still and a year that takes six times as long were always there. They
//! stood in the printouts of commands that somebody has to think of, and nobody did for a whole century of the game.

use super::figures::short;
use super::planet::save;
use super::run::sight;
use crate::pace::now;
use base::*;
use board::Happening;
use game::vitals::{self, Counting, LIST, Of, Per, Year};
use record::Record;
use std::path::PathBuf;
use std::time::Instant;
use world::{Pledged, World};

pub(crate) struct Counts {
    pub record: Record,
    counting: Counting,
    /// Seconds that the threads worked for the record: no work of the country.
    aside: f64,
    /// When the last evening was over.
    since: Instant,
    years: Vec<Year>,
    /// Loans on the last evening of each year, by what stands for them.
    pledged: Vec<(i32, [(&'static str, Pledged); 4])>,
    /// Where the lines go, after every year: a life of a hundred years may be broken off.
    file: Option<PathBuf>,
}

impl Counts {
    /// On the evening before the first day.
    pub fn begin(world: &World, file: Option<PathBuf>) -> Counts { Counts { record: Record::default(), counting: Counting::begin(world), aside: 0.0, since: now(), years: Vec::new(), pledged: Vec::new(), file } }

    /// On every evening.
    pub fn evening(&mut self, world: &World, happenings: Vec<Happening>) {
        self.counting.day(self.since.elapsed().as_secs_f64());
        self.month(world, happenings);
        self.since = now();
    }

    fn month(&mut self, world: &World, happenings: Vec<Happening>) {
        self.record.tell(happenings);
        let day = world.today();
        if !day.is_month_end() { return; }
        let before = vitals::worked();
        let seen = sight(world);
        {
            let _step = watch!("a month recorded");
            self.record.take(&seen);
        }
        self.aside += vitals::worked().zip(before).map_or(0.0, |(b, a)| b - a);
        if !day.is_year_end() { return; }
        // Written as the game writes it at the end of each year, for what it weighs.
        let bytes = world.keep_year().len();
        let counted = self.counting.year(world, Some(bytes), std::mem::take(&mut self.aside));
        self.pledged.push((day.year(), world.pledged()));
        self.years.push(Year::of(&self.record, world.facts(), &counted));
        // A line that cannot be written is no reason to stop a country.
        if let Some(Err(why)) = self.file.as_ref().map(|f| save(f, vitals::sheet(&self.years).as_bytes())) { eprintln!("{why}"); }
    }

    /// Says what the years came to.
    pub fn end(&self) {
        came_to(&self.years);
        bare(&self.pledged);
    }
}

/// Of the loans on something that can be taken, those whose debtor does not have it any more.
fn bare(years: &[(i32, [(&'static str, Pledged); 4])]) {
    println!("\nLoans on something, on the last evening of each year, and of those the ones whose debtor does not have it any more, with pounds of both");
    for (year, all) in years {
        println!("  {year}  {}", all.iter().map(|(k, p)| format!("{k} {} ({:.0}), {} without ({:.0})", p.loans, p.owed, p.bare, p.bare_owed)).collect::<Vec<_>>().join("; "));
    }
}

/// The goals of a first century and the guards, from the first year to the last; and what grew most of all that should stay as it is for each head.
fn came_to(years: &[Year]) {
    let [Some(first), Some(last)] = [years.first(), years.last()] else { return };
    println!("\nWhat the years came to, on the last evening of {} and of {}", first.year, last.year);
    for (of, called) in [(Of::Land, "land taken in"), (Of::NewWays, "new ways in use"), (Of::Works, "works"), (Of::OutOfTheFields, "out of the fields"), (Of::Guard, "guards")] {
        let all: Vec<String> = LIST.iter().enumerate().filter(|(i, v)| v.of == of && last.values[*i].is_some_and(|x| x != 0.0)).map(|(i, v)| {
            let [a, b] = [first, last].map(|y| short(y.values[i].map(|x| x as f32)));
            if first.year == last.year { format!("{} {b}", v.key) } else { format!("{} {a} to {b}", v.key) }
        }).collect();
        println!("  {called:<18} {}{}", all.join(", "), if of == Of::Guard && !last.dearest.is_empty() { format!(" ({})", last.dearest) } else { String::new() });
    }
    let grew = vitals::grew(years);
    if grew.is_empty() { return; }
    println!("\nWhat grew most of all that should stay as it is for each head, or for each family, works, firm, site and town. A mark: by more than half within ten years");
    for g in grew.iter().take(5) {
        let (many, per) = match g.what.per { Per::Itself => (1.0, ""), Per::Head => (1000.0, " for a thousand heads"), Per::Living => (1.0, " for each") };
        let [a, b] = g.each.map(|x| short(Some((x * many) as f32)));
        println!("  {} {:<18} {:>5.2} times, {a} to {b}{per}, {} to {}", if g.fast { "!" } else { " " }, g.what.key, g.times(), g.years[0], g.years[1]);
    }
}
