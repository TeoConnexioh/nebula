// Copyright (c) 2024 NebulaGraph Rust Port
//
// This source code is licensed under Apache 2.0 License.

//! Row encoding and decoding (Version 2)
//!
//! Row format (Version 2):
//! - Header byte: 00001vvv (vvv = schema version bytes)
//! - Schema version: variable length (1-8 bytes)
//! - Null flags: for nullable fields
//! - Fixed data: all non-variable fields
//! - Variable data: strings and geography data

use super::{error::{CodecError, Result}, schema::{Schema, PropertyType}};
use bytes::{BufMut, BytesMut};
use nebula_common::{types::NullType, Value};

const ENCODING_VERSION: u8 = 0b00001000;  // Version 2

pub struct RowWriter {
    schema: Schema,
    buffer: BytesMut,
    null_flags: Vec<u8>,
    var_data: BytesMut,
    values_set: Vec<bool>,
}

impl RowWriter {
    pub fn new(schema: Schema) -> Self {
        let prop_count = schema.properties.len();
        let null_flags_size = schema.null_flags_size();
        RowWriter {
            schema,
            buffer: BytesMut::new(),
            null_flags: vec![0; null_flags_size],
            var_data: BytesMut::new(),
            values_set: vec![false; prop_count],
        }
    }

    pub fn set_value(&mut self, index: usize, value: &Value) -> Result<()> {
        let prop = self.schema.get_property(index)
            .ok_or_else(|| CodecError::UnknownField(format!("{}", index)))?;

        self.values_set[index] = true;

        if value.is_null() {
            if !prop.nullable {
                return Err(CodecError::NotNullable(prop.name.clone()));
            }
            self.set_null_flag(index, true);
            return Ok(());
        }

        let prop_type = prop.prop_type.clone();
        let nullable = prop.nullable;

        self.set_null_flag(index, false);

        match prop_type {
            PropertyType::Bool => {
                let b = value.as_bool()?;
                self.buffer.put_u8(b as u8);
            }
            PropertyType::Int8 => {
                let i = value.as_int()?;
                if i < i8::MIN as i64 || i > i8::MAX as i64 {
                    return Err(CodecError::OutOfRange);
                }
                self.buffer.put_i8(i as i8);
            }
            PropertyType::Int16 => {
                let i = value.as_int()?;
                if i < i16::MIN as i64 || i > i16::MAX as i64 {
                    return Err(CodecError::OutOfRange);
                }
                self.buffer.put_i16(i as i16);
            }
            PropertyType::Int32 => {
                let i = value.as_int()?;
                if i < i32::MIN as i64 || i > i32::MAX as i64 {
                    return Err(CodecError::OutOfRange);
                }
                self.buffer.put_i32(i as i32);
            }
            PropertyType::Int64 => {
                let i = value.as_int()?;
                self.buffer.put_i64(i);
            }
            PropertyType::Float => {
                let f = value.as_float()?;
                self.buffer.put_f32(f as f32);
            }
            PropertyType::Double => {
                let f = value.as_float()?;
                self.buffer.put_f64(f);
            }
            PropertyType::String => {
                let s = value.as_str()?;
                let offset = self.var_data.len();
                self.var_data.put(s.as_bytes());
                self.buffer.put_u32(offset as u32);
                self.buffer.put_u32(s.len() as u32);
            }
            PropertyType::FixedString(len) => {
                let s = value.as_str()?;
                if s.len() > len {
                    return Err(CodecError::OutOfRange);
                }
                let bytes = s.as_bytes();
                self.buffer.put_slice(bytes);
                // Pad with zeros
                for _ in 0..(len - bytes.len()) {
                    self.buffer.put_u8(0);
                }
            }
            PropertyType::Timestamp => {
                let i = value.as_int()?;
                self.buffer.put_i64(i);
            }
            PropertyType::Date => {
                // Date encoded as u32 days since epoch
                self.buffer.put_u32(0);  // TODO: implement date encoding
            }
            PropertyType::DateTime => {
                // DateTime encoded as 15 bytes
                for _ in 0..15 {
                    self.buffer.put_u8(0);  // TODO: implement datetime encoding
                }
            }
            PropertyType::Geography => {
                // Geography stored as string with offset
                let offset = self.var_data.len();
                // TODO: implement geography encoding
                self.buffer.put_u32(offset as u32);
                self.buffer.put_u32(0);
            }
        }

        Ok(())
    }

    fn set_null_flag(&mut self, index: usize, null: bool) {
        let flag_index = index / 8;
        let bit_index = index % 8;

        if null {
            self.null_flags[flag_index] |= 1 << bit_index;
        } else {
            self.null_flags[flag_index] &= !(1 << bit_index);
        }
    }

    pub fn encode(self) -> Result<Vec<u8>> {
        // Check all required fields are set
        for (i, prop) in self.schema.properties.iter().enumerate() {
            if !self.values_set[i] && !prop.nullable {
                return Err(CodecError::FieldUnset(prop.name.clone()));
            }
        }

        let mut result = BytesMut::new();

        // Write header byte
        let schema_ver_bytes = self.schema_version_bytes() as u8;
        result.put_u8(ENCODING_VERSION | schema_ver_bytes);

        // Write schema version
        self.write_schema_version(&mut result);

        // Write null flags
        result.put_slice(&self.null_flags);

        // Write fixed data
        result.put_slice(&self.buffer);

        // Write variable data
        result.put_slice(&self.var_data);

        Ok(result.to_vec())
    }

    fn schema_version_bytes(&self) -> u8 {
        // Determine bytes needed for schema version
        let v = self.schema.version.unsigned_abs();
        if v < 0x80 {
            1
        } else if v < 0x8000 {
            2
        } else if v < 0x800000 {
            3
        } else {
            4
        }
    }

    fn write_schema_version(&self, buf: &mut BytesMut) {
        let v = self.schema.version;
        let bytes = self.schema_version_bytes();

        for i in 0..bytes {
            let shift = (bytes - 1 - i) * 8;
            buf.put_u8(((v >> shift) & 0xFF) as u8);
        }
    }
}

pub struct RowReader<'a> {
    data: &'a [u8],
    schema: Schema,
    schema_ver_bytes: u8,
    header_size: usize,
    data_offset: usize,
}

impl<'a> RowReader<'a> {
    pub fn new(data: &'a [u8], schema: Schema) -> Result<Self> {
        if data.is_empty() {
            return Err(CodecError::IncorrectValue("Empty data".to_string()));
        }

        let header = data[0];
        let version = header & 0b00011000;

        if version != ENCODING_VERSION {
            return Err(CodecError::InvalidEncodingVersion(version));
        }

        let schema_ver_bytes = header & 0b00000111;
        let header_size = 1 + schema_ver_bytes as usize;

        Ok(RowReader {
            data,
            schema,
            schema_ver_bytes,
            header_size,
            data_offset: 0,
        })
    }

    pub fn get_schema_version(&self) -> i32 {
        let mut v = 0i32;
        for i in 0..self.schema_ver_bytes {
            let byte = self.data[1 + i as usize];
            v = (v << 8) | (byte as i32);
        }
        v
    }

    pub fn get_value_by_index(&self, index: usize) -> Result<Value> {
        let prop = self.schema.get_property(index)
            .ok_or_else(|| CodecError::UnknownField(format!("{}", index)))?;

        // Check null flag
        let null_offset = self.header_size;
        let flag_index = index / 8;
        let bit_index = index % 8;
        let null_flag = self.data[null_offset + flag_index] & (1 << bit_index) != 0;

        if null_flag {
            return Ok(Value::Null(NullType::Null));
        }

        // Calculate offset in fixed data
        let mut data_offset = self.header_size + self.schema.null_flags_size();
        for i in 0..index {
            if let Some(p) = self.schema.get_property(i) {
                data_offset += p.prop_type.size();
            }
        }

        self.read_value(prop, data_offset)
    }

    fn read_value(&self, prop: &super::schema::PropertyDef, offset: usize) -> Result<Value> {
        match prop.prop_type {
            PropertyType::Bool => {
                Ok(Value::Bool(self.data[offset] != 0))
            }
            PropertyType::Int8 => {
                Ok(Value::Int(self.data[offset] as i64))
            }
            PropertyType::Int16 => {
                Ok(Value::Int(i16::from_be_bytes([
                    self.data[offset],
                    self.data[offset + 1],
                ]) as i64))
            }
            PropertyType::Int32 => {
                Ok(Value::Int(i32::from_be_bytes([
                    self.data[offset],
                    self.data[offset + 1],
                    self.data[offset + 2],
                    self.data[offset + 3],
                ]) as i64))
            }
            PropertyType::Int64 => {
                Ok(Value::Int(i64::from_be_bytes([
                    self.data[offset],
                    self.data[offset + 1],
                    self.data[offset + 2],
                    self.data[offset + 3],
                    self.data[offset + 4],
                    self.data[offset + 5],
                    self.data[offset + 6],
                    self.data[offset + 7],
                ])))
            }
            PropertyType::Float => {
                Ok(Value::Float(f32::from_be_bytes([
                    self.data[offset],
                    self.data[offset + 1],
                    self.data[offset + 2],
                    self.data[offset + 3],
                ]) as f64))
            }
            PropertyType::Double => {
                Ok(Value::Float(f64::from_be_bytes([
                    self.data[offset],
                    self.data[offset + 1],
                    self.data[offset + 2],
                    self.data[offset + 3],
                    self.data[offset + 4],
                    self.data[offset + 5],
                    self.data[offset + 6],
                    self.data[offset + 7],
                ])))
            }
            PropertyType::String => {
                let str_offset = u32::from_be_bytes([
                    self.data[offset],
                    self.data[offset + 1],
                    self.data[offset + 2],
                    self.data[offset + 3],
                ]) as usize;
                let str_len = u32::from_be_bytes([
                    self.data[offset + 4],
                    self.data[offset + 5],
                    self.data[offset + 6],
                    self.data[offset + 7],
                ]) as usize;

                let fixed_size = self.schema.fixed_data_size();
                let var_start = self.header_size + self.schema.null_flags_size() + fixed_size;

                let s = std::str::from_utf8(&self.data[var_start + str_offset..var_start + str_offset + str_len])
                    .map_err(|_| CodecError::IncorrectValue("Invalid UTF-8".to_string()))?;
                Ok(Value::String(s.to_string()))
            }
            _ => Ok(Value::Null(NullType::Null)),
        }
    }
}
