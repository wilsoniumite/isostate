//! Every sound of the game as a file and as a picture (design page 16, "Sound").
//!
//! Nothing is played. Whoever makes the sounds may not be able to hear them, or sits beside
//! somebody who sleeps, so each is held against figures: how loud it is, how far it swings,
//! whether it begins, ends or joins with a click, and whether it lies at the pitches where
//! its physics put it.

mod paper;

use super::Command;
use super::planet::save;
use crate::carried;
use crate::pace::now;
use base::GoodId;
use paper::Paper;
use scene::Heard;
use sound::bed::{BED_LOUD, tried_with_joins};
use sound::made::{self, EVENT_LOUD, Made, PANEL_LOUD, Recipe};
use sound::{Rehearsal, judge};
use std::path::{Path, PathBuf};

pub(crate) const SOUNDS: Command = Command {
    name: "sounds",
    short: "writes every sound as a wav file and a picture, and judges it by figures",
    help: "
iso-run sounds: makes every sound of the game and writes it down. Nothing is played aloud.

  iso-run sounds --out sounds-out
  iso-run sounds --only bird --no-wavs
  iso-run sounds --views

  --out FOLDER      (default sounds-out). For each sound NAME.wav and NAME.png, and
                    sheets with many of them, sheet_1.png and on
  --only WORD       only the sounds, or the views, with this word in their name
  --seconds N       how long each bed is played for its file and its figures (default 30)
  --no-wavs         pictures and figures only
  --views           in place of single sounds, the whole mix as it would be heard at some
                    typical views, with the same code as in the game: wood, harbour, town

What the figures say, one line for each sound:
  loud      LUFS, as an ear takes it. Beds are made to -21, those of single blows to a little
            less, so that no blow has to be cut off at the top; single sounds to -18
  small     the same out of a small loudspeaker, which gives nothing below 200 hertz
  peak      the highest swing, decibels under the most a file can hold; over 0 it would clip
  from, to  nine tenths of its strength lie between these pitches, hertz
  meant     how much of its strength lies where its physics put it (see its recipe), in 100
  ends      the first three samples and the last thousandth of a second against the peak,
            decibels
  join      the sharpest corner where one take of a bed grows out of another, against the
            corners round about. In noise it is under 6, with things that are struck up to
            30; a cut that clicks has 20 and more in a quiet place
With --views, kB is the made sound that is held in memory, and work how much of one core of
the computer the mixing takes, in 100.
",
    run: |args| {
        let out = PathBuf::from(args.text("out")?.unwrap_or_else(|| "sounds-out".to_string()));
        let only = args.text("only")?.unwrap_or_default();
        let seconds = args.number("seconds", 30.0f32)?.clamp(4.0, 600.0);
        let wavs = !args.flag("no-wavs");
        let views = args.flag("views");
        args.done()?;
        if views { return all_views(&out, &only, seconds, wavs); }
        singly(&out, &only, seconds, wavs)
    },
};

/// The loudspeaker of most computers runs at this.
const RATE: u32 = 48_000;

/// A sound as it is looked at: one ear or two, and marks where something was joined.
struct Look { name: String, about: String, left: Vec<f32>, right: Vec<f32>, rate: u32, marks: Vec<usize>, meant: Option<[f32; 2]> }

struct Figures { loud: f32, small: f32, cuts: Vec<f32>, peak: f32, from: f32, to: f32, meant: f32, ends: f32, join: f32 }

fn singly(out: &Path, only: &str, seconds: f32, wavs: bool) -> Result<(), String> {
    // Whatever the game asks for has to have a recipe, and nothing is made that nobody wants.
    let wanted = sound::every_file();
    let mut wrong: Vec<String> = wanted.iter().filter(|n| made::recipe(n).is_none()).map(|n| format!("{n}: nobody has written how it is made")).collect();
    wrong.extend(made::ALL.iter().filter(|r| !wanted.iter().any(|n| n == r.name)).map(|r| format!("{}: made, and never asked for", r.name)));

    println!("{:<30}{:>6}{:>8}{:>7}{:>7}{:>7}{:>7}{:>7}{:>7}{:>7}{:>7}{:>7}{:>7}", "", "takes", "seconds", "kB", "ms", "loud", "small", "peak", "from", "to", "meant", "ends", "join");
    let (mut bytes, mut longest) = (0, 0.0f64);
    let mut looks = Vec::new();
    for recipe in made::ALL.iter().filter(|r| r.name.contains(only)) {
        let begun = now();
        let Some(made) = made::make(recipe.name) else { continue };
        let took = begun.elapsed().as_secs_f64();
        longest = longest.max(took);
        bytes += made.bytes();
        let (look, takes, long, f) = looked_at(recipe, &made, seconds);
        println!(
            "{:<30}{:>6}{:>8.1}{:>7}{:>7.0}{:>7.1}{:>7.1}{:>7.1}{:>7.0}{:>7.0}{:>7.0}{:>7.0}{:>7.1}",
            recipe.name, takes, long, made.bytes() / 1024, took * 1000.0, f.loud, f.small, f.peak, f.from, f.to, f.meant * 100.0, f.ends, f.join
        );
        wrong.extend(faults(recipe, &made, &f));
        if wavs { write_wavs(out, recipe.name, &made, &look)?; }
        looks.push(look);
    }
    if looks.is_empty() { return Err(format!("no sound has \"{only}\" in its name")); }
    write_pictures(out, &looks, "sheet")?;
    println!("\n{} sounds, {:.1} MB if all of them were kept at once; the slowest took {:.0} ms to make", looks.len(), bytes as f64 / 1e6, longest * 1000.0);
    if wrong.is_empty() { println!("nothing is plainly wrong with them"); } else { println!("\nto be looked at:\n  {}", wrong.join("\n  ")); }
    Ok(())
}

/// What it is and how it measures. A bed is played for a while; the takes of a short sound
/// follow each other with a little silence between.
fn looked_at(recipe: &Recipe, made: &Made, seconds: f32) -> (Look, usize, f32, Figures) {
    match made {
        Made::Bed(bed) => {
            let (left, right, marks) = tried_with_joins(bed, seconds, RATE as f32);
            let mut f = figures(&left, RATE, recipe);
            f.loud = f.loud.max(judge::loudness(&right, RATE as f32));
            f.peak = f.peak.max(judge::decibels(peak(&right)));
            f.join = marks.iter().map(|m| judge::corner(&left, *m, 100)).fold(0.0, f32::max);
            // A bed has no ends: it glides in and out.
            f.ends = f32::NEG_INFINITY;
            let look = Look { name: recipe.name.to_string(), about: said(&f), left, right, rate: RATE, marks, meant: Some(recipe.lies) };
            (look, bed.takes(), seconds, f)
        }
        Made::Short(takes) => {
            let rate = takes.first().map_or(RATE, |t| t.rate);
            let mut all = Vec::new();
            let mut each: Vec<Figures> = Vec::new();
            for take in takes.iter() {
                let s = take.samples();
                let mut f = figures(&s, rate, recipe);
                f.loud = judge::loudest(&s, rate as f32);
                f.small = judge::loudest(&judge::small(&s, rate as f32), rate as f32);
                // A blow is at its height after half a thousandth of a second, and still it begins
                // from nothing: so only the very first samples are looked at.
                f.ends = judge::decibels(peak(&s[..3]).max(peak(&s[s.len() - rate as usize / 1000..])) / peak(&s).max(1e-6));
                each.push(f);
                all.extend(s);
                all.extend(std::iter::repeat_n(0.0, rate as usize / 5));
            }
            let mut f = figures(&all, rate, recipe);
            // The loudest take, and for the ends the worst.
            f.loud = each.iter().map(|f| f.loud).fold(f32::NEG_INFINITY, f32::max);
            f.ends = each.iter().map(|f| f.ends).fold(f32::NEG_INFINITY, f32::max);
            f.join = 0.0;
            f.small = each.iter().map(|f| f.small).fold(f32::NEG_INFINITY, f32::max);
            let quietest = each.iter().map(|f| f.loud).fold(f32::INFINITY, f32::min);
            let about = format!("{}  takes differ by {:.1} dB", said(&f), f.loud - quietest);
            let long = takes.iter().map(|t| t.seconds()).sum::<f32>() / takes.len().max(1) as f32;
            (Look { name: recipe.name.to_string(), about, right: all.clone(), left: all, rate, marks: Vec::new(), meant: Some(recipe.lies) }, takes.len(), long, f)
        }
    }
}

fn figures(s: &[f32], rate: u32, recipe: &Recipe) -> Figures {
    let rate = rate as f32;
    let spread = judge::spread(s, 4096);
    Figures {
        loud: judge::loudness(s, rate),
        small: judge::loudness(&judge::small(s, rate), rate),
        cuts: judge::cuts(s, rate),
        peak: judge::decibels(peak(s)),
        from: judge::below(&spread, rate, 0.05),
        to: judge::below(&spread, rate, 0.95),
        meant: judge::between(&spread, rate, recipe.lies[0], recipe.lies[1]),
        ends: f32::NEG_INFINITY,
        join: 0.0,
    }
}

fn peak(s: &[f32]) -> f32 { s.iter().fold(0.0, |m, s| m.max(s.abs())) }

fn said(f: &Figures) -> String { format!("{:.1} lufs  peak {:.1} db  {:.0} to {:.0} hz  {:.0} of 100 where meant", f.loud, f.peak, f.from, f.to, f.meant * 100.0) }

/// What is plainly wrong with a sound.
fn faults(recipe: &Recipe, made: &Made, f: &Figures) -> Vec<String> {
    let mut out = Vec::new();
    let mut say = |what: String| out.push(format!("{}: {what}", recipe.name));
    if f.peak > -0.2 { say(format!("it reaches {:.1} dB and clips", f.peak)); }
    if f.meant < 0.85 { say(format!("only {:.0} in 100 of it lie between {:.0} and {:.0} Hz, and should: {}", f.meant * 100.0, recipe.lies[0], recipe.lies[1], recipe.why)); }
    let (aim, slack) = match made {
        Made::Bed(_) => (BED_LOUD, 4.0),
        Made::Short(_) if recipe.name.starts_with("screens/") => (PANEL_LOUD - 2.0, 7.0),
        Made::Short(_) => (EVENT_LOUD, 4.5),
    };
    if (f.loud - aim).abs() > slack { say(format!("it is {:.1} LUFS loud where {aim:.0} was meant", f.loud)); }
    if f.loud - f.small > 7.0 { say(format!("a small loudspeaker loses {:.0} dB of it", f.loud - f.small)); }
    if !f.cuts.is_empty() { say(format!("something in it is cut off after {} s", f.cuts.iter().take(6).map(|c| format!("{c:.2}")).collect::<Vec<_>>().join(", "))); }
    if f.ends > -30.0 { say(format!("it begins or ends at {:.0} dB of its peak: a click", f.ends)); }
    out
}

fn write_wavs(out: &Path, name: &str, made: &Made, look: &Look) -> Result<(), String> {
    match made {
        Made::Bed(_) => {
            let both: Vec<f32> = look.left.iter().zip(&look.right).flat_map(|(l, r)| [*l, *r]).collect();
            save_quietly(&out.join(format!("{name}.wav")), &wav(&both, look.rate, 2))
        }
        Made::Short(takes) => {
            for (n, take) in takes.iter().enumerate() { save_quietly(&out.join(format!("{name}_{}.wav", n + 1)), &wav(&take.samples(), take.rate, 1))?; }
            Ok(())
        }
    }
}

fn save_quietly(file: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(folder) = file.parent() { std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?; }
    std::fs::write(file, bytes).map_err(|e| format!("{}: {e}", file.display()))
}

/// Sixteen bits a sample, as every program reads it.
fn wav(samples: &[f32], rate: u32, ears: u16) -> Vec<u8> {
    let long = samples.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + long as usize);
    out.extend(b"RIFF");
    out.extend((36 + long).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(ears.to_le_bytes());
    out.extend(rate.to_le_bytes());
    out.extend((rate * u32::from(ears) * 2).to_le_bytes());
    out.extend((ears * 2).to_le_bytes());
    out.extend(16u16.to_le_bytes());
    out.extend(b"data");
    out.extend(long.to_le_bytes());
    for s in samples { out.extend(((s.clamp(-1.0, 1.0) * 32767.0).round() as i16).to_le_bytes()); }
    out
}

// -------------------------------------------------------------------- pictures

const WIDE: usize = 960;
const HIGH: usize = 300;
/// So many rows of two on a sheet.
const ROWS: usize = 5;

fn write_pictures(out: &Path, looks: &[Look], sheet: &str) -> Result<(), String> {
    for (n, some) in looks.chunks(ROWS * 2).enumerate() {
        let mut paper = Paper::new(WIDE * 2, HIGH * some.len().div_ceil(2));
        for (i, look) in some.iter().enumerate() {
            let mut own = Paper::new(WIDE, HIGH);
            draw(&mut own, look);
            save_quietly(&out.join(format!("{}.png", look.name)), &own.png())?;
            paper.lay(&own, (i % 2) * WIDE, (i / 2) * HIGH);
        }
        save(&out.join(format!("{sheet}_{}.png", n + 1)), &paper.png())?;
    }
    Ok(())
}

/// Between these pitches the pictures run, an octave as high as any other.
const LOWEST: f32 = 40.0;
const HIGHEST: f32 = 16_000.0;

/// Name and figures, the swing against time, and under it how strong each pitch is at each
/// moment. The bar at the left says where its strength is meant to lie.
fn draw(p: &mut Paper, look: &Look) {
    const LEFT: usize = 46;
    const WAVE: [usize; 2] = [30, 88];
    const PITCH: [usize; 2] = [94, 284];
    let wide = WIDE - LEFT - 10;
    p.text(LEFT, 4, &look.name, 2, paper::INK);
    p.text(LEFT + look.name.len() * 12 + 14, 9, &look.about, 1, paper::FAINT);
    let n = look.left.len().max(1);
    let at = |x: usize| x * n / wide;

    let mid = (WAVE[0] + WAVE[1]) / 2;
    let half = (WAVE[1] - WAVE[0]) as f32 / 2.0;
    p.fill(LEFT, WAVE[0], wide, WAVE[1] - WAVE[0], paper::GROUND);
    for m in &look.marks { p.fill(LEFT + (m * wide / n).min(wide - 1), WAVE[0], 1, WAVE[1] - WAVE[0], paper::MARK); }
    for x in 0..wide {
        let some = &look.left[at(x).min(n - 1)..at(x + 1).clamp(at(x) + 1, n)];
        let (lo, hi) = some.iter().fold((0.0f32, 0.0f32), |(lo, hi), s| (lo.min(*s), hi.max(*s)));
        let (top, foot) = (mid as f32 - hi.min(1.0) * half, mid as f32 - lo.max(-1.0) * half);
        p.fill(LEFT + x, top as usize, 1, (foot - top).max(1.0) as usize, paper::WAVE);
    }

    // A window of a twentieth of a second: short enough for a click, long enough to tell a
    // bird from another.
    let size = ((look.rate as f32 * 0.05) as usize).next_power_of_two();
    let high = PITCH[1] - PITCH[0];
    let hz_at = |y: f32| LOWEST * (HIGHEST / LOWEST).powf(1.0 - y / high as f32);
    let each = look.rate as f32 / size as f32;
    for x in 0..wide {
        let from = at(x).saturating_sub(size / 2).min(n.saturating_sub(1));
        let mut both: Vec<f32> = look.left[from..(from + size).min(n)].to_vec();
        for (b, r) in both.iter_mut().zip(&look.right[from..]) { *b = (*b + *r) * 0.5; }
        let pitches = judge::pitches(&both, size);
        for y in 0..high {
            // Whatever lies in this row of dots: at the foot a part of one step, higher up many.
            let (a, b) = (hz_at(y as f32 + 1.0) / each, hz_at(y as f32) / each);
            let strong = if b - a < 1.0 {
                let i = (a + b) / 2.0;
                let of = |i: usize| pitches.get(i).copied().unwrap_or(0.0);
                of(i as usize) * (1.0 - i.fract()) + of(i as usize + 1) * i.fract()
            } else { pitches[(a as usize).min(pitches.len())..(b as usize + 1).min(pitches.len())].iter().fold(0.0f32, |m, s| m.max(*s)) };
            p.dot(LEFT + x, PITCH[0] + y, paper::heat((judge::decibels(strong) + 90.0) / 70.0));
        }
    }
    let y_of = |hz: f32| PITCH[0] + ((1.0 - (hz / LOWEST).ln() / (HIGHEST / LOWEST).ln()) * high as f32).clamp(0.0, high as f32 - 1.0) as usize;
    for (hz, text) in [(100.0, "100"), (300.0, "300"), (1000.0, "1k"), (3000.0, "3k"), (10_000.0, "10k")] {
        p.text(LEFT - 12 - text.len() * 6, y_of(hz) - 3, text, 1, paper::FAINT);
        p.fill(LEFT, y_of(hz), wide, 1, paper::LINE);
    }
    if let Some([lo, hi]) = look.meant { p.fill(LEFT - 7, y_of(hi), 4, (y_of(lo) - y_of(hi)).max(2), paper::MARK); }
    let seconds = n as f32 / look.rate as f32;
    let step = [0.1, 0.2, 0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0].into_iter().find(|s| seconds / s < 14.0).unwrap_or(200.0);
    let mut t = 0.0;
    while t < seconds {
        let x = LEFT + (t / seconds * wide as f32) as usize;
        p.fill(x, PITCH[1], 1, 3, paper::FAINT);
        p.text(x + 3, PITCH[1] + 5, &format!("{}", (t * 10.0).round() / 10.0), 1, paper::FAINT);
        t += step;
    }
}

// -------------------------------------------------------------------- the whole mix

/// A view as the scene would tell it, and what its works make.
struct View { name: &'static str, heard: fn(&mut Heard), works: &'static [(&'static str, f32)] }

static VIEWS: [View; 12] = [
    View { name: "a wood in May from close by", heard: |h| { h.height = 0.1; h.woods = 0.9; h.wind = 0.3; h.season = 0.37; h.year = 1760; }, works: &[] },
    View { name: "fields and hedges in July", heard: |h| { h.height = 0.15; h.woods = 0.2; h.fields = 0.7; h.wind = 0.35; h.season = 0.57; h.year = 1800; }, works: &[] },
    View { name: "a village in winter", heard: |h| { h.height = 0.15; h.woods = 0.3; h.fields = 0.4; h.town = 0.2; h.wind = 0.4; h.season = 0.02; h.year = 1770; }, works: &[] },
    View { name: "a wood without winter", heard: |h| { h.height = 0.1; h.woods = 0.9; h.warm = 1.0; h.wind = 0.2; h.river = 0.3; h.season = 0.4; h.year = 1800; }, works: &[] },
    View { name: "a coast in the rain", heard: |h| { h.height = 0.3; h.sea = 0.6; h.fields = 0.2; h.rain = 0.7; h.wind = 0.7; h.season = 0.8; h.year = 1850; }, works: &[] },
    View { name: "a market town of 1750", heard: |h| { h.height = 0.12; h.town = 0.7; h.fields = 0.2; h.wind = 0.2; h.building = 0.2; h.season = 0.4; h.year = 1750; }, works: &[("cloth", 0.2), ("metal", 0.2), ("press", 0.1)] },
    View { name: "a harbour of 1890", heard: |h| { h.height = 0.2; h.town = 0.5; h.sea = 0.3; h.harbour = 0.9; h.trains = 0.5; h.building = 0.4; h.wind = 0.4; h.season = 0.5; h.year = 1890; }, works: &[("machine", 0.3), ("food", 0.4)] },
    View { name: "a mill town of 1870", heard: |h| { h.height = 0.2; h.town = 0.7; h.trains = 0.4; h.building = 0.3; h.wind = 0.3; h.season = 0.2; h.year = 1870; }, works: &[("cloth", 0.9), ("fuel", 0.4), ("mine", 0.4)] },
    View { name: "a town of 2000", heard: |h| { h.height = 0.2; h.town = 0.8; h.trains = 0.3; h.building = 0.2; h.wind = 0.3; h.season = 0.4; h.year = 2000; }, works: &[("vehicle", 0.4), ("message", 0.3), ("service", 0.8)] },
    View { name: "a quarry of 1900", heard: |h| { h.height = 0.2; h.woods = 0.3; h.fields = 0.3; h.wind = 0.4; h.season = 0.45; h.year = 1900; }, works: &[("stone", 0.9)] },
    View { name: "the whole region", heard: |h| { h.height = 1.0; h.woods = 0.4; h.fields = 0.3; h.town = 0.05; h.sea = 0.2; h.wind = 0.8; h.season = 0.5; h.year = 1900; }, works: &[("metal", 0.1)] },
    View { name: "everything at once", heard: |h| { h.height = 0.0; h.woods = 1.0; h.fields = 1.0; h.town = 1.0; h.sea = 1.0; h.river = 1.0; h.rain = 0.5; h.wind = 1.0; h.harbour = 1.0; h.trains = 1.0; h.building = 1.0; h.season = 0.45; h.year = 1890; }, works: &[("metal", 1.0), ("cloth", 1.0), ("wood", 1.0), ("stone", 1.0), ("chemical", 1.0), ("mine", 1.0)] },
];

fn all_views(out: &Path, only: &str, seconds: f32, wavs: bool) -> Result<(), String> {
    let folder = carried::sounds();
    let mut looks = Vec::new();
    println!("{:<30}{:>7}{:>7}{:>7}{:>7}  the loudest beds", "", "loud", "peak", "kB", "work");
    for view in VIEWS.iter().filter(|v| v.name.contains(only)) {
        let (mut mix, heard) = begun(view, &folder)?;
        // The beds come in over the first seconds; what is measured begins after them.
        mix.hear(&heard, 3.0);
        let begun = now();
        let both = mix.hear(&heard, seconds);
        let work = begun.elapsed().as_secs_f32() / seconds * 100.0;
        let left: Vec<f32> = both.iter().step_by(2).copied().collect();
        let right: Vec<f32> = both.iter().skip(1).step_by(2).copied().collect();
        let (loud, most) = (judge::loudness(&left, Rehearsal::RATE as f32), judge::decibels(peak(&both)));
        let mut beds = mix.playing();
        beds.sort_by(|a, b| b.1.total_cmp(&a.1));
        let beds: Vec<String> = beds.iter().map(|b| format!("{} {:.2}", b.0.split('/').next_back().unwrap_or(&b.0), b.1)).collect();
        println!("{:<30}{:>7.1}{:>7.1}{:>7}{:>7.2}  {}", view.name, loud, most, mix.bytes() / 1024, work, beds.join(", "));
        for line in mix.told() { println!("      {line}"); }
        if wavs { save_quietly(&out.join(format!("{}.wav", view.name)), &wav(&both, Rehearsal::RATE, 2))?; }
        looks.push(Look { name: view.name.to_string(), about: format!("{loud:.1} lufs  peak {most:.1} db"), left, right, rate: Rehearsal::RATE, marks: Vec::new(), meant: None });
    }
    if looks.is_empty() { return Err(format!("no view has \"{only}\" in its name")); }
    write_pictures(out, &looks, "views")?;
    behind(&folder)?;
    seasons(&folder)
}

/// The window goes behind another and comes back.
fn behind(folder: &Path) -> Result<(), String> {
    let mut mix = Rehearsal::new(folder)?;
    let heard = Heard { height: 0.2, woods: 0.8, wind: 0.6, year: 1800, season: 0.4, ..Heard::default() };
    let loud = |s: &[f32]| judge::decibels((s.iter().map(|s| s * s).sum::<f32>() / s.len() as f32).sqrt());
    mix.hear(&heard, 3.0);
    let front = loud(&mix.hear(&heard, 2.0));
    mix.behind(true);
    mix.hear(&heard, 0.5);
    let back = peak(&mix.hear(&heard, 2.0));
    mix.behind(false);
    mix.hear(&heard, 1.0);
    let again = loud(&mix.hear(&heard, 2.0));
    println!("\nthe window behind another: {front:.1} dB before, {} half a second after, {again:.1} dB when it is back", if back == 0.0 { "nothing at all".to_string() } else { format!("{:.1} dB", judge::decibels(back)) });
    Ok(())
}

/// How far the birds of spring rise and sink while the years go by at two speeds.
fn seasons(folder: &Path) -> Result<(), String> {
    for year in [60.0f32, 3.0] {
        let mut mix = Rehearsal::new(folder)?;
        let mut heard = Heard { height: 0.1, woods: 0.9, year: 1800, ..Heard::default() };
        let (mut lo, mut hi) = (f32::INFINITY, 0.0f32);
        let steps = (year.max(12.0) * 2.0) as usize * 4;
        for n in 0..steps {
            let years = n as f32 * 0.25 / year;
            heard.season = years.fract();
            heard.year = 1800 + years as i32;
            mix.hear(&heard, 0.25);
            let level = mix.playing().iter().find(|b| b.0 == "nature/birds_in_spring").map_or(0.0, |b| b.1);
            if n > steps / 2 { (lo, hi) = (lo.min(level), hi.max(level)); }
        }
        println!("a year in {year:.0} s: the birds of spring go from {lo:.2} to {hi:.2}");
    }
    Ok(())
}

/// What is heard at a view of a real region: its shares, its beds, and a file of it.
pub(super) fn at_a_view(heard: &Heard, facts: &facts::Catalogue, file: &Path) -> Result<(), String> {
    let mut mix = Rehearsal::new(&carried::sounds())?;
    mix.trades(crate::trades::by_good(facts));
    let shares = [("height", heard.height), ("woods", heard.woods), ("fields", heard.fields), ("town", heard.town), ("sea", heard.sea), ("river", heard.river), ("rain", heard.rain), ("wind", heard.wind), ("warm", heard.warm), ("harbour", heard.harbour), ("trains", heard.trains), ("building", heard.building), ("season", heard.season)];
    println!("heard: {}", shares.iter().filter(|s| s.1 > 0.0).map(|s| format!("{} {:.2}", s.0, s.1)).collect::<Vec<_>>().join(", "));
    println!("works: {}", heard.works.iter().map(|w| format!("{} {:.2}", facts.goods.get(w.0).map_or("?", |g| &g.name), w.1)).collect::<Vec<_>>().join(", "));
    mix.hear(heard, 3.0);
    let both = mix.hear(heard, 20.0);
    let mut beds = mix.playing();
    beds.sort_by(|a, b| b.1.total_cmp(&a.1));
    let left: Vec<f32> = both.iter().step_by(2).copied().collect();
    println!("beds:  {}", beds.iter().map(|b| format!("{} {:.2}", b.0, b.1)).collect::<Vec<_>>().join(", "));
    println!("       {:.1} LUFS, peak {:.1} dB, {} kB of sound held", judge::loudness(&left, Rehearsal::RATE as f32), judge::decibels(peak(&both)), mix.bytes() / 1024);
    save(file, &wav(&both, Rehearsal::RATE, 2))
}

/// Whether every sound the game asks for has a recipe, and whether the loudest view there can
/// be plays, is heard and does not clip.
pub(super) fn all_at_once() -> Result<String, String> {
    if let Some(name) = sound::every_file().iter().find(|n| made::recipe(n).is_none()) { return Err(format!("nobody has written how {name} is made")); }
    let view = VIEWS.last().ok_or("there is no view")?;
    let (mut mix, heard) = begun(view, Path::new(""))?;
    let both = mix.hear(&heard, 4.0);
    if let Some(line) = mix.told().first() { return Err(line.clone()); }
    let most = peak(&both);
    if !(0.01..1.0).contains(&most) { return Err(format!("the highest swing of all sounds together is {most}")); }
    Ok(format!("{} sounds, {} beds at once, {:.1} dB", made::ALL.len(), mix.playing().len(), judge::decibels(most)))
}

/// A mix that is about to play this view.
fn begun(view: &View, folder: &Path) -> Result<(Rehearsal, Heard), String> {
    let mut mix = Rehearsal::new(folder)?;
    let mut heard = Heard::default();
    (view.heard)(&mut heard);
    mix.trades(view.works.iter().enumerate().map(|(n, w)| (GoodId(n as u32), w.0.to_string())).collect());
    heard.works = view.works.iter().enumerate().map(|(n, w)| (GoodId(n as u32), w.1)).collect();
    Ok((mix, heard))
}
