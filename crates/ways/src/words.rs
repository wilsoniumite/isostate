//! What the parts of the ways are called. The words stand in `words/en/ways.toml`.

use crate::{NodeWhat, PieceWhat, WayRefused};
use base::Word;

impl PieceWhat {
    pub fn word(self) -> Word {
        Word::new(match self {
            PieceWhat::Level => "ways.piece.level",
            PieceWhat::Cutting => "ways.piece.cutting",
            PieceWhat::Bank => "ways.piece.bank",
            PieceWhat::Bridge => "ways.piece.bridge",
            PieceWhat::Viaduct => "ways.piece.viaduct",
            PieceWhat::Tunnel => "ways.piece.tunnel",
            PieceWhat::Lock => "ways.piece.lock",
            PieceWhat::Ford => "ways.piece.ford",
            PieceWhat::Ferry => "ways.piece.ferry",
            PieceWhat::Rope => "ways.piece.rope",
            PieceWhat::OpenSea => "ways.piece.open_sea",
        })
    }
}

impl NodeWhat {
    pub fn word(self) -> Word {
        Word::new(match self {
            NodeWhat::Town(_) => "ways.node.town",
            NodeWhat::Village(_) => "ways.node.village",
            NodeWhat::Gate(_) => "ways.node.gate",
            NodeWhat::Junction => "ways.node.junction",
            NodeWhat::Ford => "ways.node.ford",
            NodeWhat::Landing => "ways.node.landing",
            NodeWhat::Quay(_) => "ways.node.quay",
            NodeWhat::Station(_) => "ways.node.station",
            NodeWhat::Farmland(_) => "ways.node.farmland",
            NodeWhat::Edge => "ways.node.edge",
        })
    }
}

impl WayRefused {
    pub fn word(self) -> Word {
        Word::new(match self {
            WayRefused::NoSuch => "ways.refused.no_such",
            WayRefused::Closed => "ways.refused.closed",
            WayRefused::Same => "ways.refused.same",
        })
    }
}
