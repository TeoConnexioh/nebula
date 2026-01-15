// Copyright (c) 2024 NebulaGraph Rust Port
//
// This source code is licensed under Apache 2.0 License.

//! Query execution engine for nGQL
//!
//! This crate provides the execution engine for parsed nGQL queries:
//! - DDL execution: CREATE, DROP, ALTER
//! - DML execution: INSERT, UPDATE, DELETE, UPSERT
//! - DQL execution: SELECT (GO, FETCH, LOOKUP, MATCH)

pub mod executor;
pub mod context;
pub mod plan;
pub mod error;

pub use executor::{Executor, ExecutorResult};
pub use context::{ExecutionContext, ExecutionConfig};
pub use plan::{ExecutionPlan, ExecutionPlanBuilder};
pub use error::{ExecutionError, Result};
