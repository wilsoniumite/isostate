//! A film of a town: the same walk round it through the years, with one picture for each. The eye
//! begins where the player stands, comes slowly nearer and goes a third of the way round, so that
//! every film of one place is the same walk, whatever became of the place. All pictures have the light
//! and the season of one summer day: what changes in the film is what people changed.
//!
//! The pictures are kept as files, with a page beside them that plays them and says of each which
//! year it is and how many people lived there.

use crate::doing::safe;
use crate::running::Running;
use base::*;
use board::Thing;
use game::Order;
use record::{At, Figure};
use scene::Eye;
use std::path::{Path, PathBuf};
use ui::Words;

pub(crate) struct Film {
    folder: PathBuf,
    name: String,
    /// The last evening of each year. They are kept, so none has to be lived again.
    days: Vec<Day>,
    /// The one of them that comes next.
    next: usize,
    /// The year of each picture that is taken, and how many lived in the town.
    taken: Vec<(i32, Option<f32>)>,
    waited: u32,
    from: Eye,
    town: Option<(TownId, String)>,
    /// How everything stood before, to put it back.
    back_to: Option<Day>,
    season: Option<f32>,
}

/// How far round the eye goes, and from how far to how near beside where it stood.
const ROUND: f32 = 2.1;
const FAR: [f64; 2] = [1.3, 0.85];
/// The size of the pictures, and looks to wait for one before it is passed over.
const SIZE: [u32; 2] = [1280, 720];
const AT_MOST: u32 = 1500;

/// The middle of the driest of the five warmest months of a place, as a share of the year. Its light
/// lies over all of the film.
fn summer(run: &Running, at: [f64; 2]) -> f32 {
    let usual = 0.45;
    let Some(sight) = &run.sight else { return usual };
    let Some(t) = sight.land.tract_at(Spot::from_m(at[0], at[1])).and_then(|t| sight.land.tracts.get(t)) else { return usual };
    let mut months: Vec<usize> = (0..12).collect();
    months.sort_by(|a, b| t.warmth_c[*b].total_cmp(&t.warmth_c[*a]));
    months[..5].iter().min_by(|a, b| t.rain_mm[**a].total_cmp(&t.rain_mm[**b])).map_or(usual, |m| (*m as f32 + 0.5) / 12.0)
}

impl Film {
    pub fn begin(run: &mut Running, folder: &Path) -> Option<Film> {
        let (first, last) = (run.read.as_ref()?.record.first()?, run.standing.day);
        let days: Vec<Day> = (first.year()..=last.year()).map(|y| Day::of(y, Month(11), 31).min(last)).collect();
        let town = run.town().or_else(|| crate::naming::nearest_town(run.sight.as_ref()?, Spot::from_m(run.camera.now.at[0], run.camera.now.at[1])));
        let town = town.and_then(|t| Some((t, run.sight.as_ref()?.board.towns.get(t)?.name.clone())));
        let of = town.as_ref().map_or(run.game.name.clone(), |t| t.1.clone());
        let name = safe(&format!("{of} {}-{}", first.year(), last.year()));
        if run.playing() { run.order(Order::Pause); }
        // Over the town that is chosen, from as far as somebody stands now.
        let mut from = Eye { tip: run.camera.tip, ..run.camera.now };
        if let Some(Thing::Town(t)) = run.choice.place
            && let Some((at, _)) = run.place_of(Thing::Town(t))
        {
            let (x, y) = at.m();
            from.at = [x, y];
        }
        let film = Film { folder: folder.join("pictures").join(&name), name, days, next: 0, taken: Vec::new(), waited: 0, from, town, back_to: run.standing.looking_at, season: run.season };
        run.season = Some(summer(run, from.at));
        Some(film)
    }

    pub fn so_far(&self) -> (usize, usize) { (self.next, self.days.len()) }

    /// Where the eye stands for one of the pictures.
    fn eye(&self, n: usize) -> Eye {
        let t = n as f64 / (self.days.len().max(2) - 1) as f64;
        // It sets out slowly and arrives slowly.
        let t = t * t * (3.0 - 2.0 * t);
        Eye { turn: self.from.turn + ROUND * (t as f32 - 0.5), far: self.from.far * (FAR[0] + (FAR[1] - FAR[0]) * t), ..self.from }
    }

    /// Puts everything back as it stood, and writes the page if there is anything to play.
    pub fn end(self, run: &mut Running, words: &Words) {
        run.look_at(self.back_to);
        run.season = self.season;
        run.camera.set(self.from);
        if !self.taken.is_empty() { let _ = std::fs::write(self.folder.join("film.html"), self.page(words)); }
    }

    fn page(&self, words: &Words) -> String {
        let clean = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;");
        let of = self.town.as_ref().map_or(self.name.as_str(), |t| t.1.as_str());
        let frames: Vec<String> = self.taken.iter().map(|(y, n)| format!("[{y},\"{}\"]", n.map_or(String::new(), |n| clean(&words.number(f64::from(n), Unit::Count))))).collect();
        FILM.replace("{name}", &clean(of)).replace("{people}", &clean(words.get("term.people"))).replace("{play}", &clean(words.get("time.play"))).replace("{pause}", &clean(words.get("time.pause"))).replace("{frames}", &frames.join(","))
    }
}

/// Takes the next picture once its year is on show. True while there are more to come.
pub(crate) fn next(film: &mut Option<Film>, run: &mut Running, words: &Words, shoot: &mut dyn FnMut(&Running, u32, u32) -> Vec<u8>) -> bool {
    let Some(f) = film else { return false };
    let Some(day) = f.days.get(f.next).copied() else {
        if let Some(f) = film.take() { f.end(run, words); }
        return true;
    };
    run.look_at(Some(day).filter(|d| *d < run.standing.day));
    run.camera.set(f.eye(f.next));
    f.waited += 1;
    if (run.day() - day).abs() > 31 {
        // A year that cannot be had is left out. A picture of another one would stand under its number.
        if f.waited >= AT_MOST { (f.next, f.waited) = (f.next + 1, 0); }
        return true;
    }
    // The land of that year has to stand there, as fine as it is seen from here. Nobody does anything
    // else meanwhile, so all of it is laid at once and not a few patches with each picture.
    if let Some(sight) = run.sight.clone() {
        let when = run.when();
        run.camera.now.tip = run.camera.now.tip.max(run.stage.least_tip(&sight, &run.camera.now));
        run.stage.look(&sight, &run.camera.now, when);
        run.stage.finish();
    }
    let _ = std::fs::create_dir_all(&f.folder);
    let _ = std::fs::write(f.folder.join(format!("{}.png", day.year())), shoot(run, SIZE[0], SIZE[1]));
    let people = f.town.as_ref().and_then(|t| Figure::of("people", At::Town(t.0))).and_then(|x| run.read.as_ref()?.record.value(x, day));
    f.taken.push((day.year(), people));
    (f.next, f.waited) = (f.next + 1, 0);
    true
}

/// The page that plays the pictures: a year in a quarter of a second, a slider to pull, and nothing
/// that has to be fetched from anywhere.
const FILM: &str = r#"<!doctype html><meta charset="utf-8"><title>{name}</title>
<style>body{background:#fbf7eb;color:#3e362b;font:18px sans-serif;margin:24px auto;max-width:1100px}img{width:100%;border-radius:8px;display:block}h1{font-size:28px;margin:0 0 12px}.row{display:flex;gap:16px;align-items:center;margin-top:12px}input{flex:1;accent-color:#24406e}button{font:inherit;padding:6px 16px;border:0;border-radius:6px;background:#efe4cd;color:inherit}#year{font-size:28px;min-width:3em}</style>
<h1>{name}</h1><img id="p" alt=""><div class="row"><button id="b"></button><span id="year"></span><input id="s" type="range" min="0" value="0"><span id="n"></span></div>
<script>const f=[{frames}],p=document.getElementById("p"),s=document.getElementById("s"),b=document.getElementById("b");let i=0,on=true;s.max=f.length-1;
f.forEach(x=>{const k=new Image();k.src=x[0]+".png"});
function show(n){i=n;s.value=n;p.src=f[n][0]+".png";document.getElementById("year").textContent=f[n][0];document.getElementById("n").textContent=f[n][1]?"{people} "+f[n][1]:""}
function mark(){b.textContent=on?"{pause}":"{play}"}
b.onclick=()=>{on=!on;if(on&&i==f.length-1)show(0);mark()};s.oninput=()=>{on=false;mark();show(+s.value)};
setInterval(()=>{if(!on)return;if(i<f.length-1)show(i+1);else{on=false;mark()}},250);show(0);mark();</script>
"#;
