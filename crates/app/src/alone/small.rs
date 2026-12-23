//! The small pictures of the pages, all on one sheet, for whoever judges them (design page 17,
//! group 13). Each stands there three times, as large as in a list, in the head of a card and
//! twice that, on the paper of the pages and on their darkest ground.

use facts::Catalogue;
use scene::pictures;

/// Everything in the facts that a page or a card shows by a picture, by the key it is asked for.
pub(crate) fn asked(all: &Catalogue) -> Vec<String> {
    let mut keys = Vec::new();
    let mut take = |family: &str, name: &str| keys.push(format!("{family}.{name}"));
    for (_, g) in all.goods.iter() { take("good", &g.name); }
    for (_, w) in all.wants.iter() { take("want", &w.name); }
    for (_, t) in all.trades.iter() { take("trade", &t.name); }
    for (_, l) in all.laws.iter() { take("law", &l.name); }
    for (_, i) in all.ideas.iter() { take("idea", &i.name); }
    for (_, b) in all.builds.iter() { take("build", &b.name); }
    for (_, w) in all.way_kinds.iter() { take("way", &w.name); }
    for (_, c) in all.crops.iter() { take("crop", &c.name); }
    for (_, h) in all.herds.iter() { take("herd", &h.name); }
    // The maps of the list are no facts, but they stand on a page as well.
    keys.extend(views::views().iter().map(|v| v.name().0.to_string()));
    keys
}

/// What the facts name and the table of pictures leaves out, and every line of it that cannot be
/// painted.
pub(crate) fn faults(all: &Catalogue) -> Vec<String> {
    let mut wrong: Vec<String> = asked(all).into_iter().filter(|k| pictures::find(k).is_none()).map(|k| format!("nobody has drawn a picture for {k}")).collect();
    for key in pictures::keys() {
        match pictures::find(key) {
            None => wrong.push(format!("{key} points at a picture that is not there")),
            Some(n) => if !pictures::is_whole(n) { wrong.push(format!("the picture for {key} cannot be painted")) },
        }
    }
    wrong
}

/// Side lengths in dots.
const SIZES: [u32; 3] = [20, 34, 64];
const ACROSS: u32 = 10;
const PAPER: [f32; 3] = [246.0, 239.0, 223.0];
const DARK: [f32; 3] = [52.0, 44.0, 40.0];

/// One sheet with these pictures in rows of ten. Says in words what stands in each row.
pub(crate) fn sheet(keys: &[String]) -> (Vec<u8>, [u32; 2], Vec<String>) {
    let cell = [SIZES.iter().sum::<u32>() + 4 * 8, SIZES[2] + 14];
    let rows = (keys.len() as u32).div_ceil(ACROSS);
    let [wide, high] = [cell[0] * ACROSS, cell[1] * rows.max(1)];
    let mut dots = vec![0u8; (wide * high * 3) as usize];
    for y in 0..high { for x in 0..wide {
        // Every second column stands on the dark ground.
        let ground = if (x / cell[0]) % 2 == 1 { DARK } else { PAPER };
        for k in 0..3 { dots[((y * wide + x) * 3) as usize + k] = ground[k] as u8; }
    } }
    let mut words = Vec::new();
    for (i, key) in keys.iter().enumerate() {
        let (column, row) = (i as u32 % ACROSS, i as u32 / ACROSS);
        if column == 0 { words.push(format!("row {}:", row + 1)); }
        if let Some(line) = words.last_mut() { line.push(' '); line.push_str(key.split_once('.').map_or(key, |k| k.1)); }
        let Some(number) = pictures::find(key) else { continue };
        let mut left = column * cell[0] + 8;
        for size in SIZES {
            let picture = pictures::paint(number, size);
            let top = row * cell[1] + (cell[1] - size) / 2;
            for y in 0..size { for x in 0..size {
                let from = ((y * size + x) * 4) as usize;
                let to = (((top + y) * wide + left + x) * 3) as usize;
                let solid = f32::from(picture[from + 3]) / 255.0;
                for k in 0..3 { dots[to + k] = (f32::from(picture[from + k]) * solid + f32::from(dots[to + k]) * (1.0 - solid)).round() as u8; }
            } }
            left += size + 8;
        }
    }
    (dots, [wide, high], words)
}
