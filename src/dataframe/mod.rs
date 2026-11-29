//! Core tabular cell representation with compact `Arc<str>` interning
//! and fast 64-bit row/cell hashing for low-RAM duplicate & unique tracking.

pub mod filter;
pub mod parse;
pub mod query;
pub mod types;

pub use parse::{clean_headers, infer_column_type, is_null_token, parse_cell, parse_cell_interned};
pub use types::{
    ColumnMeta, DataFrame, DatasetMeta, FilterCondition, QueryRequest, QueryResponse,
};

use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColumnType {
    Integer,
    Float,
    Boolean,
    Date,
    Text,
}

impl fmt::Display for ColumnType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ColumnType::Integer => write!(f, "Int"),
            ColumnType::Float => write!(f, "Float"),
            ColumnType::Boolean => write!(f, "Bool"),
            ColumnType::Date => write!(f, "Date"),
            ColumnType::Text => write!(f, "Text"),
        }
    }
}

/// Compact 24-byte cell value; repeated categorical text shares one `Arc<str>` allocation.
#[derive(Debug, Clone, PartialEq)]
pub enum CellValue {
    Null,
    Int(i64),
    Float(f64),
    Bool(bool),
    Text(Arc<str>),
}

/// Per-column string interner capped at 4,096 unique strings to avoid bloating high-cardinality columns.
pub struct StringInterner {
    map: HashMap<Arc<str>, ()>,
    capped: bool,
}

impl StringInterner {
    pub fn new() -> Self {
        Self {
            map: HashMap::new(),
            capped: false,
        }
    }

    pub fn intern(&mut self, s: &str) -> Arc<str> {
        if self.capped {
            return Arc::from(s);
        }
        if let Some((existing, _)) = self.map.get_key_value(s) {
            return Arc::clone(existing);
        }
        let arc: Arc<str> = Arc::from(s);
        if self.map.len() < 4096 {
            self.map.insert(Arc::clone(&arc), ());
        } else {
            self.capped = true;
            self.map.clear();
            self.map.shrink_to_fit();
        }
        arc
    }
}

impl CellValue {
    pub fn is_null(&self) -> bool {
        matches!(self, CellValue::Null)
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            CellValue::Int(v) => Some(*v as f64),
            CellValue::Float(v) => (!v.is_nan() && !v.is_infinite()).then_some(*v),
            CellValue::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
            CellValue::Text(s) => s.trim().replace(',', "").parse::<f64>().ok(),
            CellValue::Null => None,
        }
    }

    pub fn to_display_string(&self) -> String {
        match self {
            CellValue::Null => String::new(),
            CellValue::Int(v) => v.to_string(),
            CellValue::Float(v) => {
                if v.fract() == 0.0 && v.abs() < 1e15 {
                    format!("{:.1}", v)
                } else {
                    format!("{:.4}", v)
                        .trim_end_matches('0')
                        .trim_end_matches('.')
                        .to_string()
                }
            }
            CellValue::Bool(b) => b.to_string(),
            CellValue::Text(s) => s.to_string(),
        }
    }

    pub fn cmp_value(&self, other: &Self) -> Ordering {
        match (self, other) {
            (CellValue::Null, CellValue::Null) => Ordering::Equal,
            (CellValue::Null, _) => Ordering::Greater,
            (_, CellValue::Null) => Ordering::Less,
            (CellValue::Int(a), CellValue::Int(b)) => a.cmp(b),
            (CellValue::Float(a), CellValue::Float(b)) => {
                a.partial_cmp(b).unwrap_or(Ordering::Equal)
            }
            (CellValue::Int(a), CellValue::Float(b)) => {
                (*a as f64).partial_cmp(b).unwrap_or(Ordering::Equal)
            }
            (CellValue::Float(a), CellValue::Int(b)) => {
                a.partial_cmp(&(*b as f64)).unwrap_or(Ordering::Equal)
            }
            (CellValue::Bool(a), CellValue::Bool(b)) => a.cmp(b),
            (a, b) => a
                .to_display_string()
                .to_lowercase()
                .cmp(&b.to_display_string().to_lowercase()),
        }
    }
}

pub fn hash_cell(cell: &CellValue) -> u64 {
    let mut h = DefaultHasher::new();
    match cell {
        CellValue::Null => 0u8.hash(&mut h),
        CellValue::Int(v) => {
            1u8.hash(&mut h);
            v.hash(&mut h);
        }
        CellValue::Float(v) => {
            2u8.hash(&mut h);
            v.to_bits().hash(&mut h);
        }
        CellValue::Bool(b) => {
            3u8.hash(&mut h);
            b.hash(&mut h);
        }
        CellValue::Text(s) => {
            4u8.hash(&mut h);
            s.hash(&mut h);
        }
    }
    h.finish()
}

pub fn hash_row(row: &[CellValue]) -> u64 {
    let mut h = DefaultHasher::new();
    for cell in row {
        hash_cell(cell).hash(&mut h);
    }
    h.finish()
}
