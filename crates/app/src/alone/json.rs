//! Anything that can be kept, written so that other programs can read it. A map whose keys are no
//! words and no numbers becomes a list of pairs. What is no number becomes null.

use serde::ser::*;
use std::fmt::{Display, Formatter};
use std::io::{self, Write};

#[derive(Debug)]
pub(crate) struct Bad(String);
impl Display for Bad { fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result { f.write_str(&self.0) } }
impl std::error::Error for Bad {}
impl Error for Bad { fn custom<T: Display>(m: T) -> Self { Bad(m.to_string()) } }
impl From<io::Error> for Bad { fn from(e: io::Error) -> Self { Bad(e.to_string()) } }

pub(crate) struct Json<W: Write>(pub W);

pub(crate) fn text<T: Serialize + ?Sized>(what: &T) -> Result<Vec<u8>, Bad> { let mut out = Vec::new(); what.serialize(&mut Json(&mut out))?; Ok(out) }

fn word(to: &mut impl Write, s: &str) -> io::Result<()> {
    to.write_all(b"\"")?;
    for c in s.chars() {
        match c {
            '"' => to.write_all(b"\\\"")?,
            '\\' => to.write_all(b"\\\\")?,
            '\n' => to.write_all(b"\\n")?,
            c if (c as u32) < 32 => write!(to, "\\u{:04x}", c as u32)?,
            c => write!(to, "{c}")?,
        }
    }
    to.write_all(b"\"")
}

pub(crate) struct Many<'a, W: Write> { to: &'a mut Json<W>, first: bool, end: &'static [u8], pairs: Option<bool>, key: Vec<u8> }

impl<W: Write> Many<'_, W> {
    fn comma(&mut self) -> io::Result<()> { if !std::mem::replace(&mut self.first, false) { self.to.0.write_all(b",")?; } Ok(()) }
    fn put<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Bad> { self.comma()?; v.serialize(&mut *self.to) }
    fn field<T: Serialize + ?Sized>(&mut self, k: &str, v: &T) -> Result<(), Bad> { self.comma()?; word(&mut self.to.0, k)?; self.to.0.write_all(b":")?; v.serialize(&mut *self.to) }
    fn over(self) -> Result<(), Bad> { Ok(self.to.0.write_all(self.end)?) }
}

macro_rules! plain { ($($f:ident $t:ty),*) => { $(fn $f(self, v: $t) -> Result<(), Bad> { Ok(write!(self.0, "{v}")?) })* } }

impl<'a, W: Write> Serializer for &'a mut Json<W> {
    type Ok = ();
    type Error = Bad;
    type SerializeSeq = Many<'a, W>;
    type SerializeTuple = Many<'a, W>;
    type SerializeTupleStruct = Many<'a, W>;
    type SerializeTupleVariant = Many<'a, W>;
    type SerializeMap = Many<'a, W>;
    type SerializeStruct = Many<'a, W>;
    type SerializeStructVariant = Many<'a, W>;
    plain!(serialize_bool bool, serialize_i8 i8, serialize_i16 i16, serialize_i32 i32, serialize_i64 i64, serialize_i128 i128, serialize_u8 u8, serialize_u16 u16, serialize_u32 u32, serialize_u64 u64, serialize_u128 u128);
    fn serialize_f32(self, v: f32) -> Result<(), Bad> { if v.is_finite() { Ok(write!(self.0, "{v:e}")?) } else { self.serialize_unit() } }
    fn serialize_f64(self, v: f64) -> Result<(), Bad> { if v.is_finite() { Ok(write!(self.0, "{v:e}")?) } else { self.serialize_unit() } }
    fn serialize_char(self, v: char) -> Result<(), Bad> { self.serialize_str(&v.to_string()) }
    fn serialize_str(self, v: &str) -> Result<(), Bad> { Ok(word(&mut self.0, v)?) }
    fn serialize_bytes(self, v: &[u8]) -> Result<(), Bad> { Ok(write!(self.0, "\"{} bytes\"", v.len())?) }
    fn serialize_none(self) -> Result<(), Bad> { self.serialize_unit() }
    fn serialize_some<T: Serialize + ?Sized>(self, v: &T) -> Result<(), Bad> { v.serialize(self) }
    fn serialize_unit(self) -> Result<(), Bad> { Ok(self.0.write_all(b"null")?) }
    fn serialize_unit_struct(self, _: &'static str) -> Result<(), Bad> { self.serialize_unit() }
    fn serialize_unit_variant(self, _: &'static str, _: u32, v: &'static str) -> Result<(), Bad> { self.serialize_str(v) }
    fn serialize_newtype_struct<T: Serialize + ?Sized>(self, _: &'static str, v: &T) -> Result<(), Bad> { v.serialize(self) }
    fn serialize_newtype_variant<T: Serialize + ?Sized>(self, _: &'static str, _: u32, n: &'static str, v: &T) -> Result<(), Bad> { let mut m = many(self, b"{", b"}")?; m.field(n, v)?; m.over() }
    fn serialize_seq(self, _: Option<usize>) -> Result<Many<'a, W>, Bad> { many(self, b"[", b"]") }
    fn serialize_tuple(self, _: usize) -> Result<Many<'a, W>, Bad> { many(self, b"[", b"]") }
    fn serialize_tuple_struct(self, _: &'static str, _: usize) -> Result<Many<'a, W>, Bad> { many(self, b"[", b"]") }
    fn serialize_tuple_variant(self, _: &'static str, _: u32, n: &'static str, _: usize) -> Result<Many<'a, W>, Bad> { self.0.write_all(b"{")?; word(&mut self.0, n)?; many(self, b":[", b"]}") }
    fn serialize_map(self, _: Option<usize>) -> Result<Many<'a, W>, Bad> { many(self, b"", b"") }
    fn serialize_struct(self, _: &'static str, _: usize) -> Result<Many<'a, W>, Bad> { many(self, b"{", b"}") }
    fn serialize_struct_variant(self, _: &'static str, _: u32, n: &'static str, _: usize) -> Result<Many<'a, W>, Bad> { self.0.write_all(b"{")?; word(&mut self.0, n)?; many(self, b":{", b"}}") }
}

fn many<'a, W: Write>(to: &'a mut Json<W>, begin: &[u8], end: &'static [u8]) -> Result<Many<'a, W>, Bad> { to.0.write_all(begin)?; Ok(Many { to, first: true, end, pairs: None, key: Vec::new() }) }

impl<W: Write> SerializeSeq for Many<'_, W> { type Ok = (); type Error = Bad; fn serialize_element<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Bad> { self.put(v) } fn end(self) -> Result<(), Bad> { self.over() } }
impl<W: Write> SerializeTuple for Many<'_, W> { type Ok = (); type Error = Bad; fn serialize_element<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Bad> { self.put(v) } fn end(self) -> Result<(), Bad> { self.over() } }
impl<W: Write> SerializeTupleStruct for Many<'_, W> { type Ok = (); type Error = Bad; fn serialize_field<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Bad> { self.put(v) } fn end(self) -> Result<(), Bad> { self.over() } }
impl<W: Write> SerializeTupleVariant for Many<'_, W> { type Ok = (); type Error = Bad; fn serialize_field<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Bad> { self.put(v) } fn end(self) -> Result<(), Bad> { self.over() } }
impl<W: Write> SerializeStruct for Many<'_, W> { type Ok = (); type Error = Bad; fn serialize_field<T: Serialize + ?Sized>(&mut self, k: &'static str, v: &T) -> Result<(), Bad> { self.field(k, v) } fn end(self) -> Result<(), Bad> { self.over() } }
impl<W: Write> SerializeStructVariant for Many<'_, W> { type Ok = (); type Error = Bad; fn serialize_field<T: Serialize + ?Sized>(&mut self, k: &'static str, v: &T) -> Result<(), Bad> { self.field(k, v) } fn end(self) -> Result<(), Bad> { self.over() } }
impl<W: Write> SerializeMap for Many<'_, W> {
    type Ok = ();
    type Error = Bad;
    fn serialize_key<T: Serialize + ?Sized>(&mut self, k: &T) -> Result<(), Bad> { self.key = text(k)?; Ok(()) }
    fn serialize_value<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Bad> {
        let c = self.key.first().copied().unwrap_or(b'[');
        let plain = c == b'"' || c == b'-' || c.is_ascii_digit();
        if self.pairs.is_none() { self.pairs = Some(!plain); self.to.0.write_all(if plain { b"{" } else { b"[" })?; }
        self.comma()?;
        let key = std::mem::take(&mut self.key);
        if self.pairs == Some(true) {
            self.to.0.write_all(b"[")?; self.to.0.write_all(&key)?; self.to.0.write_all(b",")?;
            v.serialize(&mut *self.to)?;
            Ok(self.to.0.write_all(b"]")?)
        } else {
            if c != b'"' { self.to.0.write_all(b"\"")?; }
            self.to.0.write_all(&key)?;
            if c != b'"' { self.to.0.write_all(b"\"")?; }
            self.to.0.write_all(b":")?;
            v.serialize(&mut *self.to)
        }
    }
    fn end(self) -> Result<(), Bad> { Ok(self.to.0.write_all(match self.pairs { None => b"{}", Some(false) => b"}", Some(true) => b"]" })?) }
}

/// A struct, each field of it in a file of its own; anything else whole in one.
pub(crate) fn apart<T: Serialize>(folder: &std::path::Path, name: &str, what: &T) -> Result<(), Bad> {
    let mut f = Files { folder, name, any: false };
    what.serialize(&mut f).or_else(|e| if e.0 == WHOLE { file(&folder.join(format!("{name}.json")), what) } else { Err(e) })
}
const WHOLE: &str = "no struct";
pub(crate) fn file<T: Serialize + ?Sized>(path: &std::path::Path, what: &T) -> Result<(), Bad> {
    if let Some(up) = path.parent() { std::fs::create_dir_all(up)?; }
    let mut out = Json(io::BufWriter::with_capacity(1 << 20, std::fs::File::create(path)?));
    what.serialize(&mut out)?;
    Ok(out.0.flush()?)
}
pub(crate) struct Files<'a> { folder: &'a std::path::Path, name: &'a str, any: bool }
macro_rules! whole { ($($f:ident($($t:ty),*) -> $r:ty;)*) => { $(fn $f(self, $(_: $t),*) -> Result<$r, Bad> { Err(Bad(WHOLE.to_string())) })* } }
type No = Impossible<(), Bad>;
impl Serializer for &mut Files<'_> {
    type Ok = ();
    type Error = Bad;
    type SerializeSeq = No; type SerializeTuple = No; type SerializeTupleStruct = No; type SerializeTupleVariant = No; type SerializeMap = No; type SerializeStructVariant = No;
    type SerializeStruct = Self;
    whole! {
        serialize_bool(bool) -> (); serialize_i8(i8) -> (); serialize_i16(i16) -> (); serialize_i32(i32) -> (); serialize_i64(i64) -> (); serialize_u8(u8) -> (); serialize_u16(u16) -> (); serialize_u32(u32) -> (); serialize_u64(u64) -> ();
        serialize_f32(f32) -> (); serialize_f64(f64) -> (); serialize_char(char) -> (); serialize_str(&str) -> (); serialize_bytes(&[u8]) -> (); serialize_none() -> (); serialize_unit() -> (); serialize_unit_struct(&'static str) -> (); serialize_unit_variant(&'static str, u32, &'static str) -> ();
        serialize_seq(Option<usize>) -> No; serialize_tuple(usize) -> No; serialize_tuple_struct(&'static str, usize) -> No; serialize_tuple_variant(&'static str, u32, &'static str, usize) -> No; serialize_map(Option<usize>) -> No; serialize_struct_variant(&'static str, u32, &'static str, usize) -> No;
    }
    fn serialize_some<T: Serialize + ?Sized>(self, v: &T) -> Result<(), Bad> { v.serialize(self) }
    fn serialize_newtype_struct<T: Serialize + ?Sized>(self, _: &'static str, v: &T) -> Result<(), Bad> { v.serialize(self) }
    fn serialize_newtype_variant<T: Serialize + ?Sized>(self, _: &'static str, _: u32, _: &'static str, _: &T) -> Result<(), Bad> { Err(Bad(WHOLE.to_string())) }
    fn serialize_struct(self, _: &'static str, _: usize) -> Result<Self, Bad> { Ok(self) }
}
impl SerializeStruct for &mut Files<'_> {
    type Ok = ();
    type Error = Bad;
    fn serialize_field<T: Serialize + ?Sized>(&mut self, k: &'static str, v: &T) -> Result<(), Bad> { self.any = true; file(&self.folder.join(self.name).join(format!("{k}.json")), v) }
    fn end(self) -> Result<(), Bad> { Ok(()) }
}
