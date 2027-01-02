//! The drawn assets: houses, works, trains, plants and animals as the earlier version drew them
//! (design pages 16 and 17). By the Isolated State authors, MIT or Apache 2.0; the plants and the
//! animals are by Lexi. `README.md` beside this crate says what came and what was left behind.
//!
//! Knows: how each piece of the kit is put together from the old generators.
//! Does not know: the economy, places, the graphics card.
//! Promises: the same [`kit::Piece`] is the same mesh, always. Whatever nobody has drawn yet
//! comes out as the bare block of [`kit::Plain`], in the colours of its drawn neighbours.
//! And every key of `pictures.toml` is the same small picture, always ([`pictures`]).
//!
//! # How a piece comes about
//!
//! `old` is a closed box. Around it stands one file for each family of pieces, which says which
//! old generator answers to which piece and what it is told: how wide, what year, how near one
//! looks. The brick is told as well, because the economy knows what was cheap there: a generator
//! is handed a palette in which its own choice of brick is the brick it was told (`stuff`). What
//! comes out is turned to face the way the kit faces and measured in metres (`taken`).
//!
//! What the earlier version never drew is built by `hand`, in metres, out of the same walls, windows
//! and eaves: `civic`, `spans`, `stops`, `wayside`, `boats`, `wheels`, `heavy`, `rest`, `folk`.

#![allow(clippy::disallowed_methods)]

mod afield;
mod beasts;
mod boats;
mod civic;
mod climates;
mod diggings;
mod farms;
mod folk;
mod globes;
mod hand;
mod heavy;
mod houses;
mod living;
mod public;
mod rest;
mod spans;
mod stops;
mod old;
pub mod pictures;
mod stuff;
mod taken;
mod vehicles;
mod wares;
mod ways;
mod wayside;
mod wheels;
mod works;

use kit::{Detail, Kit, Mesh, Piece, PieceWhat, Plain, TreeState, WayPart};
use std::collections::BTreeMap;
use std::sync::Mutex;

/// Everything the earlier version drew, and bare blocks for the rest.
pub struct Drawn;

impl Kit for Drawn {
    fn make(&self, piece: &Piece, detail: Detail) -> Mesh {
        let turn = piece.turn % 8;
        let drawn = match &piece.what {
            PieceWhat::House(h) => houses::make(h, turn, detail),
            PieceWhat::Plant(p) => works::make(p, turn, detail),
            PieceWhat::Tree { key, shape, tall, hard, state: TreeState::Year { sheds, blooms } } => return living::year(*key, *shape, *tall, *hard, [*sheds, blooms.is_some()], turn, detail),
            PieceWhat::Tree { key, shape, tall, state, .. } => living::tree(*key, *shape, *tall, *state, turn, detail),
            PieceWhat::Animal { key, male, state } => beasts::make(*key, *state, turn, detail).or_else(|| living::beast(*key, *male, *state, turn, detail)),
            PieceWhat::Vehicle(v) => boats::make(v, turn, detail).or_else(|| wheels::make(v, turn, detail)).or_else(|| vehicles::make(v, turn, detail)),
            PieceWhat::Mine(m) => diggings::make(m, turn, detail),
            PieceWhat::Farm(f) => rest::farm(f, turn, detail).or_else(|| farms::make(f, turn, detail)),
            PieceWhat::Field(f) => rest::field(f, turn, detail),
            PieceWhat::Public(p) => civic::make(p, turn, detail).or_else(|| public::make(p, turn, detail)),
            PieceWhat::Way(w) => spans::make(w, turn, detail).or_else(|| stops::make(w, turn, detail)).or_else(|| ways::make(w, turn, detail)).or_else(|| wayside::make(w, turn, detail)),
            PieceWhat::Heap { ink, wide } => diggings::heaped(*ink, *wide, turn, detail),
            PieceWhat::Scaffold { wide, deep, tall, steel } => rest::scaffold(dm(*wide, 8.0), dm(*deep, 8.0), dm(*tall, 7.0), *steel, turn, detail),
            PieceWhat::Crane { tall, kind } if *kind >= 2 => rest::tower_crane(dm(*tall, 40.0), turn, detail),
            PieceWhat::Crane { tall, kind: 0 } => rest::sheers(dm(*tall, 14.0), turn, detail),
            PieceWhat::Crane { tall, .. } => rest::derrick(dm(*tall, 14.0), turn, detail),
            PieceWhat::Person { dress, state } => folk::make(*dress, *state, turn, detail),
            PieceWhat::Ruin { wide, deep, tall } => rest::shell(dm(*wide, 9.0), dm(*deep, 7.0), dm(*tall, 4.0), [kit::Ink::GreyStone, kit::Ink::RedBrick, kit::Ink::PaleStone][usize::from(turn) % 3], true, turn, detail),
        };
        drawn.unwrap_or_else(|| stuff::of_the_same_stuff(Plain.make(piece, detail)))
    }

    fn stands_on(&self, piece: &Piece) -> [f32; 2] {
        // What is told its measure keeps it, and so stands on the same ground as its stand-in. The rest
        // is as large as it was drawn.
        let own = match &piece.what {
            PieceWhat::Vehicle(_) | PieceWhat::Mine(_) | PieceWhat::Farm(_) | PieceWhat::Public(_) => true,
            PieceWhat::Way(w) => matches!(w, WayPart::Station { .. } | WayPart::WindingHouse | WayPart::EngineShed | WayPart::HarbourCrane { .. } | WayPart::SignalBox | WayPart::TollHouse | WayPart::PetrolStation { .. } | WayPart::MarketStall | WayPart::StallPacked | WayPart::LockCottage | WayPart::Substation | WayPart::RoadSign { .. }),
            _ => false,
        };
        if own { measured(piece) } else { Plain.stands_on(piece) }
    }
}

/// Is this animal drawn in flight ([`kit::AnimalState::Flying`]) as well as on its feet? Geese,
/// cranes and storks are.
pub fn flies(key: base::Key) -> bool { living::flies(key) }

/// Metres from the ground to the top of a beast, as in life.
pub fn tall(key: base::Key) -> f32 { living::tall(key) }

/// Sizes come in decimetres, and nought is the usual one.
fn dm(v: u16, usual: f32) -> f32 { if v > 0 { f32::from(v) / 10.0 } else { usual } }

/// How wide and how deep a piece came out. A scene asks for thousands of them, so each kind is
/// measured once, whatever its turn.
fn measured(piece: &Piece) -> [f32; 2] {
    static SEEN: Mutex<BTreeMap<PieceWhat, [f32; 2]>> = Mutex::new(BTreeMap::new());
    if let Some(size) = SEEN.lock().ok().and_then(|s| s.get(&piece.what).copied()) { return size; }
    let mesh = Drawn.make(&Piece { what: piece.what.clone(), turn: 0 }, Detail::Usual);
    // About its middle, because that is where it is put.
    let reach = |k: usize| mesh.points.iter().map(|p| p[k].abs()).fold(0.0f32, f32::max) * 2.0;
    let rail = matches!(&piece.what, PieceWhat::Vehicle(v) if vehicles::is_rail(v.what));
    let size = [reach(0), reach(2) + if rail { vehicles::COUPLED } else { 0.0 }];
    if let Ok(mut seen) = SEEN.lock() { seen.insert(piece.what.clone(), size); }
    size
}
