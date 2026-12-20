//! How long the flat map takes to paint, on a kept globe: what it is painted
//! from, read once for the globe (`flat::Painter::of`), and then each layer
//! (`Painter::paint`), as a click on a layer or a region asks for it. The map
//! is painted on a thread of its own (`flat::draw`), so no frame waits for
//! either; this says how long the map shown waits for the new one.
//!
//! cargo run -p isostate-planet --profile work --example flat_time -- PATH.globe

use std::time::Instant;

use isostate_planet::flat::Painter;
use isostate_planet::globe;
use isostate_planet::layers::Layer;

fn main() {
    let path = std::env::args().nth(1).expect("a kept globe's file");
    let t = Instant::now();
    let g = globe::from_bytes(&std::fs::read(&path).expect("the file")).expect("a globe of this format");
    println!("the globe read in {:.0} ms", t.elapsed().as_secs_f64() * 1000.0);
    let t = Instant::now();
    let painter = Painter::of(&g);
    println!("its painter read in {:.0} ms", t.elapsed().as_secs_f64() * 1000.0);
    for round in 0..2 {
        for layer in Layer::ALL {
            let t = Instant::now();
            let img = painter.paint(&g, layer);
            println!("round {round}: {:<10} {:6.1} ms ({} bytes)", layer.name(), t.elapsed().as_secs_f64() * 1000.0, img.len());
        }
    }
}
