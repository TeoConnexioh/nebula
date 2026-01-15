// Copyright (c) 2024 NebulaGraph Rust Port
//
// This source code is licensed under Apache 2.0 License.

use serde::{Deserialize, Serialize};

pub type EdgeType = i32;
pub type EdgeRanking = i64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NullType {
    Null,
    NaN,
    BadData,
    BadType,
    ErrOverflow,
    UnknownProp,
    DivByZero,
    OutOfRange,
}

impl std::fmt::Display for NullType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NullType::Null => write!(f, "NULL"),
            NullType::NaN => write!(f, "NaN"),
            NullType::BadData => write!(f, "BAD_DATA"),
            NullType::BadType => write!(f, "BAD_TYPE"),
            NullType::ErrOverflow => write!(f, "ERR_OVERFLOW"),
            NullType::UnknownProp => write!(f, "UNKNOWN_PROP"),
            NullType::DivByZero => write!(f, "DIV_BY_ZERO"),
            NullType::OutOfRange => write!(f, "OUT_OF_RANGE"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ValueType {
    Empty,
    Bool,
    Int,
    Float,
    String,
    Date,
    Time,
    DateTime,
    Vertex,
    Edge,
    Path,
    List,
    Map,
    Set,
    DataSet,
    Geography,
    Duration,
    NullValue,
}

impl ValueType {
    pub fn type_name(&self) -> &'static str {
        match self {
            ValueType::Empty => "empty",
            ValueType::Bool => "bool",
            ValueType::Int => "int",
            ValueType::Float => "float",
            ValueType::String => "string",
            ValueType::Date => "date",
            ValueType::Time => "time",
            ValueType::DateTime => "datetime",
            ValueType::Vertex => "vertex",
            ValueType::Edge => "edge",
            ValueType::Path => "path",
            ValueType::List => "list",
            ValueType::Map => "map",
            ValueType::Set => "set",
            ValueType::DataSet => "dataset",
            ValueType::Geography => "geography",
            ValueType::Duration => "duration",
            ValueType::NullValue => "null",
        }
    }

    pub fn is_numeric(&self) -> bool {
        matches!(self, ValueType::Int | ValueType::Float)
    }

    pub fn is_null(&self) -> bool {
        matches!(self, ValueType::NullValue)
    }
}

impl std::fmt::Display for ValueType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.type_name())
    }
}
