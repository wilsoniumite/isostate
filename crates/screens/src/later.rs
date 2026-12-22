//! Work that takes longer than a picture may: done on a thread of its own, and taken in
//! when it is ready. A page that waits for something says so and is drawn all the same.

use std::sync::mpsc::{Receiver, TryRecvError, channel};

pub(crate) struct Later<T> { from: Receiver<T> }

pub(crate) enum Come<T> {
    /// Still at it.
    NotYet,
    Here(T),
    /// The work broke off, or was taken in before.
    Never,
}

impl<T: Send + 'static> Later<T> {
    pub fn start(work: impl FnOnce() -> T + Send + 'static) -> Later<T> {
        let (to, from) = channel();
        std::thread::spawn(move || {
            // Nobody may be waiting any more; then the answer is simply dropped.
            let _ = to.send(work());
        });
        Later { from }
    }
    pub fn come(&self) -> Come<T> {
        match self.from.try_recv() {
            Ok(it) => Come::Here(it),
            Err(TryRecvError::Empty) => Come::NotYet,
            Err(TryRecvError::Disconnected) => Come::Never,
        }
    }
}

/// Takes in what has become ready, and forgets the work once it is over.
pub(crate) fn take<T: Send + 'static>(at: &mut Option<Later<T>>) -> Option<T> {
    match at.as_ref()?.come() {
        Come::NotYet => None,
        Come::Here(it) => {
            *at = None;
            Some(it)
        }
        Come::Never => {
            *at = None;
            None
        }
    }
}
