//! What is built where it stands, part by part. A part that asks for a property ("sixty
//! square metres of wall") has one way for each material that would do, and one more for
//! each thing it says it can do without. Whoever builds takes what is cheapest to own. A
//! build that goes into another brings its own parts along.

use super::draft::{Draft, add, asked, sooner};
use super::fold::{Folder, UNSAID_YEARS};
use super::hands::{Crew, Hands, add_crew};
use super::told_out;
use facts::{BuildKind, Does, Grows, load, raw};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) struct DraftPart {
    pub name: String,
    pub ways: Vec<Draft>,
    pub shell: bool,
    pub grows: Grows,
    pub years: f64,
}

impl DraftPart {
    /// Years until one way of making it has to be made again. What stands in the weather lasts
    /// as long as its material does (`TREATIES.md`, 40), and no longer than its use lets it,
    /// which is what the facts say of the part: a wall of mud is gone in twenty years, and a
    /// copper kettle burns through long before rain would eat it. A beam is under a roof in a
    /// house and in the rain in a bridge.
    ///
    /// Two ways that take other goods can have two lives (`instead`): each draft brings its own.
    pub fn lasts(&self, way: &Draft, kind: BuildKind) -> f64 {
        let open = matches!(kind, BuildKind::WayPiece | BuildKind::Water);
        sooner(way.in_use, sooner(way.lasts, if open { way.lasts_bare } else { 0.0 }))
    }
}

fn years_of(part: &raw::Part) -> f64 { if part.years > 0.0 { part.years } else { UNSAID_YEARS.value } }

pub(crate) struct DraftBuild<'a> {
    pub raw: &'a raw::Build,
    pub parts: Vec<DraftPart>,
    pub hours: Crew,
    pub crew: Crew,
    pub knows: BTreeSet<String>,
}

/// Without a folder the things asked for stay in, each as a good of its own, for the
/// first reckoning of costs.
pub(crate) fn all<'a>(file: &'a raw::File, hands: &Hands, mut folder: Option<&mut Folder<'_>>) -> Vec<DraftBuild<'a>> {
    let by_key: BTreeMap<&str, &raw::Build> = file.build.iter().map(|b| (b.key.as_str(), b)).collect();
    let does: BTreeMap<&str, Does> = file.ask.iter().map(|a| (a.key.as_str(), a.does)).collect();
    file.build
        .iter()
        .map(|build| {
            let mut whole = DraftBuild {
                raw: build,
                parts: Vec::new(),
                hours: hands.building(&build.hours, build),
                crew: hands.hours(&build.crew, &[], build.craft.as_deref()),
                knows: build.knows.iter().cloned().collect(),
            };
            let inside = Inside { by_key: &by_key, does: &does, hands };
            inside.put(&mut whole, build, None, 1.0, "", &mut folder);
            whole
        })
        .collect()
}

struct Inside<'a> {
    by_key: &'a BTreeMap<&'a str, &'a raw::Build>,
    does: &'a BTreeMap<&'a str, Does>,
    hands: &'a Hands,
}

impl Inside<'_> {
    /// Is a part nothing but walls, floors or a roof, by what is asked of its stuffs?
    fn is_shell(&self, part: &raw::Part) -> bool {
        let holds = |key: &String| matches!(self.does.get(key.as_str()), Some(Does::Wall | Does::Beam | Does::Arch | Does::Pier | Does::Roof));
        !part.asks.is_empty() && part.asks.keys().all(holds)
    }
    /// So many of one part, as one recipe.
    fn draft(&self, whole: &raw::Build, build: &raw::Build, part: &raw::Part, name: &str, times: f64) -> Draft {
        let mut draft = Draft {
            key: format!("{}.{name}", whole.key),
            main: format!("part {name}"),
            craft: build.craft.clone(),
            mark: load::honest(build.mark, &build.source),
            ..Default::default()
        };
        draft.in_use = years_of(part);
        draft.makes.insert(draft.main.clone(), 1.0);
        for (key, amount) in &part.goods {
            add(&mut draft.takes, key, amount * times);
        }
        for (key, amount) in &part.asks {
            add(&mut draft.takes, &asked(key), amount * times);
        }
        add_crew(&mut draft.hours, &self.hands.building(&part.hours, build), times);
        draft
    }

    /// Puts so many of a build's parts into the whole. Of builds inside a build there are
    /// more in a larger one, and each stays as large as it was, so the outer part says how
    /// they grow.
    fn put(
        &self,
        whole: &mut DraftBuild<'_>,
        build: &raw::Build,
        grows: Option<Grows>,
        times: f64,
        under: &str,
        folder: &mut Option<&mut Folder<'_>>,
    ) {
        for part in &build.parts {
            let name = if under.is_empty() { part.key.clone() } else { format!("{under}, {}", part.key) };
            let grows = grows.unwrap_or(part.grows);
            // A part that is nothing but other builds is put in below, piece by piece.
            if !(part.goods.is_empty() && part.asks.is_empty() && part.hours == raw::Work::default()) {
                let mut ways = Vec::new();
                for (part, spared) in told_out(part, |p| &p.instead, raw::Part::without) {
                    let draft = self.draft(whole.raw, build, &part, &format!("{name}{spared}"), times);
                    match folder {
                        Some(folder) => ways.extend(folder.complete(draft)),
                        None => ways.push(draft),
                    }
                }
                whole.parts.push(DraftPart { name: name.clone(), ways, shell: self.is_shell(part), grows, years: years_of(part) });
            }
            for (key, amount) in &part.builds {
                // No build stands inside itself, or it would have been set aside.
                let Some(inner) = self.by_key.get(key.as_str()).copied() else { continue };
                let many = amount * times;
                add_crew(&mut whole.hours, &self.hands.building(&inner.hours, inner), many);
                add_crew(&mut whole.crew, &self.hands.hours(&inner.crew, &[], inner.craft.as_deref()), many);
                whole.knows.extend(inner.knows.iter().cloned());
                self.put(whole, inner, Some(grows), many, &name, folder);
            }
        }
    }
}
