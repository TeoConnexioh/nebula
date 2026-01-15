// Copyright (c) 2024 NebulaGraph Rust Port
//
// This source code is licensed under Apache 2.0 License.

use thiserror::Error;

pub type Result<T> = std::result::Result<T, KVStoreError>;

#[derive(Error, Debug)]
pub enum KVStoreError {
    #[error("RocksDB error: {0}")]
    RocksDB(String),

    #[error("Key not found: {0:?}")]
    KeyNotFound(Vec<u8>),

    #[error("Raft error: {0}")]
    Raft(String),

    #[error("Serialization error: {0}")]
    Serialization(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Store closed")]
    StoreClosed,
}

impl From<rocksdb::Error> for KVStoreError {
    fn from(err: rocksdb::Error) -> Self {
        KVStoreError::RocksDB(err.to_string())
    }
}

impl From<bincode::Error> for KVStoreError {
    fn from(err: bincode::Error) -> Self {
        KVStoreError::Serialization(err.to_string())
    }
}

impl From<tokio::task::JoinError> for KVStoreError {
    fn from(err: tokio::task::JoinError) -> Self {
        KVStoreError::Io(std::io::Error::new(std::io::ErrorKind::Other, err))
    }
}
