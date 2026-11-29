//! Pandas-style `df.groupby().agg()` and `pd.pivot_table()` implementations.

use super::{format_num, percentile, AggSpec, GroupByRequest, PivotRequest, TableResult};
use crate::dataframe::DataFrame;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

fn aggregate_values(df: &DataFrame, rows: &[usize], col_idx: usize, func: &str) -> String {
    match func {
        "count" => rows.iter().filter(|&&r| !df.rows[r][col_idx].is_null()).count().to_string(),
        "nunique" => {
            let set: HashSet<String> = rows
                .iter()
                .filter(|&&r| !df.rows[r][col_idx].is_null())
                .map(|&r| df.rows[r][col_idx].to_display_string())
                .collect();
            set.len().to_string()
        }
        _ => {
            let mut vals: Vec<f64> = rows.iter().filter_map(|&r| df.rows[r][col_idx].as_f64()).collect();
            if vals.is_empty() { return String::new(); }
            match func {
                "sum" => format_num(vals.iter().sum()),
                "mean" => format_num(vals.iter().sum::<f64>() / vals.len() as f64),
                "min" => format_num(vals.iter().copied().fold(f64::INFINITY, f64::min)),
                "max" => format_num(vals.iter().copied().fold(f64::NEG_INFINITY, f64::max)),
                "median" => {
                    vals.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                    format_num(percentile(&vals, 0.5))
                }
                "std" if vals.len() >= 2 => {
                    let m = vals.iter().sum::<f64>() / vals.len() as f64;
                    let var = vals.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (vals.len() - 1) as f64;
                    format_num(var.sqrt())
                }
                "std" => "0".to_string(),
                _ => String::new(),
            }
        }
    }
}

pub fn run_group_by(df: &DataFrame, row_indices: &[usize], req: &GroupByRequest) -> Result<TableResult, String> {
    if req.group_cols.is_empty() {
        return Err("Select at least one GroupBy column.".to_string());
    }
    let group_idxs: Vec<usize> = req
        .group_cols
        .iter()
        .map(|c| df.col_index(c).ok_or_else(|| format!("Column '{}' not found.", c)))
        .collect::<Result<_, _>>()?;
    let agg_idxs: Vec<(usize, &AggSpec)> = req
        .aggs
        .iter()
        .map(|a| Ok((df.col_index(&a.column).ok_or_else(|| format!("Column '{}' not found.", a.column))?, a)))
        .collect::<Result<_, String>>()?;

    let mut groups: BTreeMap<Vec<String>, Vec<usize>> = BTreeMap::new();
    for &r in row_indices {
        let key = group_idxs
            .iter()
            .map(|&c| {
                let s = df.rows[r][c].to_display_string();
                if s.is_empty() { "(null)".to_string() } else { s }
            })
            .collect();
        groups.entry(key).or_default().push(r);
    }

    let mut headers = req.group_cols.clone();
    headers.push("row_count".to_string());
    for (_, spec) in &agg_idxs {
        headers.push(format!("{}({})", spec.func, spec.column));
    }

    let rows: Vec<Vec<String>> = groups
        .into_iter()
        .map(|(mut key, grp_rows)| {
            key.push(grp_rows.len().to_string());
            for &(col_idx, spec) in &agg_idxs {
                key.push(aggregate_values(df, &grp_rows, col_idx, &spec.func));
            }
            key
        })
        .collect();
    let row_count = rows.len();
    Ok(TableResult { headers, rows, row_count })
}

pub fn run_pivot_table(df: &DataFrame, row_indices: &[usize], req: &PivotRequest) -> Result<TableResult, String> {
    let idx_c = df.col_index(&req.index_col).ok_or_else(|| format!("Index column '{}' not found.", req.index_col))?;
    let piv_c = df.col_index(&req.pivot_col).ok_or_else(|| format!("Pivot column '{}' not found.", req.pivot_col))?;
    let val_c = df.col_index(&req.value_col).ok_or_else(|| format!("Value column '{}' not found.", req.value_col))?;

    let (mut pivot_vals, mut index_vals) = (BTreeSet::new(), BTreeSet::new());
    let mut buckets: HashMap<(String, String), Vec<usize>> = HashMap::new();
    for &r in row_indices {
        let iv = { let s = df.rows[r][idx_c].to_display_string(); if s.is_empty() { "(null)".into() } else { s } };
        let pv = { let s = df.rows[r][piv_c].to_display_string(); if s.is_empty() { "(null)".into() } else { s } };
        index_vals.insert(iv.clone());
        pivot_vals.insert(pv.clone());
        buckets.entry((iv, pv)).or_default().push(r);
    }

    let pivot_cols: Vec<String> = pivot_vals.into_iter().take(100).collect();
    let mut headers = Vec::with_capacity(pivot_cols.len() + 2);
    headers.push(req.index_col.clone());
    headers.extend(pivot_cols.iter().cloned());
    headers.push("Total".to_string());

    let mut rows = Vec::with_capacity(index_vals.len());
    for iv in index_vals {
        let mut row = Vec::with_capacity(headers.len());
        row.push(iv.clone());
        let mut all_idx_rows = Vec::new();
        for pv in &pivot_cols {
            if let Some(bucket) = buckets.get(&(iv.clone(), pv.clone())) {
                all_idx_rows.extend_from_slice(bucket);
                row.push(aggregate_values(df, bucket, val_c, &req.agg_func));
            } else {
                row.push(String::new());
            }
        }
        row.push(aggregate_values(df, &all_idx_rows, val_c, &req.agg_func));
        rows.push(row);
    }
    let row_count = rows.len();
    Ok(TableResult { headers, rows, row_count })
}
