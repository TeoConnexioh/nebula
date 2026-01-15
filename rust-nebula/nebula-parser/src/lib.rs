// Copyright (c) 2024 NebulaGraph Rust Port
//
// This source code is licensed under Apache 2.0 License.

//! nGQL (NebulaGraph Query Language) parser
//!
//! This module provides parsing for nGQL queries:
//! - DDL: CREATE SPACE, TAG, EDGE, INDEX
//! - DML: INSERT, UPDATE, DELETE, UPSERT
//! - DQL: MATCH, GO, FETCH, LOOKUP, FIND
//! - User management: CREATE USER, GRANT, REVOKE

pub mod parser;
pub mod lexer;
pub mod ast;
pub mod error;

pub use parser::{Parser, ParseResult, parse};
pub use ast::*;
pub use error::{ParseError, Result};
