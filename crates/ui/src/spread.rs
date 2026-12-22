//! Keeping names from lying on one another.

/// Moves things apart along a line, each as little as may be, until every one stands at
/// least so far from the next, and all between two ends. The order they stood in is kept.
///
/// Neighbours that press on each other are taken together as a block, and a block stands
/// where its members would on average like it to. That is the arrangement which moves them
/// least, taken all together.
pub(crate) fn spread(wanted: &[f32], apart: f32, lo: f32, hi: f32) -> Vec<f32> {
    let n = wanted.len();
    if n == 0 {
        return Vec::new();
    }
    let apart = if n > 1 { apart.min(((hi - lo) / (n - 1) as f32).max(0.0)) } else { apart };
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|a, b| wanted[*a].total_cmp(&wanted[*b]).then(a.cmp(b)));
    // Each block: the sum of the places its first member would have to take, and how many
    // there are in it.
    let mut blocks: Vec<(f32, usize)> = Vec::with_capacity(n);
    for (i, id) in order.iter().enumerate() {
        let mut block = (wanted[*id] - i as f32 * apart, 1usize);
        while let Some(last) = blocks.last() {
            if last.0 / last.1 as f32 <= block.0 / block.1 as f32 {
                break;
            }
            block = (block.0 + last.0, block.1 + last.1);
            blocks.pop();
        }
        blocks.push(block);
    }
    let last = hi - (n - 1) as f32 * apart;
    let mut out = vec![0.0; n];
    let mut i = 0;
    for (sum, many) in blocks {
        let first = (sum / many as f32).min(last).max(lo);
        for _ in 0..many {
            out[order[i]] = first + i as f32 * apart;
            i += 1;
        }
    }
    out
}
