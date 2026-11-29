//! Multi-dataset Merge / Join (Inner, Left, Outer) and Append (Union) operations.

use crate::dataframe::{CellValue, ColumnType, DataFrame};
use crate::transform::TransformResult;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MergeRequest {
    pub mode: String,              // "inner" | "left" | "outer" | "append"
    pub right_path: String,
    pub left_key: Option<String>,
    pub right_key: Option<String>,
}

/// Merge (`inner`, `left`, `outer`) or stack (`append`) `right` onto `left`.
pub fn merge_dataframes(left: &DataFrame, right: &DataFrame, req: &MergeRequest) -> Result<(DataFrame, TransformResult), String> {
    let (rows_before, cols_before) = (left.rows.len(), left.headers.len());
    let (next, msg) = if req.mode.eq_ignore_ascii_case("append") {
        append_frames(left, right)
    } else {
        join_frames(left, right, req)?
    };
    let res = TransformResult {
        message: msg,
        rows_before,
        rows_after: next.rows.len(),
        cols_before,
        cols_after: next.headers.len(),
    };
    Ok((next, res))
}

fn append_frames(left: &DataFrame, right: &DataFrame) -> (DataFrame, String) {
    let mut headers = left.headers.clone();
    let mut dtypes = left.dtypes.clone();
    let mut right_map: Vec<usize> = Vec::with_capacity(right.headers.len());

    for (ri, rh) in right.headers.iter().enumerate() {
        if let Some(li) = headers.iter().position(|h| h == rh) {
            right_map.push(li);
            if dtypes[li] != right.dtypes[ri] { dtypes[li] = ColumnType::Text; }
        } else {
            right_map.push(headers.len());
            headers.push(rh.clone());
            dtypes.push(right.dtypes[ri]);
        }
    }

    let total_cols = headers.len();
    let mut rows: Vec<Vec<CellValue>> = Vec::with_capacity(left.rows.len() + right.rows.len());
    for lrow in &left.rows {
        let mut r = lrow.clone();
        r.resize(total_cols, CellValue::Null);
        rows.push(r);
    }
    for rrow in &right.rows {
        let mut r = vec![CellValue::Null; total_cols];
        for (ri, &target_i) in right_map.iter().enumerate() {
            if let Some(cell) = rrow.get(ri) { r[target_i] = cell.clone(); }
        }
        rows.push(r);
    }

    let mut next = left.clone();
    next.headers = headers;
    next.dtypes = dtypes;
    next.rows = rows;
    let msg = format!("Append selesai: +{} baris dari '{}' (total {} baris).", right.rows.len(), right.source_name, next.rows.len());
    (next, msg)
}

fn join_frames(left: &DataFrame, right: &DataFrame, req: &MergeRequest) -> Result<(DataFrame, String), String> {
    let lk_name = req.left_key.as_deref().filter(|s| !s.is_empty())
        .ok_or_else(|| "Pilih kolom kunci (Left Key) dari dataset aktif.".to_string())?;
    let rk_name = req.right_key.as_deref().filter(|s| !s.is_empty())
        .ok_or_else(|| "Pilih kolom kunci (Right Key) dari file kedua.".to_string())?;
    let l_idx = left.col_index(lk_name).ok_or_else(|| format!("Kolom '{}' tidak ditemukan di dataset aktif.", lk_name))?;
    let r_idx = right.col_index(rk_name).ok_or_else(|| format!("Kolom '{}' tidak ditemukan di file kedua.", rk_name))?;

    let mode = req.mode.to_ascii_lowercase();
    if !matches!(mode.as_str(), "inner" | "left" | "outer") {
        return Err(format!("Mode join '{}' tidak dikenal (gunakan inner, left, outer, atau append).", req.mode));
    }

    // Build output schema: all left columns + all right columns except right_key (disambiguate collisions)
    let mut headers = left.headers.clone();
    let mut dtypes = left.dtypes.clone();
    let r_keep: Vec<usize> = (0..right.headers.len()).filter(|&i| i != r_idx).collect();
    for &ri in &r_keep {
        let base = &right.headers[ri];
        let name = if headers.contains(base) { format!("{}_right", base) } else { base.clone() };
        headers.push(name);
        dtypes.push(right.dtypes[ri]);
    }

    // Hash-index right rows by key string
    let mut r_index: HashMap<String, Vec<usize>> = HashMap::with_capacity(right.rows.len().min(131_072));
    for (ri, rrow) in right.rows.iter().enumerate() {
        let k = rrow[r_idx].to_display_string();
        if !k.is_empty() { r_index.entry(k).or_default().push(ri); }
    }

    let mut matched_right = vec![false; right.rows.len()];
    let mut out_rows: Vec<Vec<CellValue>> = Vec::with_capacity(left.rows.len());
    const MAX_JOIN_ROWS: usize = 500_000;

    for lrow in &left.rows {
        let k = lrow[l_idx].to_display_string();
        if let Some(matches) = (!k.is_empty()).then(|| r_index.get(&k)).flatten() {
            for &ri in matches {
                matched_right[ri] = true;
                let mut combined = Vec::with_capacity(headers.len());
                combined.extend_from_slice(lrow);
                for &ci in &r_keep { combined.push(right.rows[ri][ci].clone()); }
                out_rows.push(combined);
                if out_rows.len() >= MAX_JOIN_ROWS { break; }
            }
        } else if mode == "left" || mode == "outer" {
            let mut combined = Vec::with_capacity(headers.len());
            combined.extend_from_slice(lrow);
            combined.resize(headers.len(), CellValue::Null);
            out_rows.push(combined);
        }
        if out_rows.len() >= MAX_JOIN_ROWS { break; }
    }

    if mode == "outer" {
        for (ri, rrow) in right.rows.iter().enumerate() {
            if matched_right[ri] { continue; }
            let mut combined = vec![CellValue::Null; left.headers.len()];
            combined[l_idx] = rrow[r_idx].clone();
            for &ci in &r_keep { combined.push(rrow[ci].clone()); }
            out_rows.push(combined);
            if out_rows.len() >= MAX_JOIN_ROWS { break; }
        }
    }

    let mut next = left.clone();
    next.headers = headers;
    next.dtypes = dtypes;
    next.rows = out_rows;
    let msg = format!("{} Join dengan '{}' selesai ({} baris × {} kolom).",
        mode.to_uppercase(), right.source_name, next.rows.len(), next.headers.len());
    Ok((next, msg))
}
