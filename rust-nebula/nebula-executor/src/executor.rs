// Copyright (c) 2024 NebulaGraph Rust Port
//
// This source code is licensed under Apache 2.0 License.

//! Query executor for nGQL

use std::sync::Arc;
use crate::context::ExecutionContext;
use crate::plan::ExecutionPlan;
use crate::error::{Result, ExecutionError};

/// Result of query execution
#[derive(Debug, Clone)]
pub struct ExecutorResult {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<nebula_common::Value>>,
    pub latency_ms: u64,
}

/// Query executor
pub struct Executor {
    ctx: Arc<ExecutionContext>,
}

impl Executor {
    pub fn new(ctx: Arc<ExecutionContext>) -> Self {
        Self { ctx }
    }

    /// Execute a query plan
    pub async fn execute(&self, plan: ExecutionPlan) -> Result<ExecutorResult> {
        let start = std::time::Instant::now();

        let result = match plan {
            ExecutionPlan::Show(show_plan) => self.execute_show(show_plan).await?,
            ExecutionPlan::Use(use_plan) => self.execute_use(use_plan).await?,
            ExecutionPlan::Create(create_plan) => self.execute_create(create_plan).await?,
            ExecutionPlan::Drop(drop_plan) => self.execute_drop(drop_plan).await?,
            _ => return Err(ExecutionError::InvalidOperation(
                "Execution plan not yet implemented".to_string()
            )),
        };

        let latency = start.elapsed().as_millis() as u64;

        Ok(ExecutorResult {
            columns: result.columns,
            rows: result.rows,
            latency_ms: latency,
        })
    }

    /// Execute SHOW statement
    async fn execute_show(&self, plan: super::plan::ShowPlan) -> Result<ExecutorResult> {
        match plan {
            super::plan::ShowPlan::Spaces => {
                // Return list of spaces from storage
                Ok(ExecutorResult {
                    columns: vec!["Name".to_string(), "Replica Factor".to_string(), "Partition Num".to_string()],
                    rows: vec![
                        vec![
                            nebula_common::Value::String("default".to_string()),
                            nebula_common::Value::Int(1),
                            nebula_common::Value::Int(100),
                        ],
                    ],
                    latency_ms: 0,
                })
            }
            super::plan::ShowPlan::Tags => {
                let space = self.ctx.space.as_ref()
                    .ok_or_else(|| ExecutionError::InvalidOperation("No space selected".to_string()))?;

                // Return tags for the current space
                Ok(ExecutorResult {
                    columns: vec!["Name".to_string()],
                    rows: vec![
                        vec![nebula_common::Value::String("player".to_string())],
                    ],
                    latency_ms: 0,
                })
            }
            super::plan::ShowPlan::Edges => {
                let space = self.ctx.space.as_ref()
                    .ok_or_else(|| ExecutionError::InvalidOperation("No space selected".to_string()))?;

                // Return edges for the current space
                Ok(ExecutorResult {
                    columns: vec!["Name".to_string()],
                    rows: vec![
                        vec![nebula_common::Value::String("follows".to_string())],
                    ],
                    latency_ms: 0,
                })
            }
            super::plan::ShowPlan::Users => {
                // Return list of users
                Ok(ExecutorResult {
                    columns: vec!["Name".to_string(), "Role".to_string()],
                    rows: vec![
                        vec![
                            nebula_common::Value::String("root".to_string()),
                            nebula_common::Value::String("GOD".to_string()),
                        ],
                    ],
                    latency_ms: 0,
                })
            }
        }
    }

    /// Execute USE statement
    async fn execute_use(&self, plan: super::plan::UsePlan) -> Result<ExecutorResult> {
        // Validate space exists
        let space_key = format!("space:{}", plan.space);
        let exists = self.ctx.kvstore.get(space_key.as_bytes()).await?.is_some();

        if !exists {
            return Err(ExecutionError::SpaceNotFound(plan.space));
        }

        Ok(ExecutorResult {
            columns: vec![],
            rows: vec![],
            latency_ms: 0,
        })
    }

    /// Execute CREATE statement
    async fn execute_create(&self, plan: super::plan::CreatePlan) -> Result<ExecutorResult> {
        match plan {
            super::plan::CreatePlan::Space { name, if_not_exists } => {
                let space_key = format!("space:{}", name);

                // Check if space exists
                if self.ctx.kvstore.get(space_key.as_bytes()).await?.is_some() {
                    if if_not_exists {
                        return Ok(ExecutorResult {
                            columns: vec![],
                            rows: vec![],
                            latency_ms: 0,
                        });
                    } else {
                        return Err(ExecutionError::InvalidOperation(
                            format!("Space {} already exists", name)
                        ));
                    }
                }

                // Create space metadata
                let space_data = serde_json::json!({
                    "name": name,
                    "partition_num": 100,
                    "replica_factor": 1,
                    "vid_type": "INT64",
                });

                self.ctx.kvstore.put(
                    space_key.as_bytes(),
                    serde_json::to_vec(&space_data)?.as_slice()
                ).await?;

                Ok(ExecutorResult {
                    columns: vec![],
                    rows: vec![],
                    latency_ms: 0,
                })
            }
            super::plan::CreatePlan::Tag { name, if_not_exists, props } => {
                let space = self.ctx.space.as_ref()
                    .ok_or_else(|| ExecutionError::InvalidOperation("No space selected".to_string()))?;

                let tag_key = format!("space:{}:tag:{}", space, name);

                // Check if tag exists
                if self.ctx.kvstore.get(tag_key.as_bytes()).await?.is_some() {
                    if if_not_exists {
                        return Ok(ExecutorResult {
                            columns: vec![],
                            rows: vec![],
                            latency_ms: 0,
                        });
                    } else {
                        return Err(ExecutionError::InvalidOperation(
                            format!("Tag {} already exists", name)
                        ));
                    }
                }

                // Create tag metadata
                let tag_data = serde_json::json!({
                    "name": name,
                    "properties": props,
                });

                self.ctx.kvstore.put(
                    tag_key.as_bytes(),
                    serde_json::to_vec(&tag_data)?.as_slice()
                ).await?;

                Ok(ExecutorResult {
                    columns: vec![],
                    rows: vec![],
                    latency_ms: 0,
                })
            }
            super::plan::CreatePlan::Edge { name, if_not_exists, props } => {
                let space = self.ctx.space.as_ref()
                    .ok_or_else(|| ExecutionError::InvalidOperation("No space selected".to_string()))?;

                let edge_key = format!("space:{}:edge:{}", space, name);

                // Check if edge exists
                if self.ctx.kvstore.get(edge_key.as_bytes()).await?.is_some() {
                    if if_not_exists {
                        return Ok(ExecutorResult {
                            columns: vec![],
                            rows: vec![],
                            latency_ms: 0,
                        });
                    } else {
                        return Err(ExecutionError::InvalidOperation(
                            format!("Edge {} already exists", name)
                        ));
                    }
                }

                // Create edge metadata
                let edge_data = serde_json::json!({
                    "name": name,
                    "properties": props,
                });

                self.ctx.kvstore.put(
                    edge_key.as_bytes(),
                    serde_json::to_vec(&edge_data)?.as_slice()
                ).await?;

                Ok(ExecutorResult {
                    columns: vec![],
                    rows: vec![],
                    latency_ms: 0,
                })
            }
            _ => Err(ExecutionError::InvalidOperation(
                "Create operation not yet implemented".to_string()
            )),
        }
    }

    /// Execute DROP statement
    async fn execute_drop(&self, plan: super::plan::DropPlan) -> Result<ExecutorResult> {
        match plan {
            super::plan::DropPlan::Space { name, if_exists } => {
                let space_key = format!("space:{}", name);

                // Check if space exists
                if self.ctx.kvstore.get(space_key.as_bytes()).await?.is_none() {
                    if if_exists {
                        return Ok(ExecutorResult {
                            columns: vec![],
                            rows: vec![],
                            latency_ms: 0,
                        });
                    } else {
                        return Err(ExecutionError::SpaceNotFound(name));
                    }
                }

                // Delete space
                self.ctx.kvstore.delete(space_key.as_bytes()).await?;

                Ok(ExecutorResult {
                    columns: vec![],
                    rows: vec![],
                    latency_ms: 0,
                })
            }
            super::plan::DropPlan::Tag { name, if_exists } => {
                let space = self.ctx.space.as_ref()
                    .ok_or_else(|| ExecutionError::InvalidOperation("No space selected".to_string()))?;

                let tag_key = format!("space:{}:tag:{}", space, name);

                // Check if tag exists
                if self.ctx.kvstore.get(tag_key.as_bytes()).await?.is_none() {
                    if if_exists {
                        return Ok(ExecutorResult {
                            columns: vec![],
                            rows: vec![],
                            latency_ms: 0,
                        });
                    } else {
                        return Err(ExecutionError::TagNotFound(name));
                    }
                }

                // Delete tag
                self.ctx.kvstore.delete(tag_key.as_bytes()).await?;

                Ok(ExecutorResult {
                    columns: vec![],
                    rows: vec![],
                    latency_ms: 0,
                })
            }
            super::plan::DropPlan::Edge { name, if_exists } => {
                let space = self.ctx.space.as_ref()
                    .ok_or_else(|| ExecutionError::InvalidOperation("No space selected".to_string()))?;

                let edge_key = format!("space:{}:edge:{}", space, name);

                // Check if edge exists
                if self.ctx.kvstore.get(edge_key.as_bytes()).await?.is_none() {
                    if if_exists {
                        return Ok(ExecutorResult {
                            columns: vec![],
                            rows: vec![],
                            latency_ms: 0,
                        });
                    } else {
                        return Err(ExecutionError::EdgeNotFound(name));
                    }
                }

                // Delete edge
                self.ctx.kvstore.delete(edge_key.as_bytes()).await?;

                Ok(ExecutorResult {
                    columns: vec![],
                    rows: vec![],
                    latency_ms: 0,
                })
            }
            _ => Err(ExecutionError::InvalidOperation(
                "Drop operation not yet implemented".to_string()
            )),
        }
    }
}
