// Copyright (c) 2024 NebulaGraph Rust Port
//
// This source code is licensed under Apache 2.0 License.

//! Meta server implementation

use super::service::MetaService;
use super::error::{MetaError, Result};
use nebula_kvstore::{KVStore, RocksdbKVStore, KVStoreOptions};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, error};

/// Meta server
pub struct MetaServer {
    service: Arc<MetaService>,
    running: Arc<RwLock<bool>>,
}

impl MetaServer {
    pub async fn new(data_path: PathBuf) -> Result<Self> {
        info!("Initializing meta server with data path: {:?}", data_path);

        let opts = KVStoreOptions::default();
        let kvstore = Arc::new(RocksdbKVStore::open(&data_path, opts)?);
        let service = Arc::new(MetaService::new(kvstore));

        Ok(MetaServer {
            service,
            running: Arc::new(RwLock::new(false)),
        })
    }

    /// Start the meta server
    pub async fn start(&self) -> Result<()> {
        info!("Starting meta server");

        let mut running = self.running.write().await;
        *running = true;

        // TODO: Start gRPC/HTTP server for meta service
        info!("Meta server started");
        Ok(())
    }

    /// Stop the meta server
    pub async fn stop(&self) -> Result<()> {
        info!("Stopping meta server");

        let mut running = self.running.write().await;
        *running = false;

        info!("Meta server stopped");
        Ok(())
    }

    /// Get the meta service
    pub fn service(&self) -> Arc<MetaService> {
        Arc::clone(&self.service)
    }

    /// Check if server is running
    pub async fn is_running(&self) -> bool {
        *this.running.read().await
    }
}
