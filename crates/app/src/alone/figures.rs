//! Which figures a run prints, and the sheet it writes them on: one row a year, one column
//! a figure, readable by a person, by a spreadsheet and by `iso-run compare`.

use super::Command;
use super::names::{unknown, ware};
use super::setup::work_out;
use base::*;
use board::Board;
use facts::Catalogue;
use record::{At, Figure, MeasureId, Over, Record, measures};
use std::path::Path;

pub(crate) const FIGURES: Command = Command {
    name: "figures",
    short: "lists every figure that a run can print",
    help: "
iso-run figures: every figure that is remembered and can be asked for with `run --figure`.

  iso-run figures            all figures
  iso-run figures --wares    all goods, trades, rooms, grounds and loans, for `price:wheat`

A figure is written NAME, NAME:OF or NAME:OF@TOWN:
  real_wage                  the region
  real_wage@Blackford        one town
  price:wheat                a ware, in the whole region
  price:wheat@Blackford      a ware in one town
  towns_that_know:rotary_engine
",
    run: |args| {
        let wares = args.flag("wares");
        if wares {
            let facts = work_out(args)?.catalogue;
            args.done()?;
            for id in facts.wares.ids() { println!("{}", super::names::ware_name(&facts, id)); }
            return Ok(());
        }
        args.done()?;
        for m in measures() { println!("{:<22} {:<12} {:?}", m.key, format!("{:?}", m.over), m.unit); }
        Ok(())
    },
};

/// What a run prints when nothing else was asked for: people, bread, work, ways of living.
pub(crate) const USUAL: [&str; 14] = [
    "all_people", "births", "deaths", "hungry", "lives_to", "real_wage", "without_work_share", "output", "works_count", "building_bill", "ideas_anywhere", "schooled", "treasury", "lent",
];

/// One column.
#[derive(Clone, Debug)]
pub(crate) struct Column { pub text: String, measure: MeasureId, of: Option<Of>, town: Option<String> }

#[derive(Clone, Copy, Debug)]
enum Of { Ware(WareId), Idea(IdeaId) }

impl Column {
    pub fn read(text: &str, facts: &Catalogue) -> Result<Column, String> {
        let (rest, town) = match text.split_once('@') {
            Some((rest, town)) => (rest, Some(town.to_string())),
            None => (text, None),
        };
        let (key, of) = match rest.split_once(':') {
            Some((key, of)) => (key, Some(of)),
            None => (rest, None),
        };
        let measure = MeasureId::of(key).ok_or_else(|| unknown("figure", key, measures().iter().map(|m| m.key.to_string())))?;
        let of = match (measure.measure().over, of) {
            (Over::Wares | Over::TownWares | Over::Pairs, Some(of)) => Some(Of::Ware(ware(facts, of)?)),
            (Over::TownIdeas, Some(of)) => Some(Of::Idea(facts.idea(of).ok_or_else(|| unknown("idea", of, facts.find.idea.keys().cloned()))?)),
            (Over::Wares | Over::TownWares | Over::Pairs, None) => return Err(format!("{key} is a figure of a ware: write {key}:wheat")),
            (Over::TownIdeas, None) => return Err(format!("{key} is a figure of an idea: write {key}:rotary_engine")),
            (_, Some(of)) => return Err(format!("{key} is not a figure of any {of}: write {key}")),
            (_, None) => None,
        };
        Ok(Column { text: text.to_string(), measure, of, town })
    }

    /// A town is looked up each time, because it may not have been founded yet.
    pub fn value(&self, record: &Record, board: &Board, day: Day) -> Option<f32> {
        let town = match &self.town {
            None => None,
            Some(name) => Some(town(board, name)?),
        };
        let at = match (self.of, town) {
            (None, None) => At::Region,
            (None, Some(t)) => At::Town(t),
            (Some(Of::Ware(w)), None) => At::Ware(w),
            (Some(Of::Ware(w)), Some(t)) => At::TownWare(t, w),
            (Some(Of::Idea(i)), None) => At::Idea(i),
            (Some(Of::Idea(i)), Some(t)) => At::TownIdea(t, i),
        };
        record.value(Figure { measure: self.measure, at }, day)
    }
}

/// By its name, without regard to small and large letters; the living one of two.
pub(crate) fn town(board: &Board, name: &str) -> Option<TownId> {
    let same = |t: &board::TownLine| t.name.eq_ignore_ascii_case(name);
    board.towns_alive().find(|(_, t)| same(t)).or_else(|| board.towns.iter().find(|(_, t)| same(t))).map(|(id, _)| id)
}

/// A run on paper.
#[derive(Clone, Debug, Default)]
pub(crate) struct Paper { pub heads: Vec<String>, pub rows: Vec<Row> }

#[derive(Clone, Debug)]
pub(crate) struct Row {
    pub year: i32,
    /// Seconds the year took to live.
    pub seconds: f64,
    pub mark: Option<Marks>,
    pub values: Vec<Option<f32>>,
}

/// Three numbers for one year. Two runs whose exact ones agree are the same to the last bit. Where only what is told agrees they are
/// the same history, kept in another form; where only what is told of towns agrees, works, families or fields are numbered otherwise.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Marks { pub exact: u64, pub told: Option<u64>, pub towns: Option<u64> }

impl Marks {
    /// Of a year, from its last evening. What each figure said in each month is put behind `apart`, for [`Paper::write_told`].
    pub fn of(world: &world::World, record: &Record, year: i32, apart: &mut Vec<(Day, record::Says)>) -> Marks {
        let (mut told, mut towns) = (Key(0), Key(0));
        for month in record.months_of(year) {
            for s in record.says(month) {
                (told, towns) = (told.and(s.all), towns.and(s.towns));
                apart.push((month, s));
            }
        }
        Marks { exact: world.fingerprint(), told: Some(told.0), towns: Some(towns.0) }
    }
}

const MARKS: [&str; 3] = ["fingerprint", "told", "told_of_towns"];

impl Paper {
    pub fn write(&self, path: &Path) -> Result<(), String> {
        let mut text = format!("year,seconds,{}", MARKS.join(","));
        for head in &self.heads {
            text.push(',');
            text.push_str(head);
        }
        text.push('\n');
        for row in &self.rows {
            text.push_str(&format!("{},{:.3}", row.year, row.seconds));
            for m in [row.mark.map(|m| m.exact), row.mark.and_then(|m| m.told), row.mark.and_then(|m| m.towns)] {
                text.push(',');
                if let Some(m) = m { text.push_str(&format!("{m:016x}")); }
            }
            for v in &row.values {
                text.push(',');
                // As short as it can be written and still be the same number again.
                if let Some(v) = v { text.push_str(&v.to_string()); }
            }
            text.push('\n');
        }
        super::planet::save(path, text.as_bytes())
    }

    /// Beside the sheet of a run with marks: what every figure said in every month, as short numbers. From two of these one sees in which month two
    /// histories part and in which figures first (`tools/alike.sh`).
    pub fn write_told(path: &Path, apart: &[(Day, record::Says)]) -> Result<(), String> {
        let mut text = String::from("month,figure,all,of_towns\n");
        for (month, s) in apart { text.push_str(&format!("{}-{:02},{},{:08x},{:08x}\n", month.year(), month.month().0 + 1, s.what, s.all as u32, s.towns as u32)); }
        super::planet::save(&path.with_extension("told"), text.as_bytes())
    }

    pub fn read(path: &Path) -> Result<Paper, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let wrong = |line: usize, what: &str| format!("{}, line {}: {what}", path.display(), line + 1);
        let mut lines = text.lines().enumerate();
        let heads: Vec<String> = lines.next().map(|(_, l)| l.split(',').map(str::to_string).collect()).unwrap_or_default();
        if heads.len() < 3 || heads[0] != "year" { return Err(wrong(0, "this was not written by `iso-run run --out`")); }
        // A sheet of an earlier program has one mark and not three.
        let marks = heads[2..].iter().take_while(|h| MARKS.contains(&h.as_str())).count();
        let mut rows = Vec::new();
        for (n, line) in lines.filter(|(_, l)| !l.trim().is_empty()) {
            let cells: Vec<&str> = line.split(',').collect();
            if cells.len() != heads.len() { return Err(wrong(n, "another number of cells than the head has")); }
            rows.push(Row {
                year: cells[0].parse().map_err(|_| wrong(n, "no year"))?,
                seconds: cells[1].parse().map_err(|_| wrong(n, "no seconds"))?,
                mark: {
                    let one = |i: usize| (i < marks && !cells[2 + i].is_empty()).then(|| u64::from_str_radix(cells[2 + i], 16)).transpose().map_err(|_| wrong(n, "no fingerprint"));
                    one(0)?.map(|exact| Ok::<_, String>(Marks { exact, told: one(1)?, towns: one(2)? })).transpose()?
                },
                values: cells[2 + marks..].iter().map(|c| if c.is_empty() { Ok(None) } else { c.parse().map(Some).map_err(|_| wrong(n, "no number")) }).collect::<Result<_, _>>()?,
            });
        }
        Ok(Paper { heads: heads[2 + marks..].to_vec(), rows })
    }
}

/// A number short enough for a column: 12.4k, 3.1M, 0.042.
pub(crate) fn short(v: Option<f32>) -> String {
    let Some(v) = v else { return "·".to_string() };
    let a = v.abs();
    if a >= 1.0e9 { format!("{:.2}G", v / 1.0e9) } else if a >= 1.0e6 { format!("{:.2}M", v / 1.0e6) } else if a >= 1.0e4 { format!("{:.1}k", v / 1.0e3) } else if a >= 100.0 || a == a.trunc() { format!("{v:.0}") } else if a >= 1.0 { format!("{v:.2}") } else { format!("{v:.3}") }
}
