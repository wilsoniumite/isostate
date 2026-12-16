//! Play an overlay in memory. An ordinary save records the start and
//! orders, but cannot replay a custom world's content.

use std::path::{Path, PathBuf};

use isostate_core::{Params, content::Content, goods_groups::{GroupLine, SectionLine}, params::Rules, save::{self, Game}};

use crate::{Args, live::Opening};

pub fn path() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("ISOSTATE_PREVIEW").filter(|v| !v.is_empty()) {
        return Some(path.into());
    }
    // Double-clicking the dedicated copy must never open the ordinary
    // game, even if the player moved it away from its world folder.
    let exe = std::env::current_exe().ok()?;
    if exe.file_stem()?.to_str()?.eq_ignore_ascii_case("Matter") {
        return Some(exe.parent()?.join("world").join("params.toml"));
    }
    None
}

pub fn options(mut a: Args, file: Option<&Path>) -> Result<Args, String> {
    let Some(file) = file else { return Ok(a) };
    if !file.is_absolute() {
        return Err("ISOSTATE_PREVIEW needs the absolute path of a parameters file".into());
    }
    if a.load.is_some() || a.save.is_some() || a.keep {
        return Err("A preview starts afresh and cannot use --load, --save or --keep.".into());
    }
    if a.named_run || a.shots.is_some() || a.showcase || a.demo {
        return Err("A preview opens a live game. Use --shot or --view for pictures.".into());
    }
    a.preview = Some(file.to_path_buf());
    a.fresh = true;
    a.sandbox = !a.family;
    Ok(a)
}

/// The world travels with its own tables, even when the program is
/// started in another directory.
fn tables(p: &mut Params, file: &Path) -> Result<(), String> {
    for path in [&mut p.tree.world, &mut p.tree.file, &mut p.abroad.file, &mut p.tasks.file, &mut p.state.book_file] {
        if !path.is_empty() && Path::new(&path).is_relative() {
            let full = file.with_file_name(&path);
            *path = full.to_str().ok_or_else(|| format!("Cannot read the table name {}", full.display()))?.to_owned();
        }
    }
    Ok(())
}

/// Display metadata only. Both Markets and Making read the same key
/// from the live content. Member names resolve on this world's goods.
#[derive(Default, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Groups {
    goods_section: Vec<SectionLine>,
    goods_group: Vec<GroupLine>,
}

impl Groups {
    fn read(file: &Path) -> Result<Self, String> {
        let path = file.with_file_name("groups.toml");
        match std::fs::read_to_string(&path) {
            Ok(text) => toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(format!("{}: {e}", path.display())),
        }
    }

    fn lay(self, c: &mut Content) -> Result<(), String> {
        for section in self.goods_section {
            if c.goods_sections.iter().any(|s| s.name == section.name) {
                return Err(format!("groups.toml repeats the section {}", section.name));
            }
            c.goods_sections.push(section);
        }
        for line in self.goods_group {
            if !c.goods_sections.iter().any(|s| s.name == line.section) {
                return Err(format!("groups.toml has no section {} for {}", line.section, line.name));
            }
            if let Some(group) = c.goods_groups.iter_mut().find(|g| g.name == line.name) {
                for member in line.members {
                    if !group.members.contains(&member) {
                        group.members.push(member);
                    }
                }
            } else {
                c.goods_groups.push(line);
            }
        }
        Ok(())
    }
}

/// Check the preview's largest fixed allocations before making any
/// island. The accounts alone keep three f64s per town, method and good.
/// A works' orders and books grow as works open.
fn room(p: &Params, goods: usize, methods: usize) -> Result<(), String> {
    if p.F_max > 500_000 || p.T_max > 48 || p.n_towns > p.T_max || p.T_max == 0 {
        return Err("A preview holds up to 500,000 works and 48 towns. Allow room for the opening towns.".into());
    }
    let bytes = p.T_max.saturating_mul(goods).saturating_mul(methods).saturating_mul(3 * size_of::<f64>());
    if bytes > 1024 * 1024 * 1024 {
        return Err(format!("The books of {goods} goods and {methods} methods would need over 1 GiB just for the current inputs. Try a smaller preview."));
    }
    Ok(())
}

pub fn begin(o: &Opening, to: i64, file: &Path) -> Result<Game, String> {
    let rules = Rules::Game;
    // As with the core's --params, the overlay can change the start's
    // own settings (including the table of ideas from abroad).
    let mut base = save::params_to(rules, o.seed, o.families, to)?;
    if o.landfall {
        isostate_core::landfall::landfall(&mut base);
    }
    let begun = o.switches.set(&mut base);
    let mut p = base.load_over(file)?;
    // The viewer controls the chosen island, family count and duration.
    p.seed = o.seed;
    p.n_families = o.families;
    p.end_year = Some(to);
    if std::env::var_os("ISOSTATE_NO_BOOKS").is_some() {
        p.accounts.enabled = false;
    }
    o.island.set(&mut p)?;
    tables(&mut p, file)?;
    p.check()?;
    isostate_core::island::one_land(&p)?;
    {
        let c = isostate_core::tree::content(&p, rules.content())?;
        room(&p, c.G, c.M)?;
        eprintln!("Playing a preview with {} goods and {} methods. No game will be saved.", c.G, c.M);
    }
    let groups = Groups::read(file)?;
    let mut game = Game::begin_prepared(rules, &p, crate::saves::now(), begun)?;
    groups.lay(&mut game.sim.content)?;
    Ok(game)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{live::Keeping, opening, parse};

    fn preview(args: &str) -> Result<Opening, String> {
        let args = parse(&args.split_whitespace().map(str::to_owned).collect::<Vec<_>>())?;
        let file = std::env::temp_dir().join("preview").join("params.toml");
        options(args, Some(&file)).map(|a| opening(&a))
    }

    #[test]
    fn a_preview_never_resumes_or_saves_a_game() {
        let game = preview("").unwrap();
        assert!(game.sandbox && game.fresh && !game.plain());
        assert_eq!((game.seed, game.families, game.keeping()), (7, 6, Keeping::Nowhere));
        let shot = preview("--shot first.png --advance 5").unwrap();
        assert!(shot.sandbox && shot.shots);
        assert_eq!((shot.advance, shot.keeping()), (5, Keeping::Nowhere));
        let family = preview("--family --seed 41 --landfall").unwrap();
        assert!(!family.sandbox && family.landfall);
        assert_eq!((family.seed, family.keeping()), (41, Keeping::Nowhere));
        for args in ["--load old.json", "--save here.json", "--keep", "run.bin", "--demo", "--shots folder"] {
            assert!(preview(args).is_err(), "{args}");
        }
    }

    #[test]
    fn tables_travel_with_the_preview() {
        let mut p = isostate_core::default_params();
        let root = std::env::temp_dir().join("a test world");
        p.tree.world = "content.toml".into();
        p.tasks.file = "parts/tasks.toml".into();
        let book = std::env::temp_dir().join("history.toml");
        p.state.book_file = book.to_string_lossy().into();
        tables(&mut p, &root.join("params.toml")).unwrap();
        assert_eq!(Path::new(&p.tree.world), root.join("content.toml"));
        assert_eq!(Path::new(&p.tasks.file), root.join("parts/tasks.toml"));
        assert_eq!(Path::new(&p.state.book_file), book);
        assert!(p.tree.file.is_empty() && p.abroad.file.is_empty());
    }

    #[test]
    fn preview_groups_take_goods_by_name_and_leave_the_originals_in_place() {
        let extra: Groups = toml::from_str(r##"
            [[goods_section]]
            name = "new"
            label = "New"
            hue = "#112233"
            [[goods_group]]
            name = "another"
            label = "Another"
            section = "new"
            members = ["late", "middle"]
            [[goods_group]]
            name = "grain"
            label = "Grain"
            section = "farm"
            members = ["first", "grain"]
        "##).unwrap();
        let mut c = isostate_core::default_content();
        extra.lay(&mut c).unwrap();
        let names = ["late", "grain", "middle", "first"].map(String::from);
        let key = isostate_core::goods_groups::Key::over(&names, &names, &c.goods_sections, &c.goods_groups);
        assert_eq!(key.groups[key.group_of[1]].goods, [1, 3]);
        assert_eq!(key.groups[key.group_of[0]].goods, [0, 2]);
        assert_eq!(key.sections[key.section_of(2)].label, "New");
    }

    #[test]
    fn check_the_size_of_the_books_before_starting() {
        let mut p = isostate_core::default_params();
        p.F_max = 500_000;
        room(&p, 300, 1201).unwrap();
        assert!(room(&p, 1000, 4000).is_err());
        assert!(room(&p, 300, usize::MAX).is_err());
        p.F_max = usize::MAX;
        assert!(room(&p, 30, 50).is_err());
    }
}
