//! The drawn assets: houses, works, trains, plants and animals as the earlier version drew them
//! (design pages 16 and 17). By the Isolated State authors, MIT or Apache 2.0; the plants and the
//! animals are by Lexi. `README.md` beside this crate says what came and what was left behind.
//!
//! Knows: how each piece of the kit is put together from the old generators.
//! Does not know: the economy, places, the graphics card.
//! Promises: the same [`kit::Piece`] is the same mesh, always. Whatever nobody has drawn yet
//! comes out as the bare block of [`kit::Plain`].
//!
//! # How a piece comes about
//!
//! `old` is a closed box. Around it stands one file for each family of pieces, which says which
//! old generator answers to which piece and what it is told: how wide, what year, how near one
//! looks. The brick is told as well, because the economy knows what was cheap there: a generator
//! is handed a palette in which its own choice of brick is the brick it was told (`stuff`). What
//! comes out is turned to face the way the kit faces and measured in metres (`taken`).

#![allow(clippy::disallowed_methods)]

mod houses;
mod living;
mod old;
mod stuff;
mod taken;
mod vehicles;
mod works;

use kit::{Detail, Kit, Mesh, Piece, PieceWhat, Plain};

/// Everything the earlier version drew, and bare blocks for the rest.
pub struct Drawn;

impl Kit for Drawn {
    fn make(&self, piece: &Piece, detail: Detail) -> Mesh {
        let turn = piece.turn % 8;
        let drawn = match &piece.what {
            PieceWhat::House(h) => houses::make(h, turn, detail),
            PieceWhat::Plant(p) => works::make(p, turn, detail),
            PieceWhat::Tree { key, shape, tall, state, .. } => living::tree(*key, *shape, *tall, *state, turn, detail),
            PieceWhat::Animal { key, male, state } => living::beast(*key, *male, *state, turn, detail),
            PieceWhat::Vehicle(v) => vehicles::make(v, turn, detail),
            _ => None,
        };
        drawn.unwrap_or_else(|| Plain.make(piece, detail))
    }

    fn stands_on(&self, piece: &Piece) -> [f32; 2] {
        // What is told its measure keeps it, and so stands on the same ground as its stand-in.
        let drawn = match &piece.what {
            PieceWhat::Vehicle(v) => vehicles::size(v),
            _ => None,
        };
        drawn.unwrap_or_else(|| Plain.stands_on(piece))
    }
}
