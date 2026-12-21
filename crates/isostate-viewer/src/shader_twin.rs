//! A guard on the field system written twice (K26 of the sweep of 11
//! November). The ground shader, terrain.wesl, repeats line for line what
//! fields.rs and world.rs work out on the CPU: the hashes and the value
//! noise, the cutting of blocks into parcels and fields, the warp and the
//! fraying of the edges of wood and heath, the glades, the summer snow line
//! and how a wood deepens from its edge. The two are kept in step by hand.
//! The only check that they agree had been `ISOSTATE_COMPARE_CLASSES`, which
//! needs pictures taken on a graphics adapter.
//!
//! These tests need none. They read the shader's own source, run the
//! functions it repeats on the CPU with a small reader of the part of WGSL
//! those functions are written in (`Program`), and set what each gives
//! beside what the Rust gives, at a few thousand spots over and round an
//! island. A number or a step changed on one side and not the other fails a
//! test and names the function.
//!
//! What they do not guard: what the fragment writes inline (the order in
//! which it decides a spot's class, which parcels keep their walls, the open
//! fields' year, `max(depth, PARCEL_LEVEL)`); how the textures are packed in
//! terrain.rs and unpacked in the shader; the GPU's linear filter between the
//! texels of the wood and heath field and its own rounding, which only
//! `ISOSTATE_COMPARE_CLASSES` on a graphics adapter sees; and the places where
//! the two sides differ by design (the scrub's ramp against `world::SCRUB`,
//! the tree line against the ground's climb, the winter snow line).
//!
//! The reader knows only what those functions use: `fn`, `let`, `var`,
//! `if`, `for`, `loop`, `break`, `return`, structs, two- to four-wide
//! vectors and a dozen built-in functions. It does arithmetic in f32, i32
//! and u32 as the GPU does (whole numbers wrap), in the order the source
//! gives, so the hashes agree bit for bit and the noise to the last place.

use std::collections::HashMap;
use std::rc::Rc;

const SOURCE: &str = include_str!("terrain.wesl");

// ------------------------------------------------------------------ reading the source

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Num(String),
    Id(String),
    P(&'static str),
}

const PUNCT: [&str; 33] = [
    "->", "<<", ">>", "<=", ">=", "==", "!=", "&&", "||", "+=", "-=", "*=", "/=", "++", "--", "(", ")", "{", "}", "[", "]", ",", ";", ":", ".", "+", "-", "*", "/", "%", "<", ">", "=",
];
const PUNCT1: [&str; 5] = ["!", "&", "|", "^", "@"];

fn lex(src: &str) -> Vec<Tok> {
    let b = src.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    'next: while i < b.len() {
        let c = b[i] as char;
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if src[i..].starts_with("//") {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if c.is_ascii_digit() || (c == '.' && b.get(i + 1).is_some_and(|d| d.is_ascii_digit())) {
            let s = i;
            while i < b.len() && ((b[i] as char).is_ascii_alphanumeric() || b[i] == b'.') {
                let e = b[i] == b'e' || b[i] == b'E';
                i += 1;
                if e && i < b.len() && (b[i] == b'-' || b[i] == b'+') {
                    i += 1;
                }
            }
            out.push(Tok::Num(src[s..i].to_string()));
            continue;
        }
        if c.is_ascii_alphabetic() || c == '_' {
            let s = i;
            while i < b.len() && ((b[i] as char).is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            out.push(Tok::Id(src[s..i].to_string()));
            continue;
        }
        for p in PUNCT.iter().chain(PUNCT1.iter()) {
            if src[i..].starts_with(p) {
                out.push(Tok::P(p));
                i += p.len();
                continue 'next;
            }
        }
        panic!("the shader's twin cannot read {:?}", &src[i..(i + 20).min(src.len())]);
    }
    out
}

#[derive(Clone, Debug)]
enum Ex {
    Lit(V),
    Var(String),
    Call(String, Vec<Ex>),
    Member(Box<Ex>, String),
    Index(Box<Ex>, Box<Ex>),
    Neg(Box<Ex>),
    Not(Box<Ex>),
    Bin(&'static str, Box<Ex>, Box<Ex>),
}

#[derive(Clone, Debug)]
enum St {
    Let(String, Option<String>, Option<Ex>),
    Assign(Ex, &'static str, Ex),
    If(Ex, Vec<St>, Vec<St>),
    For(Box<St>, Ex, Box<St>, Vec<St>),
    Loop(Vec<St>),
    Break,
    Continue,
    Return(Option<Ex>),
    Block(Vec<St>),
}

struct Func {
    params: Vec<(String, String)>,
    ret: Option<String>,
    body: Vec<St>,
}

struct Parser<'a> {
    t: &'a [Tok],
    at: usize,
}

/// The binary operators from the loosest to the tightest.
const LEVELS: [&[&str]; 10] = [&["||"], &["&&"], &["|"], &["^"], &["&"], &["==", "!="], &["<", ">", "<=", ">="], &["<<", ">>"], &["+", "-"], &["*", "/", "%"]];

impl Parser<'_> {
    fn peek(&self) -> &Tok {
        self.t.get(self.at).unwrap_or(&Tok::P(";"))
    }
    fn is(&self, p: &str) -> bool {
        matches!(self.peek(), Tok::P(q) if *q == p)
    }
    fn is_id(&self, w: &str) -> bool {
        matches!(self.peek(), Tok::Id(q) if q == w)
    }
    fn eat(&mut self, p: &str) -> bool {
        let yes = self.is(p);
        self.at += yes as usize;
        yes
    }
    fn want(&mut self, p: &str) {
        assert!(self.eat(p), "the shader's twin wanted {p:?} and found {:?} (token {})", self.peek(), self.at);
    }
    fn id(&mut self) -> String {
        match self.peek().clone() {
            Tok::Id(s) => {
                self.at += 1;
                s
            }
            t => panic!("the shader's twin wanted a name and found {t:?}"),
        }
    }
    fn attributes(&mut self) {
        while self.eat("@") {
            self.id();
            if self.eat("(") {
                let mut depth = 1;
                while depth > 0 {
                    depth += self.is("(") as i32 - self.is(")") as i32;
                    self.at += 1;
                }
            }
        }
    }
    fn ty(&mut self) -> String {
        // (an array's length is a number among its type's arguments: `array<vec4<f32>, 36>`)
        if let Tok::Num(n) = self.peek().clone() {
            self.at += 1;
            return n;
        }
        let mut s = self.id();
        if self.eat("<") {
            s.push('<');
            s.push_str(&self.ty());
            while self.eat(",") {
                s.push(',');
                s.push_str(&self.ty());
            }
            self.want(">");
            s.push('>');
        }
        s
    }
    fn func(&mut self) -> Func {
        self.attributes();
        assert!(self.is_id("fn"));
        self.at += 1;
        self.id();
        self.want("(");
        let mut params = Vec::new();
        while !self.eat(")") {
            self.attributes();
            let name = self.id();
            self.want(":");
            params.push((name, self.ty()));
            self.eat(",");
        }
        let ret = if self.eat("->") {
            self.attributes();
            Some(self.ty())
        } else {
            None
        };
        Func { params, ret, body: self.block() }
    }
    fn block(&mut self) -> Vec<St> {
        self.want("{");
        let mut out = Vec::new();
        while !self.eat("}") {
            out.push(self.statement());
        }
        out
    }
    fn statement(&mut self) -> St {
        if self.is("{") {
            return St::Block(self.block());
        }
        if self.is_id("if") {
            self.at += 1;
            let cond = self.expr();
            let yes = self.block();
            let no = if self.is_id("else") {
                self.at += 1;
                if self.is_id("if") { vec![self.statement()] } else { self.block() }
            } else {
                Vec::new()
            };
            return St::If(cond, yes, no);
        }
        if self.is_id("for") {
            self.at += 1;
            self.want("(");
            let init = self.simple();
            self.want(";");
            let cond = self.expr();
            self.want(";");
            let step = self.simple();
            self.want(")");
            return St::For(Box::new(init), cond, Box::new(step), self.block());
        }
        if self.is_id("loop") {
            self.at += 1;
            return St::Loop(self.block());
        }
        let s = if self.is_id("break") {
            self.at += 1;
            St::Break
        } else if self.is_id("continue") {
            self.at += 1;
            St::Continue
        } else if self.is_id("return") {
            self.at += 1;
            St::Return(if self.is(";") { None } else { Some(self.expr()) })
        } else {
            self.simple()
        };
        self.want(";");
        s
    }
    fn simple(&mut self) -> St {
        if self.is_id("let") || self.is_id("var") {
            self.at += 1;
            let name = self.id();
            let ty = if self.eat(":") { Some(self.ty()) } else { None };
            let init = if self.eat("=") { Some(self.expr()) } else { None };
            return St::Let(name, ty, init);
        }
        let place = self.postfix();
        for op in ["=", "+=", "-=", "*=", "/="] {
            if self.eat(op) {
                let op = PUNCT.iter().find(|p| **p == op).unwrap();
                return St::Assign(place, op, self.expr());
            }
        }
        if self.eat("++") {
            return St::Assign(place, "+=", Ex::Lit(V::AI(1)));
        }
        if self.eat("--") {
            return St::Assign(place, "-=", Ex::Lit(V::AI(1)));
        }
        panic!("the shader's twin cannot read a statement at {:?}", self.peek());
    }
    fn expr(&mut self) -> Ex {
        self.level(0)
    }
    fn level(&mut self, k: usize) -> Ex {
        if k == LEVELS.len() {
            return self.unary();
        }
        let mut a = self.level(k + 1);
        'more: loop {
            for op in LEVELS[k] {
                if self.eat(op) {
                    let b = self.level(k + 1);
                    a = Ex::Bin(op, Box::new(a), Box::new(b));
                    continue 'more;
                }
            }
            return a;
        }
    }
    fn unary(&mut self) -> Ex {
        if self.eat("-") {
            return Ex::Neg(Box::new(self.unary()));
        }
        if self.eat("!") {
            return Ex::Not(Box::new(self.unary()));
        }
        self.postfix()
    }
    fn postfix(&mut self) -> Ex {
        let mut e = self.primary();
        loop {
            if self.eat(".") {
                e = Ex::Member(Box::new(e), self.id());
            } else if self.eat("[") {
                e = Ex::Index(Box::new(e), Box::new(self.expr()));
                self.want("]");
            } else {
                return e;
            }
        }
    }
    fn primary(&mut self) -> Ex {
        match self.peek().clone() {
            Tok::Num(s) => {
                self.at += 1;
                Ex::Lit(literal(&s))
            }
            Tok::P("(") => {
                self.at += 1;
                let e = self.expr();
                self.want(")");
                e
            }
            Tok::Id(mut name) => {
                self.at += 1;
                // vec2<f32>(...), bitcast<u32>(...): a type in angle brackets
                if matches!(name.as_str(), "vec2" | "vec3" | "vec4" | "bitcast") && self.is("<") {
                    self.at += 1;
                    name = format!("{name}<{}>", self.ty());
                    self.want(">");
                }
                if self.eat("(") {
                    let mut args = Vec::new();
                    while !self.eat(")") {
                        args.push(self.expr());
                        self.eat(",");
                    }
                    Ex::Call(name, args)
                } else {
                    Ex::Var(name)
                }
            }
            t => panic!("the shader's twin cannot read an expression at {t:?}"),
        }
    }
}

fn literal(s: &str) -> V {
    if let Some(n) = s.strip_suffix('u') {
        V::U(n.parse().unwrap())
    } else if let Some(n) = s.strip_suffix('i') {
        V::I(n.parse().unwrap())
    } else if let Some(n) = s.strip_suffix('f') {
        V::F(n.parse().unwrap())
    } else if s.contains(['.', 'e', 'E']) {
        V::AF(s.parse().unwrap())
    } else {
        V::AI(s.parse().unwrap())
    }
}

// ------------------------------------------------------------------ values

/// A value: the GPU's three kinds of number and truth, WGSL's abstract
/// numbers (a literal before it meets a typed value), vectors and structs.
#[derive(Clone, Debug, PartialEq)]
pub enum V {
    F(f32),
    I(i32),
    U(u32),
    B(bool),
    AI(i64),
    AF(f64),
    Vec(Vec<V>),
    S(String, Vec<(String, V)>),
}

impl V {
    pub fn f(&self) -> f32 {
        match *self {
            V::F(x) => x,
            V::AF(x) => x as f32,
            V::AI(x) => x as f32,
            ref v => panic!("{v:?} is not a number"),
        }
    }
    pub fn u(&self) -> u32 {
        match *self {
            V::U(x) => x,
            ref v => panic!("{v:?} is not a u32"),
        }
    }
    fn index(&self) -> usize {
        match *self {
            V::I(x) => x as usize,
            V::U(x) => x as usize,
            V::AI(x) => x as usize,
            ref v => panic!("{v:?} is not an index"),
        }
    }
    pub fn i(&self) -> i32 {
        match *self {
            V::I(x) => x,
            ref v => panic!("{v:?} is not an i32"),
        }
    }
    pub fn v2(&self) -> [f32; 2] {
        match self {
            V::Vec(c) if c.len() == 2 => [c[0].f(), c[1].f()],
            v => panic!("{v:?} is not a vec2"),
        }
    }
}

/// Two numbers brought to one kind: an abstract number takes the kind of a
/// typed one, as WGSL does.
fn unify(a: V, b: V) -> (V, V) {
    use V::*;
    match (a, b) {
        (AI(x), F(y)) => (F(x as f32), F(y)),
        (F(x), AI(y)) => (F(x), F(y as f32)),
        (AF(x), F(y)) => (F(x as f32), F(y)),
        (F(x), AF(y)) => (F(x), F(y as f32)),
        (AI(x), I(y)) => (I(x as i32), I(y)),
        (I(x), AI(y)) => (I(x), I(y as i32)),
        (AI(x), U(y)) => (U(x as u32), U(y)),
        (U(x), AI(y)) => (U(x), U(y as u32)),
        (AI(x), AF(y)) => (AF(x as f64), AF(y)),
        (AF(x), AI(y)) => (AF(x), AF(y as f64)),
        (a, b) => {
            assert!(std::mem::discriminant(&a) == std::mem::discriminant(&b), "the shader's twin cannot mix {a:?} and {b:?}");
            (a, b)
        }
    }
}

/// A number made the kind of a type named in the source: an abstract one as
/// it is given to a typed name, a typed one as by a constructor
/// (`vec2<i32>(textureDimensions(t))`).
fn coerce(v: V, ty: &str) -> V {
    use V::*;
    match (v, ty) {
        (AI(x), "f32") => F(x as f32),
        (AF(x), "f32") => F(x as f32),
        (I(x), "f32") => F(x as f32),
        (U(x), "f32") => F(x as f32),
        (AI(x), "i32") => I(x as i32),
        (U(x), "i32") => I(x as i32),
        (F(x), "i32") => I(x as i32),
        (AI(x), "u32") => U(x as u32),
        (I(x), "u32") => U(x as u32),
        (F(x), "u32") => U(x as u32),
        (Vec(c), t) if t.starts_with("vec") => {
            let el = t.split_once('<').map_or("", |(_, e)| e.trim_end_matches('>'));
            Vec(c.into_iter().map(|x| if el.is_empty() { concrete(x) } else { coerce(x, el) }).collect())
        }
        (Vec(c), t) if t.starts_with("array<") => Vec(c.into_iter().map(|x| coerce(x, array_of(t).0)).collect()),
        (v, _) => v,
    }
}

/// An abstract number as WGSL makes it when nothing says otherwise.
fn concrete(v: V) -> V {
    match v {
        V::AI(x) => V::I(x as i32),
        V::AF(x) => V::F(x as f32),
        V::Vec(c) => V::Vec(c.into_iter().map(concrete).collect()),
        v => v,
    }
}

/// An abstract number made the kind of what it is put into.
fn like(target: &V, v: V) -> V {
    match (target, v) {
        (V::Vec(t), V::Vec(c)) => V::Vec(t.iter().zip(c).map(|(t, x)| like(t, x)).collect()),
        (V::F(_), v) => coerce(v, "f32"),
        (V::I(_), v) => coerce(v, "i32"),
        (V::U(_), v) => coerce(v, "u32"),
        (_, v) => v,
    }
}

fn bin(op: &str, a: V, b: V) -> V {
    match (a, b) {
        (V::Vec(x), V::Vec(y)) => V::Vec(x.into_iter().zip(y).map(|(p, q)| bin(op, p, q)).collect()),
        (V::Vec(x), b) => V::Vec(x.into_iter().map(|p| bin(op, p, b.clone())).collect()),
        (a, V::Vec(y)) => V::Vec(y.into_iter().map(|q| bin(op, a.clone(), q)).collect()),
        (a, b) => scalar(op, a, b),
    }
}

fn scalar(op: &str, a: V, b: V) -> V {
    use V::*;
    macro_rules! cmp {
        ($x:expr, $y:expr) => {
            match op {
                "<" => Some(B($x < $y)),
                ">" => Some(B($x > $y)),
                "<=" => Some(B($x <= $y)),
                ">=" => Some(B($x >= $y)),
                "==" => Some(B($x == $y)),
                "!=" => Some(B($x != $y)),
                _ => None,
            }
        };
    }
    let (a, b) = unify(a, b);
    let out = match (&a, &b) {
        (F(x), F(y)) => cmp!(x, y).or(match op {
            "+" => Some(F(x + y)),
            "-" => Some(F(x - y)),
            "*" => Some(F(x * y)),
            "/" => Some(F(x / y)),
            "%" => Some(F(x % y)),
            _ => None,
        }),
        (AF(x), AF(y)) => cmp!(x, y).or(match op {
            "+" => Some(AF(x + y)),
            "-" => Some(AF(x - y)),
            "*" => Some(AF(x * y)),
            "/" => Some(AF(x / y)),
            _ => None,
        }),
        (I(x), I(y)) => cmp!(x, y).or(match op {
            "+" => Some(I(x.wrapping_add(*y))),
            "-" => Some(I(x.wrapping_sub(*y))),
            "*" => Some(I(x.wrapping_mul(*y))),
            "/" => Some(I(x.wrapping_div(*y))),
            "%" => Some(I(x.wrapping_rem(*y))),
            "^" => Some(I(x ^ y)),
            "&" => Some(I(x & y)),
            "|" => Some(I(x | y)),
            "<<" => Some(I(x.wrapping_shl(*y as u32))),
            ">>" => Some(I(x.wrapping_shr(*y as u32))),
            _ => None,
        }),
        (U(x), U(y)) => cmp!(x, y).or(match op {
            "+" => Some(U(x.wrapping_add(*y))),
            "-" => Some(U(x.wrapping_sub(*y))),
            "*" => Some(U(x.wrapping_mul(*y))),
            "/" => Some(U(x / y)),
            "%" => Some(U(x % y)),
            "^" => Some(U(x ^ y)),
            "&" => Some(U(x & y)),
            "|" => Some(U(x | y)),
            "<<" => Some(U(x.wrapping_shl(*y))),
            ">>" => Some(U(x.wrapping_shr(*y))),
            _ => None,
        }),
        (AI(x), AI(y)) => cmp!(x, y).or(match op {
            "+" => Some(AI(x + y)),
            "-" => Some(AI(x - y)),
            "*" => Some(AI(x * y)),
            "/" => Some(AI(x / y)),
            "^" => Some(AI(x ^ y)),
            _ => None,
        }),
        (B(x), B(y)) => match op {
            "&&" | "&" => Some(B(*x && *y)),
            "||" | "|" => Some(B(*x || *y)),
            "==" => Some(B(x == y)),
            "!=" => Some(B(x != y)),
            _ => None,
        },
        _ => None,
    };
    out.unwrap_or_else(|| panic!("the shader's twin cannot do {a:?} {op} {b:?}"))
}

/// A built-in function of one or more numbers, applied part by part to
/// vectors, in the kind of number its arguments come to.
fn each(args: &[V], f: &dyn Fn(&[V]) -> V) -> V {
    if let Some(n) = args.iter().find_map(|a| if let V::Vec(c) = a { Some(c.len()) } else { None }) {
        return V::Vec(
            (0..n)
                .map(|k| {
                    let part: Vec<V> = args.iter().map(|a| if let V::Vec(c) = a { c[k].clone() } else { a.clone() }).collect();
                    each(&part, f)
                })
                .collect(),
        );
    }
    // bring every argument to the kind of the first typed one
    let kind = args.iter().find(|a| !matches!(a, V::AI(_) | V::AF(_))).cloned();
    let args: Vec<V> = match kind {
        Some(k) => args.iter().map(|a| unify(a.clone(), k.clone()).0).collect(),
        None => args.iter().map(|a| if let V::AI(x) = a { V::AF(*x as f64) } else { a.clone() }).collect(),
    };
    f(&args)
}

fn f32s(a: &[V]) -> Vec<f32> {
    a.iter().map(V::f).collect()
}

fn back(like: &V, x: f32) -> V {
    if matches!(like, V::AF(_)) { V::AF(x as f64) } else { V::F(x) }
}

/// An array type's element and length: `array<f32,12>`, as `Parser::ty` writes it.
fn array_of(ty: &str) -> (&str, usize) {
    let (el, n) = ty["array<".len()..ty.len() - 1].rsplit_once(',').unwrap_or_else(|| panic!("{ty} has no length"));
    (el, n.parse().unwrap_or_else(|_| panic!("{ty}'s length")))
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn builtin(name: &str, args: Vec<V>) -> Option<V> {
    let comps = |v: &V| -> Vec<f32> {
        match v {
            V::Vec(c) => c.iter().map(V::f).collect(),
            v => vec![v.f()],
        }
    };
    Some(match name {
        "floor" => each(&args, &|a| back(&a[0], a[0].f().floor())),
        "fract" => each(&args, &|a| back(&a[0], a[0].f() - a[0].f().floor())),
        "sqrt" => each(&args, &|a| back(&a[0], a[0].f().sqrt())),
        "exp" => each(&args, &|a| back(&a[0], a[0].f().exp())),
        "exp2" => each(&args, &|a| back(&a[0], a[0].f().exp2())),
        "log2" => each(&args, &|a| back(&a[0], a[0].f().log2())),
        "pow" => each(&args, &|a| back(&a[0], a[0].f().powf(a[1].f()))),
        "cos" => each(&args, &|a| back(&a[0], a[0].f().cos())),
        "sin" => each(&args, &|a| back(&a[0], a[0].f().sin())),
        "atan2" => each(&args, &|a| back(&a[0], a[0].f().atan2(a[1].f()))),
        "abs" | "max" | "min" | "clamp" => each(&args, &|a| match (&a[0], name) {
            (V::I(_), _) => {
                let x: Vec<i32> = a.iter().map(V::i).collect();
                V::I(match name {
                    "abs" => x[0].wrapping_abs(),
                    "max" => x[0].max(x[1]),
                    "min" => x[0].min(x[1]),
                    _ => x[0].max(x[1]).min(x[2]),
                })
            }
            (V::U(_), _) => {
                let x: Vec<u32> = a.iter().map(V::u).collect();
                V::U(match name {
                    "abs" => x[0],
                    "max" => x[0].max(x[1]),
                    "min" => x[0].min(x[1]),
                    _ => x[0].max(x[1]).min(x[2]),
                })
            }
            _ => {
                let x = f32s(a);
                back(&a[0], match name {
                    "abs" => x[0].abs(),
                    "max" => x[0].max(x[1]),
                    "min" => x[0].min(x[1]),
                    _ => x[0].max(x[1]).min(x[2]),
                })
            }
        }),
        "smoothstep" => each(&args, &|a| {
            let x = f32s(a);
            back(&a[2], smoothstep(x[0], x[1], x[2]))
        }),
        "mix" => each(&args, &|a| {
            let x = f32s(a);
            back(&a[0], x[0] * (1.0 - x[2]) + x[1] * x[2])
        }),
        "step" => each(&args, &|a| {
            let x = f32s(a);
            back(&a[1], if x[1] < x[0] { 0.0 } else { 1.0 })
        }),
        "select" => match &args[2] {
            V::B(c) => if *c { args[1].clone() } else { args[0].clone() },
            V::Vec(c) => V::Vec(c.iter().enumerate().map(|(k, c)| builtin("select", vec![part(&args[0], k), part(&args[1], k), c.clone()]).unwrap()).collect()),
            v => panic!("select on {v:?}"),
        },
        "length" => {
            let c = comps(&args[0]);
            V::F(c.iter().fold(0.0, |s, x| s + x * x).sqrt())
        }
        "dot" => {
            let (a, b) = (comps(&args[0]), comps(&args[1]));
            V::F(a.iter().zip(&b).fold(0.0, |s, (x, y)| s + x * y))
        }
        "normalize" => {
            let c = comps(&args[0]);
            let r = 1.0 / c.iter().fold(0.0, |s, x| s + x * x).sqrt();
            V::Vec(c.iter().map(|x| V::F(x * r)).collect())
        }
        "bitcast<u32>" => match args[0] {
            V::I(x) => V::U(x as u32),
            V::U(x) => V::U(x),
            V::F(x) => V::U(x.to_bits()),
            ref v => panic!("bitcast<u32> of {v:?}"),
        },
        "bitcast<i32>" => match args[0] {
            V::U(x) => V::I(x as i32),
            V::I(x) => V::I(x),
            V::F(x) => V::I(x.to_bits() as i32),
            ref v => panic!("bitcast<i32> of {v:?}"),
        },
        "f32" => V::F(match args[0] {
            V::I(x) => x as f32,
            V::U(x) => x as f32,
            ref v => v.f(),
        }),
        "i32" => V::I(match args[0] {
            V::U(x) => x as i32,
            V::I(x) => x,
            V::AI(x) => x as i32,
            ref v => v.f() as i32,
        }),
        "u32" => V::U(match args[0] {
            V::I(x) => x as u32,
            V::U(x) => x,
            V::AI(x) => x as u32,
            V::B(x) => x as u32,
            ref v => v.f() as u32,
        }),
        _ if name.starts_with("vec") => {
            let n: usize = name[3..4].parse().unwrap();
            let el = name.split_once('<').map(|(_, e)| e.trim_end_matches('>').to_string());
            let mut c: Vec<V> = args.into_iter().flat_map(|a| if let V::Vec(c) = a { c } else { vec![a] }).collect();
            if c.len() == 1 {
                c = vec![c[0].clone(); n];
            }
            assert_eq!(c.len(), n, "{name} of {c:?}");
            coerce(V::Vec(c), &el.map_or(format!("vec{n}"), |e| format!("vec{n}<{e}>")))
        }
        _ => return None,
    })
}

fn part(v: &V, k: usize) -> V {
    if let V::Vec(c) = v { c[k].clone() } else { v.clone() }
}

fn swizzle(k: char) -> usize {
    match k {
        'x' | 'r' => 0,
        'y' | 'g' => 1,
        'z' | 'b' => 2,
        'w' | 'a' => 3,
        _ => panic!("no part {k} of a vector"),
    }
}

// ------------------------------------------------------------------ running it

/// The shader's source, read: its structs and constants, and its functions,
/// each read the first time it is called.
pub struct Program {
    toks: Vec<Tok>,
    fns: HashMap<String, (usize, std::cell::OnceCell<Rc<Func>>)>,
    structs: HashMap<String, Vec<(String, String)>>,
    pub consts: HashMap<String, V>,
    /// stand-ins for the shader's uniforms, by name
    pub globals: HashMap<String, V>,
    /// stand-ins for the size of the shader's textures, by name
    pub textures: HashMap<String, [i32; 2]>,
}

enum Flow {
    Next,
    Break,
    Continue,
    Return(V),
}

impl Program {
    pub fn read(src: &str) -> Program {
        let toks = lex(src);
        let mut p = Program { toks: Vec::new(), fns: HashMap::new(), structs: HashMap::new(), consts: HashMap::new(), globals: HashMap::new(), textures: HashMap::new() };
        let mut consts = Vec::new();
        let (mut depth, mut k) = (0i32, 0usize);
        while k < toks.len() {
            match &toks[k] {
                Tok::P("{") => depth += 1,
                Tok::P("}") => depth -= 1,
                Tok::Id(w) if depth == 0 && w == "fn" => {
                    if let Some(Tok::Id(name)) = toks.get(k + 1) {
                        p.fns.insert(name.clone(), (k, Default::default()));
                    }
                }
                Tok::Id(w) if depth == 0 && w == "struct" => {
                    let mut ps = Parser { t: &toks, at: k + 1 };
                    let name = ps.id();
                    ps.want("{");
                    let mut fields = Vec::new();
                    while !ps.eat("}") {
                        ps.attributes();
                        let f = ps.id();
                        ps.want(":");
                        fields.push((f, ps.ty()));
                        ps.eat(",");
                    }
                    p.structs.insert(name, fields);
                    k = ps.at;
                    continue;
                }
                Tok::Id(w) if depth == 0 && w == "const" => {
                    let mut ps = Parser { t: &toks, at: k + 1 };
                    let name = ps.id();
                    ps.want(":");
                    let ty = ps.ty();
                    ps.want("=");
                    consts.push((name, ty, ps.expr()));
                    k = ps.at;
                    continue;
                }
                _ => {}
            }
            k += 1;
        }
        p.toks = toks;
        for (name, ty, e) in consts {
            let v = coerce(p.eval(&e, &mut vec![HashMap::new()]), &ty);
            p.consts.insert(name, v);
        }
        p
    }

    fn func(&self, name: &str) -> Option<Rc<Func>> {
        let (at, cell) = self.fns.get(name)?;
        Some(cell.get_or_init(|| Rc::new(Parser { t: &self.toks, at: *at }.func())).clone())
    }

    /// Call a function of the shader with these arguments.
    pub fn call(&self, name: &str, args: Vec<V>) -> V {
        let f = self.func(name).unwrap_or_else(|| panic!("the shader has no function {name}"));
        assert_eq!(f.params.len(), args.len(), "{name} takes {} arguments", f.params.len());
        let mut scope = HashMap::new();
        for ((p, ty), a) in f.params.iter().zip(args) {
            scope.insert(p.clone(), coerce(a, ty));
        }
        let mut scopes = vec![scope];
        match self.run(&f.body, &mut scopes) {
            Flow::Return(v) => f.ret.as_deref().map_or(v.clone(), |t| coerce(v, t)),
            _ => V::B(false),
        }
    }

    fn zero(&self, ty: &str) -> V {
        match ty {
            "f32" => V::F(0.0),
            "i32" => V::I(0),
            "u32" => V::U(0),
            "bool" => V::B(false),
            t if t.starts_with("vec") => {
                let n: usize = t[3..4].parse().unwrap();
                let el = t.split_once('<').map_or("f32", |(_, e)| e.trim_end_matches('>'));
                V::Vec(vec![self.zero(el); n])
            }
            t if t.starts_with("array<") => {
                let (el, n) = array_of(t);
                V::Vec(vec![self.zero(el); n])
            }
            t => {
                let fields = self.structs.get(t).unwrap_or_else(|| panic!("no struct {t}"));
                V::S(t.to_string(), fields.iter().map(|(n, ty)| (n.clone(), self.zero(ty))).collect())
            }
        }
    }

    fn run(&self, body: &[St], scopes: &mut Vec<HashMap<String, V>>) -> Flow {
        scopes.push(HashMap::new());
        let mut flow = Flow::Next;
        for s in body {
            flow = self.step(s, scopes);
            if !matches!(flow, Flow::Next) {
                break;
            }
        }
        scopes.pop();
        flow
    }

    fn step(&self, s: &St, scopes: &mut Vec<HashMap<String, V>>) -> Flow {
        match s {
            St::Let(name, ty, init) => {
                let v = match (ty, init) {
                    (Some(t), Some(e)) => coerce(self.eval(e, scopes), t),
                    (None, Some(e)) => concrete(self.eval(e, scopes)),
                    (Some(t), None) => self.zero(t),
                    (None, None) => panic!("var {name} with neither type nor value"),
                };
                scopes.last_mut().unwrap().insert(name.clone(), v);
            }
            St::Assign(place, op, e) => {
                let v = self.eval(e, scopes);
                let slot = Self::place(place, scopes);
                let v = if *op == "=" { v } else { bin(&op[..1], slot.clone(), v) };
                *slot = like(slot, v);
            }
            St::If(c, yes, no) => {
                return match self.eval(c, scopes) {
                    V::B(true) => self.run(yes, scopes),
                    V::B(false) => self.run(no, scopes),
                    v => panic!("if on {v:?}"),
                };
            }
            St::For(init, cond, update, body) => {
                scopes.push(HashMap::new());
                self.step(init, scopes);
                let out = loop {
                    if self.eval(cond, scopes) != V::B(true) {
                        break Flow::Next;
                    }
                    match self.run(body, scopes) {
                        Flow::Break => break Flow::Next,
                        Flow::Return(v) => break Flow::Return(v),
                        _ => {}
                    }
                    self.step(update, scopes);
                };
                scopes.pop();
                return out;
            }
            St::Loop(body) => loop {
                match self.run(body, scopes) {
                    Flow::Break => return Flow::Next,
                    Flow::Return(v) => return Flow::Return(v),
                    _ => {}
                }
            },
            St::Break => return Flow::Break,
            St::Continue => return Flow::Continue,
            St::Return(e) => return Flow::Return(e.as_ref().map_or(V::B(false), |e| self.eval(e, scopes))),
            St::Block(b) => return self.run(b, scopes),
        }
        Flow::Next
    }

    fn place<'a>(e: &Ex, scopes: &'a mut [HashMap<String, V>]) -> &'a mut V {
        match e {
            Ex::Var(name) => scopes.iter_mut().rev().find_map(|s| s.get_mut(name)).unwrap_or_else(|| panic!("no variable {name}")),
            Ex::Member(base, field) => match Self::place(base, scopes) {
                V::S(_, fs) => &mut fs.iter_mut().find(|(n, _)| n == field).unwrap_or_else(|| panic!("no field {field}")).1,
                V::Vec(c) => &mut c[swizzle(field.chars().next().unwrap())],
                v => panic!("{v:?} has no {field}"),
            },
            Ex::Index(base, k) => {
                // (the index is worked out before the place it goes into is taken)
                let k = match &**k {
                    Ex::Lit(v) => v.clone(),
                    Ex::Var(n) => scopes.iter().rev().find_map(|s| s.get(n)).cloned().unwrap_or_else(|| panic!("no variable {n}")),
                    k => panic!("the shader's twin indexes a place only by a name or a number, not {k:?}"),
                };
                match Self::place(base, scopes) {
                    V::Vec(c) => &mut c[k.index()],
                    v => panic!("{v:?} cannot be indexed"),
                }
            }
            e => panic!("cannot assign to {e:?}"),
        }
    }

    fn eval(&self, e: &Ex, scopes: &mut Vec<HashMap<String, V>>) -> V {
        match e {
            Ex::Lit(v) => v.clone(),
            Ex::Var(name) => scopes
                .iter()
                .rev()
                .find_map(|s| s.get(name))
                .or_else(|| self.consts.get(name))
                .or_else(|| self.globals.get(name))
                .cloned()
                .unwrap_or_else(|| panic!("the shader's twin knows no {name}")),
            Ex::Neg(a) => match self.eval(a, scopes) {
                V::F(x) => V::F(-x),
                V::I(x) => V::I(x.wrapping_neg()),
                V::AI(x) => V::AI(-x),
                V::AF(x) => V::AF(-x),
                V::Vec(c) => V::Vec(c.into_iter().map(|x| bin("-", V::AI(0), x)).collect()),
                v => panic!("-{v:?}"),
            },
            Ex::Not(a) => match self.eval(a, scopes) {
                V::B(x) => V::B(!x),
                v => panic!("!{v:?}"),
            },
            Ex::Bin(op, a, b) => {
                let a = self.eval(a, scopes);
                // WGSL's && and || do not look at the second when the first decides
                match (*op, &a) {
                    ("&&", V::B(false)) => return V::B(false),
                    ("||", V::B(true)) => return V::B(true),
                    _ => {}
                }
                let b = self.eval(b, scopes);
                bin(op, a, b)
            }
            Ex::Member(base, field) => match self.eval(base, scopes) {
                V::S(_, fs) => fs.into_iter().find(|(n, _)| n == field).unwrap_or_else(|| panic!("no field {field}")).1,
                V::Vec(c) => {
                    let mut out: Vec<V> = field.chars().map(|k| c[swizzle(k)].clone()).collect();
                    if out.len() == 1 { out.pop().unwrap() } else { V::Vec(out) }
                }
                v => panic!("{v:?} has no {field}"),
            },
            Ex::Index(base, k) => {
                let k = self.eval(k, scopes).index();
                match self.eval(base, scopes) {
                    V::Vec(c) => c.get(k).cloned().unwrap_or_else(|| panic!("index {k} out of {}", c.len())),
                    v => panic!("{v:?} cannot be indexed"),
                }
            }
            Ex::Call(name, args) => {
                if name == "textureDimensions" {
                    let Ex::Var(t) = &args[0] else { panic!("textureDimensions of {:?}", args[0]) };
                    let d = self.textures.get(t).unwrap_or_else(|| panic!("no stand-in for the texture {t}"));
                    return V::Vec(vec![V::U(d[0] as u32), V::U(d[1] as u32)]);
                }
                let vals: Vec<V> = args.iter().map(|a| self.eval(a, scopes)).collect();
                if let Some(fields) = self.structs.get(name) {
                    return V::S(name.clone(), fields.iter().zip(vals).map(|((n, ty), v)| (n.clone(), coerce(v, ty))).collect());
                }
                if self.fns.contains_key(name) {
                    return self.call(name, vals);
                }
                builtin(name, vals).unwrap_or_else(|| panic!("the shader's twin knows no function {name}"))
            }
        }
    }
}

// ------------------------------------------------------------------ the tests

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fields;
    use crate::world;
    use bevy::math::Vec2;

    fn shader() -> Program {
        Program::read(SOURCE)
    }

    fn v2(p: Vec2) -> V {
        V::Vec(vec![V::F(p.x), V::F(p.y)])
    }

    fn v3(p: bevy::math::Vec3) -> V {
        V::Vec(vec![V::F(p.x), V::F(p.y), V::F(p.z)])
    }

    fn block(b: &fields::Block) -> V {
        V::S("Block".into(), vec![("i".into(), V::I(b.i)), ("j".into(), V::I(b.j)), ("uv".into(), v2(b.uv)), ("a".into(), v2(b.a)), ("b".into(), v2(b.b)), ("c".into(), v2(b.c)), ("d".into(), v2(b.d))])
    }

    fn cut(c: &fields::Cut) -> V {
        V::S("Cut".into(), vec![("lo".into(), v2(c.lo)), ("hi".into(), v2(c.hi)), ("id".into(), V::U(c.id))])
    }

    /// Spots over an island of 64 cells by 64 and the sea round it, the same
    /// every run: a few on whole and half cells, where floors and edges
    /// fall, and the rest scattered.
    fn spots(n: usize) -> Vec<Vec2> {
        let mut out: Vec<Vec2> = (0..n / 10).map(|k| Vec2::new((k % 9) as f32 * 7.5 - 4.0, (k / 9) as f32 * 0.5 + (k % 3) as f32 * 9.0)).collect();
        out.extend((0..n - out.len()).map(|k| Vec2::new(fields::hash3(k as u32, 1, 9) * 76.0 - 6.0, fields::hash3(k as u32, 2, 9) * 76.0 - 6.0)));
        out
    }

    fn close(what: &str, at: Vec2, gpu: f32, cpu: f32, tol: f32) {
        assert!((gpu - cpu).abs() <= tol, "{what} at ({}, {}): the shader gives {gpu} and the Rust {cpu}: the two have drifted apart", at.x, at.y);
    }

    /// A struct's field, by name.
    fn field(s: &V, name: &str) -> V {
        match s {
            V::S(_, fs) => fs.iter().find(|(n, _)| n == name).unwrap_or_else(|| panic!("no field {name}")).1.clone(),
            v => panic!("{v:?} is not a struct"),
        }
    }

    fn vf(c: &[f32]) -> V {
        V::Vec(c.iter().map(|&x| V::F(x)).collect())
    }

    /// The ground's shader lays a kind of ground's covers by where the plants stand as the code
    /// says each is laid (`laid_by`, conditions.rs `laid_by`): the plants' floors by the spot's
    /// first number, the open ground's by its second, and the heath, the damp, the ice and the
    /// mud not at all; and the three covers' shares are each so laid and sum to one again
    /// (`laid_where`), as they were where the spot is at the mean, and where none of them is laid there.
    #[test]
    fn the_shader_lays_the_covers_by_where_the_plants_stand() {
        use crate::conditions::laid_by;
        use crate::living::Cover;
        let p = shader();
        let under = Vec2::new(2.5, 0.4);
        for c in Cover::ALL {
            let want = laid_by(c).map_or(1.0, |k| under[k]);
            assert_eq!(p.call("laid_by", vec![V::I(c.index() as i32), v2(under)]).f(), want, "{c:?}");
        }
        let laid = |s: [f32; 2], covers: [Cover; 3], under: Vec2| p.call("laid_where", vec![v2(Vec2::from(s)), V::Vec(covers.iter().map(|c| V::I(c.index() as i32)).collect()), v2(under)]).v2();
        let near = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6;
        // a broadleaf wood's floor, the meadow and the heath, at a half, three tenths and the rest
        let covers = [Cover::Woodland, Cover::Meadow, Cover::Heath];
        let (s, at) = ([0.5, 0.3], |x: f32, y: f32| Vec2::new(x, y));
        // (under trees, where the woods' floor is twice its mean and the open ground none: the
        // wood's floor 1 to the heath's 0.2; in a gap, the meadow 0.3 by 2.5 to the heath's 0.2)
        for (under, want) in [(at(1.0, 1.0), s), (at(2.0, 0.0), [1.0 / 1.2, 0.0]), (at(0.0, 2.5), [0.0, 0.75 / 0.95])] {
            let got = laid(s, covers, under);
            assert!(near(got, want), "{under:?}: {got:?}, not {want:?}");
        }
        assert!(near(laid(s, [Cover::Woodland, Cover::Moss, Cover::Forest], at(0.0, 2.0)), s), "none to be laid: as they were");
    }

    #[test]
    fn the_ground_paints_over_as_many_of_the_trees_as_have_gone() {
        // a tree's pixel goes by tree_fade.wesl's rule, its grain even over nought to one: the
        // share of them gone at a spot, counted, is the share the ground paints the canopy over
        let ground = shader();
        let trees = Program::read(&include_str!("tree_fade.wesl").replace("\r\n", "\n"));
        let patches = ground.consts["TREE_PATCHES"].f();
        for (k, at) in spots(300).into_iter().enumerate() {
            let fade = (k % 31) as f32 / 30.0;
            let clump = trees.call("vnoise", vec![V::F(at.x * patches), V::F(at.y * patches), V::I(86)]).f();
            let n = 4000;
            let gone = (0..n).filter(|&i| fade > 0.04 + 0.92 * (0.75 * clump + 0.25 * ((i as f32 + 0.5) / n as f32))).count() as f32 / n as f32;
            close("the share of the trees gone", at, ground.call("trees_gone", vec![v2(at), V::F(fade)]).f(), gone, 0.002);
        }
    }

    #[test]
    fn the_crowns_far_off_cover_the_ground_as_the_trees_did() {
        let p = shader();
        let light = p.consts["CANOPY_LIGHT"].f();
        let srgb = bevy::color::Srgba::gamma_function_inverse;
        let up = [0.0, 1.0, 0.0];
        let crowns = |e: [f32; 4], l: [f32; 4], b: [f32; 4], s: [f32; 4], leaf: [f32; 4], v: [f32; 3]| p.call("canopy_of", vec![vf(&e), vf(&l), vf(&b), vf(&s), vf(&leaf), vf(&v), vf(&up)]);
        let none = [0.0; 4];
        // no trees, no cover
        assert_eq!(field(&crowns(none, none, none, none, [1.0; 4], up), "cover").f(), 0.0);
        // evergreens covering half the ground from above, their sides a fifth, seen from above:
        // what none of them falls on is uncovered, and their colour is their own, as lit
        let (top, side, col) = (0.5, 0.2, [0.05, 0.2, 0.03]);
        let e = [col[0] * (top + side), col[1] * (top + side), col[2] * (top + side), top];
        let s = [side, 0.0, 0.0, 0.0];
        let above = crowns(e, none, none, s, [1.0; 4], up);
        assert!((field(&above, "cover").f() - (1.0 - (-top).exp())).abs() < 1e-5);
        let got = field(&above, "colour");
        for ch in 0..3 {
            let want = srgb(light * col[ch]);
            let V::Vec(c) = &got else { panic!() };
            assert!((c[ch].f() - want).abs() < 1e-4, "{} against {want}", c[ch].f());
        }
        // from low down their sides close the gaps, as the trees did
        let low = [0.995, 0.0998, 0.0];
        let cover_low = field(&crowns(e, none, none, s, [1.0; 4], low), "cover").f();
        assert!(cover_low > 0.9, "{cover_low}");
        // the leaves are out or the limbs bare by the leaves' year there, in its tint
        let l = [0.1 * 0.6, 0.5 * 0.6, 0.1 * 0.6, 0.6];
        let b = [0.3 * 0.05, 0.25 * 0.05, 0.2 * 0.05, 0.05];
        let in_leaf = crowns(none, l, b, none, [0.5, 1.0, 0.5, 1.0], up);
        let bare = crowns(none, l, b, none, [0.5, 1.0, 0.5, 0.0], up);
        assert!((field(&in_leaf, "cover").f() - (1.0 - (-0.6f32).exp())).abs() < 1e-5);
        assert!((field(&bare, "cover").f() - (1.0 - (-0.05f32).exp())).abs() < 1e-5);
        let V::Vec(c) = field(&in_leaf, "colour") else { panic!() };
        assert!((c[0].f() - srgb(light * 0.1 * 0.5)).abs() < 1e-4 && (c[1].f() - srgb(light * 0.5)).abs() < 1e-4);
        let V::Vec(c) = field(&bare, "colour") else { panic!() };
        assert!((c[0].f() - srgb(light * 0.3)).abs() < 1e-4);
        // and the more of them, the deeper the shade between them
        assert!(field(&in_leaf, "shade").f() > field(&bare, "shade").f());
    }

    #[test]
    fn the_shaders_constants_are_the_rusts() {
        let p = shader();
        let k = |n: &str| p.consts.get(n).unwrap_or_else(|| panic!("the shader has no const {n}")).clone();
        for (name, class) in [
            ("SEA", world::SEA),
            ("FARM", world::FARM),
            ("PASTURE", world::PASTURE),
            ("WOOD", world::WOOD),
            ("HEATH", world::HEATH),
            ("QUARRY", world::QUARRY),
            ("CLAYPIT", world::CLAYPIT),
            ("IRONMINE", world::IRONMINE),
            ("COALMINE", world::COALMINE),
            ("WORKS", world::WORKS),
            ("URBAN", world::URBAN),
            ("DERELICT", world::DERELICT),
        ] {
            assert_eq!(k(name), V::U(class as u32), "the class {name}");
        }
        assert_eq!(k("BLOCK"), V::F(fields::BLOCK));
        assert_eq!(k("TURN_C"), V::F(fields::TURN_C));
        assert_eq!(k("TURN_S"), V::F(fields::TURN_S));
        assert_eq!(k("PARCEL_LEVEL"), V::U(fields::PARCEL_LEVEL));
    }

    #[test]
    fn the_hashes_and_the_noise_agree_bit_for_bit() {
        let p = shader();
        for k in 0..600u32 {
            let (a, b, s) = ((fields::hash3(k, 3, 1) * 4000.0) as i32 - 2000, (fields::hash3(k, 4, 1) * 4000.0) as i32 - 2000, (fields::hash3(k, 5, 1) * 600.0) as i32);
            assert_eq!(p.call("hash2", vec![V::I(a), V::I(b), V::I(s)]), V::F(world::hash2(a, b, s)), "hash2({a}, {b}, {s})");
            let (ua, ub, uc) = (a as u32, b.wrapping_mul(7919) as u32, s as u32 + 150);
            assert_eq!(p.call("hash3", vec![V::U(ua), V::U(ub), V::U(uc)]), V::F(fields::hash3(ua, ub, uc)), "hash3({ua}, {ub}, {uc})");
        }
        for (k, at) in spots(600).into_iter().enumerate() {
            let s = [5, 31, 141, 461, 465, 435][k % 6];
            let x = at * (1.0 + (k % 7) as f32);
            assert_eq!(p.call("vnoise", vec![V::F(x.x), V::F(x.y), V::I(s)]), V::F(world::vnoise(x.x, x.y, s)), "vnoise({}, {}, {s})", x.x, x.y);
        }
    }

    /// The field system: the warp into block space, the block a spot lies
    /// in, its parcel and its fields at every depth, the distance to a
    /// field's side and the field's number.
    #[test]
    fn the_shader_cuts_the_fields_where_the_rust_does() {
        let p = shader();
        for at in spots(1500) {
            let q = fields::to_block(at);
            let gq = p.call("to_block", vec![v2(at)]).v2();
            assert_eq!(gq, [q.x, q.y], "to_block at ({}, {}): the shader and the Rust have drifted apart", at.x, at.y);
            let back = p.call("from_block", vec![v2(q)]).v2();
            let rb = fields::from_block(q);
            assert_eq!(back, [rb.x, rb.y], "from_block at ({}, {})", at.x, at.y);
            let bl = fields::locate(q);
            let gb = p.call("locate", vec![v2(q)]);
            assert_eq!(gb, block(&bl), "locate at ({}, {}): the shader puts the spot in another block or elsewhere in it", at.x, at.y);
            assert_eq!(p.call("corner", vec![V::I(bl.i), V::I(bl.j)]).v2(), fields::corner(bl.i, bl.j).to_array(), "corner({}, {})", bl.i, bl.j);
            let whole = fields::Cut { lo: Vec2::ZERO, hi: Vec2::ONE, id: 1 };
            let pc = fields::cut(&bl, whole, 0, fields::PARCEL_LEVEL);
            assert_eq!(p.call("cut", vec![block(&bl), cut(&whole), V::U(0), V::U(fields::PARCEL_LEVEL)]), cut(&pc), "the parcel at ({}, {})", at.x, at.y);
            for depth in fields::PARCEL_LEVEL..=fields::MAX_DEPTH {
                let f = fields::field(&bl, pc, depth);
                let g = p.call("cut", vec![block(&bl), cut(&pc), V::U(fields::PARCEL_LEVEL), V::U(depth)]);
                assert_eq!(g, cut(&f.cut), "the field of depth {depth} at ({}, {})", at.x, at.y);
                close("the distance to a field's side", at, p.call("cut_edge", vec![block(&bl), g]).f(), f.edge, 1e-6);
                assert_eq!(p.call("field_key", vec![block(&bl), cut(&f.cut)]), V::U(fields::field_key(&f)), "field_key at ({}, {})", at.x, at.y);
            }
        }
    }

    /// A town's built-up ground is cut two levels deeper than any field, into
    /// plots, by the shader alone (`town`). In a block of strips the fields
    /// below the parcels are cut across the strips every time; were the
    /// plots cut so too, a strip's plots would be slivers a few metres wide.
    #[test]
    fn town_ground_in_strip_blocks_is_not_cut_into_sliver_plots() {
        let p = shader();
        assert_eq!(p.consts.get("PLOT_LEVEL"), Some(&V::U(fields::PLOT_LEVEL)));
        assert!(fields::PLOT_LEVEL > fields::MAX_DEPTH);
        let mut strips = 0;
        for at in spots(1500) {
            let bl = fields::locate(fields::to_block(at));
            let (lu, lv) = (0.5 * ((bl.b - bl.a).length() + (bl.c - bl.d).length()), 0.5 * ((bl.d - bl.a).length() + (bl.c - bl.b).length()));
            // how narrow a piece is for its length
            let narrow = |c: &fields::Cut| {
                let (ex, ey) = ((c.hi.x - c.lo.x) * lu, (c.hi.y - c.lo.y) * lv);
                ex.min(ey) / ex.max(ey)
            };
            let whole = fields::Cut { lo: Vec2::ZERO, hi: Vec2::ONE, id: 1 };
            // the smallest field the spot lies in, and the plot the shader cuts out of it
            let leaf = fields::cut(&bl, whole, 0, fields::MAX_DEPTH);
            let g = p.call("cut", vec![block(&bl), cut(&leaf), V::U(fields::PLOT_LEVEL), V::U(fields::PLOT_LEVEL + 2)]);
            // the Rust cuts the same plot
            let plot = fields::cut(&bl, leaf, fields::PLOT_LEVEL, fields::PLOT_LEVEL + 2);
            assert_eq!(g, cut(&plot), "the plot at ({}, {})", at.x, at.y);
            // two cuts across the longer side: a plot is never narrower for its length
            // than half what its field was, and a field that was a strip gives plots
            // nearer square than itself
            assert!(narrow(&plot) >= narrow(&leaf).min(0.5) * 0.5, "the plot at ({}, {}) is {} as wide as long, of a field {}", at.x, at.y, narrow(&plot), narrow(&leaf));
            if fields::hash3(bl.i as u32, bl.j as u32, 157) < 0.25 && narrow(&leaf) < 0.25 {
                strips += 1;
                assert!(narrow(&plot) > narrow(&leaf), "a strip at ({}, {}) cut into slivers", at.x, at.y);
            }
        }
        assert!(strips > 40, "{strips} spots on strips");
    }

    /// The ground's shader reads a real place's months as living.rs does (Pink 3): off the
    /// year's curve through them and how fast it rises (`year_curve`), how far the year is on its
    /// rise and on its fall and which way it is going (`year_turn`, `rising`, `heading`), how far
    /// a flower of the ground is in flower, one that opens as the months warm, one that opens as
    /// they cool (`in_flower`, `Place::bloom`) and one out across the warmest weeks
    /// (`Place::across`), as the field lays their weeks (`conditions::weeks`), and one that comes out as the rains come (`rains_come`,
    /// `Place::rains_come`), and how far a kind of ground has the water to grow in (`water_on`,
    /// `Place::water_on`), and how far the snow lies, on level ground and on a hill four degrees
    /// colder (`snow_lying`, `Place::snow_at`), at each place and station of the catalogue
    /// through its year; and it reads the field's layers where conditions.rs lays them.
    #[test]
    fn the_shader_reads_the_year_as_the_rust_does() {
        use crate::living::{self, Blooms, Catalogue};
        let p = shader();
        let k = |n: &str| p.consts.get(n).unwrap_or_else(|| panic!("the shader has no const {n}")).f();
        assert_eq!([k("RISING"), k("SWING_FROM"), k("SWING_TO")], [living::RISING, living::SWING[0], living::SWING[1]]);
        assert_eq!(k("RAINS_COME"), living::RAINS_COME);
        assert_eq!(k("FLOWER_DEEP"), crate::conditions::DEEP);
        assert_eq!(k("FLOWER_ACROSS"), crate::conditions::ACROSS);
        let layer = |n: &str| p.consts.get(n).unwrap_or_else(|| panic!("the shader has no const {n}")).index();
        use crate::conditions::{FLOWER, GREEN, PICKS, REST, RISES, ROCK};
        use crate::living::Cover;
        assert_eq!(["FIELD_GREEN", "FIELD_REST", "FIELD_RISES", "FIELD_FLOWERS", "FLOWERS"].map(layer), [GREEN, REST, RISES, FLOWER, living::FLOWERS]);
        // the kinds of ground's picks, the bare rock's colour, and the covers it reads by number
        assert_eq!(["FIELD_PICKS", "FIELD_ROCK", "COVERS", "COVER_WOODLAND", "COVER_ROCK"].map(layer), [PICKS, ROCK, living::COVERS, Cover::Woodland.index(), Cover::Rock.index()]);
        let cat = Catalogue::standard();
        // the catalogue's flowers' weeks, its plants' that go by the warmth, the late summer's, and
        // two across the warmest weeks, the higher first and the lower
        let mut weeks: Vec<Blooms> = cat.flowers.iter().map(|f| f.blooms).chain(cat.plants.iter().filter_map(|pl| pl.blooms)).filter(|b| matches!(b, Blooms::Warmth(_) | Blooms::Across(_))).collect();
        weeks.extend([Blooms::Warmth([18.0, 11.0]), Blooms::Warmth([24.0, 16.0]), Blooms::Across([14.0, 9.0]), Blooms::Across([8.0, 13.0])]);
        for place in cat.places.iter().chain(cat.stations.iter()) {
            let (t, r) = (vf(&place.temperature), vf(&place.rain));
            let water = place.water_year();
            for step in 0..61 {
                let ph = step as f32 / 61.0;
                let at = format!("{} at {ph:.3}", place.name);
                let now = p.call("year_curve", vec![t.clone(), V::F(ph)]);
                let [gpu, cpu] = [now.v2(), living::year_curve(&place.temperature, ph)];
                assert!((gpu[0] - cpu[0]).abs() < 1e-3 && (gpu[1] - cpu[1]).abs() < 1e-3, "the year's curve, {at}: the shader gives {gpu:?} and the Rust {cpu:?}");
                let [warmth, slope] = gpu;
                let turn = p.call("year_turn", vec![t.clone(), V::F(ph), V::F(slope)]);
                let [up, swung] = living::heading(&place.temperature, ph);
                let (gpu, cpu) = (turn.v4(), [living::rising(&place.temperature, ph, true), living::rising(&place.temperature, ph, false), up, swung]);
                assert!(gpu.iter().zip(cpu).all(|(g, c)| (g - c).abs() < 1e-3), "the year's rise and fall and which way it goes, {at}: the shader gives {gpu:?} and the Rust {cpu:?}");
                let filling = living::year_curve(&water, ph)[1];
                let climate = place.climate();
                for site in [living::Site::Fresh, living::Site::Moist] {
                    let (gpu, cpu) = (p.call("water_on", vec![V::F(living::year_at(&water, ph)), V::F(living::watered(&climate, site))]).f(), place.water_on(site, ph));
                    assert!((gpu - cpu).abs() < 1e-3, "the {site:?} ground's water to grow in, {at}: the shader gives {gpu} and the Rust {cpu}");
                }
                for cold in [0.0, 4.0] {
                    let warm = living::warm_enough(warmth - cold);
                    let (gpu, cpu) = (p.call("rains_come", vec![V::F(filling), V::F(warm)]).f(), place.rains_come(ph, cold));
                    assert!((gpu - cpu).abs() < 1e-3, "out as the rains come, {cold} °C up, {at}: the shader gives {gpu} and the Rust {cpu}");
                    let (gpu, cpu) = (p.call("snow_lying", vec![t.clone(), r.clone(), V::F(cold), V::F(ph), now.clone()]).f(), place.snow_at(ph, cold));
                    assert!((gpu - cpu).abs() < 1e-3, "the snow {cold} °C up, {at}: the shader gives {gpu} and the Rust {cpu}");
                    for &b in &weeks {
                        let [from, to] = crate::conditions::weeks(b);
                        let gpu = p.call("in_flower", vec![turn.clone(), V::F(warmth), V::F(cold), V::F(from), V::F(to)]).f();
                        let cpu = place.shows(b, ph, cold);
                        assert!((gpu - cpu).abs() < 1e-3, "in flower {b:?}, {cold} °C up, {at}: the shader gives {gpu} and the Rust {cpu}");
                    }
                }
            }
        }
    }

    /// No snow lies from `SNOW_NONE_OVER` degrees over freezing on the year's curve through the
    /// months (`snow_lying`), so that a farmed land's arable reads no rain for its snow there
    /// (`place_snow`): at each place and station of the catalogue through its year, on ground from
    /// six degrees warmer than its months to ten colder. Some snow lies above two degrees over, in
    /// a thaw, so the margin is wanted.
    #[test]
    fn no_snow_lies_from_five_degrees_over_freezing() {
        use crate::living::Catalogue;
        let p = shader();
        let over = p.consts.get("SNOW_NONE_OVER").expect("the shader has no const SNOW_NONE_OVER").f();
        let cat = Catalogue::standard();
        let mut highest = f32::NEG_INFINITY;
        for place in cat.places.iter().chain(cat.stations.iter()) {
            let (t, r) = (vf(&place.temperature), vf(&place.rain));
            for step in 0..61 {
                let ph = step as f32 / 61.0;
                let now = p.call("year_curve", vec![t.clone(), V::F(ph)]);
                for cold in (-6..=10).step_by(2).map(|c| c as f32) {
                    let snow = p.call("snow_lying", vec![t.clone(), r.clone(), V::F(cold), V::F(ph), now.clone()]).f();
                    let warmth = now.v2()[0] - cold;
                    if snow > 0.0 {
                        highest = highest.max(warmth);
                    }
                    assert!(warmth < over || snow == 0.0, "{} at {ph:.3}, {cold} °C up: {snow} of snow lies at {warmth:.2} °C over freezing", place.name);
                }
            }
        }
        assert!(highest > 2.0 && highest < over, "snow lies up to {highest:.2} °C over freezing");
    }

    /// The flowers of the ground are drawn in beds of their heads over their
    /// leaves (`flower_drifts`, `flower_heads`, Lexi 161), and not as drifts of
    /// their colour all through, which read beside the toy ground's blobs as a
    /// patch of ground of another colour: a value noise is over `over_on`'s line
    /// on as much of the ground as is asked, within five per cent of it, from a
    /// fiftieth of the ground to nine-tenths, and over none where none is; a
    /// flower's heads, all there, cover `FLOWER_HEAD_FILL` of the ground and a
    /// bed is `FLOWER_BED_THICK` thick over its ground, within three per cent;
    /// its heads cover as much of the ground as its share asks, within a sixth of
    /// it here, where six thousand spots are counted, near and farther off alike;
    /// up close three-quarters of what they cover is in heads that cover it
    /// wholly, a head being only some four to fifteen pixels across, softened
    /// over one;
    /// in a bed's heart the ground shows between them, a third to two-thirds of it
    /// covered, and they thin to its edge; and as the beds shrink below a pixel
    /// each spot takes the share.
    #[test]
    fn a_flower_is_drawn_in_beds_of_its_heads_on_as_much_ground_as_it_carpets() {
        let p = shader();
        let many: Vec<Vec2> = (0..200_000u32).map(|k| Vec2::new(fields::hash3(k, 1, 31) * 900.0, fields::hash3(k, 2, 31) * 900.0)).collect();
        for area in [0.02, 0.05, 0.1, 0.3, 0.6, 0.9] {
            let line = p.call("over_on", vec![V::F(area)]).f();
            let over = many.iter().filter(|x| world::vnoise(x.x * 3.1, x.y * 3.1, 191) > line).count() as f32 / many.len() as f32;
            assert!((over / area - 1.0).abs() < 0.05, "a value noise is over over_on({area}), {line}, on {over} of the ground");
        }
        assert!(p.call("over_on", vec![V::F(0.0)]).f() >= 1.0, "over_on(0) is under the noise's top, so beds are drawn where none is asked");
        let (fill, thick) = (p.consts["FLOWER_HEAD_FILL"].f(), p.consts["FLOWER_BED_THICK"].f());
        let beds = p.consts["FLOWER_BEDS"].f();
        let flat = v2(Vec2::ZERO);
        let heads = many[..20_000].iter().map(|x| p.call("flower_heads", vec![v2(*x), V::F(4.0), V::I(300), V::F(1.0), V::F(1e-5), flat.clone(), V::F(0.0), v3(bevy::math::Vec3::new(0.0, 0.0, 1.0)), V::I(191)]).v4()[0]).sum::<f32>() / 20_000.0;
        assert!((heads / fill - 1.0).abs() < 0.03, "a flower's heads, all there, cover {heads} of the ground, where FLOWER_HEAD_FILL says {fill}");
        for a in [0.1, 0.3, 0.6] {
            let (out, heart) = (p.call("over_on", vec![V::F(a)]).f(), p.call("over_on", vec![V::F(0.5 * a)]).f());
            let mean = many.iter().map(|x| smoothstep(out, heart, world::vnoise(x.x * beds, x.y * beds, 191))).sum::<f32>() / many.len() as f32;
            assert!((mean / a / thick - 1.0).abs() < 0.03, "beds on {a} of the ground are {} thick over it, where FLOWER_BED_THICK says {thick}", mean / a);
        }
        let few = &many[..6000];
        for f in 0..3 {
            for area in [0.05, 0.2] {
                let (mut near, mut farther, mut whole, mut crisp) = (0.0, 0.0, 0.0, 0.0);
                let (mut in_heart, mut hearts, mut at_edge, mut edges) = (0.0, 0, 0.0, 0);
                for (k, x) in few.iter().enumerate() {
                    let (fine, speck) = (world::vnoise(x.x * 9.0, x.y * 9.0, 183), world::vnoise(x.x * 23.0, x.y * 23.0, 187));
                    let drift = |foot: f32| {
                        let b = p.call("flower_drifts", vec![v2(*x), V::I(f), V::F(area), V::F(fine), V::F(speck), V::F(foot), flat.clone()]);
                        [field(&b, "heads").f(), field(&b, "leaves").f(), field(&b, "bright").f()]
                    };
                    let up_close = drift(1e-4);
                    let c = drift(0.002)[0];
                    near += c;
                    farther += drift(0.03)[0];
                    crisp += up_close[0];
                    if up_close[0] > 0.9 {
                        whole += up_close[0];
                    }
                    if up_close[1] > 0.99 {
                        (in_heart, hearts) = (in_heart + c, hearts + 1);
                    } else if up_close[1] > 0.0 && up_close[1] < 0.4 {
                        (at_edge, edges) = (at_edge + c, edges + 1);
                    }
                    if k % 10 == 0 {
                        close("the beds a pixel a cell across", *x, drift(1.0)[0], area, 1e-6);
                    }
                }
                let n = few.len() as f32;
                for (what, mean) in [("near", near / n), ("farther off", farther / n)] {
                    assert!((mean / area - 1.0).abs() < 0.17, "the {f}th flower's heads {what} cover {mean} of the ground where {area} is asked");
                }
                assert!(whole / crisp > 0.75, "the {f}th flower's heads on {area} of the ground cover only {} of what they cover wholly up close", whole / crisp);
                let (heart, edge) = (in_heart / hearts as f32, at_edge / edges as f32);
                assert!(hearts > 20 && (0.33..0.67).contains(&heart), "the {f}th flower's heads cover {heart} of its beds' hearts, at {hearts} spots");
                assert!(edges > 20 && edge < 0.5 * heart, "the {f}th flower's heads cover {edge} of its beds' edges, at {edges} spots, and {heart} of their hearts");
            }
        }
    }

    /// Up close a flower's heads stand on their stalks (`flower_heads`,
    /// Considering 7 of Lexi's lists of 14 December), and from afar they lie
    /// flat as they did: lying, what the camera's slant does is nothing, at two
    /// thousand spots; standing, the heads, each `FLOWER_HEAD_UP` as wide as
    /// lying, cover no less of the ground than that share of what they do lying
    /// twice over, less four per cent, and no more than lying, whether seen from
    /// straight above or aslant, so that standing they are as many; from straight above no stalk
    /// is seen, each under its head, and aslant the stalks cover between a
    /// five-hundredth and a twentieth of the ground; their shadows lie on some
    /// of it; and at every spot what is drawn is what every head, stalk and
    /// shadow of the five squares each way about it makes, the nearer the
    /// camera over the farther, so that the three squares the shader reads miss
    /// none, even seen from low; and in beds, each head is there by where its
    /// own foot is in its bed, so that none is drawn in part.
    #[test]
    fn a_flower_stands_up_close_and_lies_flat_from_afar() {
        let p = shader();
        let many: Vec<Vec2> = (0..2000u32).map(|k| Vec2::new(fields::hash3(k, 3, 37) * 16.0, fields::hash3(k, 4, 37) * 16.0)).collect();
        let (stalk, stem, beds) = (p.consts["FLOWER_STALK"].f(), p.consts["FLOWER_STEM"].f(), p.consts["FLOWER_BEDS"].f());
        let (head, up) = (p.consts["FLOWER_HEAD"].f(), p.consts["FLOWER_HEAD_UP"].f());
        let sun = Vec2::from(p.consts["SUN_XZ"].v2());
        // (a bed all there, every head of four in five at it, and one of some shares of the ground)
        let all = bevy::math::Vec3::new(-9.0, -8.0, 0.8);
        let (lo, hi) = (p.call("over_on", vec![V::F(0.3)]).f(), p.call("over_on", vec![V::F(0.15)]).f());
        let some = bevy::math::Vec3::new(lo, hi, 1.0);
        let o = p.consts["FLOWER_HEADS_MOST"].f().log2().round();
        let heads = |x: Vec2, up: f32, lean: Vec2, bed: bevy::math::Vec3| p.call("flower_heads", vec![v2(x), V::F(o), V::I(300), V::F(0.8), V::F(1e-6), v2(lean), V::F(up), v3(bed), V::I(191)]).v4();
        // lying, the slant changes nothing
        let mut flat = 0.0;
        for x in &many {
            let lying = heads(*x, 0.0, Vec2::ZERO, all);
            assert_eq!(heads(*x, 0.0, Vec2::new(0.7, 0.4), all), lying, "a flower's heads lying flat stand at ({}, {})", x.x, x.y);
            flat += lying[0] / many.len() as f32;
        }
        let n = o.exp2();
        for (bed, lean) in [(all, Vec2::ZERO), (all, Vec2::new(0.7, 0.4)), (all, Vec2::new(-2.0, 1.0)), (some, Vec2::new(0.7, 0.4))] {
            let (mut cover, mut stalks, mut shaded) = (0.0, 0.0, 0.0);
            for (k, x) in many.iter().enumerate() {
                let got = heads(*x, 1.0, lean, bed);
                cover += got[0];
                stalks += got[2];
                shaded += got[3];
                if k % 4 != 0 {
                    continue;
                }
                // what every head, stalk and shadow of the five squares each way makes
                let wrap = (*x * 0.125).floor();
                let q = (*x - 8.0 * wrap) * n;
                let seed = 300i32.wrapping_add(13 * o as i32).wrapping_add(7919i32.wrapping_mul(wrap.x as i32)).wrapping_add(104729i32.wrapping_mul(wrap.y as i32));
                let hash = |ix: i32, iy: i32, s: i32| p.call("hash2", vec![V::I(ix), V::I(iy), V::I(s)]).f();
                let px = n * 1e-6;
                let mut lift = stalk * lean;
                lift *= (0.55 / lift.length().max(1e-6)).min(1.0);
                let fall = -0.25 * sun;
                let (mut first, mut second, mut shade) = ([1e9f32, 0.0, 0.0, 1.0], [1e9f32, 0.0, 0.0, 1.0], 0.0f32);
                for j in -5..=5 {
                    for i in -5..=5 {
                        let at = q.floor() + Vec2::new(i as f32, j as f32);
                        let (ix, iy) = (at.x as i32, at.y as i32);
                        let mid = at + Vec2::new(hash(ix, iy, seed + 1), hash(ix, iy, seed + 2));
                        let m = (mid / n + 8.0 * wrap) * beds;
                        let there = bed.z * smoothstep(bed.x, bed.y, p.call("vnoise", vec![V::F(m.x), V::F(m.y), V::I(191)]).f());
                        if hash(ix, iy, seed) >= there {
                            continue;
                        }
                        let h = hash(ix, iy, seed + 3);
                        let r = head * (0.7 + 0.3 * h) * up;
                        let tall = 0.8 + 0.4 * (h * 3.7).fract();
                        let top = mid + lift * tall;
                        let kh = 1.0 - smoothstep(r - 0.5 * px, r + 0.5 * px, (q - top).length());
                        let st = top - mid;
                        let along = ((q - mid).dot(st) / st.dot(st).max(1e-6)).clamp(0.0, 1.0);
                        let ks = (1.0 - smoothstep(0.5 * (stem - px), 0.5 * (stem + px), (q - mid - along * st).length())) * (1.0 - kh);
                        shade = shade.max(1.0 - smoothstep(0.8 * r - px, 0.8 * r + px, (q - mid - fall * tall).length()));
                        if kh + ks > 0.0 {
                            let one = [mid.dot(lift), kh, ks, (0.86 + 0.28 * (h * 7.31).fract()) * (1.0 + 0.2 * (q - top).dot(sun) / r)];
                            if one[0] < first[0] {
                                second = first;
                                first = one;
                            } else if one[0] < second[0] {
                                second = one;
                            }
                        }
                    }
                }
                let behind = 1.0 - first[1] - first[2];
                let (hd, sk) = (first[1] + behind * second[1], first[2] + behind * second[2]);
                let want = [hd, sk, shade * (1.0 - hd - sk).max(0.0)];
                for (what, g, w) in [("heads", got[0], want[0]), ("stalks", got[2], want[1]), ("shadows", got[3], want[2])] {
                    assert!((g - w).abs() < 1e-4, "seen {lean} aslant, in the bed {bed}, the {what} at ({}, {}) are drawn {g} over the spot where the squares about it make {w}", x.x, x.y);
                }
            }
            if bed != all {
                continue;
            }
            let m = many.len() as f32;
            let (cover, stalks, shaded) = (cover / m, stalks / m, shaded / m);
            assert!((0.96 * up * up * flat..=flat).contains(&cover), "seen {lean} aslant, standing heads cover {cover} of the ground, where lying flat they cover {flat}");
            if lean == Vec2::ZERO {
                assert!(stalks < 1e-6, "from straight above, the stalks cover {stalks} of the ground");
            } else {
                assert!((0.002..0.05).contains(&stalks), "seen {lean} aslant, the stalks cover {stalks} of the ground");
            }
            assert!(shaded > 0.01, "seen {lean} aslant, the heads' shadows lie on {shaded} of the ground");
        }
    }

    /// A click on the ground finds a flower in its bed where the ground draws one
    /// (showcase/what.rs `drift`, `bed_at`; Considering 8): the Rust's bed is the
    /// shader's, as thick as it is where it is seen whole, its numbers the shader's,
    /// and its line the shader's `over_on`.
    #[test]
    fn a_click_finds_a_flower_where_the_ground_draws_its_drift() {
        use crate::showcase::what::{drift, FLOWER_BEDS, FLOWER_BED_THICK, FLOWER_DRIFTS, FLOWER_HEAD_FILL};
        let p = shader();
        assert_eq!(p.consts["FLOWER_DRIFTS"].f(), FLOWER_DRIFTS);
        assert_eq!(["FLOWER_BEDS", "FLOWER_HEAD_FILL", "FLOWER_BED_THICK"].map(|c| p.consts[c].f()), [FLOWER_BEDS, FLOWER_HEAD_FILL, FLOWER_BED_THICK]);
        for (k, at) in spots(900).into_iter().enumerate() {
            let (f, out) = (k % 3, (k % 23) as f32 / 22.0);
            let area = FLOWER_DRIFTS * out;
            close("over_on", at, p.call("over_on", vec![V::F(area)]).f(), world::over_on(area), 1e-6);
            let (fine, speck) = (world::vnoise(at.x * 9.0, at.y * 9.0, 183), world::vnoise(at.x * 23.0, at.y * 23.0, 187));
            // (from 0.03 a cell to a pixel its beds are seen whole and its heads lie flat,
            // so a bed's leaves are as thick as it is)
            let bed = p.call("flower_drifts", vec![v2(at), V::I(f as i32), V::F(area), V::F(fine), V::F(speck), V::F(0.03), v2(Vec2::ZERO)]);
            close("a flower's bed", at, field(&bed, "leaves").f(), drift(at, f, out), 1e-4);
        }
    }

    /// A click on a flower weighs it by each kind of ground's share of the spot as the ground's
    /// shader lays them (showcase/what.rs `bed_on`; terrain.wesl `site_shares`, sites.rs `shares`):
    /// the same shares, from the same numbers, summing to one.
    #[test]
    fn a_click_on_a_flower_takes_the_kinds_of_ground_as_the_ground_does() {
        let p = shader();
        for (k, at) in spots(600).into_iter().enumerate() {
            let n = |s: i32| 0.5 + 0.5 * world::vnoise(at.x * 3.1, at.y * 3.1, s);
            let (k4, marsh) = ([n(1) * 1.1, n(2), n(3), n(4) * 4.0], [0.0, n(5), 1.0][k % 3]);
            let (rough, fine) = (world::vnoise(at.x * 2.3, at.y * 2.3, 181), world::vnoise(at.x * 9.0, at.y * 9.0, 183));
            let V::Vec(gpu) = p.call("site_shares", vec![V::Vec(k4.iter().map(|&x| V::F(x)).collect()), V::F(marsh), V::F(rough), V::F(fine)]) else { panic!("site_shares gave no array") };
            let cpu = crate::sites::shares(k4, marsh, rough, fine);
            for s in 0..6 {
                close("a kind of ground's share", at, gpu[s].f(), cpu[s], 1e-6);
            }
            close("the shares' sum", at, cpu.iter().sum::<f32>(), 1.0, 1e-5);
        }
    }

    /// A click on a game's ground reads the place there where its ground's shader does (what_here.rs;
    /// Considering 8): as far off the spot, by the same two noises of its own (terrain.wesl
    /// `ragged_off`, conditions.rs `ragged_off`, which `Field::drawn_at` reads by).
    #[test]
    fn a_click_reads_a_game_s_place_as_far_off_as_its_ground_does() {
        let p = shader();
        for (k, at) in spots(600).into_iter().enumerate() {
            let r = [crate::conditions::RAGGED, 1.0, 0.1][k % 3];
            let (gpu, cpu) = (p.call("ragged_off", vec![v2(at), V::F(r)]).v2(), crate::conditions::ragged_off(at, r));
            close("ragged_off, across", at, gpu[0], cpu.x, 1e-5);
            close("ragged_off, down", at, gpu[1], cpu.y, 1e-5);
        }
    }

    #[test]
    fn the_quads_are_inverted_alike() {
        let p = shader();
        for (k, at) in spots(400).into_iter().enumerate() {
            let (i, j) = ((k % 20) as i32 - 10, (k / 20) as i32 - 10);
            let (a, b, c, d) = (fields::corner(i, j), fields::corner(i + 1, j), fields::corner(i + 1, j + 1), fields::corner(i, j + 1));
            let q = Vec2::new(i as f32, j as f32) + (at - at.floor()) * 1.2 - Vec2::splat(0.1);
            let uv = fields::inv_bilinear(q, a, b, c, d);
            assert_eq!(p.call("inv_bilinear", vec![v2(q), v2(a), v2(b), v2(c), v2(d)]).v2(), uv.to_array(), "inv_bilinear in block ({i}, {j})");
            assert_eq!(p.call("bilinear", vec![v2(a), v2(b), v2(c), v2(d), v2(uv)]).v2(), fields::bilinear(a, b, c, d, uv).to_array(), "bilinear in block ({i}, {j})");
        }
    }

    /// Where wood and heath meet the farmed land: the warp and the fraying
    /// of their edges, the summer snow line, how a wood deepens from its
    /// edge and the glades in it.
    #[test]
    fn the_edges_of_wood_and_heath_are_drawn_where_the_trees_stand() {
        let p = shader();
        for (k, at) in spots(1200).into_iter().enumerate() {
            let (wx, wz) = world::edge_warp(at.x, at.y);
            assert_eq!(p.call("edge_warp", vec![v2(at)]).v2(), [wx, wz], "edge_warp at ({}, {}): the shader and the Rust have drifted apart", at.x, at.y);
            close("edge_fray", at, p.call("edge_fray", vec![v2(at)]).f(), world::edge_fray(at.x, at.y), 1e-6);
            close("summer_snow_line", at, p.call("summer_snow_line", vec![v2(at)]).f(), world::summer_snow_line(at.x, at.y), 1e-6);
            let w = (k % 41) as f32 / 30.0 - 0.15;
            close("wood_depth", at, p.call("wood_depth", vec![V::F(w)]).f(), world::wood_depth(w), 1e-6);
            let deep = (k % 11) as f32 / 10.0;
            // the shader's mix and the Rust's sum round differently in the last place
            close("glade", at, p.call("glade", vec![v2(at), V::F(deep)]).f(), world::glade(at.x, at.y, deep), 1e-4);
        }
    }

    /// The shader finds a parcel's texel where `Land::index` numbers it, for
    /// every block of the grid. (Beyond the grid the two part: `Land::index`
    /// keeps the parcel's number in the nearest block and the shader takes
    /// the nearest texel. Those blocks lie off the map in the sea.)
    #[test]
    fn the_shader_reads_each_parcel_where_the_rust_writes_it() {
        let mut p = shader();
        let (bi0, bj0, bw, bh) = (-7, -4, 23usize, 19usize);
        let land = world::Land { bi0, bj0, bw, bh, ..Default::default() };
        p.textures.insert("year_parcels".into(), [(bw * 8) as i32, bh as i32]);
        let mut ground = p.zero("PatchworkParams");
        if let V::S(_, fs) = &mut ground {
            for (n, v) in fs.iter_mut() {
                match n.as_str() {
                    "block_i0" => *v = V::I(bi0),
                    "block_j0" => *v = V::I(bj0),
                    _ => {}
                }
            }
        }
        p.globals.insert("ground".into(), ground);
        for bj in bj0..bj0 + bh as i32 {
            for bi in bi0..bi0 + bw as i32 {
                for id in 8..16u32 {
                    let t = p.call("parcel_texel", vec![V::I(bi), V::I(bj), V::U(id)]);
                    let [x, y] = [t.v2i()[0] as usize, t.v2i()[1] as usize];
                    assert_eq!(y * bw * 8 + x, land.index(bi, bj, id), "parcel {id} of block ({bi}, {bj})");
                }
            }
        }
    }

    /// The reader itself: changes to the shader that it is meant to catch are
    /// caught. In a copy of the source a number of the field system's warp is
    /// changed, and a step of its cutting, and each copy no longer agrees with
    /// the Rust. (In the planned country the warp is nothing, so not every
    /// spot moves.)
    #[test]
    fn a_change_on_one_side_is_caught() {
        for (was, now) in [("vnoise(q.x * 1.1, q.y * 1.1, 143)", "vnoise(q.x * 1.2, q.y * 1.1, 143)"), ("if (k < 0.12) {", "if (k < 0.13) {"), ("c.id = c.id * 2u + 1u;", "c.id = c.id * 2u;")] {
            let changed = SOURCE.replacen(was, now, 1);
            assert_ne!(changed, SOURCE, "the shader no longer has {was:?}, which this test changes");
            let p = Program::read(&changed);
            let differ = spots(200)
                .into_iter()
                .filter(|&at| {
                    let bl = fields::locate(fields::to_block(at));
                    let whole = fields::Cut { lo: Vec2::ZERO, hi: Vec2::ONE, id: 1 };
                    let f = fields::field(&bl, fields::cut(&bl, whole, 0, fields::PARCEL_LEVEL), fields::MAX_DEPTH);
                    let g = p.call("cut", vec![p.call("locate", vec![p.call("to_block", vec![v2(at)])]), cut(&whole), V::U(0), V::U(fields::MAX_DEPTH)]);
                    g != cut(&f.cut)
                })
                .count();
            assert!(differ > 0, "with {now:?} in place of {was:?} the shader still cuts every field where the Rust does");
        }
    }

    // ------------------------------------------------------------------ what lies on the map's axes

    /// The measure of stage 3 of leaving the grid (26 November 2026): the
    /// length, in kilometres, of the edges in a raster of the ground's paint
    /// that run straight along one of the map's axes, within about three
    /// degrees of it, for 400 m or more. `v` holds `n` by `n` values `d`
    /// metres apart, a row at a time along x. An edge between two rows (or
    /// columns) is where the paint changes by more than `thr` across one step
    /// or across eight, so that a soft edge counts as a hard one does, taken
    /// once where the change is greatest; a run of such edges along one row
    /// boundary, unbroken for `400 / d` steps, is a straight edge on the axis
    /// (an edge turned three degrees from the axis steps to the next row
    /// within 19 steps). `tests::the_ground_paints_nothing_on_the_maps_axes`
    /// holds it, and the pictures' own measure (in the notes of the piece)
    /// is the same on the pixels of a picture taken straight down.
    pub(crate) fn on_axes(v: &[f32], n: usize, d: f32, thr: f32, grain: bool) -> f32 {
        let at = |i: usize, j: usize, along_x: bool| if along_x { v[j * n + i] } else { v[i * n + j] };
        let need = (400.0 / d).ceil() as usize;
        let mut metres = 0.0;
        for along_x in [true, false] {
            // the change across the boundary between row j and row j + 1
            let change = |i: usize, j: usize| {
                let near = (at(i, j + 1, along_x) - at(i, j, along_x)).abs();
                let wide = if j >= 3 && j + 5 < n { (at(i, j + 5, along_x) - at(i, j - 3, along_x)).abs() } else { 0.0 };
                near.max(wide)
            };
            for j in 1..n - 2 {
                // in a picture (`grain`) a run may pass over one step with no edge, as its grain breaks a line
                let (mut run, mut gap) = (0, 0);
                for i in 0..=n {
                    let edge = i < n && {
                        let c = change(i, j);
                        c > thr && c >= change(i, j - 1) && c > change(i, j + 1)
                    };
                    if edge {
                        run += 1 + gap;
                        gap = 0;
                    } else if grain && run > 0 && gap == 0 && i < n {
                        gap = 1;
                    } else {
                        if run >= need {
                            metres += run as f32 * d;
                        }
                        (run, gap) = (0, 0);
                    }
                }
            }
        }
        metres / 1000.0
    }

    fn rgb(h: u32) -> [f32; 3] {
        [((h >> 16) & 255) as f32 / 255.0, ((h >> 8) & 255) as f32 / 255.0, (h & 255) as f32 / 255.0]
    }

    fn lum(c: [f32; 3]) -> f32 {
        0.30 * c[0] + 0.59 * c[1] + 0.11 * c[2]
    }

    /// `n` by `n` values of `f` a step of `d` metres apart round `mid`, in
    /// rows turned `turn` radians against the map's x axis.
    fn raster(n: usize, d: f32, mid: Vec2, turn: f32, f: &dyn Fn(Vec2) -> f32) -> Vec<f32> {
        let (sin, cos) = turn.sin_cos();
        let half = (n as f32 - 1.0) * 0.5;
        (0..n * n)
            .map(|k| {
                let (u, v) = ((k % n) as f32 - half, (k / n) as f32 - half);
                f(mid + Vec2::new(cos * u - sin * v, sin * u + cos * v) * (d / 2000.0))
            })
            .collect()
    }

    /// Works ground (`works_ground`, `works_drift`) and a view of town ground
    /// (`built_at`, `built_reach`) paint nothing along the map's axes: no
    /// more than the same paint shows along two lines turned 45 degrees
    /// against them, which is what any curve shows by chance. The rules they
    /// took the place of, copied here as they stood on main at f8bf321,
    /// painted tens of kilometres along the axes in a few squares, which
    /// shows that the measure sees what it is for.
    #[test]
    fn the_ground_paints_nothing_on_the_maps_axes() {
        let p = shader();
        let quarter = std::f32::consts::FRAC_PI_4;
        // works ground over 6 km by 6 km, a pixel every 20 m: the share of
        // hard standing, cinder and gravel, as the shader mixes it
        let (n, d, mid) = (300usize, 20.0f32, Vec2::new(32.5, 18.5));
        let new = |at: Vec2| 0.3 * 0.85 * smoothstep(0.45, 0.85, p.call("works_drift", vec![v2(at)]).f());
        // the old rule: tiles of 1/3.5 of a square on the map's axes, each
        // cinder, plain yard or gravel, with lanes along their sides
        let old = |at: Vec2| {
            let q = at * 3.5;
            let b = world::hash2(q.x.floor() as i32, q.y.floor() as i32, 93);
            let tile = if b < 0.3 { 0.0 } else if b > 0.72 { 0.3 } else { 0.15 };
            let lane = |x: f32| ((x - x.floor() + 0.035).fract() < 0.07) as u8 as f32;
            tile + (0.45 - tile) * lane(q.x).max(lane(q.y))
        };
        let km = |f: &dyn Fn(Vec2) -> f32, turn: f32| on_axes(&raster(n, d, mid, turn, f), n, d, 0.04, false);
        let (works_old, works_new, works_chance) = (km(&old, 0.0), km(&new, 0.0), km(&new, quarter));
        eprintln!("works ground, 36 km2: {works_old:.1} km of edge on the map's axes by the old tiles; now {works_new:.2} km, and {works_chance:.2} km along lines turned 45 degrees");
        assert!(works_old > 50.0, "the measure no longer sees the old tiles: {works_old} km");
        assert!(works_new <= (1.5 * works_chance).max(0.3), "works ground paints {works_new} km of edge along the map's axes, where it shows {works_chance} km along lines turned 45 degrees");

        // a view of town ground: a town of six squares and a lone square off it,
        // over 12 km by 12 km, a pixel every 30 m. Its tints are four shades of
        // indigo (Residents), the land round it paper. A spot is built where its
        // parcel's point, warped, lies in a town square, as `world::class_key` has it
        let town = |x: i32, y: i32| matches!((x, y), (11, 21) | (12, 21) | (12, 22) | (13, 22) | (11, 22) | (12, 23) | (15, 20));
        let shade = |x: i32, y: i32| rgb([0xaebde0, 0x8497c9, 0x5a6dab, 0x333f7d][((x * 7 + y * 3) % 4) as usize]);
        let blank = rgb(0xd9d3c4);
        let tap = |x: i32, y: i32| {
            let t = if town(x, y) { shade(x, y) } else { blank };
            V::Vec(vec![V::F(t[0]), V::F(t[1]), V::F(t[2]), V::F(0.5)])
        };
        let lie = |x: i32, y: i32| V::F(if town(x, y) { 1.0 } else { 0.0 });
        let tinted = std::cell::Cell::new(0usize);
        // the new: the built ground's own outline, read in the warped map
        let new = |at: Vec2| {
            let (cx, cy) = fields::parcel(at).2.into();
            let (wx, wy) = world::warp_raw(cx, cy);
            let built = town(wx.floor() as i32, wy.floor() as i32);
            let b = p.call("built_at", vec![v2(at)]).v2();
            let (bx, by) = (b[0] - 0.5, b[1] - 0.5);
            let (x0, y0) = (bx.floor() as i32, by.floor() as i32);
            let f = Vec2::new(bx - bx.floor(), by - by.floor());
            let bt = p.call("built_reach", vec![v2(f), tap(x0, y0), tap(x0 + 1, y0), tap(x0, y0 + 1), tap(x0 + 1, y0 + 1), lie(x0, y0), lie(x0 + 1, y0), lie(x0, y0 + 1), lie(x0 + 1, y0 + 1), V::F(built as u8 as f32)]).v4();
            tinted.set(tinted.get() + (bt[3] > 0.5) as usize);
            lum([0, 1, 2].map(|k| blank[k] * (1.0 - bt[3]) + bt[k] * bt[3]))
        };
        // the old: one tint a square, its edges wandered by 0.11 and blended over 0.06
        let old = |at: Vec2| {
            let q = Vec2::new(at.x + 0.11 * world::vnoise(at.x * 1.7 + 3.1, at.y * 1.7 + 9.2, 91), at.y + 0.11 * world::vnoise(at.x * 1.7 + 7.7, at.y * 1.7 + 1.3, 93));
            let b = q - Vec2::splat(0.5);
            let (x0, y0) = (b.x.floor() as i32, b.y.floor() as i32);
            let (wx, wy) = (smoothstep(0.44, 0.56, b.x - b.x.floor()), smoothstep(0.44, 0.56, b.y - b.y.floor()));
            let t = |x: i32, y: i32| if town(x, y) { shade(x, y) } else { blank };
            lum([0, 1, 2].map(|k| (1.0 - wx) * (1.0 - wy) * t(x0, y0)[k] + wx * (1.0 - wy) * t(x0 + 1, y0)[k] + (1.0 - wx) * wy * t(x0, y0 + 1)[k] + wx * wy * t(x0 + 1, y0 + 1)[k]))
        };
        let (n, d, mid) = (400usize, 30.0f32, Vec2::new(13.0, 21.0));
        let km = |f: &dyn Fn(Vec2) -> f32, turn: f32| on_axes(&raster(n, d, mid, turn, f), n, d, 0.04, false);
        let view_new = km(&new, 0.0);
        let area = tinted.get() as f32 * d * d / 1e6;
        let (view_old, view_chance) = (km(&old, 0.0), km(&new, quarter));
        eprintln!("a view of town ground, 144 km2: {view_old:.1} km of edge on the map's axes one tint a square; now {view_new:.2} km, and {view_chance:.2} km along lines turned 45 degrees; {area:.1} km2 tinted");
        assert!(view_old > 15.0, "the measure no longer sees the squares: {view_old} km");
        assert!(view_new <= (1.5 * view_chance).max(0.3), "a view of town ground paints {view_new} km of edge along the map's axes, where it shows {view_chance} km along lines turned 45 degrees");
        // and the town is still tinted: about its seven squares, less the faded edges
        assert!(area > 8.0, "the town's ground is hardly tinted: {area} km2");
    }

    /// The same measure on pictures taken straight down, looking north
    /// (`--view PATH,YEAR,X,Z,0,89.9,DIST`), with the interface cut away: the
    /// picture's middle, 20 to 1580 across and 90 to 680 down of 1600 by
    /// 1000. `ISOSTATE_AXES` lists the pictures, parted by `;`, and
    /// `A.png-B.png` measures what A has that B has not (a map view less the
    /// plain map: the wash alone). `ISOSTATE_AXES_M` is the metres a pixel
    /// (1.072 times the camera's distance in squares, for 1000 pixels down
    /// and a field of view of 30 degrees).
    /// `cargo test -p isostate-viewer --bin isostate-viewer measure_pictures -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn measure_pictures() {
        let list = std::env::var("ISOSTATE_AXES").expect("ISOSTATE_AXES names the pictures");
        let m: f32 = std::env::var("ISOSTATE_AXES_M").expect("ISOSTATE_AXES_M gives the metres a pixel").parse().unwrap();
        // how much the paint must change to be an edge, of 1 (0.04, as in the test, unless `ISOSTATE_AXES_THR` says)
        let thr: f32 = std::env::var("ISOSTATE_AXES_THR").ok().and_then(|t| t.parse().ok()).unwrap_or(0.04);
        let lums = |path: &str| {
            let (w, h, px) = crate::shots::load_rgba(std::path::Path::new(path)).unwrap();
            let (w, h) = (w as usize, h as usize);
            (0..w * h).map(|i| lum([px[i * 4] as f32 / 255.0, px[i * 4 + 1] as f32 / 255.0, px[i * 4 + 2] as f32 / 255.0])).collect::<Vec<f32>>()
        };
        for item in list.split(';').filter(|s| !s.is_empty()) {
            let (a, b) = match item.split_once(".png-") {
                Some((a, b)) => (format!("{a}.png"), Some(b.to_string())),
                None => (item.to_string(), None),
            };
            let mut v = lums(&a);
            if let Some(b) = &b {
                for (x, y) in v.iter_mut().zip(lums(b)) {
                    *x -= y;
                }
            }
            // the grain the ground is drawn with smoothed away: three pixels by three, twice
            for _ in 0..2 {
                let was = v.clone();
                for y in 1..999 {
                    for x in 1..1599 {
                        let mut s = 0.0;
                        for dy in 0..3 {
                            for dx in 0..3 {
                                s += was[(y + dy - 1) * 1600 + x + dx - 1];
                            }
                        }
                        v[y * 1600 + x] = s / 9.0;
                    }
                }
            }
            // the middle of a picture of 1600 by 1000, in three squares of 520
            // side by side from (20, 90)
            let n = 520usize;
            let mut km = 0.0;
            for x0 in [20usize, 540, 1060] {
                let crop: Vec<f32> = (0..n * n).map(|i| v[(90 + i / n) * 1600 + x0 + i % n]).collect();
                km += on_axes(&crop, n, m, thr, true);
            }
            eprintln!("axes: {item}: {km:.2} km of edge on the map's axes ({:.1} by {:.1} km measured)", 1560.0 * m / 1000.0, 520.0 * m / 1000.0);
        }
    }

    /// The warp the shader reads a view of town ground in is the one the
    /// parcels take their class by.
    #[test]
    fn the_shader_warps_the_squares_as_the_parcels_do() {
        let p = shader();
        for at in spots(1200) {
            let (wx, wz) = world::warp_raw(at.x, at.y);
            assert_eq!(p.call("warp_raw", vec![v2(at)]).v2(), [wx, wz], "warp_raw at ({}, {}): the shader and the Rust have drifted apart", at.x, at.y);
        }
    }

    /// Every shader in the viewer's source, and its text: a new one is read too.
    fn shaders() -> Vec<(std::path::PathBuf, String)> {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut found: Vec<_> = std::fs::read_dir(&dir)
            .expect("the viewer's source")
            .map(|entry| entry.expect("a file of the viewer's source").path())
            .filter(|path| path.extension().is_some_and(|e| e == "wesl" || e == "wgsl"))
            .map(|path| {
                let src = std::fs::read_to_string(&path).expect("a shader's source");
                (path, src)
            })
            .collect();
        found.sort();
        assert!(found.len() >= 5, "only {} shaders were found in {}", found.len(), dir.display());
        found
    }

    /// Every shader of the viewer's parses as the renderer parses it first,
    /// with the parser bevy compiles a WESL shader with (`wesl`'s, as
    /// `bevy_shader` reads a shader's imports), so a bracket missing, a word
    /// out of place or a word WGSL keeps for itself fails here, with the line,
    /// rather than leaving out what the shader draws when the renderer is
    /// asked for it (Next 7 of Lexi's lists of 12 December 2026); and so does
    /// a name beginning `__`, which the parser lets by. The names a shader
    /// takes from bevy, and whether the types agree, are the renderer's to
    /// find. (`contrib/lexi` reads the shaders for the words WGSL keeps with
    /// the twin's own reader, as it has no parser: the parse here does that
    /// and more.)
    #[test]
    fn every_shader_parses_as_the_renderer_parses_it() {
        let parse = |src: &str| src.parse::<wesl::syntax::TranslationUnit>().map(|_| ()).map_err(|e| e.to_string());
        // the check bites: the ninety-third round's parameter called `from`, a value called `loop`, a
        // field called `type`, and a brace left open
        let from = parse("fn f(from: f32) -> f32 { return from; }").expect_err("a parameter called `from`");
        assert!(from.contains("reserved word"), "{from}");
        assert!(parse("fn f(x: f32) -> f32 { let loop = x; return loop; }").is_err(), "a value called `loop`");
        assert!(parse("struct S { type: f32 }").is_err(), "a field called `type`");
        assert!(parse("fn f(x: f32) -> f32 { return x;").is_err());
        // (and a name beginning `__`, which the parser lets by and the renderer refuses: read with
        // the twin's own reader)
        let doubled = |src: &str| lex(src).into_iter().filter_map(|t| if let Tok::Id(w) = t { w.starts_with("__").then_some(w) } else { None }).collect::<Vec<_>>();
        assert_eq!(doubled("struct S { __x: f32, x__: f32 }"), ["__x"]);
        assert_eq!(parse("import a::{b, c};\nfn f(x: f32) -> f32 { @if(SOME) { return x; } return 2.0 * x; }"), Ok(()));
        for (path, src) in shaders() {
            let src = src.replace("\r\n", "\n");
            if let Err(e) = parse(&src) {
                // the parser says where in characters; the line is easier to find
                let at = e.split("chars ").nth(1).and_then(|r| r.split(|c: char| !c.is_ascii_digit()).next()).and_then(|n| n.parse::<usize>().ok());
                let line = at.map(|c| src.chars().take(c).filter(|&ch| ch == '\n').count() + 1);
                panic!("{} does not parse{}: {e}", path.display(), line.map_or(String::new(), |l| format!(" (line {l})")));
            }
            let bad = doubled(&src);
            assert!(bad.is_empty(), "{} names {bad:?}: WGSL keeps the names beginning `__` for itself, and the renderer would refuse the shader", path.display());
        }
    }

    impl V {
        fn v4(&self) -> [f32; 4] {
            match self {
                V::Vec(c) if c.len() == 4 => [c[0].f(), c[1].f(), c[2].f(), c[3].f()],
                v => panic!("{v:?} is not a vec4<f32>"),
            }
        }

        fn v2i(&self) -> [i32; 2] {
            match self {
                V::Vec(c) if c.len() == 2 => [c[0].i(), c[1].i()],
                v => panic!("{v:?} is not a vec2<i32>"),
            }
        }
    }
}
