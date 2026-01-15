// Copyright (c) 2024 NebulaGraph Rust Port
//
// This source code is licensed under Apache 2.0 License.

//! Graph service for NebulaGraph
//!
//! This module provides the query execution engine:
//! - Query parsing and validation
//! - Execution planning
//! - Query optimization
//! - Result serialization

pub mod service;
pub mod engine;
pub mod planner;
pub mod executor;
pub mod validator;
pub mod context;
pub mod error;
pub mod session;

pub use service::GraphService;
pub use error::{GraphError, Result};
