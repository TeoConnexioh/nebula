// Copyright (c) 2024 NebulaGraph Rust Port
//
// This source code is licensed under Apache 2.0 License.

//! Codec module for encoding and decoding graph data
//!
//! This module provides serialization/deserialization for:
//! - Row data with schema support
//! - Vertex and Edge data
//! - Property values

pub mod row;
pub mod schema;
pub mod error;

pub use row::{RowWriter, RowReader};
pub use schema::{Schema, SchemaProvider, PropertyType};
pub use error::{CodecError, Result};
