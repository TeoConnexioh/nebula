// Copyright (c) 2024 NebulaGraph Rust Port
//
// This source code is licensed under Apache 2.0 License.

use thiserror::Error;

pub type Result<T> = std::result::Result<T, StorageError>;

#[derive(Error, Debug)]
pub enum StorageError {
    #[error("Key not found")]
    KeyNotFound,

    #[error("Space not found: {0}")]
    SpaceNotFound(u32),

    #[error("Partition not found: space={0}, part={1}")]
    PartitionNotFound(u32, u32),

    #[error("KVStore error: {0}")]
    KVStore(String),

    #[error("Codec error: {0}")]
    Codec(String),

    #[error("Invalid schema: {0}")]
    InvalidSchema(String),

    #[error("Index error: {0}")]
    Index(String),

    #[error("Transaction error: {0}")]
    Transaction(String),

    #[error("Internal error: {0}")]
    Internal(String),
}

impl From<nebula_kvstore::KVStoreError> for StorageError {
    fn from(err: nebula_kvstore::KVStoreError) -> Self {
        StorageError::KVStore(err.to_string())
    }
}

impl From<nebula_codec::CodecError> for StorageError {
    fn from(err: nebula_codec::CodecError) -> Self {
        StorageError::Codec(err.to_string())
    }
}
