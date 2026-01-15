// Copyright (c) 2024 NebulaGraph Rust Port
//
// This source code is licensed under Apache 2.0 License.

//! Storage service for NebulaGraph
//!
//! This module provides the storage layer that handles:
//! - Vertex and edge storage
//! - Query processing
//! - Index management
//! - Data partitioning

pub mod server;
pub mod env;
pub mod processor;
pub mod query;
pub mod mutate;
pub mod admin;
pub mod error;

pub use server::StorageServer;
pub use error::{StorageError, Result};
