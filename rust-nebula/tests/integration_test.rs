// Copyright (c) 2024 NebulaGraph Rust Port
//
// This source code is licensed under Apache 2.0 License.

//! Integration test for NebulaGraph Rust

use nebula_common::{Value, Vertex, Edge, datatypes::vertex::Tag};
use nebula_parser::parse;
use std::collections::HashMap;

#[test]
fn test_graph_data_workflow() {
    // Create a simple social graph
    let alice = Vertex::new(Value::Int(1));
    let bob = Vertex::new(Value::Int(2));
    let charlie = Vertex::new(Value::Int(3));

    // Add properties to Alice
    let mut alice_props = HashMap::new();
    alice_props.insert("name".to_string(), Value::String("Alice".to_string()));
    alice_props.insert("age".to_string(), Value::Int(25));
    let mut alice_vertex = Vertex::new(Value::Int(1));
    alice_vertex.add_tag(Tag::with_props("person".to_string(), alice_props));

    // Create follows relationships
    let follows1 = Edge::new(Value::Int(1), Value::Int(2), 1, "follows", 0);
    let follows2 = Edge::new(Value::Int(2), Value::Int(3), 1, "follows", 0);

    assert_eq!(alice_vertex.vid, Value::Int(1));
    assert!(alice_vertex.contains("name"));
    assert_eq!(follows1.src, Value::Int(1));
    assert_eq!(follows1.dst, Value::Int(2));
}

#[test]
fn test_parse_basic_queries() {
    let queries = vec![
        "SHOW SPACES",
        "USE my_space",
        "CREATE SPACE test_space",
        "DROP SPACE test_space",
    ];

    for query in queries {
        assert!(parse(query).is_ok(), "Query should parse: {}", query);
    }
}

#[test]
fn test_value_operations() {
    let v1: Value = 42.into();
    let v2: Value = 10.into();

    // Test type checking
    assert!(v1.is_numeric());
    assert!(v1.is_int());
    assert!(!v1.is_str());

    // Test conversions
    let s: Value = "hello".into();
    assert!(s.is_str());

    let b: Value = true.into();
    assert!(b.is_bool());
}

#[test]
fn test_complex_vertex() {
    let mut vertex = Vertex::new(Value::Int(100));

    // Add multiple tags
    let mut player_props = HashMap::new();
    player_props.insert("name".to_string(), Value::String("Mario".to_string()));
    player_props.insert("score".to_string(), Value::Int(1000));

    let mut game_props = HashMap::new();
    game_props.insert("level".to_string(), Value::Int(5));

    vertex.add_tag(Tag::with_props("player".to_string(), player_props));
    vertex.add_tag(Tag::with_props("game".to_string(), game_props));

    assert_eq!(vertex.tags.len(), 2);
    assert!(vertex.value("name").is_some());
    assert!(vertex.value("score").is_some());
}

#[test]
fn test_edge_with_properties() {
    let mut props = HashMap::new();
    props.insert("weight".to_string(), Value::Float(0.85));
    props.insert("since".to_string(), Value::Int(2020));

    let edge = Edge::with_props(
        Value::Int(1),
        Value::Int(2),
        1,
        "knows",
        100,
        props,
    );

    assert!(edge.contains("weight"));
    assert!(edge.contains("since"));
    assert_eq!(edge.ranking, 100);
}
