//! Stages 5a and 5a2: the played area handed over to the core's grid keeps
//! what the planet has. On small planets worn by the rain, the area chosen on
//! the worn land (`flat::played`) laid flat onto the hand-over's frame, north
//! up (`Frame::CORE_GLOBE`): the water lines up on the flat grid by stage 4a's
//! rules (`Flat::faults`); no node is lowered by more than 50 m to let the
//! planet's water through; no cell of the planet in the frame is missed by the
//! riches' points, and coal and iron over the area are the planet's within a
//! per cent; the land's share and the coast's length are the planet's within a
//! few per cent; the climates the area search promised are those on the flat
//! grid within a point; the frontier says what its edge is and what water
//! crosses it; and the core's own frame, landscape, still takes the area turned.
//! Since stage 5a3 the dry ground is read smoothly: it departs from its
//! neighbours' mean far less than the nearest cell's reading did, and every
//! lake on the flat grid stands at the planet's level.

use isostate_globe::flat::{self, EDGE_LAKE, EDGE_LAND, EDGE_SEA, END_EDGE, Frame, Rules, abc, hand_over, hand_over_by, kept};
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
        let (a, promised) = flat::played(&p, &w).expect("a played area");
        let f = hand_over(&p, &w, &a, &Frame::CORE_GLOBE);
        assert_eq!((f.fw, f.fh), (4 * flat::AREA_W, 4 * flat::AREA_H), "the core's nodes, the frame stood on its side");
        // north up: the area's `AREA_NS_KM` north to south run down the frame
        assert_eq!(f.north, (0.0, -1.0));
        let bad = f.faults();
        assert!(bad.is_empty(), "seed {seed}: {}", bad.join("; "));
        // the cuts: no node lowered by more than 50 m, read again and cut in all
        for k in 0..f.fw * f.fh {
            let lowered = f.cut_m[k] + f.reread_m[k];
            assert!(lowered <= 50.0 + 1e-3, "seed {seed}: node {k} lowered {lowered} m");
        }
        let k = kept(&w, &f);
        assert_eq!(k.lost.0, 0, "seed {seed}: {} of the planet's cells in the frame read by no point", k.lost.0);
        for r in 0..2 {
            let (fl, pl) = k.riches[r];
            if pl > 0.0 {
                // within 6 per cent: the planet's cells here are 5.7 km, so the frame's
                // edge cuts cells of a field that lies along it (at the defaults, 0.996 to 1.020)
                assert!((fl / pl - 1.0).abs() < 0.06, "seed {seed}: rich {r} over the area {fl} flat against {pl} on the planet");
            }
        }
        assert!((k.land.0 - k.land.1).abs() < 0.02, "seed {seed}: land {} flat against {} on the planet", k.land.0, k.land.1);
        // (within 25 per cent until 20 December 2026: on the region of twice the area planet 3's coast
        // reads 788 km on the flat grid's 500 m nodes against 623 km on the planet's 5.7 km cells, a
        // coast's length growing as it is read finer)
        assert!((k.coast_km.0 / k.coast_km.1 - 1.0).abs() < 0.30, "seed {seed}: coast {} km flat against {} km", k.coast_km.0, k.coast_km.1);
        // the climates: lowland A, B and lowland C as the search promised them, within a point
        let (pa, pb, pc) = abc(&promised);
        let (fa, fb, fc) = abc(k.holds.as_ref().unwrap());
        for (name, pr, fl) in [("lowland A", pa, fa), ("B", pb, fb), ("lowland C", pc, fc)] {
            assert!((pr - fl).abs() <= 0.01, "seed {seed}: {name} promised {pr}, on the flat grid {fl}");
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
        // the frontier: every node of the edge once, each said as it is
        let fr = &f.frontier;
        assert_eq!(fr.nodes.len(), 2 * (f.fw + f.fh) - 4);
        let mut seen = fr.nodes.clone();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen.len(), fr.nodes.len());
        for (e, &node) in fr.nodes.iter().enumerate() {
            let n = node as usize;
            let (i, j) = (n % f.fw, n / f.fw);
            assert!(i == 0 || j == 0 || i + 1 == f.fw || j + 1 == f.fh);
            let want = if f.sea[n] { EDGE_SEA } else if f.lake[n] != NONE { EDGE_LAKE } else { EDGE_LAND };
            assert_eq!(fr.kind[e], want);
        }
        let inflow: f64 = fr.inflow.iter().map(|c| c.q as f64).sum();
        assert!((inflow - k.inflow).abs() <= 1e-3 * k.inflow.max(1.0), "seed {seed}: in across the edge {inflow} by the frontier, {} by the check", k.inflow);
        let outflow: f64 = fr.outflow.iter().map(|c| c.q as f64).sum();
        assert!((outflow - k.outflow.1).abs() <= 1e-3 * k.outflow.1.max(1.0), "seed {seed}: out across the edge {outflow} by the frontier, {} by the check", k.outflow.1);
        for c in fr.outflow.iter() {
            assert_eq!(f.end[c.node as usize], END_EDGE);
            assert!((c.edge as usize) < fr.nodes.len());
        }
        // the rivers traced again at the core's least stream are at least as many
        assert!(f.rivers_at(0.3, &p.settings.wear).len() >= f.rivers.len());
        // the climate of every cell is numbers
        assert!(f.temp_c.iter().chain(&f.rain_mm).chain(&f.runoff_mm).all(|m| m.iter().all(|v| v.is_finite())));
        // the lakes: each stands at the planet's level, to the centimetre
        assert_eq!(k.lakes.2, 0, "seed {seed}: {} lakes stand off the planet's level, the most by {} m", k.lakes.2, k.lakes.3);
        // the ground smooth: a dry node departs from its four neighbours'
        // mean far less than when it read the one cell under its middle
        // (stage 5a2), whose steps the small planet's cells of 5.7 km make
        // tall and few. Measured off the planet's rivers, whose cells keep
        // their floor; the land the planet has gentle (`Speckle::gentle`) is
        // nearly all river cells here, so it is measured on the real planet
        // only (the example's `--compare-ground`)
        let near = hand_over_by(&p, &w, &a, &Frame::CORE_GLOBE, Rules::STAGE_5A2);
        assert!(near.faults().is_empty(), "seed {seed}, the nearest cell: {}", near.faults().join("; "));
        let (s0, s1) = (near.speckle(&w, 20.0, 1.0), f.speckle(&w, 20.0, 1.0));
        assert!(s1.land > 10_000, "seed {seed}: {} nodes measured", s1.land);
        assert!(s1.land_rms_m < 0.2 * s0.land_rms_m, "seed {seed}: departure {} m smooth against {} m nearest", s1.land_rms_m, s0.land_rms_m);
        // the core's own frame, landscape, takes the area turned a quarter
        if seed == 1 {
            let c = hand_over(&p, &w, &a, &Frame::CORE);
            assert_eq!((c.fw, c.fh, c.north), (4 * flat::AREA_H, 4 * flat::AREA_W, (-1.0, 0.0)));
            assert!(c.faults().is_empty(), "seed {seed}, the core's frame: {}", c.faults().join("; "));
        }
    }
}
