//! The experimental rules (docs/designs/experimental.md): the newest switches,
//! landed asleep and not yet the game's, played together on top of the
//! game's rules, so that they can be played before they are moved into
//! `default_params()`.
//!
//! The set is the list `SET` and nothing else: each line a dotted name as
//! `--set` takes it, the value it is set to, the line the start page's
//! tooltip shows for it, and its page. Adding a switch to the set, or taking
//! one out, is a line here. No number is chosen here: each switch keeps the
//! values its own piece landed with.
//!
//! A game begun with them records it (`save::Switches::experimental`, kept in
//! its save) and is played again under them. They are laid after the start
//! (`landfall::landfall`) and before the start's own two switches and the
//! island's settings, so that what the player asked for by name wins. Off,
//! nothing here is read, and the game is the game's to the bit.

use crate::params::Params;

/// One switch of the set.
#[derive(Clone, Copy, Debug)]
pub struct Line {
    /// The dotted name, as `--set` takes it (`state.book`).
    pub name: &'static str,
    /// The value, as `--set` takes it (`true`, `history`).
    pub value: &'static str,
    /// Its name on the start page's tooltip, in the game's words
    /// (docs/designs/words.md).
    pub label: &'static str,
    /// What it does, in a plain line of twelve words at most for the same
    /// tooltip.
    pub says: &'static str,
    /// An article of the English Wikipedia the tooltip links to, by its title,
    /// or "" for none.
    pub wiki: &'static str,
    /// Its page, from the top of the repository.
    pub page: &'static str,
}

/// The experimental rules, as of 15 December 2026. Why each is in, and the
/// switches considered and left out, are in docs/designs/experimental.md.
/// (The planet's lowland, `land.globe.arcshore`, was the set's first line
/// from 11 December until it became the game's on 14 December.)
pub const SET: &[Line] = &[
    Line {
        name: "abroad.ideas",
        value: "true",
        label: "Abroad",
        says: "Ports learn technology from abroad on the Settled start too.",
        wiki: "Diffusion of innovations",
        page: "docs/rules/abroad.md",
    },
    Line {
        name: "tree.causes",
        value: "true",
        label: "Causes",
        says: "Technology is discovered by its causes, not after a year.",
        wiki: "Induced innovation",
        page: "docs/rules/causes.md",
    },
    // (after Causes: the rungs are ideas found by their causes, and the
    // switch is refused without tree.causes)
    Line {
        name: "tasks.rungs",
        value: "true",
        label: "Rungs",
        says: "Machines for tasks improve town by town, generation by generation.",
        wiki: "Productivity-improving technologies",
        page: "docs/rules/tasks.md",
    },
    Line {
        name: "state.book",
        value: "history",
        label: "Acts",
        says: "Schools, pensions and roads come in history's years.",
        wiki: "Elementary Education Act 1870",
        page: "docs/rules/state.md",
    },
    Line {
        name: "firms.by_month",
        value: "true",
        label: "Reviews",
        says: "Each firm is reviewed in its own month.",
        wiki: "",
        page: "docs/rules/works.md",
    },
    Line {
        name: "ways.rail_radius",
        value: "true",
        label: "Curves",
        says: "Railways turn no tighter than their engines could.",
        wiki: "Minimum railway curve radius",
        page: "docs/rules/rail-course.md",
    },
    Line {
        name: "ports.enabled",
        value: "true",
        label: "Ports",
        says: "Quays and docks are built where trade pays for them.",
        wiki: "Port",
        page: "docs/rules/ports.md",
    },
    // (in since 15 December 2026: as hauling machines take a part of a place's
    // hauling, the tending and judging that served it go with them, at the
    // collieries' theta read from Britain's pits and 0 elsewhere. Measured
    // when it landed, it harms no check on either start, under the game's
    // rules or these, and costs no processor time; and it is the general form
    // that later places' theta will need. Refused without tasks.enabled,
    // which the game's rules have on.)
    Line {
        name: "tasks.whole",
        value: "true",
        label: "Whole tasks",
        says: "Machines at coal pits take whole tasks, freeing minders and overseers.",
        wiki: "Longwall mining",
        page: "docs/rules/tasks.md",
    },
];

/// `P` with the experimental rules laid on it, each line set as `--set` sets
/// it. A line that cannot be set is a fault of this file, said in `--set`'s
/// own words.
pub fn lay(P: &mut Params) -> Result<(), String> {
    for line in SET {
        *P = crate::sweep::set_field(&*P, line.name, &crate::sweep::parse_value(line.value)).map_err(|e| format!("the experimental rules: {e}"))?;
    }
    Ok(())
}

/// Whether `P` has every line of the set as the set has it.
pub fn laid(P: &Params) -> bool {
    let mut on = P.clone();
    lay(&mut on).is_ok() && on == *P
}
