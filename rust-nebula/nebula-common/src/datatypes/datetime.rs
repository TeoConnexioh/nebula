// Copyright (c) 2024 NebulaGraph Rust Port
//
// This source code is licensed under Apache 2.0 License.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DateTime {
    pub value: String,
}

impl DateTime {
    pub fn new(value: String) -> Self {
        DateTime { value }
    }

    pub fn to_string(&self) -> String {
        self.value.clone()
    }
}
