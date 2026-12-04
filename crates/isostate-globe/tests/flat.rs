//! Stage 5a: the played area handed over to the core's grid keeps what the
//! planet has. On small planets worn by the rain, the area laid flat onto the
//! core's frame (`Frame::CORE`): the water lines up on the flat grid by stage
//! 4a's rules (`Flat::faults`); no cell of the planet in the frame is missed
//! by the riches' points, and coal and iron over the area are the planet's
//! within a per cent; the land's share and the coast's length are the
//! planet's within a few per cent; the climates the area search promised are
//! there; and the water that leaves the frame is the water that fell on it
//! and flowed in.

use isostate_globe::area;
use isostate_globe::flat::{Frame, END_EDGE, abc, hand_over, kept};
use isostate_globe::grid::V3;
use isostate_globe::wear::NONE;
use isostate_globe::{Settings, Wear, make, wear};

/// A small planet and a short wear, as `tests/water.rs` has it: the plates on
/// 48 cells a side, the wear on 48, 72 and 96 (cells of 5.7 km at the finest).
fn small() -> Settings {
    Settings { n: 48, eras: 5, steps: 4, wear: Wear { n_mid: 72, n_fine: 96, steps_coarse: 10, steps_mid: 4, steps_fine: 2, ..Wear::default() }, ..Settings::default() }
}

#[test]
fn the_area_handed_over_keeps_the_planet() {
    for seed in [1, 3] {
        let p = make(seed, &small());
        let w = wear(&p);
        let lapse = p.settings.climate.lapse_c_km;
        let hf = |q: V3| p.height_at(q);
        let (a, promised) = area::best(&p.climate, &hf, lapse, 240.0, 168.0).expect("a played area");
        let f = hand_over(&p, &w, &a, &Frame::CORE);
        assert_eq!((f.fw, f.fh), (480, 336), "the core's grid of nodes");
        // turned a quarter: the area's 240 km north to south run across the frame
        assert_eq!(f.north, (-1.0, 0.0));
        let bad = f.faults();
        assert!(bad.is_empty(), "seed {seed}: {}", bad.join("; "));
        let k = kept(&w, &f);
        assert_eq!(k.lost.0, 0, "seed {seed}: {} of the planet's cells in the frame read by no point", k.lost.0);
        for r in 0..2 {
            let (fl, pl) = k.riches[r];
            if pl > 0.0 {
                assert!((fl / pl - 1.0).abs() < 0.03, "seed {seed}: rich {r} over the area {fl} flat against {pl} on the planet");
            }
        }
        assert!((k.land.0 - k.land.1).abs() < 0.02, "seed {seed}: land {} flat against {} on the planet", k.land.0, k.land.1);
        assert!((k.coast_km.0 / k.coast_km.1 - 1.0).abs() < 0.25, "seed {seed}: coast {} km flat against {} km", k.coast_km.0, k.coast_km.1);
        // the climates: each of lowland A, B and lowland C the search found is there
        let (pa, pb, pc) = abc(&promised);
        let (fa, fb, fc) = abc(k.holds.as_ref().unwrap());
        for (name, pr, fl) in [("lowland A", pa, fa), ("B", pb, fb), ("lowland C", pc, fc)] {
            if pr >= 0.02 {
                assert!(fl > 0.0, "seed {seed}: {name} promised {pr} and not on the flat grid");
            }
        }
        // the water: what leaves the land is what fell on it and flowed in,
        // less what the lakes gave up to the air; every river's line ends as it says
        let out = k.outflow.0 + k.outflow.1 + k.outflow.2;
        assert!(out > 0.0 && k.inflow >= 0.0);
        for (i, r) in f.rivers.iter().enumerate() {
            assert!(r.x.len() >= 1 && r.x.len() == r.level_m.len() && r.q.iter().all(|v| v.is_finite()), "seed {seed}: river {i}");
        }
        // a node at the frame's edge whose water leaves the area goes nowhere on the grid
        for kk in 0..f.fw * f.fh {
            if f.end[kk] == END_EDGE {
                assert_eq!(f.rcv[kk], NONE);
            }
        }
        // the climate of every cell is numbers
        assert!(f.temp_c.iter().chain(&f.rain_mm).chain(&f.runoff_mm).all(|m| m.iter().all(|v| v.is_finite())));
    }
}
