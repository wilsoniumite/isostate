//! Where do two things differ? Not only that they do.
//!
//! A fingerprint says that two states are not the same, and among some millions of numbers
//! that is little help. Here a thing is walked over just as it is written when it is kept,
//! so it needs nothing but the `Serialize` it has already. Every number, word and choice in
//! it is a **leaf** and has a path: `books.deals.rows[812].owed.0`. Two things are laid side
//! by side leaf by leaf, and the first that differ are told with their paths.
//!
//! The same walk finds everybody and every place that is named in a thing, with the list in which the name stands ([`names`]): nobody has to write down which lists
//! he keeps, and nobody can forget one.
//!
//! For finding faults. Nothing in a game asks for it.

use crate::ids::Name;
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

/// Where a name stands.
#[derive(Clone, Copy)]
pub struct Place<'a> { steps: &'a [Step], whose: &'a [Name] }

impl Place<'_> {
    /// The list: the fields that lead to it, without saying in which row. What stands as the key of a map ends in `[key]`.
    pub fn list(&self) -> String {
        let mut out = String::new();
        for step in self.steps {
            match step {
                Step::Field(name) => { if !out.is_empty() { out.push('.'); } out.push_str(name); }
                Step::Key(_) => out.push_str("[key]"),
                Step::Row(_) => {}
            }
        }
        out
    }
    /// And the very row.
    pub fn row(&self) -> String { path_of(self.steps) }
    /// In whose row it stands, the outermost first: a row of a [`crate::Table`] is his whose number it has, what stands in a map his who is its key, and what comes
    /// behind a field `id` his who is named there.
    pub fn whose(&self) -> &[Name] { self.whose }
}

/// Everybody and every place that is named in a thing, as it is written when it is kept. What is not kept (`#[serde(skip)]`) is not gone through: it is made again from
/// the rest whenever a game is fetched, so it names nobody whom the rest does not name.
pub fn names<T: Serialize>(thing: &T, each: &mut dyn FnMut(&Place, Name)) {
    let mut walk = Walk { path: Vec::new(), at: 0, what: What::Names(Listen { each, party: None, id: None, rows: None, whose: Vec::new(), heard: None }) };
    let _ = thing.serialize(&mut walk);
}

/// A number for every leaf, in order.
fn marks<T: Serialize>(thing: &T) -> Vec<u64> {
    let mut walk = Walk { path: Vec::new(), at: 0, what: What::Marks(Vec::new()) };
    // Only a leaf can fail, and none does.
    let _ = thing.serialize(&mut walk);
    match walk.what { What::Marks(marks) => marks, _ => Vec::new() }
}

/// The paths of some leaves and what stands there, by their number, which must rise.
fn told<T: Serialize>(thing: &T, wanted: &[usize]) -> Vec<(String, String)> {
    let mut walk = Walk { path: Vec::new(), at: 0, what: What::Told { wanted, out: Vec::new() } };
    let _ = thing.serialize(&mut walk);
    match walk.what { What::Told { out, .. } => out, _ => Vec::new() }
}

enum What<'a> {
    Marks(Vec<u64>),
    Told { wanted: &'a [usize], out: Vec<(String, String)> },
    Names(Listen<'a>),
}

struct Listen<'a> {
    each: &'a mut dyn FnMut(&Place, Name),
    /// The kind of party in which we are, the kind of id whose number comes next, and of the list that comes next whose rows it has.
    party: Option<&'static str>,
    id: Option<&'static str>,
    rows: Option<&'static str>,
    /// In whose rows we are, and the last name that was heard.
    whose: Vec<Name>,
    heard: Option<Name>,
}

#[derive(Clone, Copy)]
enum Step { Field(&'static str), Row(usize), Key(usize) }

struct Walk<'a> { path: Vec<Step>, at: usize, what: What<'a> }

type Way = Result<(), fmt::Error>;

fn path_of(steps: &[Step]) -> String {
    let mut path = String::new();
    for step in steps {
        match step {
            Step::Field(name) if path.is_empty() => path.push_str(name),
            Step::Field(name) => { path.push('.'); path.push_str(name); }
            Step::Row(n) => path.push_str(&format!("[{n}]")),
            Step::Key(n) => path.push_str(&format!("[key {n}]")),
        }
    }
    path
}

impl<'a> Walk<'a> {
    /// Whoever only listens for names.
    fn ear(&mut self) -> Option<&mut Listen<'a>> { if let What::Names(l) = &mut self.what { Some(l) } else { None } }

    fn leaf(&mut self, bits: u64, text: impl FnOnce() -> String) -> Way {
        match &mut self.what {
            What::Marks(marks) => marks.push(bits),
            What::Told { wanted, out } => {
                if wanted.get(out.len()) == Some(&self.at) { out.push((path_of(&self.path), text())); }
            }
            What::Names(l) => if let Some(name) = l.id.take().and_then(|id| Name::of(id, l.party, bits as u32)) {
                l.heard = Some(name);
                (l.each)(&Place { steps: &self.path, whose: &l.whose }, name);
            },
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
struct Inside<'w, 'a> {
    walk: &'w mut Walk<'a>,
    n: usize,
    named: bool,
    /// Whose rows they are, if this is the list of a table; and in how many rows of somebody we have stepped here and not out of again.
    by: Option<&'static str>,
    whose: usize,
}

impl<'a> Inside<'_, 'a> {
    fn row<T: Serialize + ?Sized>(&mut self, thing: &T) -> Way {
        self.n += 1;
        let whose = self.by.and_then(|by| Name::of(by, None, (self.n - 1) as u32));
        self.enters(whose);
        let way = self.walk.within(Step::Row(self.n - 1), thing);
        self.leaves();
        way
    }
    fn field<T: Serialize + ?Sized>(&mut self, name: &'static str, thing: &T) -> Way {
        if let Some(l) = self.walk.ear() { l.heard = None; }
        self.walk.within(Step::Field(name), thing)?;
        if name == "id" { let whose = self.walk.ear().and_then(|l| l.heard); self.enters(whose); }
        Ok(())
    }
    fn enters(&mut self, whose: Option<Name>) { if let (Some(l), Some(who)) = (self.walk.ear(), whose) { l.whose.push(who); self.whose += 1; } }
    fn leaves(&mut self) {
        let many = std::mem::take(&mut self.whose);
        if let Some(l) = self.walk.ear() { l.whose.truncate(l.whose.len() - many); }
    }
    fn over(mut self) -> Way {
        self.leaves();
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
    fn serialize_newtype_struct<T: Serialize + ?Sized>(self, of: &'static str, thing: &T) -> Way {
        if let Some(l) = self.ear() { match of.strip_prefix("rows by ") { Some(by) => l.rows = Some(by), None => l.id = Some(of) } }
        let way = thing.serialize(&mut *self);
        if let Some(l) = self.ear() { l.id = None; }
        way
    }
    fn serialize_newtype_variant<T: Serialize + ?Sized>(self, of: &'static str, n: u32, name: &'static str, thing: &T) -> Way {
        if of == "Party" && let Some(l) = self.ear() {
            // Whoever it is stands in this place, and not in one within it.
            l.party = Some(name);
            let way = thing.serialize(&mut *self);
            if let Some(l) = self.ear() { l.party = None; }
            return way;
        }
        self.leaf(n as u64, || name.to_string())?;
        self.within(Step::Field(name), thing)
    }
    fn serialize_seq(self, long: Option<usize>) -> Result<Inside<'w, 'a>, fmt::Error> {
        self.long(long)?;
        let by = self.ear().and_then(|l| l.rows.take());
        Ok(Inside { walk: self, n: 0, named: false, by, whose: 0 })
    }
    fn serialize_tuple(self, _: usize) -> Result<Inside<'w, 'a>, fmt::Error> { Ok(Inside { walk: self, n: 0, named: false, by: None, whose: 0 }) }
    fn serialize_tuple_struct(self, _: &'static str, _: usize) -> Result<Inside<'w, 'a>, fmt::Error> { Ok(Inside { walk: self, n: 0, named: false, by: None, whose: 0 }) }
    fn serialize_tuple_variant(self, _: &'static str, n: u32, name: &'static str, _: usize) -> Result<Inside<'w, 'a>, fmt::Error> {
        self.leaf(n as u64, || name.to_string())?;
        self.path.push(Step::Field(name));
        Ok(Inside { walk: self, n: 0, named: true, by: None, whose: 0 })
    }
    fn serialize_map(self, long: Option<usize>) -> Result<Inside<'w, 'a>, fmt::Error> {
        self.long(long)?;
        Ok(Inside { walk: self, n: 0, named: false, by: None, whose: 0 })
    }
    fn serialize_struct(self, of: &'static str, _: usize) -> Result<Inside<'w, 'a>, fmt::Error> {
        if let Some(l) = self.ear() { l.rows = of.strip_prefix("rows by "); }
        Ok(Inside { walk: self, n: 0, named: false, by: None, whose: 0 })
    }
    fn serialize_struct_variant(self, _: &'static str, n: u32, name: &'static str, _: usize) -> Result<Inside<'w, 'a>, fmt::Error> {
        self.leaf(n as u64, || name.to_string())?;
        self.path.push(Step::Field(name));
        Ok(Inside { walk: self, n: 0, named: true, by: None, whose: 0 })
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
        if let Some(l) = self.walk.ear() { l.heard = None; }
        self.walk.within(Step::Key(self.n - 1), key)?;
        let whose = self.walk.ear().and_then(|l| l.heard);
        self.enters(whose);
        Ok(())
    }
    fn serialize_value<T: Serialize + ?Sized>(&mut self, thing: &T) -> Way {
        let way = self.walk.within(Step::Row(self.n - 1), thing);
        self.leaves();
        way
    }
    fn end(self) -> Way { self.over() }
}
impl ser::SerializeStruct for Inside<'_, '_> {
    type Ok = ();
    type Error = fmt::Error;
    fn serialize_field<T: Serialize + ?Sized>(&mut self, name: &'static str, thing: &T) -> Way { self.field(name, thing) }
    fn end(self) -> Way { self.over() }
}
impl ser::SerializeStructVariant for Inside<'_, '_> {
    type Ok = ();
    type Error = fmt::Error;
    fn serialize_field<T: Serialize + ?Sized>(&mut self, name: &'static str, thing: &T) -> Way { self.field(name, thing) }
    fn end(self) -> Way { self.over() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;
    use serde::Serialize;
    use std::collections::BTreeMap;

    #[derive(Serialize)]
    enum What { Nothing, For(Party), Street { street: StreetId, m: f32 } }

    #[derive(Serialize)]
    struct House { id: MerchantId, owner: Option<GroupId> }

    #[derive(Serialize)]
    struct Memory { houses: Vec<(Party, u32)>, #[serde(serialize_with = "crate::rows_by::<WorksId, _, _>")] works: Vec<TownId>, by: BTreeMap<TownId, Option<GroupId>>, what: [What; 3], recipe: RecipeId, of: Table<FirmId, Vec<House>>, last: LinkId }

    /// Everybody is found with the list in which he stands, whatever stands round him, and no number that names nobody.
    #[test]
    fn whoever_is_named_is_found() {
        let memory = Memory {
            houses: vec![(Party::State, 3), (Party::Farms(TownId(4)), 5)],
            works: vec![TownId(3)],
            by: BTreeMap::from([(TownId(6), None), (TownId(7), Some(GroupId(8)))]),
            what: [What::For(Party::Works(WorksId(9))), What::Nothing, What::Street { street: StreetId(10), m: 11.0 }],
            recipe: RecipeId(12),
            of: Table::from_vec(vec![vec![], vec![House { id: MerchantId(13), owner: Some(GroupId(14)) }]]),
            last: LinkId(15),
        };
        let mut found = Vec::new();
        names(&memory, &mut |place, name| found.push((place.list(), place.row(), name, place.whose().to_vec())));
        let own = |list: &str, row: &str, name, whose: &[Name]| (list.to_string(), row.to_string(), name, whose.to_vec());
        let of = |list: &str, row: &str, name| own(list, row, name, &[]);
        let (firm, house) = (Name::Party(Party::Firm(FirmId(1))), Name::Party(Party::Merchant(MerchantId(13))));
        assert_eq!(found, [
            of("houses", "houses[1][0]", Name::Party(Party::Farms(TownId(4)))),
            own("works", "works[0]", Name::Town(TownId(3)), &[Name::Party(Party::Works(WorksId(0)))]),
            of("by[key]", "by[key 0]", Name::Town(TownId(6))),
            of("by[key]", "by[key 1]", Name::Town(TownId(7))),
            own("by", "by[1]", Name::Party(Party::Group(GroupId(8))), &[Name::Town(TownId(7))]),
            of("what.For", "what[0].For", Name::Party(Party::Works(WorksId(9)))),
            of("what.Street.street", "what[2].Street.street", Name::Street(StreetId(10))),
            own("of.rows.id", "of.rows[1][0].id", house, &[firm]),
            own("of.rows.owner", "of.rows[1][0].owner", Name::Party(Party::Group(GroupId(14))), &[firm, house]),
            of("last", "last", Name::Link(LinkId(15))),
        ]);
        // An id is kept as its bare number.
        assert_eq!(keep::to_bytes(&TownId(300)), keep::to_bytes(&300u32));
        assert_eq!(keep::from_bytes::<Table<FirmId, u32>>(&keep::to_bytes(&Table::<FirmId, u32>::from_vec(vec![5, 6]))).unwrap().rows(), [5, 6]);
    }
}
