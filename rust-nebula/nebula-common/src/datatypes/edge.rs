// Copyright (c) 2024 NebulaGraph Rust Port
//
// This source code is licensed under Apache 2.0 License.

use crate::datatypes::value::Value;
use crate::types::{EdgeRanking, EdgeType};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Edge {
    pub src: Value,
    pub dst: Value,
    pub edge_type: EdgeType,
    pub name: String,
    pub ranking: EdgeRanking,
    pub props: HashMap<String, Value>,
}

impl Edge {
    pub fn new(
        src: Value,
        dst: Value,
        edge_type: EdgeType,
        name: impl Into<String>,
        ranking: EdgeRanking,
    ) -> Self {
        Edge {
            src,
            dst,
            edge_type,
            name: name.into(),
            ranking,
            props: HashMap::new(),
        }
    }

    pub fn with_props(
        src: Value,
        dst: Value,
        edge_type: EdgeType,
        name: impl Into<String>,
        ranking: EdgeRanking,
        props: HashMap<String, Value>,
    ) -> Self {
        Edge {
            src,
            dst,
            edge_type,
            name: name.into(),
            ranking,
            props,
        }
    }

    pub fn contains(&self, key: &str) -> bool {
        self.props.contains_key(key)
    }

    pub fn value(&self, key: &str) -> Option<&Value> {
        self.props.get(key)
    }

    pub fn key_equal(&self, other: &Edge) -> bool {
        self.src == other.src
            && self.dst == other.dst
            && self.edge_type == other.edge_type
            && self.ranking == other.ranking
    }

    pub fn id(&self) -> String {
        format!(
            "{}_{}_{}_{}",
            self.src.to_string(),
            self.edge_type,
            self.ranking,
            self.dst.to_string()
        )
    }

    pub fn format(&mut self) {
        if self.edge_type < 0 {
            self.reverse();
        }
    }

    pub fn reverse(&mut self) {
        std::mem::swap(&mut self.src, &mut self.dst);
        self.edge_type = -self.edge_type;
    }

    pub fn to_string(&self) -> String {
        format!(
            "{} -> [{} {} {} {}]{}",
            self.src.to_string(),
            self.name,
            self.edge_type,
            self.ranking,
            self.dst.to_string(),
            if self.props.is_empty() {
                String::new()
            } else {
                format!(" {:?}", self.props)
            }
        )
    }
}

impl PartialEq for Edge {
    fn eq(&self, other: &Self) -> bool {
        self.src == other.src
            && self.dst == other.dst
            && self.edge_type == other.edge_type
            && self.ranking == other.ranking
            && self.name == other.name
            && self.props == other.props
    }
}

impl Eq for Edge {}

impl Hash for Edge {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.src.hash(state);
        self.dst.hash(state);
        self.edge_type.hash(state);
        self.ranking.hash(state);
        self.name.hash(state);
        // Note: props not included in hash for performance
        for (k, v) in &self.props {
            k.hash(state);
            v.hash(state);
        }
    }
}
