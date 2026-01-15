// Copyright (c) 2024 NebulaGraph Rust Port
//
// This source code is licensed under Apache 2.0 License.

//! Raft consensus implementation for distributed KV store
//!
//! This module provides distributed consensus using the Raft algorithm,
//! ensuring strong consistency across replicas.

use crate::error::{Result, KVStoreError};
use crate::store::KVStore;
use openraft::{
    Config, Raft, RaftStorage, ServerState, StorageError, SnapshotMeta, Vote,
    Entry, EntryPayload, Snapshot, SnapshotData, EffectiveMembership, Membership,
    RaftTypeConfig, LogId, StoredMembership, NodeId, TypeConfig,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

pub type NodeId = u64;

/// Raft configuration for a single partition
#[derive(Debug, Clone)]
pub struct RaftConfig {
    pub node_id: NodeId,
    pub peers: Vec<NodeId>,
    pub election_timeout_min: u64,
    pub election_timeout_max: u64,
    pub heartbeat_interval: u64,
    pub snapshot_policy: openraft::SnapshotPolicy,
}

impl Default for RaftConfig {
    fn default() -> Self {
        RaftConfig {
            node_id: 0,
            peers: Vec::new(),
            election_timeout_min: 150,
            election_timeout_max: 300,
            heartbeat_interval: 50,
            snapshot_policy: openraft::SnapshotPolicy::LogsSinceLast(5000),
        }
    }
}

/// Raft log entry type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LogCommand {
    Put { key: Vec<u8>, value: Vec<u8> },
    Delete { key: Vec<u8> },
    Batch { ops: Vec<(Vec<u8>, Vec<u8>)> },
}

/// Application data stored in Raft log
pub type AppData = LogCommand;
pub type AppDataResponse = Option<Vec<u8>>;

/// Raft type configuration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct RaftTypeDef;

impl TypeConfig for RaftTypeDef {
    type NodeId = NodeId;
    type Node = BasicNode;
    type Entry = openraft::Entry<Self>;
    type SnapshotData = SnapshotDataOf;
    type SnapshotMeta = SnapshotMetaOf;
}

pub type BasicNode = openraft::BasicNode;
pub type SnapshotDataOf = openraft::SnapshotDataOf<RaftTypeDef>;
pub type SnapshotMetaOf = openraft::SnapshotMetaOf<RaftTypeDef>;

/// Raft partition managing a single shard
pub struct RaftPart {
    node_id: NodeId,
    raft: Raft<RaftTypeDef>,
}

impl RaftPart {
    /// Create a new Raft partition
    pub async fn new(
        config: RaftConfig,
        storage: Arc<RaftStorageImpl>,
    ) -> Result<Self> {
        let raft_config = Config {
            heartbeat_interval: config.heartbeat_interval,
            election_timeout_min: config.election_timeout_min,
            election_timeout_max: config.election_timeout_max,
            max_payload_entries: 300,
            snapshot_policy: config.snapshot_policy,
            ..Default::default()
        };

        let raft = Raft::new(config.node_id, storage, raft_config).await?;

        Ok(RaftPart {
            node_id: config.node_id,
            raft,
        })
    }

    /// Check if this partition is the leader
    pub async fn is_leader(&self) -> bool {
        matches!(
            self.raft.ensure_linearizable(None).await,
            Ok(ServerState::Leader)
        )
    }

    /// Get the current leader ID
    pub async fn leader(&self) -> Option<NodeId> {
        let state = self.raft.ensure_linearizable(None).await.ok()?;
        match state {
            ServerState::Leader { .. } => Some(self.node_id),
            ServerState::Learner { .. } => None,
            ServerState::Follower { leader_id, .. } => leader_id,
            ServerState::Shutdown | ServerState::Uninitialized { .. } => None,
        }
    }

    /// Propose a write operation to the Raft cluster
    pub async fn put(&self, key: Vec<u8>, value: Vec<u8>) -> Result<()> {
        let cmd = LogCommand::Put { key, value };
        self.raft.client_write(cmd).await
            .map_err(|e| KVStoreError::Raft(e.to_string()))?;
        Ok(())
    }

    /// Propose a delete operation
    pub async fn delete(&self, key: Vec<u8>) -> Result<()> {
        let cmd = LogCommand::Delete { key };
        self.raft.client_write(cmd).await
            .map_err(|e| KVStoreError::Raft(e.to_string()))?;
        Ok(())
    }

    /// Propose a batch operation
    pub async fn batch_put(&self, ops: Vec<(Vec<u8>, Vec<u8>)>) -> Result<()> {
        let cmd = LogCommand::Batch { ops };
        self.raft.client_write(cmd).await
            .map_err(|e| KVStoreError::Raft(e.to_string()))?;
        Ok(())
    }

    /// Add a learner to the cluster
    pub async fn add_learner(&self, node_id: NodeId, node: BasicNode) -> Result<()> {
        self.raft.add_learner(node_id, node, true).await
            .map_err(|e| KVStoreError::Raft(e.to_string()))?;
        Ok(())
    }

    /// Change cluster membership
    pub async fn change_membership(&self, members: HashMap<NodeId, BasicNode>) -> Result<()> {
        let membership = Membership::new(members, None);
        self.raft.change_membership(membership, false, true).await
            .map_err(|e| KVStoreError::Raft(e.to_string()))?;
        Ok(())
    }

    /// Trigger a snapshot
    pub async fn trigger_snapshot(&self) -> Result<()> {
        self.raft.trigger().await
            .map_err(|e| KVStoreError::Raft(e.to_string()))?;
        Ok(())
    }
}

/// Raft storage implementation
pub struct RaftStorageImpl {
    node_id: NodeId,
    kv_store: Arc<RwLock<dyn KVStore>>,
    log: Arc<RwLock<HashMap<u64, Entry<RaftTypeDef>>>>,
    snapshot: Arc<RwLock<Option<Snapshot<RaftTypeDef>>>>,
    current_snapshot: Arc<RwLock<Option<SnapshotDataOf>>>,
    state: Arc<RwLock<StoredMembership<RaftTypeDef>>>,
}

impl RaftStorageImpl {
    pub fn new(node_id: NodeId, kv_store: Arc<RwLock<dyn KVStore>>) -> Self {
        RaftStorageImpl {
            node_id,
            kv_store,
            log: Arc::new(RwLock::new(HashMap::new())),
            snapshot: Arc::new(RwLock::new(None)),
            current_snapshot: Arc::new(RwLock::new(None)),
            state: Arc::new(RwLock::new(StoredMembership::default())),
        }
    }
}

#[async_trait::async_trait]
impl RaftStorage<RaftTypeDef> for RaftStorageImpl {
    type SnapshotData = SnapshotDataOf;
    type LogicalData = ();
    type SnapshotBuilder = SnapshotBuilderOf;

    async fn save_vote(&mut self, vote: &Vote<RaftTypeDef>) -> Result<(), StorageError<RaftTypeDef>> {
        // TODO: Persist vote to stable storage
        Ok(())
    }

    async fn read_vote(&mut self) -> Result<Option<Vote<RaftTypeDef>>, StorageError<RaftTypeDef>> {
        // TODO: Read vote from stable storage
        Ok(None)
    }

    async fn get_log_state(&mut self) -> Result<LogState<RaftTypeDef>, StorageError<RaftTypeDef>> {
        let log = self.log.read().await;
        let last = log.keys().copied().max();
        let last_purged = None;
        Ok(LogState {
            last_purged_log_id: last_purged,
            last_log_id: last.map(|idx| LogId::new(0, idx)),
        })
    }

    async fn try_get_log_entries<RB: RangeBounds<u64> + Clone + Send + Sync>(
        &mut self,
        range: RB,
    ) -> Result<Vec<Entry<RaftTypeDef>>, StorageError<RaftTypeDef>> {
        let log = self.log.read().await;
        let start = match range.start_bound() {
            std::ops::Bound::Included(&x) => x,
            std::ops::Bound::Excluded(&x) => x + 1,
            std::ops::Bound::Unbounded => 0,
        };

        let mut entries = Vec::new();
        for idx in start.. {
            if let std::ops::Bound::Excluded(&end) = range.end_bound() {
                if idx >= end {
                    break;
                }
            } else if let std::ops::Bound::Included(&end) = range.end_bound() {
                if idx > end {
                    break;
                }
            }

            if let Some(entry) = log.get(&idx) {
                entries.push(entry.clone());
            } else {
                break;
            }
        }
        Ok(entries)
    }

    async fn append_to_log(&mut self, entries: &[&Entry<RaftTypeDef>]) -> Result<(), StorageError<RaftTypeDef>> {
        let mut log = self.log.write().await;
        for entry in entries {
            log.insert(entry.log_id.index, (*entry).clone());
        }
        Ok(())
    }

    async fn delete_conflict_logs_since(&mut self, log_id: LogId<RaftTypeDef>) -> Result<(), StorageError<RaftTypeDef>> {
        let mut log = self.log.write().await;
        log.retain(|&idx, _| idx < log_id.index);
        Ok(())
    }

    async fn purge_logs_upto(&mut self, log_id: LogId<RaftTypeDef>) -> Result<(), StorageError<RaftTypeDef>> {
        let mut log = self.log.write().await;
        log.retain(|&idx, _| idx > log_id.index);
        Ok(())
    }

    async fn last_applied_state(
        &mut self,
    ) -> Result<(Option<LogId<RaftTypeDef>>, StoredMembership<RaftTypeDef>), StorageError<RaftTypeDef>> {
        let state = self.state.read().await;
        Ok((None, state.clone()))
    }

    async fn apply_to_state_machine(&mut self, entries: &[&Entry<RaftTypeDef>]) -> Result<Vec<AppDataResponse>, StorageError<RaftTypeDef>> {
        let mut results = Vec::new();
        let store = self.kv_store.write().await;

        for entry in entries {
            if let EntryPayload::Blank = entry.payload {
                continue;
            }

            let result = match &entry.payload {
                EntryPayload::Blank => None,
                EntryPayload::Normal(cmd) => {
                    match cmd {
                        LogCommand::Put { key, value } => {
                            if let Err(e) = tokio::task::block_in_place(|| {
                                tokio::runtime::Handle::current().block_on(async {
                                    store.put(key, value).await
                                })
                            }) {
                                tracing::error!("Failed to apply put: {:?}", e);
                            }
                            None
                        }
                        LogCommand::Delete { key } => {
                            if let Err(e) = tokio::task::block_in_place(|| {
                                tokio::runtime::Handle::current().block_on(async {
                                    store.delete(key).await
                                })
                            }) {
                                tracing::error!("Failed to apply delete: {:?}", e);
                            }
                            None
                        }
                        LogCommand::Batch { ops } => {
                            if let Err(e) = tokio::task::block_in_place(|| {
                                tokio::runtime::Handle::current().block_on(async {
                                    store.batch_put(ops.clone()).await
                                })
                            }) {
                                tracing::error!("Failed to apply batch: {:?}", e);
                            }
                            None
                        }
                    }
                }
                EntryPayload::Membership(_) => None,
            };
            results.push(result);
        }

        Ok(results)
    }

    async fn build_snapshot(&mut self) -> Result<Snapshot<RaftTypeDef>, StorageError<RaftTypeDef>> {
        // TODO: Implement snapshot building
        Err(StorageError::read("No snapshot available"))
    }

    async fn begin_receiving_snapshot(&mut self) -> Result<Box<Self::SnapshotData>, StorageError<RaftTypeDef>> {
        Ok(Box::new(SnapshotDataOf::default()))
    }

    async fn install_snapshot(
        &mut self,
        meta: &SnapshotMetaOf,
        snapshot: Box<Self::SnapshotData>,
    ) -> Result<(), StorageError<RaftTypeDef>> {
        *self.current_snapshot.write().await = Some(*snapshot);
        Ok(())
    }

    async fn get_snapshot(&mut self) -> Result<Option<Snapshot<RaftTypeDef>>, StorageError<RaftTypeDef>> {
        Ok(None)
    }

    async fn get_current_snapshot(
        &mut self,
    ) -> Result<Option<Snapshot<RaftTypeDef>>, StorageError<RaftTypeDef>> {
        Ok(None)
    }
}

pub type SnapshotBuilderOf = openraft::storage::SnapshotBuilderOf<RaftTypeDef>;

/// Raft service managing multiple partitions
pub struct RaftexService {
    parts: Arc<RwLock<HashMap<(u32, u32), Arc<RaftPart>>>>,
}

impl RaftexService {
    pub fn new() -> Self {
        RaftexService {
            parts: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn add_partition(&self, space_id: u32, part_id: u32, part: Arc<RaftPart>) {
        let mut parts = self.parts.write().await;
        parts.insert((space_id, part_id), part);
    }

    pub async fn remove_partition(&self, space_id: u32, part_id: u32) {
        let mut parts = self.parts.write().await;
        parts.remove(&(space_id, part_id));
    }

    pub async fn find_part(&self, space_id: u32, part_id: u32) -> Option<Arc<RaftPart>> {
        let parts = self.parts.read().await;
        parts.get(&(space_id, part_id)).cloned()
    }

    pub async fn stop(&self) {
        let mut parts = self.parts.write().await;
        parts.clear();
    }
}

impl Default for RaftexService {
    fn default() -> Self {
        Self::new()
    }
}
