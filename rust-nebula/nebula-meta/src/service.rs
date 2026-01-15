// Copyright (c) 2024 NebulaGraph Rust Port
//
// This source code is licensed under Apache 2.0 License.

//! Meta service implementation

use super::schema::*;
use super::error::{MetaError, Result};
use nebula_kvstore::KVStore;
use nebula_codec::SchemaProvider;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, debug};

/// Meta service
pub struct MetaService {
    kvstore: Arc<dyn KVStore>,
    spaces: Arc<RwLock<HashMap<u32, Space>>>,
    space_names: Arc<RwLock<HashMap<String, u32>>>,
    next_space_id: Arc<RwLock<u32>>,
}

impl MetaService {
    pub fn new(kvstore: Arc<dyn KVStore>) -> Self {
        MetaService {
            kvstore,
            spaces: Arc::new(RwLock::new(HashMap::new())),
            space_names: Arc::new(RwLock::new(HashMap::new())),
            next_space_id: Arc::new(RwLock::new(1)),
        }
    }

    /// Create a new space
    pub async fn create_space(
        &self,
        name: String,
        partition_num: u32,
        replica_factor: u32,
        vid_type: VidType,
    ) -> Result<u32> {
        info!("Creating space: {}", name);

        // Check if space already exists
        let space_names = self.space_names.read().await;
        if space_names.contains_key(&name) {
            return Err(MetaError::SpaceAlreadyExists(name));
        }
        drop(space_names);

        // Generate new space ID
        let space_id = {
            let mut next_id = self.next_space_id.write().await;
            let id = *next_id;
            *next_id += 1;
            id
        };

        let space = Space {
            id: space_id,
            name: name.clone(),
            partition_num,
            replica_factor,
            vid_type,
        };

        // Store space
        {
            let mut spaces = self.spaces.write().await;
            spaces.insert(space_id, space.clone());
        }

        {
            let mut space_names = self.space_names.write().await;
            space_names.insert(name, space_id);
        }

        // Persist to KV store
        let key = Self::encode_space_key(space_id)?;
        let value = serde_json::to_vec(&space)?;
        self.kvstore.put(&key, &value).await?;

        debug!("Created space {} with ID {}", space.name, space_id);
        Ok(space_id)
    }

    /// Get a space by ID
    pub async fn get_space(&self, space_id: u32) -> Result<Space> {
        let spaces = self.spaces.read().await;
        spaces.get(&space_id)
            .cloned()
            .ok_or_else(|| MetaError::SpaceNotFound(format!("ID {}", space_id)))
    }

    /// Get a space by name
    pub async fn get_space_by_name(&self, name: &str) -> Result<Space> {
        let space_names = self.space_names.read().await;
        let space_id = space_names.get(name)
            .copied()
            .ok_or_else(|| MetaError::SpaceNotFound(name.to_string()))?;
        drop(space_names);

        self.get_space(space_id).await
    }

    /// List all spaces
    pub async fn list_spaces(&self) -> Result<Vec<Space>> {
        let spaces = self.spaces.read().await;
        Ok(spaces.values().cloned().collect())
    }

    /// Drop a space
    pub async fn drop_space(&self, name: &str) -> Result<()> {
        info!("Dropping space: {}", name);

        let space_id = {
            let mut space_names = self.space_names.write().await;
            space_names.remove(name)
                .ok_or_else(|| MetaError::SpaceNotFound(name.to_string()))?
        };

        {
            let mut spaces = self.spaces.write().await;
            spaces.remove(&space_id);
        }

        // Remove from KV store
        let key = Self::encode_space_key(space_id)?;
        self.kvstore.delete(&key).await?;

        debug!("Dropped space {} (ID {})", name, space_id);
        Ok(())
    }

    /// Create a tag schema
    pub async fn create_tag(
        &self,
        space_id: u32,
        name: String,
        fields: Vec<Field>,
    ) -> Result<u32> {
        info!("Creating tag {} in space {}", name, space_id);

        // TODO: Implement tag creation
        Ok(1)
    }

    /// Get a tag schema
    pub async fn get_tag(&self, space_id: u32, name: &str) -> Result<TagSchema> {
        // TODO: Implement tag retrieval
        Err(MetaError::TagNotFound(name.to_string()))
    }

    /// List all tags in a space
    pub async fn list_tags(&self, space_id: u32) -> Result<Vec<TagSchema>> {
        // TODO: Implement tag listing
        Ok(Vec::new())
    }

    /// Create an edge schema
    pub async fn create_edge(
        &self,
        space_id: u32,
        name: String,
        fields: Vec<Field>,
    ) -> Result<u32> {
        info!("Creating edge {} in space {}", name, space_id);

        // TODO: Implement edge creation
        Ok(1)
    }

    /// Get an edge schema
    pub async fn get_edge(&self, space_id: u32, name: &str) -> Result<EdgeSchema> {
        // TODO: Implement edge retrieval
        Err(MetaError::EdgeNotFound(name.to_string()))
    }

    /// List all edges in a space
    pub async fn list_edges(&self, space_id: u32) -> Result<Vec<EdgeSchema>> {
        // TODO: Implement edge listing
        Ok(Vec::new())
    }

    /// Create a tag index
    pub async fn create_tag_index(
        &self,
        space_id: u32,
        index_name: String,
        tag_name: String,
        fields: Vec<String>,
    ) -> Result<u32> {
        info!("Creating tag index {} on {}", index_name, tag_name);

        // TODO: Implement tag index creation
        Ok(1)
    }

    /// Create an edge index
    pub async fn create_edge_index(
        &self,
        space_id: u32,
        index_name: String,
        edge_name: String,
        fields: Vec<String>,
    ) -> Result<u32> {
        info!("Creating edge index {} on {}", index_name, edge_name);

        // TODO: Implement edge index creation
        Ok(1)
    }

    /// List tag indexes
    pub async fn list_tag_indexes(&self, space_id: u32) -> Result<Vec<TagIndex>> {
        // TODO: Implement tag index listing
        Ok(Vec::new())
    }

    /// List edge indexes
    pub async fn list_edge_indexes(&self, space_id: u32) -> Result<Vec<EdgeIndex>> {
        // TODO: Implement edge index listing
        Ok(Vec::new())
    }

    /// Get partition allocation
    pub async fn get_parts_alloc(&self, space_id: u32) -> Result<Vec<PartAllocation>> {
        // TODO: Implement partition allocation
        Ok(Vec::new())
    }

    fn encode_space_key(space_id: u32) -> Result<Vec<u8>> {
        let mut key = b"space_".to_vec();
        key.extend_from_slice(&space_id.to_be_bytes());
        Ok(key)
    }
}
