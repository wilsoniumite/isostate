//! What only those have who are there.
//!
//! A number is never given twice, so whoever was there once keeps his row for good: after a hundred years a country has eighty households that are no more for
//! each that lives, and four works that are gone for each that stands. Of those a stone is enough: a name, a town, a day, an heir. What the living have beside
//! that lies in a [`Life`], and it is let go of when they go. So a row that is over weighs next to nothing in memory, in the picture of the month and in a kept
//! year, and it still has its number and its place in the list.
//!
//! Nobody has to ask first whether somebody is still there. Whoever asks one who is gone for his coin, his rooms or his hands reads what nobody has.

use serde::{Deserialize, Serialize};
use std::ops::{Deref, DerefMut};
use std::sync::Arc;

/// Shared, so that a picture of the whole board is made without copying anybody.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Life<T>(Option<Arc<T>>);

/// What is read of one who is no more. Written by [`crate::nobody!`].
pub trait Nobody: Sized + 'static {
    fn nobody() -> &'static Self;
}

/// Says that whoever is gone has nothing of all that: what `Default` says.
#[macro_export]
macro_rules! nobody {
    ($what:ty) => {
        impl $crate::life::Nobody for $what {
            fn nobody() -> &'static Self {
                static NOBODY: std::sync::LazyLock<$what> = std::sync::LazyLock::new(Default::default);
                &NOBODY
            }
        }
    };
}

impl<T> Life<T> {
    pub fn new(what: T) -> Self { Self(Some(Arc::new(what))) }
    /// He is no more, and all of it is let go of.
    pub fn end(&mut self) { self.0 = None; }
    pub fn is_over(&self) -> bool { self.0.is_none() }
}

/// Of one who has never been there.
impl<T> Default for Life<T> {
    fn default() -> Self { Self(None) }
}

impl<T: Nobody> Deref for Life<T> {
    type Target = T;
    #[inline]
    fn deref(&self) -> &T { self.0.as_deref().unwrap_or_else(|| T::nobody()) }
}

/// Whoever writes something down of him brings him to life, so nobody does who goes through a whole list.
impl<T: Nobody + Clone + Default> DerefMut for Life<T> {
    fn deref_mut(&mut self) -> &mut T { Arc::make_mut(self.0.get_or_insert_with(Default::default)) }
}
