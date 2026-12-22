//! Loads that share a road are one stream. Drawn load by load, two hundred sellers of
//! grain are a tangle; drawn way by way, they are ten thousand short strokes. Here the
//! loads on each way are added up, and the ways are strung together from where a stream
//! begins to where it ends, the largest going on into the largest at every meeting. So a
//! stream swells where others run into it and thins out where something is left behind, and
//! that is how a line comes to be wide at the seller and narrow at the buyer.

use base::*;
use ways::Ways;

/// What passes on one way in one direction.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Load {
    pub link: LinkId,
    /// From the first end of the link to the second.
    pub forth: bool,
    pub much: f32,
    /// Points it is drawn wide.
    pub wide: f32,
    /// Metres it keeps to the right, where as much goes the other way beside it.
    pub aside_m: f64,
}

/// A stretch along which the width changes evenly from the one end to the other.
#[derive(Clone, Debug)]
pub(crate) struct Stream { pub line: Vec<Spot>, pub wide: [f32; 2], pub of: LinkId }

/// How many points a stream may grow or shrink inside one stretch.
const STEP: f32 = 1.25;
const NONE: u32 = u32::MAX;

/// Strings loads together. With `one_way` a stream flows; without, the loads have no
/// direction and any two ends may meet.
pub(crate) fn gather(ways: &Ways, loads: &[Load], one_way: bool, metres_a_point: f64) -> Vec<Stream> {
    let next = meetings(ways, loads, one_way);
    let mut done = vec![false; loads.len()];
    let mut out = Vec::new();
    // An end is a load and a side of it: 0 where it sets out, 1 where it arrives.
    let begins = (0..loads.len() as u32 * 2).filter(|e| next[*e as usize] == NONE && (!one_way || e % 2 == 0));
    // What is left after these runs in a ring and may be opened anywhere.
    let rest = (0..loads.len() as u32).map(|i| i * 2);
    for start in begins.collect::<Vec<_>>().into_iter().chain(rest) {
        if done[start as usize / 2] { continue; }
        let mut chain: Vec<u32> = Vec::new();
        let mut end = start;
        loop {
            let i = end as usize / 2;
            if done[i] { break; }
            done[i] = true;
            chain.push(end);
            match next[(end ^ 1) as usize] {
                NONE => break,
                n => end = n,
            }
        }
        cut(ways, loads, &chain, metres_a_point, &mut out);
    }
    out
}

/// For every end the end it goes on into.
fn meetings(ways: &Ways, loads: &[Load], one_way: bool) -> Vec<u32> {
    let mut ends: Vec<(NodeId, u32)> = Vec::with_capacity(loads.len() * 2);
    for (i, l) in loads.iter().enumerate() {
        let [a, b] = ways.links[l.link].ends;
        let (from, to) = if l.forth { (a, b) } else { (b, a) };
        ends.push((from, i as u32 * 2));
        ends.push((to, i as u32 * 2 + 1));
    }
    let much = |e: u32| loads[e as usize / 2].much;
    ends.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(much(b.1).total_cmp(&much(a.1))).then(a.1.cmp(&b.1)));
    let mut next = vec![NONE; loads.len() * 2];
    let mut from = 0;
    while from < ends.len() {
        let to = from + ends[from..].iter().take_while(|e| e.0 == ends[from].0).count();
        let here = &ends[from..to];
        for (k, (_, e)) in here.iter().enumerate() {
            if next[*e as usize] != NONE || (one_way && e % 2 == 0) { continue; }
            let link = loads[*e as usize / 2].link;
            let meets = |o: u32| next[o as usize] == NONE && loads[o as usize / 2].link != link;
            let partner = if one_way {
                // What arrives goes on into the largest that sets out and is still free.
                here.iter().map(|x| x.1).find(|o| o % 2 == 0 && meets(*o))
            } else {
                here[k + 1..].iter().map(|x| x.1).find(|o| meets(*o))
            };
            if let Some(o) = partner {
                next[*e as usize] = o;
                next[o as usize] = *e;
            }
        }
        from = to;
    }
    next
}

/// Cuts a chain into stretches wherever its width has changed by a step, and lays each
/// along the ground.
fn cut(ways: &Ways, loads: &[Load], chain: &[u32], metres_a_point: f64, out: &mut Vec<Stream>) {
    let Some(first) = chain.first() else { return };
    let load = |e: u32| loads[e as usize / 2];
    let mut line: Vec<Spot> = Vec::new();
    let mut of = load(*first);
    for (k, e) in chain.iter().enumerate() {
        let l = load(*e);
        if (l.wide - of.wide).abs() > STEP && line.len() > 1 {
            let last = line[line.len() - 1];
            out.push(Stream { line: crate::lay::thinned(&line, metres_a_point), wide: [of.wide, l.wide], of: of.link });
            line = vec![last];
            of = l;
        }
        let ground = &ways.links[l.link].line.0;
        // Along the line of the way, or back along it.
        let forward = l.forth == (e % 2 == 0);
        let mut part: Vec<Spot> = if forward { ground.clone() } else { ground.iter().rev().copied().collect() };
        if l.aside_m > 0.0 { part = aside(&part, l.aside_m); }
        if line.last() == part.first() && !line.is_empty() { part.remove(0); }
        line.extend(part);
        if k + 1 == chain.len() && line.len() > 1 {
            out.push(Stream { line: crate::lay::thinned(&line, metres_a_point), wide: [of.wide, l.wide], of: of.link });
        }
    }
}

/// The same line so many metres to its right.
pub(crate) fn aside(line: &[Spot], metres: f64) -> Vec<Spot> {
    let n = line.len();
    (0..n)
        .map(|i| {
            let (a, b) = (line[i.saturating_sub(1)], line[(i + 1).min(n - 1)]);
            if a == b { return line[i]; }
            let angle = maths::atan2(b.y as f64 - a.y as f64, b.x as f64 - a.x as f64);
            line[i].step(angle - maths::PI / 2.0, metres)
        })
        .collect()
}
