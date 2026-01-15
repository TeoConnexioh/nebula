// Copyright (c) 2024 NebulaGraph Rust Port
//
// This source code is licensed under Apache 2.0 License.

//! Meta service for NebulaGraph
//!
//! This module provides metadata management:
//! - Space management
//! - Schema management (Tag, Edge)
//! - Index management
//! - User and role management
//! - Host and partition management

pub mod server;
pub mod service;
pub mod schema;
pub mod client;
pub mod error;

pub use server::MetaServer;
pub use service::MetaService;
pub use error::{MetaError, Result};
