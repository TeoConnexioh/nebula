// Copyright (c) 2024 NebulaGraph Rust Port
//
// This source code is licensed under Apache 2.0 License.

use crate::error::Result;
use async_trait::async_trait;
use rocksdb::{Options, DB as RocksDBDB, WriteBatch as RocksDBWriteBatch};
use std::path::Path;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct KVStoreOptions {
    pub create_if_missing: bool,
    pub max_open_files: i32,
    pub use_fsync: bool,
    pub compression: rocksdb::DBCompressionType,
}

impl Default for KVStoreOptions {
    fn default() -> Self {
        KVStoreOptions {
            create_if_missing: true,
            max_open_files: 5000,
            use_fsync: false,
            compression: rocksdb::DBCompressionType::Lz4,
        }
    }
}

#[async_trait]
pub trait KVStore: Send + Sync {
    async fn get(&self, key: &[u8]) -> Result<Option<Vec<u8>>>;
    async fn put(&self, key: &[u8], value: &[u8]) -> Result<()>;
    async fn delete(&self, key: &[u8]) -> Result<()>;
    async fn batch_put(&self, pairs: Vec<(Vec<u8>, Vec<u8>)>) -> Result<()>;
    async fn scan_prefix(&self, prefix: &[u8]) -> Result<Vec<(Vec<u8>, Vec<u8>)>>;
}

pub struct RocksdbKVStore {
    db: Arc<RocksDBDB>,
}

impl RocksdbKVStore {
    pub fn open<P: AsRef<Path>>(path: P, opts: KVStoreOptions) -> Result<Self> {
        let mut db_opts = Options::default();
        db_opts.create_if_missing(opts.create_if_missing);
        db_opts.set_max_open_files(opts.max_open_files);
        db_opts.set_use_fsync(opts.use_fsync);
        db_opts.set_compression_type(opts.compression);

        let db = RocksDBDB::open(&db_opts, path)?;
        Ok(RocksdbKVStore {
            db: Arc::new(db),
        })
    }

    pub fn with_db(db: Arc<RocksDBDB>) -> Self {
        RocksdbKVStore { db }
    }
}

#[async_trait]
impl KVStore for RocksdbKVStore {
    async fn get(&self, key: &[u8]) -> Result<Option<Vec<u8>>> {
        let db = Arc::clone(&self.db);
        let key = key.to_vec();

        tokio::task::spawn_blocking(move || {
            Ok(db.get(&key)?)
        }).await?
    }

    async fn put(&self, key: &[u8], value: &[u8]) -> Result<()> {
        let db = Arc::clone(&self.db);
        let key = key.to_vec();
        let value = value.to_vec();

        tokio::task::spawn_blocking(move || {
            Ok(db.put(&key, &value)?)
        }).await?
    }

    async fn delete(&self, key: &[u8]) -> Result<()> {
        let db = Arc::clone(&self.db);
        let key = key.to_vec();

        tokio::task::spawn_blocking(move || {
            Ok(db.delete(&key)?)
        }).await?
    }

    async fn batch_put(&self, pairs: Vec<(Vec<u8>, Vec<u8>)>) -> Result<()> {
        let db = Arc::clone(&self.db);

        tokio::task::spawn_blocking(move || {
            let mut batch = RocksDBWriteBatch::default();
            for (key, value) in pairs {
                batch.put(&key, &value);
            }
            Ok(db.write(batch)?)
        }).await?
    }

    async fn scan_prefix(&self, prefix: &[u8]) -> Result<Vec<(Vec<u8>, Vec<u8>)>> {
        let db = Arc::clone(&self.db);
        let prefix = prefix.to_vec();

        tokio::task::spawn_blocking(move || {
            let mut results = Vec::new();
            let iter = db.prefix_iterator(&prefix);
            for item in iter {
                let (key, value) = item?;
                results.push((key.to_vec(), value.to_vec()));
            }
            Ok(results)
        }).await?
    }
}
