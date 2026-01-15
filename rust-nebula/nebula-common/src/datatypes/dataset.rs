// Copyright (c) 2024 NebulaGraph Rust Port
//
// This source code is licensed under Apache 2.0 License.

use crate::datatypes::value::Value;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DataSet {
    pub column_names: Vec<String>,
    pub rows: Vec<Vec<Value>>,
}

impl DataSet {
    pub fn new(column_names: Vec<String>) -> Self {
        DataSet {
            column_names,
            rows: Vec::new(),
        }
    }

    pub fn with_rows(column_names: Vec<String>, rows: Vec<Vec<Value>>) -> Self {
        DataSet {
            column_names,
            rows,
        }
    }

    pub fn add_row(&mut self, row: Vec<Value>) {
        self.rows.push(row);
    }

    pub fn row_count(&self) -> usize {
        self.rows.len()
    }

    pub fn col_count(&self) -> usize {
        self.column_names.len()
    }

    pub fn to_string(&self) -> String {
        let mut result = format!("Columns: {:?}\n", self.column_names);
        for row in &self.rows {
            let row_str: Vec<String> = row.iter().map(|v| v.to_string()).collect();
            result.push_str(&format!("{}\n", row_str.join(", ")));
        }
        result
    }
}
