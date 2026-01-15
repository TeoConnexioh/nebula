// Copyright (c) 2024 NebulaGraph Rust Port
//
// This source code is licensed under Apache 2.0 License.

//! Abstract Syntax Tree for nGQL

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Statement type
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Statement {
    Show(ShowStatement),
    Use(UseStatement),
    Create(CreateStatement),
    Drop(DropStatement),
    Insert(InsertStatement),
    Update(UpdateStatement),
    Delete(DeleteStatement),
    Fetch(FetchStatement),
    Find(FindStatement),
    Match(MatchStatement),
    Go(GoStatement),
    Lookup(LookupStatement),
}

/// SHOW statements
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ShowStatement {
    Spaces,
    Tags,
    Edges,
    TagIndexes,
    EdgeIndexes,
    Users,
    Roles,
}

/// USE statement
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UseStatement {
    pub space: String,
}

/// CREATE statements
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CreateStatement {
    Space(CreateSpaceStatement),
    Tag(CreateTagStatement),
    Edge(CreateEdgeStatement),
    TagIndex(CreateTagIndexStatement),
    EdgeIndex(CreateEdgeIndexStatement),
    User(CreateUserStatement),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreateSpaceStatement {
    pub if_not_exists: bool,
    pub name: String,
    pub partition_num: Option<u32>,
    pub replica_factor: Option<u32>,
    pub vid_type: Option<VidType>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum VidType {
    Int64,
    FixedString(usize),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreateTagStatement {
    pub if_not_exists: bool,
    pub name: String,
    pub props: Vec<PropertySpec>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreateEdgeStatement {
    pub if_not_exists: bool,
    pub name: String,
    pub props: Vec<PropertySpec>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PropertySpec {
    pub name: String,
    pub data_type: DataType,
    pub nullable: bool,
    pub default: Option<Expression>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DataType {
    Bool,
    Int8,
    Int16,
    Int32,
    Int64,
    Float,
    Double,
    String,
    FixedString(usize),
    Timestamp,
    Date,
    Time,
    DateTime,
    Geography,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Expression {
    Literal(Literal),
    Identifier(String),
    BinaryOp {
        op: BinaryOperator,
        left: Box<Expression>,
        right: Box<Expression>,
    },
    UnaryOp {
        op: UnaryOperator,
        operand: Box<Expression>,
    },
    FunctionCall {
        name: String,
        args: Vec<Expression>,
    },
    List(Vec<Expression>),
    Map(HashMap<String, Expression>),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Literal {
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    Null,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum BinaryOperator {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Eq,
    Neq,
    Lt,
    Lte,
    Gt,
    Gte,
    And,
    Or,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum UnaryOperator {
    Neg,
    Not,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreateTagIndexStatement {
    pub if_not_exists: bool,
    pub index_name: String,
    pub tag_name: String,
    pub props: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreateEdgeIndexStatement {
    pub if_not_exists: bool,
    pub index_name: String,
    pub edge_name: String,
    pub props: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreateUserStatement {
    pub if_not_exists: bool,
    pub username: String,
    pub password: String,
}

/// DROP statements
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DropStatement {
    Space(DropSpaceStatement),
    Tag(DropTagStatement),
    Edge(DropEdgeStatement),
    TagIndex(DropTagIndexStatement),
    EdgeIndex(DropEdgeIndexStatement),
    User(DropUserStatement),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DropSpaceStatement {
    pub if_exists: bool,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DropTagStatement {
    pub if_exists: bool,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DropEdgeStatement {
    pub if_exists: bool,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DropTagIndexStatement {
    pub if_exists: bool,
    pub index_name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DropEdgeIndexStatement {
    pub if_exists: bool,
    pub index_name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DropUserStatement {
    pub if_exists: bool,
    pub username: String,
}

/// INSERT statement
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InsertStatement {
    pub insert_type: InsertType,
    pub space: Option<String>,
    pub vertices: Vec<VertexInsertSpec>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum InsertType {
    Vertex,
    Edge,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VertexInsertSpec {
    pub vid: Expression,
    pub tags: Vec<TagInsertSpec>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TagInsertSpec {
    pub name: String,
    pub props: HashMap<String, Expression>,
}

/// UPDATE statement
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UpdateStatement {
    pub update_type: UpdateType,
    pub space: Option<String>,
    pub vid: Expression,
    pub tag_name: Option<String>,
    pub edge_name: Option<String>,
    pub updates: HashMap<String, Expression>,
    pub conditions: Option<Expression>,
    pub yield_clause: Option<YieldClause>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum UpdateType {
    Vertex,
    Edge,
}

/// DELETE statement
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeleteStatement {
    pub delete_type: DeleteType,
    pub space: Option<String>,
    pub vids: Vec<Expression>,
    pub conditions: Option<Expression>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DeleteType {
    Vertex,
    Edge,
}

/// FETCH statement
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FetchStatement {
    pub fetch_type: FetchType,
    pub space: Option<String>,
    pub vids: Vec<Expression>,
    pub tags: Vec<String>,
    pub yield_clause: Option<YieldClause>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum FetchType {
    Vertex,
    Edge,
    EdgeProp,
}

/// FIND statement
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FindStatement {
    pub find_type: FindType,
    pub where_clause: Option<Expression>,
    pub yield_clause: Option<YieldClause>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum FindType {
    Path,
    ShortestPath,
}

/// MATCH statement (Cypher-like)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatchStatement {
    pub pattern: Pattern,
    pub where_clause: Option<Expression>,
    pub return_clause: Option<ReturnClause>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Pattern {
    Path(PathPattern),
    Multiple(Vec<Pattern>),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PathPattern {
    pub start: NodePattern,
    pub edges: Vec<EdgePattern>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NodePattern {
    pub variable: Option<String>,
    pub labels: Vec<String>,
    pub props: HashMap<String, Expression>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EdgePattern {
    pub variable: Option<String>,
    pub edge_types: Vec<String>,
    pub direction: EdgeDirection,
    pub props: HashMap<String, Expression>,
    pub range: Option<(u64, u64)>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EdgeDirection {
    Outgoing,
    Incoming,
    Undirected,
}

/// GO statement (graph traversal)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GoStatement {
    pub from_clause: FromClause,
    pub over_edges: Vec<String>,
    pub to_clause: ToClause,
    pub where_clause: Option<Expression>,
    pub yield_clause: YieldClause,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FromClause {
    pub vids: Vec<Expression>,
    pub src: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToClause {
    pub variable: String,
    pub steps: StepClause,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum StepClause {
    Exactly(u32),
    Range(u32, u32),
    Upto(u32),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct YieldClause {
    pub columns: Vec<YieldColumn>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct YieldColumn {
    pub expression: Expression,
    pub alias: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReturnClause {
    pub columns: Vec<YieldColumn>,
}

/// LOOKUP statement
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LookupStatement {
    pub lookup_type: LookupType,
    pub where_clause: Option<Expression>,
    pub yield_clause: YieldClause,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum LookupType {
    Tag(String),
    Edge(String),
}
