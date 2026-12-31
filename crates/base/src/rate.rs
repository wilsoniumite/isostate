//! How much of something in how long a time. What is sold in a month, earned in a year or eaten in a day is a type of its
//! own round the bare figure, so a sum that puts a week's to a year's does not compile, and nobody has to read in a
//! comment what the figure is of that somebody else wrote.
//!
//! ```compile_fail
//! use base::{ByWeek, ByYear};
//! let wrong = ByWeek::of(3.0) + ByYear::of(150.0);
//! ```
//! ```
//! use base::{ByWeek, ByYear};
//! let right = ByWeek::of(3.0).a_year() + ByYear::of(150.0);
//! assert!(right > ByYear::of(306.0) && right < ByYear::of(307.0));
//! ```
//!
//! **Whoever turns one time into another does it here**: [`Per::a_day`], [`Per::a_week`], [`Per::a_month`], [`Per::a_year`],
//! and [`Per::over`] for so many days. How long a week, a month and a year are stands here too.
//!
//! What it is not for: an hour's pay, a price, a share, weeks that something lasts. And what somebody does *on each day that
//! is worked* is no figure by the day: there are six of these in a week ([`calendar`](crate::calendar) knows only the seven).
//!
//! In a save it is the bare figure.

use crate::calendar::DAYS_IN_YEAR;
use crate::{Amount, Coin, Price};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::fmt;
use std::iter::Sum;
use std::marker::PhantomData;
use std::ops::{Add, AddAssign, Div, Mul, MulAssign, Neg, Sub, SubAssign};

/// Days in each.
pub const WEEK: f64 = 7.0;
/// The month of the board: what passed in the last thirty days, gliding.
pub const MONTH: f64 = 30.0;
pub const YEAR: f64 = DAYS_IN_YEAR as f64;

pub const WEEKS_IN_YEAR: f64 = YEAR / WEEK;
/// The part of a year that a week is.
pub const WEEK_IN_YEARS: f64 = WEEK / YEAR;
pub const WEEKS_IN_MONTH: f64 = MONTH / WEEK;
pub const MONTHS_IN_YEAR: f64 = 12.0;
pub const MONTH_IN_YEARS: f64 = 1.0 / 12.0;
/// Weeks in a twelfth of a year.
pub const WEEKS_IN_TWELFTH: f64 = YEAR / WEEK / 12.0;
/// The same where whoever asks takes the board's month for the thirty days that it is, and not for a twelfth of a year.
pub const THIRTIES_IN_YEAR: f64 = YEAR / MONTH;

/// So much of something `T` in a time `D`. It is written [`ByDay`], [`ByWeek`], [`ByMonth`] and [`ByYear`]. `.0` is what comes together in one
/// such time: the tonnes of a month, the pounds of a year.
#[derive(Serialize, Deserialize)]
#[serde(transparent, bound(serialize = "T: Serialize", deserialize = "T: Deserialize<'de>"))]
pub struct Per<D, T>(pub T, #[serde(skip)] PhantomData<fn() -> D>);

pub type ByDay<T> = Per<ADay, T>;
pub type ByWeek<T> = Per<AWeek, T>;
pub type ByMonth<T> = Per<AMonth, T>;
pub type ByYear<T> = Per<AYear, T>;

/// The four times. Nobody ever holds one of these.
pub enum ADay {}
pub enum AWeek {}
pub enum AMonth {}
pub enum AYear {}

/// What such a figure can be made of.
pub trait Figure: Copy + PartialOrd {
    const NONE: Self;
    fn to_f64(self) -> f64;
    fn from_f64(x: f64) -> Self;
    fn lesser(self, o: Self) -> Self;
    fn greater(self, o: Self) -> Self;
}
impl Figure for f64 {
    const NONE: f64 = 0.0;
    fn to_f64(self) -> f64 { self }
    fn from_f64(x: f64) -> f64 { x }
    fn lesser(self, o: f64) -> f64 { self.min(o) }
    fn greater(self, o: f64) -> f64 { self.max(o) }
}
impl Figure for f32 {
    const NONE: f32 = 0.0;
    fn to_f64(self) -> f64 { self as f64 }
    fn from_f64(x: f64) -> f32 { x as f32 }
    fn lesser(self, o: f32) -> f32 { self.min(o) }
    fn greater(self, o: f32) -> f32 { self.max(o) }
}
macro_rules! whole { ($($name:ident),*) => { $(impl Figure for $name {
    const NONE: $name = $name(0);
    fn to_f64(self) -> f64 { self.to_f64() }
    fn from_f64(x: f64) -> $name { $name::from_f64(x) }
    fn lesser(self, o: $name) -> $name { Ord::min(self, o) }
    fn greater(self, o: $name) -> $name { Ord::max(self, o) }
})* } }
whole!(Coin, Amount, Price);

// One time into another.
impl<T: Figure> ByDay<T> {
    pub fn a_week(self) -> ByWeek<f64> { Per::of(self.0.to_f64() * WEEK) }
    pub fn a_month(self) -> ByMonth<f64> { Per::of(self.0.to_f64() * MONTH) }
    pub fn a_year(self) -> ByYear<f64> { Per::of(self.0.to_f64() * YEAR) }
    pub fn over(self, days: f64) -> f64 { self.0.to_f64() * days }
}
impl<T: Figure> ByWeek<T> {
    pub fn a_day(self) -> ByDay<f64> { Per::of(self.0.to_f64() / WEEK) }
    pub fn a_month(self) -> ByMonth<f64> { Per::of(self.0.to_f64() * MONTH / WEEK) }
    pub fn a_year(self) -> ByYear<f64> { Per::of(self.0.to_f64() * WEEKS_IN_YEAR) }
    pub fn over(self, days: f64) -> f64 { self.0.to_f64() * days / WEEK }
}
impl<T: Figure> ByMonth<T> {
    pub fn a_day(self) -> ByDay<f64> { Per::of(self.0.to_f64() / MONTH) }
    pub fn a_week(self) -> ByWeek<f64> { Per::of(self.0.to_f64() * WEEK / MONTH) }
    pub fn a_year(self) -> ByYear<f64> { Per::of(self.0.to_f64() * MONTHS_IN_YEAR) }
    pub fn over(self, days: f64) -> f64 { self.0.to_f64() * days / MONTH }
}
// The same with the last bit rounded otherwise, as the sums stood that were done by hand.
impl<T: Figure> ByMonth<T> {
    pub fn a_week_b(self) -> ByWeek<f64> { Per::of(self.0.to_f64() / WEEKS_IN_MONTH) }
    pub fn a_week_c(self) -> ByWeek<f64> { Per::of(self.0.to_f64() * (WEEK / MONTH)) }
    pub fn a_year_b(self) -> ByYear<f64> { Per::of(self.0.to_f64() * THIRTIES_IN_YEAR) }
    /// The month taken for the thirty days that it is, and not for a twelfth of a year.
    pub fn a_year_of_thirties(self) -> ByYear<f64> { Per::of(self.0.to_f64() * YEAR / MONTH) }
    /// The month taken for a twelfth of a year.
    pub fn a_week_of_a_twelfth(self) -> ByWeek<f64> { Per::of(self.0.to_f64() / (YEAR / WEEK / 12.0)) }
}
impl<T: Figure> ByWeek<T> {
    pub fn a_month_b(self) -> ByMonth<f64> { Per::of(self.0.to_f64() * WEEKS_IN_MONTH) }
    /// A month that is a twelfth of a year.
    pub fn a_twelfth(self) -> ByMonth<f64> { Per::of(self.0.to_f64() * (YEAR / WEEK / 12.0)) }
    pub fn a_year_b(self) -> ByYear<f64> { Per::of(self.0.to_f64() * YEAR / WEEK) }
}
impl<T: Figure> ByYear<T> {
    pub fn a_week_b(self) -> ByWeek<f64> { Per::of(self.0.to_f64() * (WEEK / YEAR)) }
    pub fn a_week_c(self) -> ByWeek<f64> { Per::of(self.0.to_f64() * WEEK / YEAR) }
    pub fn a_month_b(self) -> ByMonth<f64> { Per::of(self.0.to_f64() / THIRTIES_IN_YEAR) }
}
impl<T: Figure> ByYear<T> {
    pub fn a_day(self) -> ByDay<f64> { Per::of(self.0.to_f64() / YEAR) }
    pub fn a_week(self) -> ByWeek<f64> { Per::of(self.0.to_f64() / WEEKS_IN_YEAR) }
    pub fn a_month(self) -> ByMonth<f64> { Per::of(self.0.to_f64() / MONTHS_IN_YEAR) }
    pub fn over(self, days: f64) -> f64 { self.0.to_f64() * days / YEAR }
}

impl<D, T> Per<D, T> {
    pub const fn of(much: T) -> Self { Per(much, PhantomData) }
}
impl<D, T: Figure> Per<D, T> {
    pub const NONE: Self = Per::of(T::NONE);
    /// To reckon with.
    pub fn to_f64(self) -> Per<D, f64> { Per::of(self.0.to_f64()) }
    /// As a page keeps it: rounded to what it is kept in.
    pub fn kept<U: Figure>(self) -> Per<D, U> { Per::of(U::from_f64(self.0.to_f64())) }
    /// More than none.
    pub fn is_some(self) -> bool { self.0 > T::NONE }
    pub fn is_none(self) -> bool { self.0 == T::NONE }
    pub fn at_least_none(self) -> Self { self.max(Self::NONE) }
    pub fn min(self, o: Self) -> Self { Per::of(self.0.lesser(o.0)) }
    pub fn max(self, o: Self) -> Self { Per::of(self.0.greater(o.0)) }
}
impl<D> Per<D, f64> {
    pub fn total_cmp(&self, o: &Self) -> Ordering { self.0.total_cmp(&o.0) }
    pub fn clamp(self, lo: Self, hi: Self) -> Self { Per::of(self.0.clamp(lo.0, hi.0)) }
}
impl<D> Per<D, f32> { pub fn total_cmp(&self, o: &Self) -> Ordering { self.0.total_cmp(&o.0) } }
impl<D> Per<D, Amount> {
    /// What so much costs in the same time.
    pub fn at(self, price: Price) -> Per<D, Coin> { Per::of(price.of(self.0)) }
}

// Two of one kind add up, and one is so many times the other; a share of one is one.
impl<D, T: Add<Output = T>> Add for Per<D, T> { type Output = Self; fn add(self, o: Self) -> Self { Per::of(self.0 + o.0) } }
impl<D, T: Sub<Output = T>> Sub for Per<D, T> { type Output = Self; fn sub(self, o: Self) -> Self { Per::of(self.0 - o.0) } }
impl<D, T: Neg<Output = T>> Neg for Per<D, T> { type Output = Self; fn neg(self) -> Self { Per::of(-self.0) } }
impl<D, T: AddAssign> AddAssign for Per<D, T> { fn add_assign(&mut self, o: Self) { self.0 += o.0 } }
impl<D, T: SubAssign> SubAssign for Per<D, T> { fn sub_assign(&mut self, o: Self) { self.0 -= o.0 } }
impl<D, T: Sum> Sum for Per<D, T> { fn sum<I: Iterator<Item = Self>>(it: I) -> Self { Per::of(it.map(|x| x.0).sum()) } }
impl<D> Div for Per<D, f64> { type Output = f64; fn div(self, o: Self) -> f64 { self.0 / o.0 } }
impl<D> Div for Per<D, f32> { type Output = f32; fn div(self, o: Self) -> f32 { self.0 / o.0 } }
impl<D> Mul<f64> for Per<D, f64> { type Output = Self; fn mul(self, n: f64) -> Self { Per::of(self.0 * n) } }
impl<D> Mul<f32> for Per<D, f32> { type Output = Self; fn mul(self, n: f32) -> Self { Per::of(self.0 * n) } }
impl<D> Mul<Per<D, f64>> for f64 { type Output = Per<D, f64>; fn mul(self, r: Per<D, f64>) -> Per<D, f64> { Per::of(self * r.0) } }
impl<D> Mul<Per<D, f32>> for f32 { type Output = Per<D, f32>; fn mul(self, r: Per<D, f32>) -> Per<D, f32> { Per::of(self * r.0) } }
impl<D> Div<f64> for Per<D, f64> { type Output = Self; fn div(self, n: f64) -> Self { Per::of(self.0 / n) } }
impl<D> Div<f32> for Per<D, f32> { type Output = Self; fn div(self, n: f32) -> Self { Per::of(self.0 / n) } }
impl<D, T: MulAssign> MulAssign<T> for Per<D, T> { fn mul_assign(&mut self, n: T) { self.0 *= n } }

// What every number can do. Written out, since `derive` would ask the same of `D`, which is nothing.
impl<D, T: Copy> Copy for Per<D, T> {}
impl<D, T: Clone> Clone for Per<D, T> { fn clone(&self) -> Self { Per::of(self.0.clone()) } }
impl<D, T: Default> Default for Per<D, T> { fn default() -> Self { Per::of(T::default()) } }
impl<D, T: PartialEq> PartialEq for Per<D, T> { fn eq(&self, o: &Self) -> bool { self.0 == o.0 } }
impl<D, T: Eq> Eq for Per<D, T> {}
impl<D, T: PartialOrd> PartialOrd for Per<D, T> { fn partial_cmp(&self, o: &Self) -> Option<Ordering> { self.0.partial_cmp(&o.0) } }
impl<D, T: Ord> Ord for Per<D, T> { fn cmp(&self, o: &Self) -> Ordering { self.0.cmp(&o.0) } }
impl<D, T: fmt::Display> fmt::Display for Per<D, T> { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { self.0.fmt(f) } }
impl<D, T: fmt::Debug> fmt::Debug for Per<D, T> { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { self.0.fmt(f) } }
