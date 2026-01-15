// Copyright (c) 2024 NebulaGraph Rust Port
//
// This source code is licensed under Apache 2.0 License.

use thiserror::Error;

pub type Result<T> = std::result::Result<T, ExecutionError>;

#[derive(Error, Debug)]
pub enum ExecutionError {
    #[error("Parse error: {0}")]
    ParseError(String),

    #[error("Storage error: {0}")]
    StorageError(String),

    #[error("Space not found: {0}")]
    SpaceNotFound(String),

    #[error("Tag not found: {0}")]
    TagNotFound(String),

    #[error("Edge not found: {0}")]
    EdgeNotFound(String),

    #[error("Index not found: {0}")]
    IndexNotFound(String),

    #[error("Vertex not found: {0}")]
    VertexNotFound(String),

    #[error("Type mismatch: {0}")]
    TypeMismatch(String),

    #[error("Constraint violation: {0}")]
    ConstraintViolation(String),

    #[error("Invalid operation: {0}")]
    InvalidOperation(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serialization(String),
}

impl From<nebula_parser::ParseError> for ExecutionError {
    fn from(err: nebula_parser::ParseError) -> Self {
        ExecutionError::ParseError(err.to_string())
    }
}

impl From<nebula_storage::StorageError> for ExecutionError {
    fn from(err: nebula_storage::StorageError) -> Self {
        ExecutionError::StorageError(err.to_string())
    }
}

impl From<nebula_kvstore::KVStoreError> for ExecutionError {
    fn from(err: nebula_kvstore::KVStoreError) -> Self {
        ExecutionError::StorageError(err.to_string())
    }
}
