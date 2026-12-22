//! Where do two things differ? Not only that they do.
//!
//! A fingerprint says that two states are not the same, and among some millions of numbers
//! that is little help. Here a thing is walked over just as it is written when it is kept,
//! so it needs nothing but the `Serialize` it has already. Every number, word and choice in
//! it is a **leaf** and has a path: `books.deals.rows[812].owed.0`. Two things are laid side
//! by side leaf by leaf, and the first that differ are told with their paths.
//!
//! For finding faults. Nothing in a game asks for it.

use serde::ser::{self, Serialize};
use std::fmt::{self, Display};

/// One place in which two things differ, and what stands there in each.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Difference { pub path: String, pub one: String, pub other: String }

impl Display for Difference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}: {} and {}", self.path, self.one, self.other) }
}

/// All in which two things differ.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Differences {
    /// How many leaves. Where one has a row more than the other, all behind it are counted.
    pub leaves: usize,
    pub first: Vec<Difference>,
}

/// Lays two things side by side and tells of the first so many places in which they differ.
pub fn differences<T: Serialize>(one: &T, other: &T, most: usize) -> Differences {
    let (a, b) = (marks(one), marks(other));
    let long = a.len().max(b.len());
    let apart: Vec<usize> = (0..long).filter(|n| a.get(*n) != b.get(*n)).collect();
    let wanted = &apart[..apart.len().min(most)];
    let (a, b) = (told(one, wanted), told(other, wanted));
    let nothing = || ("nothing".to_string(), "nothing".to_string());
    let first = (0..wanted.len())
        .map(|n| {
            let (one, other) = (a.get(n).cloned(), b.get(n).cloned());
            let path = one.as_ref().or(other.as_ref()).map_or(String::new(), |t| t.0.clone());
            Difference { path, one: one.unwrap_or_else(nothing).1, other: other.unwrap_or_else(nothing).1 }
        })
        .collect();
    Differences { leaves: apart.len(), first }
}

/// A number for every leaf, in order.
fn marks<T: Serialize>(thing: &T) -> Vec<u64> {
    let mut walk = Walk { path: Vec::new(), at: 0, what: What::Marks(Vec::new()) };
    // Only a leaf can fail, and none does.
    let _ = thing.serialize(&mut walk);
    match walk.what { What::Marks(marks) => marks, What::Told { .. } => Vec::new() }
}

/// The paths of some leaves and what stands there, by their number, which must rise.
fn told<T: Serialize>(thing: &T, wanted: &[usize]) -> Vec<(String, String)> {
    let mut walk = Walk { path: Vec::new(), at: 0, what: What::Told { wanted, out: Vec::new() } };
    let _ = thing.serialize(&mut walk);
    match walk.what { What::Told { out, .. } => out, What::Marks(_) => Vec::new() }
}

enum What<'a> {
    Marks(Vec<u64>),
    Told { wanted: &'a [usize], out: Vec<(String, String)> },
}

#[derive(Clone, Copy)]
enum Step { Field(&'static str), Row(usize), Key(usize) }

struct Walk<'a> { path: Vec<Step>, at: usize, what: What<'a> }

type Way = Result<(), fmt::Error>;

impl Walk<'_> {
    fn leaf(&mut self, bits: u64, text: impl FnOnce() -> String) -> Way {
        match &mut self.what {
            What::Marks(marks) => marks.push(bits),
            What::Told { wanted, out } => {
                if wanted.get(out.len()) == Some(&self.at) {
                    let mut path = String::new();
                    for step in &self.path {
                        match step {
                            Step::Field(name) if path.is_empty() => path.push_str(name),
                            Step::Field(name) => { path.push('.'); path.push_str(name); }
                            Step::Row(n) => path.push_str(&format!("[{n}]")),
                            Step::Key(n) => path.push_str(&format!("[key {n}]")),
                        }
                    }
                    out.push((path, text()));
                }
            }
        }
        self.at += 1;
        Ok(())
    }

    fn within<T: Serialize + ?Sized>(&mut self, step: Step, thing: &T) -> Way {
        self.path.push(step);
        let way = thing.serialize(&mut *self);
        self.path.pop();
        way
    }

    /// How long a list is, as a leaf of its own: that two are of unequal length is told
    /// before what stands in them.
    fn long(&mut self, long: Option<usize>) -> Way { self.leaf(long.unwrap_or(0) as u64, || format!("{} rows", long.unwrap_or(0))) }
}

fn of_bytes(bytes: &[u8]) -> u64 { crate::keep::fingerprint(bytes) }

/// Whatever has things inside. Counts them, for their paths.
struct Inside<'w, 'a> { walk: &'w mut Walk<'a>, n: usize, named: bool }

impl<'a> Inside<'_, 'a> {
    fn row<T: Serialize + ?Sized>(&mut self, thing: &T) -> Way {
        self.n += 1;
        self.walk.within(Step::Row(self.n - 1), thing)
    }
    fn over(self) -> Way {
        if self.named { self.walk.path.pop(); }
        Ok(())
    }
}

impl<'w, 'a> ser::Serializer for &'w mut Walk<'a> {
    type Ok = ();
    type Error = fmt::Error;
    type SerializeSeq = Inside<'w, 'a>;
    type SerializeTuple = Inside<'w, 'a>;
    type SerializeTupleStruct = Inside<'w, 'a>;
    type SerializeTupleVariant = Inside<'w, 'a>;
    type SerializeMap = Inside<'w, 'a>;
    type SerializeStruct = Inside<'w, 'a>;
    type SerializeStructVariant = Inside<'w, 'a>;

    /// As it is kept, and not as it is shown.
    fn is_human_readable(&self) -> bool { false }

    fn serialize_bool(self, v: bool) -> Way { self.leaf(v as u64, || v.to_string()) }
    fn serialize_i8(self, v: i8) -> Way { self.leaf(v as u64, || v.to_string()) }
    fn serialize_i16(self, v: i16) -> Way { self.leaf(v as u64, || v.to_string()) }
    fn serialize_i32(self, v: i32) -> Way { self.leaf(v as u64, || v.to_string()) }
    fn serialize_i64(self, v: i64) -> Way { self.leaf(v as u64, || v.to_string()) }
    fn serialize_u8(self, v: u8) -> Way { self.leaf(v as u64, || v.to_string()) }
    fn serialize_u16(self, v: u16) -> Way { self.leaf(v as u64, || v.to_string()) }
    fn serialize_u32(self, v: u32) -> Way { self.leaf(v as u64, || v.to_string()) }
    fn serialize_u64(self, v: u64) -> Way { self.leaf(v, || v.to_string()) }
    // By their bits, since -0 and 0 are kept apart as well.
    fn serialize_f32(self, v: f32) -> Way { self.leaf(v.to_bits() as u64, || format!("{v:?}")) }
    fn serialize_f64(self, v: f64) -> Way { self.leaf(v.to_bits(), || format!("{v:?}")) }
    fn serialize_char(self, v: char) -> Way { self.leaf(v as u64, || v.to_string()) }
    fn serialize_str(self, v: &str) -> Way { self.leaf(of_bytes(v.as_bytes()), || format!("{v:?}")) }
    fn serialize_bytes(self, v: &[u8]) -> Way { self.leaf(of_bytes(v), || format!("{} bytes, marked {:016x}", v.len(), of_bytes(v))) }
    fn serialize_none(self) -> Way { self.leaf(0, || "none".to_string()) }
    fn serialize_some<T: Serialize + ?Sized>(self, thing: &T) -> Way {
        self.leaf(1, || "some".to_string())?;
        thing.serialize(self)
    }
    fn serialize_unit(self) -> Way { Ok(()) }
    fn serialize_unit_struct(self, _: &'static str) -> Way { Ok(()) }
    fn serialize_unit_variant(self, _: &'static str, n: u32, name: &'static str) -> Way { self.leaf(n as u64, || name.to_string()) }
    fn serialize_newtype_struct<T: Serialize + ?Sized>(self, _: &'static str, thing: &T) -> Way { thing.serialize(self) }
    fn serialize_newtype_variant<T: Serialize + ?Sized>(self, _: &'static str, n: u32, name: &'static str, thing: &T) -> Way {
        self.leaf(n as u64, || name.to_string())?;
        self.within(Step::Field(name), thing)
    }
    fn serialize_seq(self, long: Option<usize>) -> Result<Inside<'w, 'a>, fmt::Error> {
        self.long(long)?;
        Ok(Inside { walk: self, n: 0, named: false })
    }
    fn serialize_tuple(self, _: usize) -> Result<Inside<'w, 'a>, fmt::Error> { Ok(Inside { walk: self, n: 0, named: false }) }
    fn serialize_tuple_struct(self, _: &'static str, _: usize) -> Result<Inside<'w, 'a>, fmt::Error> { Ok(Inside { walk: self, n: 0, named: false }) }
    fn serialize_tuple_variant(self, _: &'static str, n: u32, name: &'static str, _: usize) -> Result<Inside<'w, 'a>, fmt::Error> {
        self.leaf(n as u64, || name.to_string())?;
        self.path.push(Step::Field(name));
        Ok(Inside { walk: self, n: 0, named: true })
    }
    fn serialize_map(self, long: Option<usize>) -> Result<Inside<'w, 'a>, fmt::Error> {
        self.long(long)?;
        Ok(Inside { walk: self, n: 0, named: false })
    }
    fn serialize_struct(self, _: &'static str, _: usize) -> Result<Inside<'w, 'a>, fmt::Error> { Ok(Inside { walk: self, n: 0, named: false }) }
    fn serialize_struct_variant(self, _: &'static str, n: u32, name: &'static str, _: usize) -> Result<Inside<'w, 'a>, fmt::Error> {
        self.leaf(n as u64, || name.to_string())?;
        self.path.push(Step::Field(name));
        Ok(Inside { walk: self, n: 0, named: true })
    }
}

impl ser::SerializeSeq for Inside<'_, '_> {
    type Ok = ();
    type Error = fmt::Error;
    fn serialize_element<T: Serialize + ?Sized>(&mut self, thing: &T) -> Way { self.row(thing) }
    fn end(self) -> Way { self.over() }
}
impl ser::SerializeTuple for Inside<'_, '_> {
    type Ok = ();
    type Error = fmt::Error;
    fn serialize_element<T: Serialize + ?Sized>(&mut self, thing: &T) -> Way { self.row(thing) }
    fn end(self) -> Way { self.over() }
}
impl ser::SerializeTupleStruct for Inside<'_, '_> {
    type Ok = ();
    type Error = fmt::Error;
    fn serialize_field<T: Serialize + ?Sized>(&mut self, thing: &T) -> Way { self.row(thing) }
    fn end(self) -> Way { self.over() }
}
impl ser::SerializeTupleVariant for Inside<'_, '_> {
    type Ok = ();
    type Error = fmt::Error;
    fn serialize_field<T: Serialize + ?Sized>(&mut self, thing: &T) -> Way { self.row(thing) }
    fn end(self) -> Way { self.over() }
}
impl ser::SerializeMap for Inside<'_, '_> {
    type Ok = ();
    type Error = fmt::Error;
    fn serialize_key<T: Serialize + ?Sized>(&mut self, key: &T) -> Way {
        self.n += 1;
        self.walk.within(Step::Key(self.n - 1), key)
    }
    fn serialize_value<T: Serialize + ?Sized>(&mut self, thing: &T) -> Way { self.walk.within(Step::Row(self.n - 1), thing) }
    fn end(self) -> Way { self.over() }
}
impl ser::SerializeStruct for Inside<'_, '_> {
    type Ok = ();
    type Error = fmt::Error;
    fn serialize_field<T: Serialize + ?Sized>(&mut self, name: &'static str, thing: &T) -> Way { self.walk.within(Step::Field(name), thing) }
    fn end(self) -> Way { self.over() }
}
impl ser::SerializeStructVariant for Inside<'_, '_> {
    type Ok = ();
    type Error = fmt::Error;
    fn serialize_field<T: Serialize + ?Sized>(&mut self, name: &'static str, thing: &T) -> Way { self.walk.within(Step::Field(name), thing) }
    fn end(self) -> Way { self.over() }
}
