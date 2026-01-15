// Copyright (c) 2024 NebulaGraph Rust Port
//
// This source code is licensed under Apache 2.0 License.

use super::{
    date::Date as NebulaDate,
    datetime::DateTime as NebulaDateTime,
    duration::Duration as NebulaDuration,
    edge::Edge,
    geography::Geography as NebulaGeography,
    list::List,
    map::Map,
    path::Path,
    set::Set,
    time::Time as NebulaTime,
    vertex::Vertex,
};
use crate::{error::Error, types::NullType, types::ValueType, Result};
use serde::{Deserialize, Serialize};
use std::hash::{Hash, Hasher};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Value {
    Empty,
    Null(NullType),
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    Date(NebulaDate),
    Time(NebulaTime),
    DateTime(NebulaDateTime),
    Vertex(Box<Vertex>),
    Edge(Box<Edge>),
    Path(Box<Path>),
    List(List),
    Map(Map),
    Set(Set),
    DataSet(crate::datatypes::dataset::DataSet),
    Geography(NebulaGeography),
    Duration(NebulaDuration),
}

impl Value {
    pub const EMPTY: Value = Value::Empty;

    pub fn null() -> Self {
        Value::Null(NullType::Null)
    }

    pub fn nan() -> Self {
        Value::Null(NullType::NaN)
    }

    pub fn type_of(&self) -> ValueType {
        match self {
            Value::Empty => ValueType::Empty,
            Value::Null(_) => ValueType::NullValue,
            Value::Bool(_) => ValueType::Bool,
            Value::Int(_) => ValueType::Int,
            Value::Float(_) => ValueType::Float,
            Value::String(_) => ValueType::String,
            Value::Date(_) => ValueType::Date,
            Value::Time(_) => ValueType::Time,
            Value::DateTime(_) => ValueType::DateTime,
            Value::Vertex(_) => ValueType::Vertex,
            Value::Edge(_) => ValueType::Edge,
            Value::Path(_) => ValueType::Path,
            Value::List(_) => ValueType::List,
            Value::Map(_) => ValueType::Map,
            Value::Set(_) => ValueType::Set,
            Value::DataSet(_) => ValueType::DataSet,
            Value::Geography(_) => ValueType::Geography,
            Value::Duration(_) => ValueType::Duration,
        }
    }

    pub fn is_empty(&self) -> bool {
        matches!(self, Value::Empty)
    }

    pub fn is_null(&self) -> bool {
        matches!(self, Value::Null(_))
    }

    pub fn is_bad_null(&self) -> bool {
        matches!(self, Value::Null(n) if matches!(n,
            NullType::NaN | NullType::BadData | NullType::BadType |
            NullType::ErrOverflow | NullType::UnknownProp |
            NullType::DivByZero | NullType::OutOfRange))
    }

    pub fn is_numeric(&self) -> bool {
        matches!(self, Value::Int(_) | Value::Float(_))
    }

    pub fn is_bool(&self) -> bool {
        matches!(self, Value::Bool(_))
    }

    pub fn is_int(&self) -> bool {
        matches!(self, Value::Int(_))
    }

    pub fn is_float(&self) -> bool {
        matches!(self, Value::Float(_))
    }

    pub fn is_str(&self) -> bool {
        matches!(self, Value::String(_))
    }

    pub fn is_vertex(&self) -> bool {
        matches!(self, Value::Vertex(_))
    }

    pub fn is_edge(&self) -> bool {
        matches!(self, Value::Edge(_))
    }

    pub fn as_bool(&self) -> Result<bool> {
        match self {
            Value::Bool(b) => Ok(*b),
            _ => Err(Error::BadType {
                expected: "bool".to_string(),
                found: self.type_of().type_name().to_string(),
            }),
        }
    }

    pub fn as_int(&self) -> Result<i64> {
        match self {
            Value::Int(i) => Ok(*i),
            _ => Err(Error::BadType {
                expected: "int".to_string(),
                found: self.type_of().type_name().to_string(),
            }),
        }
    }

    pub fn as_float(&self) -> Result<f64> {
        match self {
            Value::Float(f) => Ok(*f),
            _ => Err(Error::BadType {
                expected: "float".to_string(),
                found: self.type_of().type_name().to_string(),
            }),
        }
    }

    pub fn as_str(&self) -> Result<&str> {
        match self {
            Value::String(s) => Ok(s),
            _ => Err(Error::BadType {
                expected: "string".to_string(),
                found: self.type_of().type_name().to_string(),
            }),
        }
    }

    pub fn to_string(&self) -> String {
        match self {
            Value::Empty => "".to_string(),
            Value::Null(n) => n.to_string(),
            Value::Bool(b) => b.to_string(),
            Value::Int(i) => i.to_string(),
            Value::Float(f) => f.to_string(),
            Value::String(s) => s.clone(),
            Value::Date(d) => d.to_string(),
            Value::Time(t) => t.to_string(),
            Value::DateTime(dt) => dt.to_string(),
            Value::Vertex(v) => v.to_string(),
            Value::Edge(e) => e.to_string(),
            Value::Path(p) => p.to_string(),
            Value::List(l) => l.to_string(),
            Value::Map(m) => m.to_string(),
            Value::Set(s) => s.to_string(),
            Value::DataSet(ds) => ds.to_string(),
            Value::Geography(g) => g.to_string(),
            Value::Duration(d) => d.to_string(),
        }
    }
}

impl Default for Value {
    fn default() -> Self {
        Value::Empty
    }
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Value::Empty, Value::Empty) => true,
            (Value::Null(n1), Value::Null(n2)) => n1 == n2,
            (Value::Bool(b1), Value::Bool(b2)) => b1 == b2,
            (Value::Int(i1), Value::Int(i2)) => i1 == i2,
            (Value::Float(f1), Value::Float(f2)) => (f1 - f2).abs() < 1e-8,
            (Value::String(s1), Value::String(s2)) => s1 == s2,
            (Value::Vertex(v1), Value::Vertex(v2)) => v1 == v2,
            (Value::Edge(e1), Value::Edge(e2)) => e1 == e2,
            _ => false,
        }
    }
}

impl Eq for Value {}

impl Hash for Value {
    fn hash<H: Hasher>(&self, state: &mut H) {
        match self {
            Value::Empty => 0.hash(state),
            Value::Null(n) => n.hash(state),
            Value::Bool(b) => b.hash(state),
            Value::Int(i) => i.hash(state),
            Value::Float(f) => (f.to_bits()).hash(state),
            Value::String(s) => s.hash(state),
            Value::Vertex(v) => v.hash(state),
            Value::Edge(e) => e.hash(state),
            _ => {
                // For complex types, hash their string representation
                self.to_string().hash(state)
            }
        }
    }
}

// Conversion helpers
impl From<bool> for Value {
    fn from(b: bool) -> Self {
        Value::Bool(b)
    }
}

impl From<i64> for Value {
    fn from(i: i64) -> Self {
        Value::Int(i)
    }
}

impl From<f64> for Value {
    fn from(f: f64) -> Self {
        Value::Float(f)
    }
}

impl From<String> for Value {
    fn from(s: String) -> Self {
        Value::String(s)
    }
}

impl From<&str> for Value {
    fn from(s: &str) -> Self {
        Value::String(s.to_string())
    }
}

impl From<Vertex> for Value {
    fn from(v: Vertex) -> Self {
        Value::Vertex(Box::new(v))
    }
}

impl From<Edge> for Value {
    fn from(e: Edge) -> Self {
        Value::Edge(Box::new(e))
    }
}
