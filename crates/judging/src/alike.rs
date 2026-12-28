//! A row of alike shops whose books are kept as one: what part in it somebody has who joins with a shop of his own, and how many of
//! them go when it cannot pay.

/// Parts of a row for somebody who brings so many shops into it: as large a part for each as any other there has. `parts` are those that the `shops` there have now.
pub fn parts_for(parts: u32, shops: u32, brings: f64) -> u32 { (parts as f64 * brings.round().max(1.0) / shops as f64).clamp(1.0, 1.0e6) as u32 }

/// How many shops of a row go when it owes more than it has: it is one master who cannot pay and not all of them, so as many as owe what the row has not, and one at least.
pub fn how_many_fail(shops: u32, owes: f64, has: f64) -> u32 {
    let part = if owes > 0.0 { ((owes - has) / owes).clamp(0.0, 1.0) } else { 0.0 };
    ((shops as f64 * part).round() as u32).max(1)
}
