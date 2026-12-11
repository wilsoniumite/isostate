//! A small reader for the crate's tables: comma-separated, a header line naming
//! the columns, lines beginning with '#' are comments. No field holds a comma.

use std::collections::HashMap;

pub struct Table {
    pub cols: HashMap<String, usize>,
    pub rows: Vec<Vec<String>>,
}

impl Table {
    pub fn parse(text: &str) -> Table {
        let mut lines = text.lines().map(|l| l.trim_end()).filter(|l| !l.is_empty() && !l.starts_with('#'));
        let head = lines.next().expect("a table with no header");
        let cols = head.split(',').enumerate().map(|(i, c)| (c.trim().to_string(), i)).collect();
        let rows = lines.map(|l| l.split(',').map(|f| f.trim().to_string()).collect()).collect();
        Table { cols, rows }
    }

    pub fn get<'a>(&self, row: &'a [String], col: &str) -> &'a str {
        let i = *self.cols.get(col).unwrap_or_else(|| panic!("no column {col}"));
        row.get(i).map(|s| s.as_str()).unwrap_or("")
    }

    pub fn num(&self, row: &[String], col: &str) -> Option<f64> {
        let s = self.get(row, col);
        if s.is_empty() { None } else { Some(s.parse().unwrap_or_else(|_| panic!("column {col}: {s} is not a number"))) }
    }
}
