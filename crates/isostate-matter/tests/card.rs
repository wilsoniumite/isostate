//! Timber's wall on the card (docs/designs/matter-card.md): no timber stand is written or priced above the
//! height its splices hold, at every step and at doubled gravity; no timber column is priced past its own
//! weight; and each of the railway's ten works has a price in its own material.

use isostate_matter::principles::{self, Settings};
use isostate_matter::{history, inventions, materials, solve, templates, Data, Menu};

fn world(g: f64) -> (Data, Menu, principles::Principles) {
    let mut d = Data::earth();
    d.world.g = g;
    let (m, pr) = principles::build(&d, &Settings::default());
    (d, m, pr)
}

/// A product's height, m, from its parameters.
fn height(pr: &principles::Principles, good: usize) -> f64 {
    pr.products.iter().find(|p| p.good == good).and_then(|p| p.params.iter().find(|x| x.0 == "height_m")).map(|x| x.1).unwrap()
}

/// At Earth's gravity and at twice it: every timber viaduct row stands below the wall of its deck's span, and
/// every timber tower row's leg holds; at each of the six steps, a viaduct held to timber has no price above
/// its wall, and a timber column none where it would carry more than itself.
#[test]
fn no_timber_stands_above_its_wall() {
    for g in [9.81, 19.62] {
        let (d, m, pr) = world(g);
        let s = Settings::default();
        let q = 0.5 * d.world.air_density * s.design_wind_m_s.powi(2) * 1.3;
        let iron = pr.mat(&materials::timber().splice.iron).unwrap().st();
        let rent = principles::rents(&m, &s);
        for k in ["hardwood", "softwood"] {
            let mi = pr.mat_index[k];
            let mt = &pr.mats[mi];
            let walls = [templates::timber_wall(mt, q, s.deck_t_m, g, 20.0, iron), templates::timber_wall(mt, q, s.deck_t_m, g, 200.0, iron)];
            assert!(walls.iter().all(|w| w.is_finite() && *w > mt.stick().unwrap().length_m), "{k} at g {g}: walls {walls:?}");
            let mut viaducts = 0;
            for (ri, info) in &pr.info {
                if info.mat != Some(mi) {
                    continue;
                }
                let h = || height(&pr, info.product);
                match info.template {
                    "viaduct" => {
                        let span = if info.label.starts_with("prod:beam:200:") { 200.0 } else { 20.0 };
                        let wall = if span == 200.0 { walls[1] } else { walls[0] };
                        assert!(h() <= wall, "{k} at g {g}: a viaduct row {} m tall over a wall of {wall:.0} m ({})", h(), m.rows[*ri].name);
                        viaducts += 1;
                    }
                    "tower" => {
                        let hh = h();
                        let force = q * 0.25 * (hh / 6.0) / 2.0 * hh * hh / 3.0 / (hh / 6.0);
                        assert!(mt.leg_stands(hh, force - 0.5 * 10_000.0 * g, iron), "{k} at g {g}: a tower {hh} m tall past its wall");
                    }
                    _ => {}
                }
            }
            assert!(viaducts > 0, "{k} at g {g}: no timber viaduct at all");
            let top = walls[0].max(walls[1]);
            for cap in principles::steps() {
                let allowed = principles::allowed_only(&m, &pr, &cap, "viaduct", mi);
                let p = solve::recursion(&m, &allowed, solve::Joint::Whole, &rent, 50_000);
                for &hh in templates::H_GRID.iter().filter(|&&h| h >= 10.0) {
                    let price = p.p[m.good(&format!("prod:viaduct:{hh}")).unwrap()];
                    if hh > top {
                        assert!(!price.is_finite(), "{k} at g {g}, step {}: a viaduct {hh} m tall priced at {price} over a wall of {top:.0} m", cap.name);
                    }
                }
                // a column that would carry more than itself (a self-input of a whole column) has no price
                let pc = principles::prices(&m, &s, &cap);
                for (ri, info) in &pr.info {
                    if info.template == "column" && info.mat == Some(mi) && principles::self_share(&m.rows[*ri]) >= 1.0 {
                        assert!(!principles::unit_cost(&m, &m.rows[*ri], &pc.p, &rent).is_finite(), "{k} at g {g}: {} priced past its wall", m.rows[*ri].name);
                    }
                }
            }
        }
    }
}

/// The ten works of the railway's price list (data/works.toml) each have a price in their own material at their
/// year: brick or stone piers on arches of the same, a brick-lined bore.
#[test]
fn the_ten_works_have_a_price_in_their_own_material() {
    #[derive(serde::Deserialize)]
    struct W {
        name: String,
        kind: String,
        year: i32,
        #[serde(default)]
        material: String,
        #[serde(default)]
        rock: String,
        #[serde(default)]
        bores: f64,
    }
    #[derive(serde::Deserialize)]
    struct F {
        work: Vec<W>,
    }
    let f: F = toml::from_str(include_str!("../data/works.toml")).unwrap();
    assert_eq!(f.work.len(), 10);
    let d = Data::earth();
    let s = Settings::default();
    let (m, pr, top) = inventions::build(&d, &s);
    let rent = principles::rents(&m, &s);
    for w in f.work {
        let cap = history::capability(w.year, &top);
        let (allowed, key) = if w.kind == "viaduct" {
            (principles::allowed_only(&m, &pr, &cap, "viaduct", pr.mat_index[&w.material]), "prod:viaduct:30".to_string())
        } else {
            let bore = if w.bores >= 2.0 { 30 } else { 60 };
            (principles::allowed_only(&m, &pr, &cap, "tunnel", pr.mat_index["brickwork_lime"]), format!("prod:tunnel:{}:{bore}:5", w.rock))
        };
        let p = solve::recursion(&m, &allowed, solve::Joint::Whole, &rent, 50_000);
        let price = p.p[m.good(&key).unwrap()];
        assert!(price.is_finite() && price > 0.0, "{}: {key} has no price in its own material in {}", w.name, w.year);
    }
}
