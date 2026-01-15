// Copyright (c) 2024 NebulaGraph Rust Port
//
// This source code is licensed under Apache 2.0 License.

//! Meta client for communicating with meta service

use super::error::Result;
use super::schema::*;

// TODO: Implement meta client for RPC communication
pub struct MetaClient {
    // TODO: Add RPC client
}

impl MetaClient {
    pub async fn new(addr: String) -> Result<Self> {
        Ok(MetaClient {})
    }
}
