//! Tables of f64 for the state. Most are dense and row-major. A works' orders
//! have a permanent row number, but need storage only while the works stands.
//!
//! `m[(r, c)]` reads like numpy's `m[r, c]`, and `m.row(r)` is `m[r]`.

use std::ops::{Index, IndexMut};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mat {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<f64>,
}

impl Mat {
    pub fn zeros(rows: usize, cols: usize) -> Mat {
        Mat::filled(rows, cols, 0.0)
    }

    pub fn filled(rows: usize, cols: usize, v: f64) -> Mat {
        Mat { rows, cols, data: vec![v; rows * cols] }
    }

    pub fn from_vec(rows: usize, cols: usize, data: Vec<f64>) -> Mat {
        assert_eq!(data.len(), rows * cols, "Mat::from_vec: {} values for a {rows}x{cols} matrix", data.len());
        Mat { rows, cols, data }
    }

    pub fn row(&self, r: usize) -> &[f64] {
        &self.data[r * self.cols..(r + 1) * self.cols]
    }

    pub fn row_mut(&mut self, r: usize) -> &mut [f64] {
        &mut self.data[r * self.cols..(r + 1) * self.cols]
    }

    pub fn fill(&mut self, v: f64) {
        self.data.iter_mut().for_each(|x| *x = v);
    }
}

impl Index<(usize, usize)> for Mat {
    type Output = f64;
    fn index(&self, (r, c): (usize, usize)) -> &f64 {
        debug_assert!(r < self.rows && c < self.cols);
        &self.data[r * self.cols + c]
    }
}

impl IndexMut<(usize, usize)> for Mat {
    fn index_mut(&mut self, (r, c): (usize, usize)) -> &mut f64 {
        debug_assert!(r < self.rows && c < self.cols);
        &mut self.data[r * self.cols + c]
    }
}

/// Capital orders by permanent works ID and good. A closed works still reads
/// as a row of zeroes, without keeping a whole row of goods for the rest of
/// the run. The rows in use keep the same goods order and precision as Mat.
#[derive(Clone, Debug, Default)]
pub struct FirmOrders {
    slots: Vec<Option<Box<[f64]>>>,
    zero: Box<[f64]>,
}

impl FirmOrders {
    pub fn zeros(rows: usize, cols: usize) -> Self {
        Self { slots: vec![None; rows], zero: vec![0.0; cols].into_boxed_slice() }
    }

    pub fn rows(&self) -> usize {
        self.slots.len()
    }

    pub fn cols(&self) -> usize {
        self.zero.len()
    }

    pub fn allocated_rows(&self) -> usize {
        self.slots.iter().filter(|row| row.is_some()).count()
    }

    pub(crate) fn open(&mut self, f: usize) -> &mut [f64] {
        if f == self.rows() {
            self.slots.push(None);
        }
        self.row_mut(f)
    }

    pub(crate) fn clear_row(&mut self, f: usize) {
        self.slots[f] = None;
    }

    pub fn row(&self, f: usize) -> &[f64] {
        self.slots[f].as_deref().unwrap_or(&self.zero)
    }

    pub fn row_mut(&mut self, f: usize) -> &mut [f64] {
        self.slots[f].get_or_insert_with(|| self.zero.clone())
    }
}

impl Index<(usize, usize)> for FirmOrders {
    type Output = f64;
    fn index(&self, (f, g): (usize, usize)) -> &f64 {
        &self.row(f)[g]
    }
}

impl IndexMut<(usize, usize)> for FirmOrders {
    fn index_mut(&mut self, (f, g): (usize, usize)) -> &mut f64 {
        &mut self.row_mut(f)[g]
    }
}

impl PartialEq for FirmOrders {
    fn eq(&self, other: &Self) -> bool {
        self.cols() == other.cols() && self.rows() == other.rows() && (0..self.rows()).all(|f| self.row(f) == other.row(f))
    }
}

// kept in a saved game (state_file.rs)
crate::state_file::keep!(FirmOrders { slots, zero });
