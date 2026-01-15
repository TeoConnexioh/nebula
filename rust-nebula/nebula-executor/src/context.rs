// Copyright (c) 2024 NebulaGraph Rust Port
//
// This source code is licensed under Apache 2.0 License.

//! Execution context for nGQL queries

use std::sync::Arc;
use nebula_storage::StorageService;
use nebula_kvstore::KVStore;

/// Configuration for query execution
#[derive(Debug, Clone)]
pub struct ExecutionConfig {
    pub timeout_ms: u64,
    pub max_memory_mb: usize,
    pub enable_optimization: bool,
}

impl Default for ExecutionConfig {
    fn default() -> Self {
        Self {
            timeout_ms: 30000,      // 30 seconds
            max_memory_mb: 1024,    // 1GB
            enable_optimization: true,
        }
    }
}

/// Execution context for a single query
pub struct ExecutionContext {
    pub space: Option<String>,
    pub config: ExecutionConfig,
    pub storage: Arc<dyn StorageService>,
    pub kvstore: Arc<dyn KVStore>,
}

impl ExecutionContext {
    pub fn new(
        storage: Arc<dyn StorageService>,
        kvstore: Arc<dyn KVStore>,
    ) -> Self {
        Self {
            space: None,
            config: ExecutionConfig::default(),
            storage,
            kvstore,
        }
    }

    pub fn with_space(mut self, space: String) -> Self {
        self.space = Some(space);
        self
    }

    pub fn with_config(mut self, config: ExecutionConfig) -> Self {
        self.config = config;
        self
    }
}
