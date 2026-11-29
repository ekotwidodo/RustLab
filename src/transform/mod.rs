//! Data cleaning & column transformation dispatcher (drop_duplicates, drop_nulls, rename, drop).

pub mod engineering;
pub mod merge;
mod ops;

pub use engineering::{run_engineering_op, EngineeringRequest};
pub use merge::{merge_dataframes, MergeRequest};

use crate::dataframe::{hash_row, DataFrame};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransformRequest {
    pub action: String, // drop_duplicates, drop_nulls, fill_nulls, add_column, cast_column, rename_column, drop_column
    pub column: Option<String>,
    #[serde(default)]
    pub columns: Option<Vec<String>>, // batch target columns (e.g. multi-variable cast_column)
    pub new_name: Option<String>,
    pub strategy: Option<String>, // mean, median, mode, zero, custom, ffill
    pub value: Option<String>,
    pub expression: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransformResult {
    pub message: String,
    pub rows_before: usize,
    pub rows_after: usize,
    pub cols_before: usize,
    pub cols_after: usize,
}

pub fn apply_transform(df: &DataFrame, req: &TransformRequest) -> Result<(DataFrame, TransformResult), String> {
    let (rows_before, cols_before) = (df.rows.len(), df.headers.len());
    let mut next = df.clone();

    let message = match req.action.as_str() {
        "drop_duplicates" => {
            let mut seen: HashSet<u64> = HashSet::with_capacity(next.rows.len().min(262_144));
            next.rows.retain(|row| seen.insert(hash_row(row)));
            format!("Removed {} duplicate row(s).", rows_before.saturating_sub(next.rows.len()))
        }
        "drop_nulls" => {
            if let Some(ref col) = req.column.as_ref().filter(|s| !s.is_empty() && *s != "__ALL__") {
                let idx = next.col_index(col).ok_or_else(|| format!("Column '{}' not found.", col))?;
                next.rows.retain(|row| !row[idx].is_null());
            } else {
                next.rows.retain(|row| row.iter().all(|c| !c.is_null()));
            }
            format!("Dropped {} row(s) containing null values.", rows_before.saturating_sub(next.rows.len()))
        }
        "fill_nulls" => ops::fill_nulls_op(&mut next, req)?,
        "add_column" => ops::add_column_op(&mut next, req)?,
        "cast_column" => ops::cast_column_op(&mut next, req)?,
        "rename_column" => {
            let col = req.column.as_deref().ok_or_else(|| "Select a column to rename.".to_string())?;
            let new_name = req.new_name.as_deref().map(|s| s.trim()).filter(|s| !s.is_empty())
                .ok_or_else(|| "Provide a new column name.".to_string())?;
            let idx = next.col_index(col).ok_or_else(|| format!("Column '{}' not found.", col))?;
            if next.col_index(new_name).is_some() {
                return Err(format!("Column '{}' already exists.", new_name));
            }
            next.headers[idx] = new_name.to_string();
            format!("Renamed '{}' to '{}'.", col, new_name)
        }
        "drop_column" => {
            let col = req.column.as_deref().ok_or_else(|| "Select a column to drop.".to_string())?;
            let idx = next.col_index(col).ok_or_else(|| format!("Column '{}' not found.", col))?;
            if next.headers.len() <= 1 {
                return Err("Cannot drop the last remaining column.".to_string());
            }
            next.headers.remove(idx);
            next.dtypes.remove(idx);
            for row in &mut next.rows { row.remove(idx); }
            format!("Dropped column '{}'.", col)
        }
        other => return Err(format!("Unknown transform action '{}'.", other)),
    };

    let res = TransformResult {
        message,
        rows_before,
        rows_after: next.rows.len(),
        cols_before,
        cols_after: next.headers.len(),
    };
    Ok((next, res))
}
