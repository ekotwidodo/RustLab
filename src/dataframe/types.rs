//! Core DataFrame schema and query DTO structs.

use super::{CellValue, ColumnType};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColumnMeta {
    pub index: usize,
    pub name: String,
    pub dtype: ColumnType,
    pub non_null_count: usize,
    pub null_count: usize,
    pub unique_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatasetMeta {
    pub source_name: String,
    pub source_path: Option<String>,
    pub file_format: String,
    pub file_size_bytes: u64,
    pub is_truncated: bool,
    pub row_limit_applied: Option<usize>,
    pub sheet_names: Vec<String>,
    pub active_sheet: Option<String>,
    pub has_header: bool,
    pub detected_delimiter: Option<String>,
    pub row_count: usize,
    pub col_count: usize,
    pub columns: Vec<ColumnMeta>,
    pub can_undo: bool,
    pub is_modified: bool,
}

#[derive(Debug, Clone)]
pub struct DataFrame {
    pub source_name: String,
    pub source_path: Option<String>,
    pub file_format: String,
    pub file_size_bytes: u64,
    pub is_truncated: bool,
    pub row_limit_applied: Option<usize>,
    pub sheet_names: Vec<String>,
    pub active_sheet: Option<String>,
    pub has_header: bool,
    pub detected_delimiter: Option<char>,
    pub headers: Vec<String>,
    pub dtypes: Vec<ColumnType>,
    pub rows: Vec<Vec<CellValue>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilterCondition {
    pub column: String,
    pub operator: String,
    pub value: String,
    pub value2: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryRequest {
    pub search: Option<String>,
    pub filters: Vec<FilterCondition>,
    pub filter_logic: Option<String>,
    pub sort_col: Option<String>,
    pub sort_dir: Option<String>,
    pub page: usize,
    pub page_size: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryResponse {
    pub total_rows: usize,
    pub filtered_rows: usize,
    pub page: usize,
    pub page_size: usize,
    pub headers: Vec<String>,
    pub dtypes: Vec<ColumnType>,
    pub rows: Vec<Vec<String>>,
    pub row_numbers: Vec<usize>,
}
