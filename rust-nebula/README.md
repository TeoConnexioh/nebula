# NebulaGraph Rust Port

A distributed, scalable graph database in Rust - port of the C++ NebulaGraph project.

## Overview

This is a Rust implementation of [NebulaGraph](https://github.com/vesoft-inc/nebula), a distributed, fast open-source graph database. This port aims to provide:

- Memory safety without garbage collection
- fearless concurrency
- zero-cost abstractions
- modern async/await with Tokio

## Architecture

The project is organized into several crates:

- **nebula-common**: Core data types (Value, Vertex, Edge, DataSet)
- **nebula-kvstore**: KV storage layer with RocksDB and Raft consensus
- **nebula-codec**: Row encoding/decoding (Version 2 compatible)
- **nebula-storage**: Storage service for vertices and edges
- **nebula-meta**: Metadata management (spaces, schemas, indexes)
- **nebula-parser**: nGQL (NebulaGraph Query Language) parser
- **nebula-graph**: Query execution engine
- **nebula-client**: Client library for connecting to NebulaGraph

## Building

```bash
# Build all crates
cargo build

# Build with optimizations
cargo build --release

# Run example
cargo run --example basic_usage
```

## Usage

### Creating Data Structures

```rust
use nebula_common::{datatypes::{Value, Vertex, Tag}, types::EdgeRanking};
use std::collections::HashMap;

// Create a vertex
let mut vertex = Vertex::new(Value::Int(1001));

// Add tags with properties
let mut props = HashMap::new();
props.insert("name".to_string(), Value::String("Alice".to_string()));
props.insert("age".to_string(), Value::Int(25));
vertex.add_tag(Tag::with_props("player".to_string(), props));
```

### Parsing nGQL Queries

```rust
use nebula_parser::parse;

let result = parse("CREATE TAG player(name string, age int64)")?;
// Returns Statement::Create(CreateStatement::Tag(...))
```

### Using the Graph Service

```rust
use nebula_graph::service::GraphService;

let service = GraphService::new();
let session_id = service.authenticate("user".to_string(), "pass".to_string()).await?;
let result = service.execute(session_id, "SHOW SPACES".to_string()).await?;
```

## nGQL Support

### DDL (Data Definition Language)
- `CREATE SPACE` / `DROP SPACE`
- `CREATE TAG` / `DROP TAG`
- `CREATE EDGE` / `DROP EDGE`
- `CREATE TAG INDEX` / `DROP TAG INDEX`
- `CREATE EDGE INDEX` / `DROP EDGE INDEX`

### DML (Data Manipulation Language)
- `INSERT VERTEX` / `INSERT EDGE`
- `UPDATE VERTEX` / `UPDATE EDGE`
- `DELETE VERTEX` / `DELETE EDGE`

### DQL (Data Query Language)
- `MATCH` (Cypher-like pattern matching)
- `GO` (graph traversal)
- `FETCH` (retrieve vertices/edges)
- `LOOKUP` (index-based queries)
- `FIND PATH` (shortest path)

## Status

This is an active development project. Currently implemented:

- ✅ Core data structures
- ✅ KV storage with RocksDB
- ✅ Raft consensus (openraft)
- ✅ Row codec (V2 compatible)
- ✅ nGQL lexer and parser
- ✅ Meta service framework
- ✅ Storage service framework
- ✅ Graph service framework

### TODO

- Complete query execution engine
- Implement Cypher-like MATCH execution
- Add comprehensive tests
- Performance benchmarking
- gRPC/HTTP server endpoints
- Full transaction support
- Authentication and authorization

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## License

This project is licensed under Apache 2.0 License, same as the original NebulaGraph project.

## Acknowledgments

This is a port of the excellent [NebulaGraph](https://github.com/vesoft-inc/nebula) project by vesoft inc.
