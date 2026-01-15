// Copyright (c) 2024 NebulaGraph Rust Port
//
// This source code is licensed under Apache 2.0 License.

//! Execution plan for nGQL queries

use nebula_parser::Statement;
use crate::error::Result;

/// Execution plan for a query
pub enum ExecutionPlan {
    /// Show spaces, tags, edges, users
    Show(ShowPlan),

    /// Use a specific space
    Use(UsePlan),

    /// Create space, tag, edge, index, user
    Create(CreatePlan),

    /// Drop space, tag, edge, index, user
    Drop(DropPlan),

    /// Insert vertices or edges
    Insert(InsertPlan),

    /// Update vertices or edges
    Update(UpdatePlan),

    /// Delete vertices or edges
    Delete(DeletePlan),

    /// Fetch vertex or edge data
    Fetch(FetchPlan),

    /// Find paths
    Find(FindPlan),

    /// Match pattern (Cypher-style)
    Match(MatchPlan),

    /// GO traversal
    Go(GoPlan),

    /// LOOKUP query
    Lookup(LookupPlan),
}

pub enum ShowPlan {
    Spaces,
    Tags,
    Edges,
    Users,
}

pub struct UsePlan {
    pub space: String,
}

pub enum CreatePlan {
    Space { name: String, if_not_exists: bool },
    Tag { name: String, if_not_exists: bool, props: Vec<PropertyDef> },
    Edge { name: String, if_not_exists: bool, props: Vec<PropertyDef> },
    TagIndex { name: String, tag_name: String, props: Vec<String> },
    EdgeIndex { name: String, edge_name: String, props: Vec<String> },
    User { name: String, if_not_exists: bool, password: String },
}

pub enum DropPlan {
    Space { name: String, if_exists: bool },
    Tag { name: String, if_exists: bool },
    Edge { name: String, if_exists: bool },
    TagIndex { name: String, if_exists: bool },
    EdgeIndex { name: String, if_exists: bool },
    User { name: String, if_exists: bool },
}

pub enum InsertPlan {
    Vertex { space: String, vertices: Vec<VertexInsert> },
    Edge { space: String, edges: Vec<EdgeInsert> },
}

pub struct VertexInsert {
    pub vid: i64,
    pub tags: Vec<TagData>,
}

pub struct TagData {
    pub name: String,
    pub props: std::collections::HashMap<String, nebula_common::Value>,
}

pub struct EdgeInsert {
    pub src: i64,
    pub dst: i64,
    pub edge_type: i32,
    pub ranking: i64,
    pub props: std::collections::HashMap<String, nebula_common::Value>,
}

pub struct UpdatePlan {
    pub space: String,
    pub vid: i64,
    pub tag_name: Option<String>,
    pub updates: std::collections::HashMap<String, nebula_common::Value>,
    pub conditions: Option<String>,
    pub yield_clause: Option<String>,
}

pub struct DeletePlan {
    pub space: String,
    pub vids: Vec<i64>,
    pub conditions: Option<String>,
}

pub struct FetchPlan {
    pub space: String,
    pub vids: Vec<i64>,
    pub tags: Vec<String>,
    pub yield_clause: Option<String>,
}

pub struct FindPlan {
    pub where_clause: Option<String>,
    pub yield_clause: Option<String>,
}

pub struct MatchPlan {
    pub pattern: String,
    pub where_clause: Option<String>,
    pub return_clause: Option<String>,
}

pub struct GoPlan {
    pub from_clause: FromClause,
    pub over_edges: Vec<String>,
    pub to_clause: ToClause,
    pub where_clause: Option<String>,
    pub yield_clause: YieldClause,
}

pub struct FromClause {
    pub vids: Vec<i64>,
    pub src: Option<String>,
}

pub struct ToClause {
    pub variable: String,
    pub steps: StepClause,
}

pub enum StepClause {
    Exactly(usize),
    Range(usize, usize),
}

pub struct YieldClause {
    pub columns: Vec<String>,
}

pub struct LookupPlan {
    pub lookup_type: LookupType,
    pub where_clause: Option<String>,
    pub yield_clause: YieldClause,
}

pub enum LookupType {
    Tag(String),
    Edge(String),
}

pub struct PropertyDef {
    pub name: String,
    pub data_type: nebula_parser::ast::DataType,
    pub nullable: bool,
}

/// Build execution plan from parsed statement
pub struct ExecutionPlanBuilder;

impl ExecutionPlanBuilder {
    pub fn build(stmt: Statement) -> Result<ExecutionPlan> {
        match stmt {
            Statement::Show(show) => Ok(ExecutionPlan::Show(match show {
                nebula_parser::ast::ShowStatement::Spaces => ShowPlan::Spaces,
                nebula_parser::ast::ShowStatement::Tags => ShowPlan::Tags,
                nebula_parser::ast::ShowStatement::Edges => ShowPlan::Edges,
                nebula_parser::ast::ShowStatement::Users => ShowPlan::Users,
            })),
            Statement::Use(use_stmt) => Ok(ExecutionPlan::Use(UsePlan {
                space: use_stmt.space,
            })),
            Statement::Create(create) => Ok(ExecutionPlan::Create(match create {
                nebula_parser::ast::CreateStatement::Space(space) => CreatePlan::Space {
                    name: space.name,
                    if_not_exists: space.if_not_exists,
                },
                nebula_parser::ast::CreateStatement::Tag(tag) => CreatePlan::Tag {
                    name: tag.name,
                    if_not_exists: tag.if_not_exists,
                    props: tag.props.into_iter().map(|p| PropertyDef {
                        name: p.name,
                        data_type: p.data_type,
                        nullable: p.nullable,
                    }).collect(),
                },
                nebula_parser::ast::CreateStatement::Edge(edge) => CreatePlan::Edge {
                    name: edge.name,
                    if_not_exists: edge.if_not_exists,
                    props: edge.props.into_iter().map(|p| PropertyDef {
                        name: p.name,
                        data_type: p.data_type,
                        nullable: p.nullable,
                    }).collect(),
                },
                _ => return Err(crate::error::ExecutionError::InvalidOperation(
                    "Create operation not yet implemented".to_string()
                )),
            })),
            Statement::Drop(drop) => Ok(ExecutionPlan::Drop(match drop {
                nebula_parser::ast::DropStatement::Space(space) => DropPlan::Space {
                    name: space.name,
                    if_exists: space.if_exists,
                },
                nebula_parser::ast::DropStatement::Tag(tag) => DropPlan::Tag {
                    name: tag.name,
                    if_exists: tag.if_exists,
                },
                nebula_parser::ast::DropStatement::Edge(edge) => DropPlan::Edge {
                    name: edge.name,
                    if_exists: edge.if_exists,
                },
                _ => return Err(crate::error::ExecutionError::InvalidOperation(
                    "Drop operation not yet implemented".to_string()
                )),
            })),
            _ => Err(crate::error::ExecutionError::InvalidOperation(
                "Statement type not yet implemented".to_string()
            )),
        }
    }
}
