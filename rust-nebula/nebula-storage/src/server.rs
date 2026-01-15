// Copyright (c) 2024 NebulaGraph Rust Port
//
// This source code is licensed under Apache 2.0 License.

//! Storage server implementation

use super::env::{StorageEnv, StorageEnvConfig};
use super::error::{Result, StorageError};
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, error};

/// Storage server status
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServerStatus {
    Uninitialized,
    Running,
    Stopped,
}

/// Storage server
pub struct StorageServer {
    env: Option<StorageEnv>,
    status: Arc<RwLock<ServerStatus>>,
}

impl StorageServer {
    pub fn new() -> Self {
        StorageServer {
            env: None,
            status: Arc::new(RwLock::new(ServerStatus::Uninitialized)),
        }
    }

    /// Start the storage server
    pub async fn start(&mut self, config: StorageEnvConfig) -> Result<()> {
        info!("Starting storage server with data paths: {:?}", config.data_paths);

        let schema_provider = Arc::new(RwLock::new(
            nebula_codec::MemorySchemaProvider::new()
        ));

        let env = StorageEnv::new(config, schema_provider).await?;
        self.env = Some(env);

        *self.status.write().await = ServerStatus::Running;
        info!("Storage server started successfully");

        Ok(())
    }

    /// Stop the storage server
    pub async fn stop(&mut self) -> Result<()> {
        info!("Stopping storage server");

        *self.status.write().await = ServerStatus::Stopped;
        self.env = None;

        info!("Storage server stopped");
        Ok(())
    }

    /// Get current server status
    pub async fn status(&self) -> ServerStatus {
        *self.status.read().await
    }

    /// Check if server is running
    pub async fn is_running(&self) -> bool {
        *self.status.read().await == ServerStatus::Running
    }

    /// Get the storage environment
    pub fn env(&self) -> Option<&StorageEnv> {
        self.env.as_ref()
    }
}

impl Default for StorageServer {
    fn default() -> Self {
        Self::new()
    }
}

/// Storage processor for handling queries and mutations
pub struct StorageProcessor {
    env: Arc<StorageEnv>,
}

impl StorageProcessor {
    pub fn new(env: Arc<StorageEnv>) -> Self {
        StorageProcessor { env }
    }

    /// Get a vertex by ID
    pub async fn get_vertex(&self, space_id: u32, part_id: u32, vertex_id: Vec<u8>) -> Result<Option<Vec<u8>>> {
        let key = self.encode_vertex_key(space_id, part_id, &vertex_id)?;
        self.env.kvstore.get(&key).await
            .map_err(StorageError::from)
    }

    /// Get edges by source vertex
    pub async fn get_edges(&self, space_id: u32, part_id: u32, src: Vec<u8>) -> Result<Vec<Vec<u8>>> {
        let prefix = self.encode_edge_prefix(space_id, part_id, &src)?;
        let results = self.env.kvstore.scan_prefix(&prefix).await
            .map_err(StorageError::from)?;
        Ok(results.into_iter().map(|(_, v)| v).collect())
    }

    fn encode_vertex_key(&self, space_id: u32, part_id: u32, vertex_id: &[u8]) -> Result<Vec<u8>> {
        // Nebula key format: type(1) + part_id(4) + vertex_id(var)
        let mut key = Vec::new();
        key.push(0x01); // Vertex type marker
        key.extend_from_slice(&part_id.to_be_bytes());
        key.extend_from_slice(vertex_id);
        Ok(key)
    }

    fn encode_edge_prefix(&self, space_id: u32, part_id: u32, src: &[u8]) -> Result<Vec<u8>> {
        // Nebula edge key format: type(1) + part_id(4) + src_vertex_id(var)
        let mut key = Vec::new();
        key.push(0x02); // Edge type marker
        key.extend_from_slice(&part_id.to_be_bytes());
        key.extend_from_slice(src);
        Ok(key)
    }
}
