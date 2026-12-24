//! Small pictures, found by the key of what they show. Where none has been drawn yet a
//! letter on a tinted square stands in.
//!
//! What one does and where one goes (play, search, a page) are signs drawn here by hand, from
//! strokes, dots and blocks on a square of 24 by 24, in whatever ink is asked for, so they stay
//! sharp at every size. What there is in the world (a good, a trade, a law) is a picture in its own
//! colours, which somebody outside paints ([`Pictures`]), because this toolkit knows no goods.

use crate::inside::Show;
use crate::look::{Look, blend, rect};
use crate::marks::mark;
use crate::pen::Side;
use crate::{Icon, TextLook};
use draw::{Painted, Rect, Rgba, Shape};
use std::sync::OnceLock;

/// Whoever paints the things of the world small.
pub trait Pictures: Send + Sync {
    /// The number of the picture for a key like `good.wheat`, below a million; None if there is none.
    fn find(&self, key: &str) -> Option<u32>;
    /// The picture so many dots wide and high: red, green, blue and how solid, row by row.
    fn paint(&self, number: u32, dots: u32) -> Vec<u8>;
}

static GIVEN: OnceLock<Box<dyn Pictures>> = OnceLock::new();
/// Hands over the painter of pictures, once, before the first page is shown.
pub fn give(pictures: Box<dyn Pictures>) { let _ = GIVEN.set(pictures); }

#[derive(Clone, Copy, Debug, Default)]
pub struct Icons {}

impl Icons {
    /// The picture for a key: `page.goods`, `play`, `want.food`. For a key without a picture
    /// of its own, the first letter of its last part: `good.wheat` is a W.
    pub fn find(&self, key: &str) -> Icon {
        let last = key.rsplit('.').next().unwrap_or(key);
        let known = |name: &str| DRAWN.iter().position(|d| d.0.split(' ').any(|n| n == name)).map(|n| Icon(n as u32));
        let painted = || GIVEN.get().and_then(|p| p.find(key)).map(|n| Icon(PAINTED | n));
        if let Some(icon) = known(key).or_else(painted).or_else(|| known(last)) {
            return icon;
        }
        let letter = last.chars().find(|c| c.is_alphanumeric()).and_then(|c| c.to_uppercase().next()).unwrap_or('?');
        let tint = (mark(3, key) % Look::KINDS_THERE_ARE as u64) as u32;
        Icon(STANDS_IN | tint << 21 | letter as u32)
    }
    /// Has somebody drawn it?
    pub fn is_drawn(&self, icon: Icon) -> bool { icon.0 & STANDS_IN == 0 }
    /// Is it a picture of a thing of the world, in its own colours, and no sign?
    pub fn is_picture(&self, icon: Icon) -> bool { self.is_drawn(icon) && icon.0 & PAINTED != 0 }
}

const STANDS_IN: u32 = 1 << 31;
const PAINTED: u32 = 1 << 30;
const LETTER: u32 = (1 << 21) - 1;

/// What an icon is drawn with. Numbers are places on the square of 24.
enum Bit {
    /// A stroke through these points.
    Way(&'static [[f32; 2]]),
    /// A filled shape between an upper and a lower line of points.
    Full(&'static [[f32; 2]], &'static [[f32; 2]]),
    /// A filled box: left, top, width, height, how round.
    Block(f32, f32, f32, f32, f32),
    /// Its outline.
    Frame(f32, f32, f32, f32, f32),
    /// A disc and a circle: middle and width.
    Dot(f32, f32, f32),
    Round(f32, f32, f32),
}
use Bit::*;

/// Every picture with the names it goes by.
const DRAWN: &[(&str, &[Bit])] = &[
    // The pages.
    ("page.goods goods", &[Block(3.0, 13.0, 4.5, 8.0, 1.0), Block(9.75, 8.0, 4.5, 13.0, 1.0), Block(16.5, 3.0, 4.5, 18.0, 1.0)]),
    ("page.towns towns town", &[
        Full(&[[8.0, 10.0], [12.0, 2.0], [16.0, 10.0]], &[[8.0, 10.0], [12.0, 10.0], [16.0, 10.0]]),
        Block(9.0, 10.0, 6.0, 11.0, 0.0),
        Full(&[[2.0, 15.0], [5.5, 11.5], [9.0, 15.0]], &[[2.0, 21.0], [5.5, 21.0], [9.0, 21.0]]),
        Full(&[[15.0, 15.0], [18.5, 11.5], [22.0, 15.0]], &[[15.0, 21.0], [18.5, 21.0], [22.0, 21.0]]),
    ]),
    ("page.people people group company news_company", &[
        Dot(8.0, 7.5, 6.5), Block(3.0, 12.0, 10.0, 8.5, 4.0),
        Dot(17.0, 9.0, 5.0), Block(14.2, 12.8, 7.0, 7.7, 3.0),
    ]),
    ("page.ideas ideas idea", &[
        Round(12.0, 9.5, 13.0), Way(&[[9.5, 16.0], [9.5, 18.5], [14.5, 18.5], [14.5, 16.0]]), Way(&[[10.5, 21.0], [13.5, 21.0]]),
        Way(&[[9.8, 9.0], [12.0, 11.5], [14.2, 9.0]]), Way(&[[12.0, 11.5], [12.0, 15.5]]),
    ]),
    ("page.money money coin bank", &[Round(12.0, 12.0, 18.0), Round(12.0, 12.0, 13.0), Way(&[[14.3, 8.8], [12.4, 7.8], [10.8, 9.2], [10.8, 15.8]]), Way(&[[9.2, 12.2], [13.4, 12.2]]), Way(&[[9.2, 16.0], [14.6, 16.0]])]),
    ("page.government government law laws council", &[
        Full(&[[2.5, 9.0], [12.0, 3.0], [21.5, 9.0]], &[[2.5, 9.5], [12.0, 9.5], [21.5, 9.5]]),
        Block(4.5, 11.0, 2.6, 7.0, 0.0), Block(10.7, 11.0, 2.6, 7.0, 0.0), Block(16.9, 11.0, 2.6, 7.0, 0.0), Block(3.0, 19.0, 18.0, 2.2, 0.0),
    ]),
    ("page.news news", &[Frame(3.5, 4.0, 17.0, 16.0, 1.5), Block(6.0, 6.8, 12.0, 2.4, 0.0), Way(&[[6.0, 12.0], [11.0, 12.0]]), Way(&[[6.0, 14.7], [11.0, 14.7]]), Way(&[[6.0, 17.3], [11.0, 17.3]]), Block(13.0, 11.4, 5.0, 6.4, 0.0)]),
    ("page.edits edits edit rename", &[Full(&[[6.0, 15.2], [16.6, 4.4], [19.8, 7.4]], &[[6.0, 15.2], [9.0, 18.2], [19.8, 7.4]]), Full(&[[3.6, 20.6], [5.2, 16.2]], &[[3.6, 20.6], [8.0, 19.2]])]),
    ("page.rules rules given", &[Way(&[[12.0, 3.5], [12.0, 20.0]]), Way(&[[7.5, 20.5], [16.5, 20.5]]), Way(&[[4.5, 7.0], [19.5, 7.0]]), Way(&[[1.8, 13.5], [4.5, 7.2], [7.2, 13.5], [1.8, 13.5]]), Way(&[[16.8, 13.5], [19.5, 7.2], [22.2, 13.5], [16.8, 13.5]]), Dot(12.0, 4.5, 3.0)]),
    // What one does.
    ("menu", &[Way(&[[4.0, 6.5], [20.0, 6.5]]), Way(&[[4.0, 12.0], [20.0, 12.0]]), Way(&[[4.0, 17.5], [20.0, 17.5]])]),
    ("search find", &[Round(10.0, 10.0, 12.0), Way(&[[14.6, 14.6], [20.5, 20.5]])]),
    ("play", &[Full(&[[6.5, 3.5], [20.0, 12.0]], &[[6.5, 20.5], [20.0, 12.0]])]),
    ("pause", &[Block(6.0, 4.0, 4.2, 16.0, 1.0), Block(13.8, 4.0, 4.2, 16.0, 1.0)]),
    ("plus faster add", &[Way(&[[12.0, 5.0], [12.0, 19.0]]), Way(&[[5.0, 12.0], [19.0, 12.0]])]),
    ("minus slower", &[Way(&[[5.0, 12.0], [19.0, 12.0]])]),
    ("close", &[Way(&[[6.0, 6.0], [18.0, 18.0]]), Way(&[[18.0, 6.0], [6.0, 18.0]])]),
    ("on next forward", &[Way(&[[13.0, 5.0], [19.5, 12.0], [13.0, 19.0]]), Way(&[[19.5, 12.0], [4.0, 12.0]])]),
    ("back", &[Way(&[[11.0, 5.0], [4.5, 12.0], [11.0, 19.0]]), Way(&[[4.5, 12.0], [20.0, 12.0]])]),
    ("undo", &[Way(&[[8.0, 4.0], [3.5, 8.5], [8.0, 13.0]]), Way(&[[3.5, 8.5], [14.5, 8.5], [18.6, 10.2], [20.2, 14.0], [18.6, 17.8], [14.5, 19.5], [8.0, 19.5]])]),
    ("map view views", &[Way(&[[3.5, 6.5], [9.0, 4.0], [15.0, 6.5], [20.5, 4.0], [20.5, 17.5], [15.0, 20.0], [9.0, 17.5], [3.5, 20.0], [3.5, 6.5]]), Way(&[[9.0, 4.0], [9.0, 17.5]]), Way(&[[15.0, 6.5], [15.0, 20.0]])]),
    ("slice cut", &[Full(&[[3.0, 8.0], [9.0, 5.5], [15.0, 8.0], [21.0, 6.0]], &[[3.0, 11.0], [9.0, 9.5], [15.0, 11.0], [21.0, 9.5]]), Way(&[[3.0, 14.0], [9.0, 12.8], [15.0, 14.3], [21.0, 13.0]]), Way(&[[3.0, 17.4], [9.0, 16.4], [15.0, 17.6], [21.0, 16.5]]), Way(&[[3.0, 20.8], [21.0, 20.8]])]),
    ("star.off star_off", &[Way(&[[12.0, 3.0], [14.6, 9.0], [21.0, 9.6], [16.2, 13.9], [17.6, 20.3], [12.0, 17.0], [6.4, 20.3], [7.8, 13.9], [3.0, 9.6], [9.4, 9.0], [12.0, 3.0]])]),
    ("star starred", &[Full(&[[3.0, 9.6], [9.4, 9.0], [12.0, 3.0], [14.6, 9.0], [21.0, 9.6]], &[[3.0, 9.6], [7.8, 13.9], [12.0, 14.2], [16.2, 13.9], [21.0, 9.6]]), Full(&[[6.4, 20.3], [7.8, 13.2], [12.0, 13.0], [16.2, 13.2], [17.6, 20.3]], &[[6.4, 20.3], [9.2, 18.65], [12.0, 17.0], [14.8, 18.65], [17.6, 20.3]])]),
    ("graph", &[Way(&[[3.5, 3.5], [3.5, 20.5], [21.0, 20.5]]), Way(&[[6.5, 16.0], [10.5, 10.5], [14.0, 13.0], [20.0, 5.5]])]),
    ("hide", &[Way(&[[2.5, 12.0], [7.0, 7.3], [12.0, 5.8], [17.0, 7.3], [21.5, 12.0], [17.0, 16.7], [12.0, 18.2], [7.0, 16.7], [2.5, 12.0]]), Dot(12.0, 12.0, 5.5), Way(&[[4.0, 20.5], [20.0, 3.5]])]),
    ("disc", &[Round(12.0, 12.0, 22.0)]),
    ("square", &[Frame(2.0, 2.0, 20.0, 20.0, 0.0)]),
    ("pin", &[Dot(12.0, 8.5, 9.0), Way(&[[12.0, 12.0], [12.0, 21.0]])]),
    ("goto follow target", &[Round(12.0, 12.0, 13.0), Dot(12.0, 12.0, 4.0), Way(&[[12.0, 2.0], [12.0, 6.5]]), Way(&[[12.0, 17.5], [12.0, 22.0]]), Way(&[[2.0, 12.0], [6.5, 12.0]]), Way(&[[17.5, 12.0], [22.0, 12.0]])]),
    ("note notes", &[Way(&[[5.0, 3.5], [19.0, 3.5], [19.0, 15.5], [14.0, 20.5], [5.0, 20.5], [5.0, 3.5]]), Way(&[[14.0, 20.5], [14.0, 15.5], [19.0, 15.5]]), Way(&[[8.0, 8.0], [16.0, 8.0]]), Way(&[[8.0, 12.0], [13.5, 12.0]])]),
    ("picture camera", &[Frame(2.5, 6.5, 19.0, 13.5, 2.5), Round(12.0, 13.2, 8.0), Block(8.5, 4.0, 7.0, 3.0, 1.0)]),
    ("settings", &[Way(&[[3.5, 7.0], [20.5, 7.0]]), Way(&[[3.5, 17.0], [20.5, 17.0]]), Dot(15.0, 7.0, 6.0), Dot(8.5, 17.0, 6.0)]),
    ("load", &[Way(&[[3.0, 19.0], [3.0, 5.5], [9.5, 5.5], [11.5, 8.0], [21.0, 8.0], [21.0, 19.0], [3.0, 19.0]])]),
    ("delete", &[Way(&[[4.0, 6.5], [20.0, 6.5]]), Way(&[[6.0, 6.5], [7.2, 20.5], [16.8, 20.5], [18.0, 6.5]]), Way(&[[9.0, 6.0], [9.0, 3.5], [15.0, 3.5], [15.0, 6.0]])]),
    ("copy", &[Frame(3.5, 3.5, 12.5, 12.5, 1.5), Frame(8.0, 8.0, 12.5, 12.5, 1.5)]),
    ("up", &[Way(&[[5.0, 15.0], [12.0, 8.0], [19.0, 15.0]])]),
    ("down", &[Way(&[[5.0, 9.0], [12.0, 16.0], [19.0, 9.0]])]),
    ("warning", &[Way(&[[12.0, 3.5], [21.5, 20.0], [2.5, 20.0], [12.0, 3.5]]), Way(&[[12.0, 9.5], [12.0, 14.5]]), Dot(12.0, 17.2, 2.2)]),
    ("surprise", &[Frame(4.0, 4.0, 16.0, 16.0, 3.5), Dot(8.5, 8.5, 2.8), Dot(15.5, 8.5, 2.8), Dot(12.0, 12.0, 2.8), Dot(8.5, 15.5, 2.8), Dot(15.5, 15.5, 2.8)]),
    ("compare", &[Way(&[[3.0, 19.0], [8.0, 13.0], [13.0, 13.0], [21.0, 5.0]]), Way(&[[13.0, 13.0], [16.0, 15.0]]), Way(&[[18.0, 16.0], [21.0, 17.5]])]),
    ("making", &[Block(3.0, 3.5, 3.0, 17.0, 1.0), Block(18.0, 3.5, 3.0, 8.0, 1.0), Block(18.0, 13.5, 3.0, 7.0, 1.0), Way(&[[6.5, 7.0], [10.0, 7.2], [14.0, 6.6], [17.5, 7.0]]), Way(&[[6.5, 16.0], [10.0, 15.8], [14.0, 17.0], [17.5, 17.0]])]),
    ("story chronicle learning", &[Way(&[[12.0, 6.5], [8.0, 4.8], [3.0, 5.0], [3.0, 18.5], [8.0, 18.3], [12.0, 20.0], [16.0, 18.3], [21.0, 18.5], [21.0, 5.0], [16.0, 4.8], [12.0, 6.5]]), Way(&[[12.0, 6.5], [12.0, 20.0]])]),
    ("film", &[Frame(2.5, 5.0, 19.0, 14.0, 1.0), Way(&[[7.5, 5.0], [7.5, 19.0]]), Way(&[[16.5, 5.0], [16.5, 19.0]]), Block(4.2, 7.4, 1.6, 2.2, 0.0), Block(4.2, 14.4, 1.6, 2.2, 0.0), Block(18.2, 7.4, 1.6, 2.2, 0.0), Block(18.2, 14.4, 1.6, 2.2, 0.0)]),
    ("rings", &[Round(12.0, 12.0, 19.0), Round(12.0, 12.0, 11.0), Dot(12.0, 12.0, 4.5)]),
    // The branches of what is known.
    ("power steam", &[Round(12.0, 12.0, 13.0), Dot(12.0, 12.0, 4.0), Way(&[[12.0, 2.0], [12.0, 5.5]]), Way(&[[12.0, 18.5], [12.0, 22.0]]), Way(&[[2.0, 12.0], [5.5, 12.0]]), Way(&[[18.5, 12.0], [22.0, 12.0]]), Way(&[[4.9, 4.9], [7.4, 7.4]]), Way(&[[16.6, 16.6], [19.1, 19.1]]), Way(&[[4.9, 19.1], [7.4, 16.6]]), Way(&[[16.6, 7.4], [19.1, 4.9]])]),
    ("metal", &[Full(&[[2.5, 6.0], [9.0, 5.5], [21.5, 5.5]], &[[2.5, 6.5], [9.0, 11.0], [21.5, 11.0]]), Block(10.5, 10.5, 6.0, 6.0, 0.0), Block(7.0, 16.0, 13.0, 4.5, 1.0)]),
    ("chemistry", &[Way(&[[9.5, 3.5], [9.5, 9.5], [4.0, 20.5], [20.0, 20.5], [14.5, 9.5], [14.5, 3.5]]), Way(&[[8.0, 3.5], [16.0, 3.5]]), Full(&[[7.4, 15.0], [16.6, 15.0]], &[[5.0, 20.0], [19.0, 20.0]])]),
    ("glass_stone", &[Frame(3.0, 5.0, 18.0, 14.5, 1.0), Way(&[[3.0, 12.2], [21.0, 12.2]]), Way(&[[12.0, 5.0], [12.0, 12.0]]), Way(&[[7.5, 12.4], [7.5, 19.5]]), Way(&[[16.5, 12.4], [16.5, 19.5]])]),
    ("mines", &[Way(&[[6.0, 20.5], [15.5, 8.5]]), Way(&[[6.0, 8.0], [11.0, 4.6], [16.5, 6.5], [20.0, 11.5], [20.0, 16.0]])]),
    ("building", &[Way(&[[5.0, 21.0], [5.0, 3.5]]), Way(&[[3.0, 6.0], [21.0, 6.0]]), Way(&[[5.0, 11.0], [10.5, 6.2]]), Way(&[[17.5, 6.0], [17.5, 12.0]]), Block(14.8, 12.0, 5.4, 4.6, 0.0), Way(&[[2.5, 21.0], [9.0, 21.0]])]),
    ("messages", &[Frame(3.0, 5.5, 18.0, 13.5, 1.5), Way(&[[3.5, 6.5], [12.0, 13.2], [20.5, 6.5]])]),
    ("reckoning", &[Frame(4.0, 3.0, 16.0, 18.0, 1.5), Block(7.0, 6.0, 10.0, 3.6, 0.5), Dot(8.4, 13.2, 2.4), Dot(12.0, 13.2, 2.4), Dot(15.6, 13.2, 2.4), Dot(8.4, 17.4, 2.4), Dot(12.0, 17.4, 2.4), Dot(15.6, 17.4, 2.4)]),
    ("organising", &[Block(9.0, 3.0, 6.0, 5.0, 1.0), Block(2.5, 15.5, 6.0, 5.0, 1.0), Block(15.5, 15.5, 6.0, 5.0, 1.0), Way(&[[12.0, 8.0], [12.0, 12.0]]), Way(&[[5.5, 15.5], [5.5, 12.0], [18.5, 12.0], [18.5, 15.5]])]),
    // What stands on the map.
    ("planet", &[Round(12.0, 12.0, 18.0), Way(&[[4.5, 7.5], [9.0, 9.0], [11.5, 7.5], [10.0, 12.0], [13.5, 14.0], [12.5, 18.0], [14.0, 20.5]]), Way(&[[15.0, 3.8], [16.5, 8.0], [20.5, 10.0]])]),
    ("works firm", &[Full(&[[3.0, 12.0], [9.0, 8.0], [9.0, 12.0], [15.0, 8.0], [15.0, 12.0], [21.0, 12.0]], &[[3.0, 21.0], [9.0, 21.0], [9.0, 21.0], [15.0, 21.0], [15.0, 21.0], [21.0, 21.0]]), Block(17.0, 3.0, 2.8, 10.0, 0.0)]),
    ("mine ore bed", &[Way(&[[7.0, 21.0], [12.0, 4.0], [17.0, 21.0]]), Way(&[[9.0, 14.0], [15.0, 14.0]]), Round(12.0, 5.5, 6.0), Way(&[[3.5, 21.0], [20.5, 21.0]])]),
    ("farm fields field crop food", &[Way(&[[12.0, 21.5], [12.0, 4.0]]), Way(&[[7.0, 8.0], [12.0, 12.0], [17.0, 8.0]]), Way(&[[7.0, 12.5], [12.0, 16.5], [17.0, 12.5]]), Way(&[[8.5, 4.0], [12.0, 7.5], [15.5, 4.0]])]),
    ("wood woods tree plant", &[Full(&[[4.5, 15.5], [12.0, 2.5], [19.5, 15.5]], &[[4.5, 16.0], [12.0, 16.0], [19.5, 16.0]]), Block(10.7, 16.0, 2.6, 5.5, 0.0)]),
    ("way road ways", &[Way(&[[8.5, 3.0], [4.0, 21.0]]), Way(&[[15.5, 3.0], [20.0, 21.0]]), Way(&[[12.0, 4.0], [12.0, 7.5]]), Way(&[[12.0, 10.5], [12.0, 14.0]]), Way(&[[12.0, 17.0], [12.0, 20.5]])]),
    ("railway train getting_about", &[Block(5.0, 4.0, 14.0, 12.0, 3.0), Way(&[[7.0, 21.0], [9.0, 17.0]]), Way(&[[17.0, 21.0], [15.0, 17.0]]), Way(&[[5.5, 19.8], [18.5, 19.8]])]),
    ("ship canal harbour", &[Full(&[[2.5, 14.0], [21.5, 14.0]], &[[6.0, 20.0], [18.0, 20.0]]), Way(&[[11.0, 13.0], [11.0, 3.0]]), Full(&[[12.0, 4.0], [18.5, 12.0]], &[[12.0, 12.0], [18.5, 12.0]])]),
    ("house home room street", &[Full(&[[2.5, 12.0], [12.0, 3.5], [21.5, 12.0]], &[[2.5, 12.5], [12.0, 12.5], [21.5, 12.5]]), Block(5.0, 12.0, 14.0, 9.0, 0.0)]),
    // What people want.
    ("warmth fuel", &[Full(&[[6.0, 15.0], [9.0, 9.0], [12.0, 2.5], [15.0, 8.0], [18.0, 15.0]], &[[6.0, 15.0], [8.5, 19.8], [12.0, 21.5], [15.5, 19.8], [18.0, 15.0]])]),
    ("clothes cloth", &[Full(&[[2.5, 8.0], [8.0, 4.0], [12.0, 6.0], [16.0, 4.0], [21.5, 8.0]], &[[4.5, 11.5], [8.0, 10.0], [12.0, 10.0], [16.0, 10.0], [19.5, 11.5]]), Block(7.0, 9.0, 10.0, 12.0, 0.0)]),
    ("light", &[Dot(12.0, 12.0, 8.0), Way(&[[12.0, 2.5], [12.0, 5.5]]), Way(&[[12.0, 18.5], [12.0, 21.5]]), Way(&[[2.5, 12.0], [5.5, 12.0]]), Way(&[[18.5, 12.0], [21.5, 12.0]]), Way(&[[5.3, 5.3], [7.4, 7.4]]), Way(&[[16.6, 16.6], [18.7, 18.7]]), Way(&[[5.3, 18.7], [7.4, 16.6]]), Way(&[[16.6, 7.4], [18.7, 5.3]])]),
    ("home_things machine", &[Way(&[[5.0, 9.0], [6.0, 20.5], [18.0, 20.5], [19.0, 9.0], [5.0, 9.0]]), Way(&[[8.0, 9.0], [9.0, 4.0], [15.0, 4.0], [16.0, 9.0]])]),
    ("table", &[Full(&[[4.0, 15.5], [6.0, 10.0], [12.0, 7.0], [18.0, 10.0], [20.0, 15.5]], &[[4.0, 15.5], [6.0, 15.5], [12.0, 15.5], [18.0, 15.5], [20.0, 15.5]]), Dot(12.0, 5.5, 2.6), Way(&[[2.5, 18.8], [21.5, 18.8]])]),
    ("drink", &[Way(&[[5.0, 5.0], [6.5, 20.5], [15.0, 20.5], [16.5, 5.0], [5.0, 5.0]]), Way(&[[16.2, 8.5], [20.5, 9.0], [20.0, 14.5], [15.8, 15.0]]), Way(&[[5.6, 9.5], [16.0, 9.5]])]),
    ("care health", &[Block(9.5, 3.5, 5.0, 17.0, 1.0), Block(3.5, 9.5, 17.0, 5.0, 1.0)]),
    ("pleasure", &[Round(8.0, 17.5, 6.0), Way(&[[11.0, 17.5], [11.0, 4.0], [19.0, 6.0], [19.0, 10.0], [11.0, 8.0]])]),
];

impl<Act: Clone> Show<'_, Act> {
    pub(crate) fn icon(&mut self, icon: Icon, at: Rect, ink: Rgba) {
        if !self.pen.sees(at) {
            return;
        }
        if icon.0 & STANDS_IN != 0 {
            let tint = Look::kind((icon.0 >> 21 & 7) as usize);
            self.pen.fill(at, blend(tint, Look::cream(), 0.66), at.w * 0.22);
            let letter = char::from_u32(icon.0 & LETTER).unwrap_or('?');
            let look = if at.w >= 20.0 * self.z { TextLook::Body } else { TextLook::Small };
            // A letter may stand out over a very small square, but never be cut.
            let room = rect(at.x - at.w * 0.5, at.y, at.w * 2.0, at.h);
            self.pen.label(letter.encode_utf8(&mut [0; 4]), look, blend(tint, Look::brown(), 0.6), room, Side::Middle);
            return;
        }
        if icon.0 & PAINTED != 0 {
            let Some(painter) = GIVEN.get() else { return };
            let number = icon.0 & !PAINTED;
            // As many dots as it covers, so that each is painted for its own size and stays sharp.
            let dots = ((at.w.min(at.h) / self.pen.hair()).round() as u32).clamp(8, 255);
            let id = number << 8 | dots;
            if self.painted.insert(id) { self.pen.sheet.new_painted.push(Painted { id, wide: dots, high: dots, dots: painter.paint(number, dots) }); }
            let side = dots as f32 * self.pen.hair();
            let solid = self.pen.pale;
            self.pen.sheet.shapes.push(Shape::Painted { id, at: [at.x + (at.w - side) / 2.0, at.y + (at.h - side) / 2.0], solid });
            return;
        }
        let Some((_, bits)) = DRAWN.get(icon.0 as usize) else { return };
        let by = at.w.min(at.h) / 24.0;
        let corner = [at.x + (at.w - 24.0 * by) / 2.0, at.y + (at.h - 24.0 * by) / 2.0];
        let on = |p: &[f32; 2]| [corner[0] + p[0] * by, corner[1] + p[1] * by];
        let wide = (1.9 * by).max(self.pen.hair());
        for bit in *bits {
            match bit {
                Way(points) => self.pen.line(points.iter().map(on).collect(), wide, ink),
                Full(upper, lower) => self.pen.band(upper.iter().map(on).collect(), lower.iter().map(on).collect(), ink),
                Block(x, y, w, h, round) => self.pen.fill(rect(corner[0] + x * by, corner[1] + y * by, w * by, h * by), ink, round * by),
                Frame(x, y, w, h, round) => self.pen.frame(rect(corner[0] + x * by, corner[1] + y * by, w * by, h * by), [ink[0], ink[1], ink[2], 0.0], round * by, wide, ink),
                Dot(x, y, across) => self.pen.disc(on(&[*x, *y]), across * by, ink),
                Round(x, y, across) => self.pen.circle(on(&[*x, *y]), across * by, wide, ink),
            }
        }
    }
}
