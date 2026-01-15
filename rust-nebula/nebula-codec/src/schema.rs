// Copyright (c) 2024 NebulaGraph Rust Port
//
// This source code is licensed under Apache 2.0 License.

//! Schema definitions for row encoding/decoding

use nebula_common::types::ValueType;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PropertyType {
    Bool,
    Int8,
    Int16,
    Int32,
    Int64,
    Float,
    Double,
    String,
    FixedString(usize),
    Timestamp,
    Date,
    DateTime,
    Geography,
}

impl PropertyType {
    pub fn size(&self) -> usize {
        match self {
            PropertyType::Bool => 1,
            PropertyType::Int8 => 1,
            PropertyType::Int16 => 2,
            PropertyType::Int32 => 4,
            PropertyType::Int64 => 8,
            PropertyType::Float => 4,
            PropertyType::Double => 8,
            PropertyType::String => 8,  // offset (4) + length (4)
            PropertyType::FixedString(len) => *len,
            PropertyType::Timestamp => 8,
            PropertyType::Date => 4,
            PropertyType::DateTime => 15,
            PropertyType::Geography => 8,
        }
    }

    pub fn is_variable_length(&self) -> bool {
        matches!(self, PropertyType::String | PropertyType::Geography)
    }
}

impl From<ValueType> for PropertyType {
    fn from(value_type: ValueType) -> Self {
        match value_type {
            ValueType::Bool => PropertyType::Bool,
            ValueType::Int => PropertyType::Int64,
            ValueType::Float => PropertyType::Double,
            ValueType::String => PropertyType::String,
            ValueType::Date => PropertyType::Date,
            ValueType::DateTime => PropertyType::DateTime,
            ValueType::Geography => PropertyType::Geography,
            _ => PropertyType::String,  // Default fallback
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertyDef {
    pub name: String,
    pub prop_type: PropertyType,
    pub nullable: bool,
}

impl PropertyDef {
    pub fn new(name: impl Into<String>, prop_type: PropertyType, nullable: bool) -> Self {
        PropertyDef {
            name: name.into(),
            prop_type,
            nullable,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Schema {
    pub version: i32,
    pub properties: Vec<PropertyDef>,
    pub prop_index: HashMap<String, usize>,
}

impl Schema {
    pub fn new(version: i32) -> Self {
        Schema {
            version,
            properties: Vec::new(),
            prop_index: HashMap::new(),
        }
    }

    pub fn add_property(&mut self, prop: PropertyDef) {
        let idx = self.properties.len();
        self.prop_index.insert(prop.name.clone(), idx);
        self.properties.push(prop);
    }

    pub fn get_property_index(&self, name: &str) -> Option<usize> {
        self.prop_index.get(name).copied()
    }

    pub fn get_property(&self, index: usize) -> Option<&PropertyDef> {
        self.properties.get(index)
    }

    pub fn num_nullables(&self) -> usize {
        self.properties.iter().filter(|p| p.nullable).count()
    }

    pub fn null_flags_size(&self) -> usize {
        if self.num_nullables() == 0 {
            return 0;
        }
        ((self.num_nullables() - 1) / 8) + 1
    }

    pub fn fixed_data_size(&self) -> usize {
        self.properties.iter()
            .map(|p| p.prop_type.size())
            .sum()
    }
}

/// Schema provider trait
pub trait SchemaProvider: Send + Sync {
    fn get_schema(&self, version: i32) -> Option<Schema>;
    fn get_latest_version(&self) -> Option<i32>;
}

/// In-memory schema provider
pub struct MemorySchemaProvider {
    schemas: HashMap<i32, Schema>,
    latest_version: Option<i32>,
}

impl MemorySchemaProvider {
    pub fn new() -> Self {
        MemorySchemaProvider {
            schemas: HashMap::new(),
            latest_version: None,
        }
    }

    pub fn add_schema(&mut self, schema: Schema) {
        if self.latest_version.is_none() || self.latest_version < Some(schema.version) {
            self.latest_version = Some(schema.version);
        }
        self.schemas.insert(schema.version, schema);
    }
}

impl Default for MemorySchemaProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl SchemaProvider for MemorySchemaProvider {
    fn get_schema(&self, version: i32) -> Option<Schema> {
        self.schemas.get(&version).cloned()
    }

    fn get_latest_version(&self) -> Option<i32> {
        self.latest_version
    }
}
