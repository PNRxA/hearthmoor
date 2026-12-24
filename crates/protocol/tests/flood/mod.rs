//! Makes up the worst messages a stranger's server could send, from the types alone: whatever is added to the protocol is in here.

use hm_protocol::*;
use serde::{
    Deserialize,
    de::{self, DeserializeSeed, IntoDeserializer, Visitor, value::Error},
};
use std::cell::Cell;

/// What every message is filled with, until the frame is full.
#[derive(Clone, Copy, Debug)]
pub struct Shape {
    /// Repeated until a text is this long.
    pub text: &'static str,
    pub bytes: usize,
    /// How long lists are, and lists in lists.
    pub outer: usize,
    pub inner: usize,
}

/// Says "word" 512 times.
const SWELL: &str = "\u{e}{a}{a}{a}{a}{a}{a}{a}{a}\u{1e}a\u{1f}\u{e}{a}{a}{a}{a}{a}{a}{a}{a}\u{1e}a\u{1f}\u{e}{a}{a}{a}{a}{a}{a}{a}{a}\u{1e}a\u{1f}word \u{f}\u{f}\u{f}";
const fn shape(text: &'static str, bytes: usize, outer: usize, inner: usize) -> Shape {
    Shape {
        text,
        bytes,
        outer,
        inner,
    }
}
pub const SHAPES: &[Shape] = &[
    // Millions of nothing.
    shape("", 0, usize::MAX, 0),
    shape("x", 1, 20_000, 1),
    shape("я", 40, 4_000, 20),
    // As long as what is honest, and more often.
    shape("many words ", 500, 1_000, 3),
    shape("a line of many words ", 4_000, 400, 1),
    shape("words", 8_000, 60, 8),
    // Books, some of them hard to read.
    shape("a book of many words ", 1 << 20, 4, 1),
    shape("{", 1 << 20, 4, 1),
    shape("[", 1 << 20, 4, 1),
    shape("\u{e}", 1 << 20, 4, 1),
    shape(SWELL, 90, 1_000, 8),
    shape(SWELL, 1_000, 400, 1),
    shape(SWELL, 8_000, 60, 8),
];

/// All kinds of messages there are, by name.
pub fn kinds() -> &'static [&'static str] {
    let (left, count, names) = (Cell::new(0), Cell::new(0), Cell::new(&[][..]));
    let probe = Flood {
        kind: None,
        shape: SHAPES[0],
        left: &left,
        count: &count,
        names: Some(&names),
        depth: 0,
    };
    let _ = ServerMsg::deserialize(probe);
    names.get()
}

/// A message of this kind, of about this many bytes. With another `start`, ids and numbers are others as well. Every list and text
/// also says how long it is, which is not counted.
pub fn flood_from(kind: usize, shape: Shape, bytes: usize, start: usize) -> ServerMsg {
    let (left, count) = (Cell::new(bytes), Cell::new(start));
    ServerMsg::deserialize(Flood {
        kind: Some(kind),
        shape,
        left: &left,
        count: &count,
        names: None,
        depth: 0,
    })
    .expect("a message")
}

#[derive(Clone, Copy)]
struct Flood<'a> {
    /// Of the message itself. What is in it takes turns.
    kind: Option<usize>,
    shape: Shape,
    left: &'a Cell<usize>,
    count: &'a Cell<usize>,
    /// Where to put the names of all kinds, if that is all that is wanted.
    names: Option<&'a Cell<&'static [&'static str]>>,
    depth: usize,
}

impl Flood<'_> {
    fn next(&self, bytes: usize) -> usize {
        self.left.set(self.left.get().saturating_sub(bytes));
        self.count.set(self.count.get() + 1);
        self.count.get()
    }
    fn text(&self) -> String {
        let n = self.shape.bytes.min(self.left.get());
        let mut s = self.shape.text.repeat(n.div_ceil(self.shape.text.len().max(1)));
        s.truncate(s.floor_char_boundary(n));
        self.next(s.len() + 1);
        s
    }
}

macro_rules! numbers {
    ($($how:ident $visit:ident $bytes:literal $n:ident $value:expr;)+) => {$(
        fn $how<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Error> {
            let $n = self.next($bytes);
            v.$visit($value)
        }
    )+};
}

impl<'de> de::Deserializer<'de> for Flood<'_> {
    type Error = Error;
    numbers! {
        deserialize_bool visit_bool 1 n n.is_multiple_of(2);
        deserialize_i8 visit_i8 1 n n as i8;
        deserialize_i16 visit_i16 3 n n as i16;
        deserialize_i32 visit_i32 5 n if n.is_multiple_of(2) { i32::MIN } else { i32::MAX };
        deserialize_i64 visit_i64 10 n if n.is_multiple_of(2) { i64::MIN } else { i64::MAX };
        deserialize_u8 visit_u8 1 n n as u8;
        deserialize_u16 visit_u16 3 n (n % 700) as u16;
        // Often an id, and those that are new cost most.
        deserialize_u32 visit_u32 5 n n as u32;
        deserialize_u64 visit_u64 10 n if n.is_multiple_of(2) { u64::MAX } else { n as u64 };
        deserialize_f32 visit_f32 4 n [1.0, f32::INFINITY, 50.0, f32::NAN, f32::MAX, -1.0, f32::NEG_INFINITY][n % 7];
        deserialize_f64 visit_f64 8 n [1.0, f64::INFINITY, 50.0, f64::NAN, f64::MAX][n % 5];
        deserialize_char visit_char 2 _n 'x';
    }
    fn deserialize_str<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Error> {
        v.visit_string(self.text())
    }
    fn deserialize_string<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Error> {
        v.visit_string(self.text())
    }
    fn deserialize_option<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Error> {
        self.next(1);
        if self.left.get() == 0 {
            v.visit_none()
        } else {
            v.visit_some(self)
        }
    }
    fn deserialize_unit<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Error> {
        v.visit_unit()
    }
    fn deserialize_newtype_struct<V: Visitor<'de>>(self, _: &'static str, v: V) -> Result<V::Value, Error> {
        v.visit_newtype_struct(self)
    }
    fn deserialize_seq<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Error> {
        let most = if self.depth == 0 {
            self.shape.outer
        } else {
            self.shape.inner
        };
        self.next(1);
        v.visit_seq(Items {
            of: Flood {
                depth: self.depth + 1,
                ..self
            },
            left: most,
            list: true,
        })
    }
    fn deserialize_tuple<V: Visitor<'de>>(self, n: usize, v: V) -> Result<V::Value, Error> {
        v.visit_seq(Items {
            of: self,
            left: n,
            list: false,
        })
    }
    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        fields: &'static [&'static str],
        v: V,
    ) -> Result<V::Value, Error> {
        self.deserialize_tuple(fields.len(), v)
    }
    fn deserialize_enum<V: Visitor<'de>>(
        self,
        name: &'static str,
        variants: &'static [&'static str],
        v: V,
    ) -> Result<V::Value, Error> {
        if let Some(names) = self.names {
            names.set(variants);
            return Err(de::Error::custom("only asked for names"));
        }
        let turn = self.next(1);
        let i = if name == "ServerMsg" { self.kind.unwrap() } else { turn };
        v.visit_enum(Choice {
            of: self,
            i: (i % variants.len()) as u32,
        })
    }
    serde::forward_to_deserialize_any! { bytes byte_buf unit_struct tuple_struct map identifier ignored_any }
    fn deserialize_any<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Error> {
        unimplemented!("the protocol has nothing like this so far")
    }
}

struct Items<'a> {
    of: Flood<'a>,
    left: usize,
    /// It ends when the frame is full.
    list: bool,
}
impl<'de> de::SeqAccess<'de> for Items<'_> {
    type Error = Error;
    fn next_element_seed<T: DeserializeSeed<'de>>(&mut self, seed: T) -> Result<Option<T::Value>, Error> {
        if self.left == 0 || self.list && self.of.left.get() == 0 {
            return Ok(None);
        }
        self.left -= 1;
        seed.deserialize(self.of).map(Some)
    }
}

struct Choice<'a> {
    of: Flood<'a>,
    i: u32,
}
impl<'de> de::EnumAccess<'de> for Choice<'_> {
    type Error = Error;
    type Variant = Self;
    fn variant_seed<T: DeserializeSeed<'de>>(self, seed: T) -> Result<(T::Value, Self), Error> {
        let i: de::value::U32Deserializer<Error> = self.i.into_deserializer();
        Ok((seed.deserialize(i)?, self))
    }
}
impl<'de> de::VariantAccess<'de> for Choice<'_> {
    type Error = Error;
    fn unit_variant(self) -> Result<(), Error> {
        Ok(())
    }
    fn newtype_variant_seed<T: DeserializeSeed<'de>>(self, seed: T) -> Result<T::Value, Error> {
        seed.deserialize(self.of)
    }
    fn tuple_variant<V: Visitor<'de>>(self, n: usize, v: V) -> Result<V::Value, Error> {
        de::Deserializer::deserialize_tuple(self.of, n, v)
    }
    fn struct_variant<V: Visitor<'de>>(self, fields: &'static [&'static str], v: V) -> Result<V::Value, Error> {
        de::Deserializer::deserialize_tuple(self.of, fields.len(), v)
    }
}
