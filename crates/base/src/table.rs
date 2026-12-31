//! Rows found by their id, and tables with two headings.

use crate::ids::Id;
use serde::{Deserialize, Serialize};
use std::marker::PhantomData;
use std::ops::{Index, IndexMut};

/// A list whose rows are found by one kind of id. Rows are added and never removed. One
/// owner does otherwise and says so: `books` gives the place of a promise that has long
/// been kept to a new one, or a region would drag every wage since 1750 along.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(bound(deserialize = "T: Deserialize<'de>"))]
pub struct Table<I, T> {
    rows: Vec<T>,
    #[serde(skip)]
    of: PhantomData<fn() -> I>,
}

/// For a plain list with a row for each of something: `#[serde(serialize_with = "base::rows_by::<TownId, _, _>")]` says so to whoever listens ([`crate::leaves::names`]). What is kept is the same.
pub fn rows_by<I: Id, T: Serialize, S: serde::Serializer>(rows: &T, to: S) -> Result<S::Ok, S::Error> { to.serialize_newtype_struct(I::ROWS, rows) }

/// As it would be derived, but that it says whose rows these are to whoever listens.
impl<I: Id, T: Serialize> Serialize for Table<I, T> {
    fn serialize<S: serde::Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut table = to.serialize_struct(I::ROWS, 1)?;
        table.serialize_field("rows", &self.rows)?;
        table.end()
    }
}

impl<I, T> Default for Table<I, T> {
    fn default() -> Self {
        Self { rows: Vec::new(), of: PhantomData }
    }
}

impl<I: Id, T> Table<I, T> {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn from_vec(rows: Vec<T>) -> Self {
        Self { rows, of: PhantomData }
    }
    pub fn filled(len: usize, value: T) -> Self
    where
        T: Clone,
    {
        Self::from_vec(vec![value; len])
    }
    pub fn add(&mut self, row: T) -> I {
        self.rows.push(row);
        I::new(self.rows.len() - 1)
    }
    /// The id the next row will get.
    pub fn next_id(&self) -> I {
        I::new(self.rows.len())
    }
    pub fn len(&self) -> usize {
        self.rows.len()
    }
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
    pub fn get(&self, id: I) -> Option<&T> {
        self.rows.get(id.index())
    }
    pub fn get_mut(&mut self, id: I) -> Option<&mut T> {
        self.rows.get_mut(id.index())
    }
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (I, &T)> + DoubleEndedIterator + '_ {
        self.rows.iter().enumerate().map(|(i, r)| (I::new(i), r))
    }
    pub fn iter_mut(&mut self) -> impl ExactSizeIterator<Item = (I, &mut T)> + '_ {
        self.rows.iter_mut().enumerate().map(|(i, r)| (I::new(i), r))
    }
    pub fn ids(&self) -> impl ExactSizeIterator<Item = I> + DoubleEndedIterator + use<I, T> {
        (0..self.rows.len()).map(I::new)
    }
    pub fn rows(&self) -> &[T] {
        &self.rows
    }
    pub fn rows_mut(&mut self) -> &mut [T] {
        &mut self.rows
    }
    /// Grows to `len` rows, for tables that follow another one.
    pub fn grow_to(&mut self, len: usize, value: T)
    where
        T: Clone,
    {
        if self.rows.len() < len {
            self.rows.resize(len, value);
        }
    }
}

impl<I: Id, T> Index<I> for Table<I, T> {
    type Output = T;
    #[inline]
    fn index(&self, id: I) -> &T {
        &self.rows[id.index()]
    }
}
impl<I: Id, T> IndexMut<I> for Table<I, T> {
    #[inline]
    fn index_mut(&mut self, id: I) -> &mut T {
        &mut self.rows[id.index()]
    }
}

/// A table with two headings, such as a price for each town and ware. New rows can
/// be added while a game runs (a town is founded); the columns stay as they are.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(bound(serialize = "T: Serialize", deserialize = "T: Deserialize<'de>"))]
pub struct Cross<R, C, T> {
    wide: usize,
    cells: Vec<T>,
    #[serde(skip)]
    of: PhantomData<fn() -> (R, C)>,
}

impl<R, C, T> Default for Cross<R, C, T> {
    fn default() -> Self {
        Self { wide: 0, cells: Vec::new(), of: PhantomData }
    }
}

impl<R: Id, C: Id, T: Clone + Default> Cross<R, C, T> {
    pub fn new(rows: usize, columns: usize) -> Self {
        Self { wide: columns, cells: vec![T::default(); rows * columns], of: PhantomData }
    }
    pub fn rows(&self) -> usize {
        if self.wide == 0 { 0 } else { self.cells.len() / self.wide }
    }
    pub fn columns(&self) -> usize {
        self.wide
    }
    pub fn grow_to(&mut self, rows: usize) {
        if self.cells.len() < rows * self.wide {
            self.cells.resize(rows * self.wide, T::default());
        }
    }
    pub fn row(&self, r: R) -> &[T] {
        &self.cells[r.index() * self.wide..(r.index() + 1) * self.wide]
    }
    pub fn row_mut(&mut self, r: R) -> &mut [T] {
        let wide = self.wide;
        &mut self.cells[r.index() * wide..(r.index() + 1) * wide]
    }
    /// Every row, apart, so that towns can be worked on at the same time.
    pub fn rows_apart(&mut self) -> std::slice::ChunksMut<'_, T> {
        let wide = self.wide.max(1);
        self.cells.chunks_mut(wide)
    }
    pub fn cells(&self) -> &[T] {
        &self.cells
    }
}

impl<R: Id, C: Id, T> Index<(R, C)> for Cross<R, C, T> {
    type Output = T;
    #[inline]
    fn index(&self, (r, c): (R, C)) -> &T {
        &self.cells[r.index() * self.wide + c.index()]
    }
}
impl<R: Id, C: Id, T> IndexMut<(R, C)> for Cross<R, C, T> {
    #[inline]
    fn index_mut(&mut self, (r, c): (R, C)) -> &mut T {
        &mut self.cells[r.index() * self.wide + c.index()]
    }
}
