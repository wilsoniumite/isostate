//! Ferries and bridges over standing water (docs/rules/crossings.md, "Lakes
//! and tideways"): on each land asked for, with `crossings.standing` on (or
//! off, `--off`), what the table of crossings makes of the lakes and the
//! tide, and in the years asked for the ferries, the bridges, their fares, and
//! the drawn roads still over standing water at dry land's price.
//!
//!     cargo run --profile work -p isostate-core --example ferries -- [--seeds gate|7|1-8]
//!         [--years 1750,1800,1850,1900] [--start settled|landfall] [--off] [--list]
//!
//! The table, once: the links whose straight way crosses standing water, how
//! many go round (and how much further, km) and how many cross by ferry (and
//! over how much water, lake and tide), the longest, and what making the
//! table took (milliseconds, this thread). Each year: of the links that cross
//! standing water, those bridged (inherited in 1750, built since) and those
//! still ferried, the ferried ones that carried anything, the fares paid at
//! them (freight times weight times charge, money a year), and of the
//! drawn courses' km over standing water (`courses::water_runs`, as the
//! measure of 5 December reads them) how much lies on a link that crosses as
//! the table says and how much is carted over at dry land's price. With
//! `--list` every stretch of 100 m or more left at dry land's price is named,
//! with what the table says of its link.
#![allow(non_snake_case)]
use isostate_globe::m;
use isostate_core::crossings::{self, OnLand, NOT_BUILT, STILL};
use isostate_core::*;
use isostate_core::{courses, traffic};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mut seeds, mut years, mut landfall, mut off, mut list) = ("gate".to_string(), vec![1750i64, 1800, 1850, 1900], false, false, false);
    let mut k = 0;
    while k < args.len() {
        match args[k].as_str() {
            "--seeds" => {
                k += 1;
                seeds = args[k].clone();
            }
            "--years" => {
                k += 1;
                years = args[k].split(',').map(|y| y.parse().unwrap()).collect();
            }
            "--start" => {
                k += 1;
                landfall = args[k] == "landfall";
            }
            "--off" => off = true,
            "--list" => list = true,
            a => panic!("unknown argument {a}"),
        }
        k += 1;
    }
    let (seeds, own) = sweep::parse_areas(&seeds).unwrap();
    let last = *years.iter().max().unwrap();
    let outs: Vec<String> = std::thread::scope(|sc| {
        let hs: Vec<_> = seeds
            .iter()
            .map(|&seed| {
                let (years, own) = (&years, &own);
                sc.spawn(move || {
                    let mut P = default_params();
                    P.seed = seed;
                    P.n_families = 6;
                    P.end_year = Some(last);
                    if landfall {
                        isostate_core::landfall::landfall(&mut P);
                    }
                    if let Some((_, isl)) = own.iter().find(|o| o.0 == seed) {
                        isl.set(&mut P).unwrap();
                    }
                    P.crossings.standing = !off;
                    let mut sim = sim::start(&P, default_content());
                    let mut out = format!("\n{}, standing water {}\n", sweep::land_word(&P), if off { "off" } else { "on" });
                    {
                        let st = &sim.st;
                        let lf = st.world.landform.as_deref().unwrap();
                        let on = OnLand { lf, w: st.world.W, h: st.world.H };
                        let mut C = P.crossings.clone();
                        C.standing = true;
                        let t0 = std::time::Instant::now();
                        let with = crossings::table(&on, &st.world.land, &st.world.terrain, &C);
                        let ms_on = t0.elapsed().as_secs_f64() * 1e3;
                        C.standing = false;
                        let t0 = std::time::Instant::now();
                        let _ = crossings::table(&on, &st.world.land, &st.world.terrain, &C);
                        let ms_off = t0.elapsed().as_secs_f64() * 1e3;
                        let (mut round, mut round_km, mut ferried, mut lake_m, mut tide_m, mut longest) = (0, 0.0, 0, 0.0, 0.0, 0.0f32);
                        let (mut lakes, mut tides) = (0, 0);
                        let plain = crossings::table(&on, &st.world.land, &st.world.terrain, &C);
                        for (li, l) in with.links.iter().enumerate() {
                            let river_detour = plain.between(st.world.W, l.a as usize, l.b as usize).map_or(0.0, |p| plain.links[p].detour);
                            if l.still > 0.0 {
                                ferried += 1;
                                longest = longest.max(l.still);
                                let c = with.of(li).iter().find(|c| c.river == STILL).unwrap();
                                if c.seg > 0 {
                                    lakes += 1;
                                    lake_m += l.still as f64;
                                } else {
                                    tides += 1;
                                    tide_m += l.still as f64;
                                }
                            } else if l.detour > river_detour + 1e-6 {
                                round += 1;
                                round_km += (l.detour - river_detour) as f64 * 2.0;
                            }
                        }
                        out += &format!(
                            "  the table: {round} links go round standing water ({round_km:.1} km further in all); {ferried} cross it by ferry: {tides} over the tide ({:.1} km of water), {lakes} over a lake ({:.1} km); the longest {longest:.0} m; made in {ms_on:.0} ms against {ms_off:.0} ms without\n",
                            tide_m / 1000.0,
                            lake_m / 1000.0
                        );
                        if list {
                            for l in with.links.iter().filter(|l| l.still > 0.0) {
                                let W = st.world.W;
                                out += &format!("      ferry {},{} to {},{}: {:.0} m of water, {:.2} cells further\n", l.a as usize % W, l.a as usize / W, l.b as usize % W, l.b as usize / W, l.still, l.detour);
                            }
                        }
                    }
                    out += "  year  ferries  bridged (inherited, built)  busy ferries  fares a year  km of bridge  courses km over water  on a crossing  at land's price\n";
                    let mut say = |sim: &mut sim::Sim, year: i64| {
                        let runs = courses::water_runs(&mut sim.st);
                        let st = &sim.st;
                        let (W, H) = (st.world.W, st.world.H);
                        let freight = longrun::freight(st, &P);
                        let xs = &st.xs;
                        let (mut ferries, mut inh, mut built, mut busy, mut fares, mut bridge_m) = (0, 0, 0, 0, 0.0, 0.0);
                        for (li, l) in xs.table.links.iter().enumerate() {
                            if l.still <= 0.0 {
                                continue;
                            }
                            if xs.built.get(li).is_some_and(|&b| b != NOT_BUILT) {
                                bridge_m += l.span as f64;
                                if xs.bridges.iter().any(|b| b.link == li as u32 && b.inherited) {
                                    inh += 1;
                                } else {
                                    built += 1;
                                }
                            } else {
                                ferries += 1;
                                let t = xs.traffic.get(li).copied().unwrap_or(0.0);
                                if t > 0.0 {
                                    busy += 1;
                                    fares += freight * t * l.charge as f64;
                                }
                            }
                        }
                        let (mut on_km, mut land_km) = (0.0, 0.0);
                        let mut left = Vec::new();
                        // (km of stretches of 100 m or more at dry land's price: on a course between the
                        // table's meeting places, and on one from a place of its own)
                        let mut left_km = [0.0f64; 2];
                        for r in &runs {
                            let c = r.link as usize / 4;
                            let m = traffic::other_end(W, H, c, r.link as usize % 4);
                            let li = m.and_then(|m| xs.table.between(W, c, m));
                            let crossing = li.is_some_and(|li| xs.table.links[li].still > 0.0);
                            if crossing {
                                on_km += r.metres as f64 / 1000.0;
                            } else {
                                land_km += r.metres as f64 / 1000.0;
                                if r.metres >= 100.0 {
                                    // whether the course runs between the table's meeting places, or from a place of its own
                                    let pts = &st.wc.courses[&r.link].pts;
                                    let (p, q) = (courses::CourseBook::at(pts[0]), courses::CourseBook::at(pts[pts.len() - 1]));
                                    let mids = m.map(|m| (xs.table.middles[c], xs.table.middles[m]));
                                    let off = |u: (f32, f32), v: (f32, f32)| m::hypotf(u.0 - v.0, u.1 - v.1) > 0.02;
                                    let own = mids.is_some_and(|(mc, mm)| (off(p, mc) || off(q, mm)) && (off(p, mm) || off(q, mc)));
                                    let why = match (li, own) {
                                        (None, true) => "the table's straight way is dry, and the course runs from a place of its own",
                                        (None, false) => "the table's straight way is dry",
                                        (Some(li), true) if xs.table.links[li].detour > 0.0 => "the table goes round, and the course runs from a place of its own",
                                        (Some(li), false) if xs.table.links[li].detour > 0.0 => "the table goes round",
                                        (Some(_), _) => "the table has only a river on it",
                                    };
                                    left_km[own as usize] += r.metres as f64 / 1000.0;
                                    left.push(format!("      {} of {}: {:.0} m at {:.2},{:.2}, {} ({} to {:?})\n", courses::KINDS[r.kind as usize], r.year, r.metres, r.at.0, r.at.1, why, c, m));
                                }
                            }
                        }
                        out += &format!(
                            "  {year}  {ferries:7}  {:7} ({inh}, {built})  {busy:12}  {fares:12.1}  {:12.2}  {:21.1}  {on_km:13.1}  {land_km:15.1}\n",
                            inh + built,
                            bridge_m / 1000.0,
                            on_km + land_km
                        );
                        out += &format!("        of it in stretches of 100 m or more: {:.1} km on courses between the table's meeting places, {:.1} km on courses from places of their own\n", left_km[0], left_km[1]);
                        if list {
                            for s in left {
                                out += &s;
                            }
                        }
                    };
                    if years.contains(&(sim.year - 1)) || years.contains(&sim.year) {
                        let y = sim.year;
                        say(&mut sim, y);
                    }
                    while sim.year <= sim.end_year {
                        let year = sim.year;
                        sim::run_year(&mut sim).expect("money is conserved");
                        if years.contains(&year) && year != 1750 {
                            say(&mut sim, year);
                        }
                    }
                    out
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    for o in outs {
        print!("{o}");
    }
}
