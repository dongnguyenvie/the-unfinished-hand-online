//! Numbers that depend on a value known only at run time, and parameter lists.
//!
//! The reference writes these as closures (`effects: (v) => …`, `mods: (p, s) => …`). As data they
//! are `Num`: `clamp(x·var + add, min, max)`, rounded if asked. JSON writes a constant as a plain
//! number and the rest as an object: `{ "x": -1, "min": -0.6 }` (−min(0.6, p)),
//! `{ "stacks": 0.05 }` (0.05·s), `{ "x": 1, "round": true }` (round(v)).

use core::fmt;

use serde::de::{self, MapAccess, SeqAccess, Visitor};
use serde::ser::{SerializeMap, SerializeSeq};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::ids::ParamId;

/// Which run-time value a [`Num`] scales.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Var {
    /// The rolled value of an aspect or affix, or a status's potency.
    #[default]
    X,
    /// A status's stack count.
    Stacks,
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize)]
pub struct Num {
    pub var: Var,
    pub mul: f32,
    pub add: f32,
    pub min: f32,
    pub max: f32,
    pub round: bool,
}

impl Num {
    pub const ZERO: Num = Num::constant(0.0);

    pub const fn constant(v: f32) -> Num {
        Num {
            var: Var::X,
            mul: 0.0,
            add: v,
            min: f32::NEG_INFINITY,
            max: f32::INFINITY,
            round: false,
        }
    }

    pub fn is_constant(&self) -> bool {
        self.mul == 0.0
    }

    /// The value for `x` (roll or potency) and `stacks`.
    #[inline]
    pub fn eval(&self, x: f32, stacks: f32) -> f32 {
        let v = match self.var {
            Var::X => x,
            Var::Stacks => stacks,
        };
        let r = (self.mul * v + self.add).clamp(self.min, self.max);
        if self.round { r.round() } else { r }
    }
}

impl Default for Num {
    fn default() -> Self {
        Num::ZERO
    }
}

/// The binary form, field by field.
#[derive(Deserialize)]
struct NumBin {
    var: Var,
    mul: f32,
    add: f32,
    min: f32,
    max: f32,
    round: bool,
}

impl<'de> Deserialize<'de> for Num {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        if !d.is_human_readable() {
            let b = NumBin::deserialize(d)?;
            return Ok(Num {
                var: b.var,
                mul: b.mul,
                add: b.add,
                min: b.min,
                max: b.max,
                round: b.round,
            });
        }
        d.deserialize_any(NumVisitor)
    }
}

struct NumVisitor;

impl<'de> Visitor<'de> for NumVisitor {
    type Value = Num;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a number or { x | stacks, add, min, max, round }")
    }

    fn visit_f64<E: de::Error>(self, v: f64) -> Result<Num, E> {
        Ok(Num::constant(v as f32))
    }

    fn visit_i64<E: de::Error>(self, v: i64) -> Result<Num, E> {
        Ok(Num::constant(v as f32))
    }

    fn visit_u64<E: de::Error>(self, v: u64) -> Result<Num, E> {
        Ok(Num::constant(v as f32))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Num, A::Error> {
        let mut n = Num::ZERO;
        let mut scaled = false;
        while let Some(key) = map.next_key::<String>()? {
            match key.as_str() {
                "x" | "stacks" => {
                    if scaled {
                        return Err(de::Error::custom("a Num has one of `x` and `stacks`"));
                    }
                    scaled = true;
                    n.var = if key == "x" { Var::X } else { Var::Stacks };
                    n.mul = map.next_value()?;
                }
                "add" => n.add = map.next_value()?,
                "min" => n.min = map.next_value()?,
                "max" => n.max = map.next_value()?,
                "round" => n.round = map.next_value()?,
                other => {
                    return Err(de::Error::unknown_field(
                        other,
                        &["x", "stacks", "add", "min", "max", "round"],
                    ));
                }
            }
        }
        if !scaled {
            return Err(de::Error::custom(
                "an object Num needs `x` or `stacks`; write a constant as a number",
            ));
        }
        Ok(n)
    }
}

/// A parameter list, sorted by id for `get`. JSON: `{ "coef": 0.95, "castTime": 0.42 }`.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Params(pub Vec<(ParamId, f32)>);

impl Params {
    #[inline]
    pub fn get(&self, key: ParamId) -> Option<f32> {
        self.0
            .binary_search_by_key(&key, |(k, _)| *k)
            .ok()
            .map(|i| self.0[i].1)
    }

    pub fn iter(&self) -> impl Iterator<Item = (ParamId, f32)> + '_ {
        self.0.iter().copied()
    }
}

impl Serialize for Params {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        if s.is_human_readable() {
            let mut m = s.serialize_map(Some(self.0.len()))?;
            for (k, v) in &self.0 {
                m.serialize_entry(k, v)?;
            }
            m.end()
        } else {
            let mut q = s.serialize_seq(Some(self.0.len()))?;
            for e in &self.0 {
                q.serialize_element(e)?;
            }
            q.end()
        }
    }
}

impl<'de> Deserialize<'de> for Params {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Vec<(ParamId, f32)>;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a map of parameter name to number")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut out = Vec::new();
                while let Some(e) = map.next_entry::<ParamId, f32>()? {
                    out.push(e);
                }
                Ok(out)
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                let mut out = Vec::with_capacity(seq.size_hint().unwrap_or(0));
                while let Some(e) = seq.next_element::<(ParamId, f32)>()? {
                    out.push(e);
                }
                Ok(out)
            }
        }
        let mut v = if d.is_human_readable() {
            d.deserialize_map(V)?
        } else {
            d.deserialize_seq(V)?
        };
        v.sort_by_key(|(k, _)| *k);
        if v.windows(2).any(|w| w[0].0 == w[1].0) {
            return Err(de::Error::custom("a parameter is given twice"));
        }
        Ok(Params(v))
    }
}
