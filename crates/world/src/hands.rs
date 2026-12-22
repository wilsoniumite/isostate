//! So many threads and no others. The game leaves it to the computer how many there are; a
//! check that one history comes out the same on one thread and on eight has to say it.

use rayon::{ThreadPool, ThreadPoolBuilder};

/// Threads of one's own. Whatever is done by [`Hands::work`] is split among them alone.
pub struct Hands(ThreadPool);

impl Hands {
    pub fn new(many: usize) -> Hands { Hands(ThreadPoolBuilder::new().num_threads(many.max(1)).build().expect("a computer that runs a game can start a thread")) }
    pub fn many(&self) -> usize { self.0.current_num_threads() }
    pub fn work<T: Send>(&self, work: impl FnOnce() -> T + Send) -> T { self.0.install(work) }
}
