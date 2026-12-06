//! B960: the online state hash fed straight from the state's values (serde), with no text built: the state's
//! `Debug` text took ~100 µs to write every [`super::super::netplay::HASH_EVERY`] ticks, this ~10.
//!
//! Each value goes in as a 64-bit word: integers and bools as they are, floats as their bits (every NaN as one, as
//! their text read "NaN"), strings and bytes as their length then 8 bytes at a time, an `Option`'s and an enum's
//! case as a number, a sequence's or map's length first and an end mark after. Same values, same hash, on every
//! platform. What serde leaves out (`#[serde(skip)]`, `Const`'s constants) is left out here too, as the text did.

use serde::ser::{self, Serialize};
use std::fmt;

/// The hash of everything serialised into it ([`State::finish`]).
pub(crate) struct State(u64);

impl Default for State {
    fn default() -> Self {
        State(0xcbf2_9ce4_8422_2325)
    }
}

impl State {
    fn word(&mut self, w: u64) {
        self.0 = (self.0.rotate_left(5) ^ w).wrapping_mul(0x517c_c1b7_2722_0a95);
    }

    fn bytes(&mut self, b: &[u8]) {
        self.word(b.len() as u64);
        let mut words = b.chunks_exact(8);
        for w in &mut words {
            self.word(u64::from_le_bytes(w.try_into().unwrap()));
        }
        let mut last = [0; 8];
        last[..words.remainder().len()].copy_from_slice(words.remainder());
        self.word(u64::from_le_bytes(last));
    }

    /// `v` in.
    pub(crate) fn add<T: Serialize + ?Sized>(&mut self, v: &T) {
        let _ = v.serialize(&mut *self);
    }

    /// The hash, its bits mixed through (MurmurHash3's finaliser).
    pub(crate) fn finish(&self) -> u64 {
        let mut h = self.0;
        h ^= h >> 33;
        h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
        h ^= h >> 33;
        h = h.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
        h ^ (h >> 33)
    }
}

/// Never made: hashing can't fail.
#[derive(Debug)]
pub(crate) struct Never;

impl fmt::Display for Never {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("state hash")
    }
}

impl std::error::Error for Never {}

impl ser::Error for Never {
    fn custom<T: fmt::Display>(_: T) -> Self {
        Never
    }
}

/// A sequence's or map's end, so `[[a], [b, c]]` and `[[a, b], [c]]` hash apart.
const END: u64 = 0x9e37_79b9_7f4a_7c15;
/// A sequence whose length serde wasn't told.
const UNKNOWN: u64 = u64::MAX;

impl ser::Serializer for &mut State {
    type Ok = ();
    type Error = Never;
    type SerializeSeq = Self;
    type SerializeTuple = Self;
    type SerializeTupleStruct = Self;
    type SerializeTupleVariant = Self;
    type SerializeMap = Self;
    type SerializeStruct = Self;
    type SerializeStructVariant = Self;

    fn serialize_bool(self, v: bool) -> Result<(), Never> {
        self.word(v as u64);
        Ok(())
    }
    fn serialize_i8(self, v: i8) -> Result<(), Never> {
        self.serialize_i64(v as i64)
    }
    fn serialize_i16(self, v: i16) -> Result<(), Never> {
        self.serialize_i64(v as i64)
    }
    fn serialize_i32(self, v: i32) -> Result<(), Never> {
        self.serialize_i64(v as i64)
    }
    fn serialize_i64(self, v: i64) -> Result<(), Never> {
        self.word(v as u64);
        Ok(())
    }
    fn serialize_i128(self, v: i128) -> Result<(), Never> {
        self.serialize_u128(v as u128)
    }
    fn serialize_u8(self, v: u8) -> Result<(), Never> {
        self.serialize_u64(v as u64)
    }
    fn serialize_u16(self, v: u16) -> Result<(), Never> {
        self.serialize_u64(v as u64)
    }
    fn serialize_u32(self, v: u32) -> Result<(), Never> {
        self.serialize_u64(v as u64)
    }
    fn serialize_u64(self, v: u64) -> Result<(), Never> {
        self.word(v);
        Ok(())
    }
    fn serialize_u128(self, v: u128) -> Result<(), Never> {
        self.word(v as u64);
        self.word((v >> 64) as u64);
        Ok(())
    }
    fn serialize_f32(self, v: f32) -> Result<(), Never> {
        self.word(if v.is_nan() { f32::NAN.to_bits() } else { v.to_bits() } as u64);
        Ok(())
    }
    fn serialize_f64(self, v: f64) -> Result<(), Never> {
        self.word(if v.is_nan() { f64::NAN.to_bits() } else { v.to_bits() });
        Ok(())
    }
    fn serialize_char(self, v: char) -> Result<(), Never> {
        self.serialize_u64(v as u64)
    }
    fn serialize_str(self, v: &str) -> Result<(), Never> {
        self.bytes(v.as_bytes());
        Ok(())
    }
    fn serialize_bytes(self, v: &[u8]) -> Result<(), Never> {
        self.bytes(v);
        Ok(())
    }
    fn serialize_none(self) -> Result<(), Never> {
        self.word(0);
        Ok(())
    }
    fn serialize_some<T: Serialize + ?Sized>(self, v: &T) -> Result<(), Never> {
        self.word(1);
        v.serialize(self)
    }
    fn serialize_unit(self) -> Result<(), Never> {
        Ok(())
    }
    fn serialize_unit_struct(self, _: &'static str) -> Result<(), Never> {
        Ok(())
    }
    fn serialize_unit_variant(self, _: &'static str, i: u32, _: &'static str) -> Result<(), Never> {
        self.serialize_u64(i as u64)
    }
    fn serialize_newtype_struct<T: Serialize + ?Sized>(self, _: &'static str, v: &T) -> Result<(), Never> {
        v.serialize(self)
    }
    fn serialize_newtype_variant<T: Serialize + ?Sized>(self, _: &'static str, i: u32, _: &'static str, v: &T) -> Result<(), Never> {
        self.word(i as u64);
        v.serialize(self)
    }
    fn serialize_seq(self, len: Option<usize>) -> Result<Self, Never> {
        self.word(len.map_or(UNKNOWN, |n| n as u64));
        Ok(self)
    }
    fn serialize_tuple(self, _: usize) -> Result<Self, Never> {
        Ok(self)
    }
    fn serialize_tuple_struct(self, _: &'static str, _: usize) -> Result<Self, Never> {
        Ok(self)
    }
    fn serialize_tuple_variant(self, _: &'static str, i: u32, _: &'static str, _: usize) -> Result<Self, Never> {
        self.word(i as u64);
        Ok(self)
    }
    fn serialize_map(self, len: Option<usize>) -> Result<Self, Never> {
        self.word(len.map_or(UNKNOWN, |n| n as u64));
        Ok(self)
    }
    fn serialize_struct(self, _: &'static str, _: usize) -> Result<Self, Never> {
        Ok(self)
    }
    fn serialize_struct_variant(self, _: &'static str, i: u32, _: &'static str, _: usize) -> Result<Self, Never> {
        self.word(i as u64);
        Ok(self)
    }
}

impl ser::SerializeSeq for &mut State {
    type Ok = ();
    type Error = Never;
    fn serialize_element<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Never> {
        v.serialize(&mut **self)
    }
    fn end(self) -> Result<(), Never> {
        self.word(END);
        Ok(())
    }
}

impl ser::SerializeTuple for &mut State {
    type Ok = ();
    type Error = Never;
    fn serialize_element<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Never> {
        v.serialize(&mut **self)
    }
    fn end(self) -> Result<(), Never> {
        Ok(())
    }
}

impl ser::SerializeTupleStruct for &mut State {
    type Ok = ();
    type Error = Never;
    fn serialize_field<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Never> {
        v.serialize(&mut **self)
    }
    fn end(self) -> Result<(), Never> {
        Ok(())
    }
}

impl ser::SerializeTupleVariant for &mut State {
    type Ok = ();
    type Error = Never;
    fn serialize_field<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Never> {
        v.serialize(&mut **self)
    }
    fn end(self) -> Result<(), Never> {
        Ok(())
    }
}

impl ser::SerializeMap for &mut State {
    type Ok = ();
    type Error = Never;
    fn serialize_key<T: Serialize + ?Sized>(&mut self, k: &T) -> Result<(), Never> {
        k.serialize(&mut **self)
    }
    fn serialize_value<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Never> {
        v.serialize(&mut **self)
    }
    fn end(self) -> Result<(), Never> {
        self.word(END);
        Ok(())
    }
}

impl ser::SerializeStruct for &mut State {
    type Ok = ();
    type Error = Never;
    fn serialize_field<T: Serialize + ?Sized>(&mut self, _: &'static str, v: &T) -> Result<(), Never> {
        v.serialize(&mut **self)
    }
    fn skip_field(&mut self, _: &'static str) -> Result<(), Never> {
        Ok(())
    }
    fn end(self) -> Result<(), Never> {
        Ok(())
    }
}

impl ser::SerializeStructVariant for &mut State {
    type Ok = ();
    type Error = Never;
    fn serialize_field<T: Serialize + ?Sized>(&mut self, _: &'static str, v: &T) -> Result<(), Never> {
        v.serialize(&mut **self)
    }
    fn end(self) -> Result<(), Never> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::State;

    fn hash<T: serde::Serialize>(v: &T) -> u64 {
        let mut s = State::default();
        s.add(v);
        s.finish()
    }

    /// Each kind of change shows, every NaN hashes as one, and nesting can't swap one shape for another.
    #[test]
    fn values_hash_apart() {
        let base = (1.25f32, -0.0f32, Some(3u8), vec![vec![1u32], vec![2, 3]], "court");
        let h = hash(&base);
        assert_ne!(h, hash(&(1.2500001f32, -0.0f32, Some(3u8), vec![vec![1u32], vec![2, 3]], "court")));
        assert_ne!(h, hash(&(1.25f32, 0.0f32, Some(3u8), vec![vec![1u32], vec![2, 3]], "court")), "-0 and 0 printed apart");
        assert_ne!(h, hash(&(1.25f32, -0.0f32, None::<u8>, vec![vec![1u32], vec![2, 3]], "court")));
        assert_ne!(h, hash(&(1.25f32, -0.0f32, Some(3u8), vec![vec![1u32, 2], vec![3]], "court")));
        assert_ne!(h, hash(&(1.25f32, -0.0f32, Some(3u8), vec![vec![1u32], vec![2, 3]], "courts")));
        assert_eq!(h, hash(&base));
        assert_eq!(hash(&f32::from_bits(0x7fc0_0001)), hash(&f32::from_bits(0xffc0_0000)), "NaNs read alike");
        assert_ne!(hash(&f32::NAN), hash(&f32::INFINITY));
    }
}
