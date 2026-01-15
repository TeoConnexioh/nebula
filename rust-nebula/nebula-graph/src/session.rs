// Copyright (c) 2024 NebulaGraph Rust Port
//
// This source code is licensed under Apache 2.0 License.

//! Session management

use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;
use tokio::sync::RwLock;

/// Graph session
#[derive(Debug, Clone)]
pub struct Session {
    pub id: i64,
    pub username: String,
    pub space: Option<String>,
}

/// Session manager
pub struct SessionManager {
    sessions: Arc<RwLock<HashMap<i64, Session>>>,
    next_id: Arc<AtomicI64>,
}

impl SessionManager {
    pub fn new() -> Self {
        SessionManager {
            sessions: Arc::new(RwLock::new(HashMap::new())),
            next_id: Arc::new(AtomicI64::new(1)),
        }
    }

    pub async fn create_session(&self, username: String) -> i64 {
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        let session = Session {
            id,
            username,
            space: None,
        };

        self.sessions.write().await.insert(id, session);
        id
    }

    pub async fn remove_session(&self, session_id: i64) {
        self.sessions.write().await.remove(&session_id);
    }

    pub async fn has_session(&self, session_id: i64) -> bool {
        self.sessions.read().await.contains_key(&session_id)
    }

    pub async fn get_session(&self, session_id: i64) -> Option<Session> {
        self.sessions.read().await.get(&session_id).cloned()
    }
}

impl Default for SessionManager {
    fn default() -> Self {
        Self::new()
    }
}
