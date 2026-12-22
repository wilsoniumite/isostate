//! A queue for sweeps over a net: gives back the cheapest first. It asks that nothing
//! cheaper than what was last taken is ever put in, which is so in every sweep, and is
//! quicker for it than a heap. Costs are whole numbers, so the order is the same on every
//! machine, and equals come out in an order that depends on nothing but the sweep.

pub(crate) struct Queue<T> {
    last: u64,
    /// Box `n` holds what differs from `last` in its n-th binary place and none above.
    boxes: [Vec<(u64, T)>; 65],
    len: usize,
}

impl<T: Copy> Queue<T> {
    pub fn new() -> Self {
        Self { last: 0, boxes: std::array::from_fn(|_| Vec::new()), len: 0 }
    }

    #[inline]
    fn box_of(&self, cost: u64) -> usize {
        (64 - (cost ^ self.last).leading_zeros()) as usize
    }

    #[inline]
    pub fn put(&mut self, cost: u64, what: T) {
        // A guess of what is still to come may be off by its last figure.
        let cost = cost.max(self.last);
        let b = self.box_of(cost);
        self.boxes[b].push((cost, what));
        self.len += 1;
    }

    pub fn take(&mut self) -> Option<(u64, T)> {
        if self.len == 0 { return None; }
        if self.boxes[0].is_empty() {
            let b = self.boxes.iter().position(|b| !b.is_empty())?;
            let mut list = std::mem::take(&mut self.boxes[b]);
            self.last = list.iter().map(|x| x.0).min()?;
            for (cost, what) in list.drain(..) {
                let to = self.box_of(cost);
                self.boxes[to].push((cost, what));
            }
            // Everything has gone to a lower box, so the room can be used again.
            self.boxes[b] = list;
        }
        self.len -= 1;
        self.boxes[0].pop()
    }
}

/// Pounds as whole millionths, for a queue.
#[inline]
pub(crate) fn whole(pounds: f64) -> u64 {
    if pounds < 1.0e12 { (pounds.max(0.0) * 1.0e6 + 0.5) as u64 } else { FAR }
}

/// Dearer than anything, and small enough to be added to.
pub(crate) const FAR: u64 = u64::MAX / 4;
