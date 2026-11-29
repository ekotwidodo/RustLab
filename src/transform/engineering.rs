//! Data Engineering & Feature Preparation: Split/Concat, Text clean, Z-Score/MinMax, Binning, One-Hot, Window, Train/Test.

use crate::dataframe::{CellValue, ColumnType, DataFrame};
use crate::transform::TransformResult;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineeringRequest {
    pub op: String, // split | concat | text_clean | scale_z | scale_minmax | bin | one_hot | window | train_test
    pub column: Option<String>,
    pub column2: Option<String>,
    pub param: Option<String>, // delimiter, clean mode, window func, or bins/ratio
    pub new_name: Option<String>,
}

pub fn run_engineering_op(df: &DataFrame, req: &EngineeringRequest) -> Result<(DataFrame, TransformResult), String> {
    let (rb, cb) = (df.rows.len(), df.headers.len());
    let mut next = df.clone();
    let msg = match req.op.as_str() {
        "split" => op_split(&mut next, req)?,
        "concat" => op_concat(&mut next, req)?,
        "text_clean" => op_text_clean(&mut next, req)?,
        "scale_z" | "scale_minmax" => op_scale(&mut next, req)?,
        "bin" => op_bin(&mut next, req)?,
        "one_hot" => op_one_hot(&mut next, req)?,
        "window" => op_window(&mut next, req)?,
        "train_test" => op_train_test(&mut next, req)?,
        other => return Err(format!("Operasi engineering '{}' tidak dikenal.", other)),
    };
    Ok((next.clone(), TransformResult { message: msg, rows_before: rb, rows_after: next.rows.len(), cols_before: cb, cols_after: next.headers.len() }))
}

fn require_col(df: &DataFrame, name: Option<&str>) -> Result<(String, usize), String> {
    let c = name.filter(|s| !s.trim().is_empty()).ok_or_else(|| "Pilih kolom target terlebih dahulu.".to_string())?;
    let idx = df.col_index(c).ok_or_else(|| format!("Kolom '{}' tidak ditemukan.", c))?;
    Ok((c.to_string(), idx))
}

fn op_split(df: &mut DataFrame, req: &EngineeringRequest) -> Result<String, String> {
    let (col, idx) = require_col(df, req.column.as_deref())?;
    let delim = req.param.as_deref().filter(|s| !s.is_empty()).unwrap_or(" ");
    let parts: Vec<Vec<String>> = df.rows.iter().map(|r| {
        r[idx].to_display_string().split(delim).take(6).map(|s| s.trim().to_string()).collect()
    }).collect();
    let max_p = parts.iter().map(|p| p.len()).max().unwrap_or(0).clamp(1, 6);
    for p_i in 0..max_p {
        df.headers.push(format!("{}_{}", col, p_i + 1));
        df.dtypes.push(ColumnType::Text);
    }
    for (row, p) in df.rows.iter_mut().zip(parts.into_iter()) {
        for p_i in 0..max_p {
            let v = p.get(p_i).filter(|s| !s.is_empty()).map(|s| CellValue::Text(Arc::from(s.as_str()))).unwrap_or(CellValue::Null);
            row.push(v);
        }
    }
    Ok(format!("Kolom '{}' dipecah dengan '{}' menjadi {} kolom baru.", col, delim, max_p))
}

fn op_concat(df: &mut DataFrame, req: &EngineeringRequest) -> Result<String, String> {
    let (c1, i1) = require_col(df, req.column.as_deref())?;
    let (c2, i2) = require_col(df, req.column2.as_deref())?;
    let sep = req.param.as_deref().unwrap_or(" ");
    let out = req.new_name.as_deref().map(|s| s.trim()).filter(|s| !s.is_empty()).map(String::from)
        .unwrap_or_else(|| format!("{}_{}", c1, c2));
    df.headers.push(out.clone());
    df.dtypes.push(ColumnType::Text);
    for row in &mut df.rows {
        let s = format!("{}{}{}", row[i1].to_display_string(), sep, row[i2].to_display_string());
        row.push(CellValue::Text(Arc::from(s)));
    }
    Ok(format!("Kolom '{}' dan '{}' digabung ke '{}'.", c1, c2, out))
}

fn op_text_clean(df: &mut DataFrame, req: &EngineeringRequest) -> Result<String, String> {
    let (col, idx) = require_col(df, req.column.as_deref())?;
    let mode = req.param.as_deref().unwrap_or("trim");
    for row in &mut df.rows {
        if row[idx].is_null() { continue; }
        let s = row[idx].to_display_string();
        let cleaned = match mode {
            "lower" => s.trim().to_lowercase(),
            "upper" => s.trim().to_uppercase(),
            "title" => s.split_whitespace().map(|w| {
                let mut ch = w.chars();
                match ch.next() { Some(c) => c.to_uppercase().collect::<String>() + &ch.as_str().to_lowercase(), None => String::new() }
            }).collect::<Vec<_>>().join(" "),
            "squish" => s.split_whitespace().collect::<Vec<_>>().join(" "),
            _ => s.trim().to_string(),
        };
        row[idx] = CellValue::Text(Arc::from(cleaned));
    }
    df.dtypes[idx] = ColumnType::Text;
    Ok(format!("Text cleaning ({}) selesai pada kolom '{}'.", mode, col))
}

fn op_scale(df: &mut DataFrame, req: &EngineeringRequest) -> Result<String, String> {
    let (col, idx) = require_col(df, req.column.as_deref())?;
    let vals: Vec<f64> = df.rows.iter().filter_map(|r| r[idx].as_f64()).collect();
    if vals.len() < 2 { return Err(format!("Kolom '{}' membutuhkan minimal 2 nilai numerik.", col)); }
    let is_z = req.op == "scale_z";
    let (a, b) = if is_z {
        let m = vals.iter().sum::<f64>() / vals.len() as f64;
        let sd = (vals.iter().map(|v| (v - m).powi(2)).sum::<f64>() / vals.len() as f64).sqrt().max(1e-12);
        (m, sd)
    } else {
        let mn = vals.iter().copied().fold(f64::INFINITY, f64::min);
        let mx = vals.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        (mn, (mx - mn).max(1e-12))
    };
    let out = req.new_name.as_deref().map(|s| s.trim()).filter(|s| !s.is_empty()).map(String::from)
        .unwrap_or_else(|| format!("{}_{}", col, if is_z { "zscore" } else { "norm" }));
    df.headers.push(out.clone()); df.dtypes.push(ColumnType::Float);
    for row in &mut df.rows {
        let cell = row[idx].as_f64().map(|v| CellValue::Float((v - a) / b)).unwrap_or(CellValue::Null);
        row.push(cell);
    }
    Ok(format!("Kolom scaling '{}' berhasil dibuat.", out))
}

fn op_bin(df: &mut DataFrame, req: &EngineeringRequest) -> Result<String, String> {
    let (col, idx) = require_col(df, req.column.as_deref())?;
    let n_bins: usize = req.param.as_deref().and_then(|s| s.parse().ok()).unwrap_or(4).clamp(2, 10);
    let mut sorted: Vec<f64> = df.rows.iter().filter_map(|r| r[idx].as_f64()).collect();
    if sorted.len() < n_bins { return Err("Jumlah nilai numerik terlalu sedikit untuk binning.".into()); }
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let cuts: Vec<f64> = (1..n_bins).map(|i| sorted[(i * sorted.len()) / n_bins]).collect();
    let out = format!("{}_bin", col);
    df.headers.push(out.clone()); df.dtypes.push(ColumnType::Text);
    for row in &mut df.rows {
        let lbl = row[idx].as_f64().map(|v| {
            let b = cuts.iter().position(|&c| v <= c).unwrap_or(n_bins - 1);
            CellValue::Text(Arc::from(format!("Q{}", b + 1)))
        }).unwrap_or(CellValue::Null);
        row.push(lbl);
    }
    Ok(format!("Binning {} kuantil ditambahkan ke kolom '{}'.", n_bins, out))
}

fn op_one_hot(df: &mut DataFrame, req: &EngineeringRequest) -> Result<String, String> {
    let (col, idx) = require_col(df, req.column.as_deref())?;
    let mut freq: HashMap<String, usize> = HashMap::new();
    for r in &df.rows { let s = r[idx].to_display_string(); if !s.is_empty() { *freq.entry(s).or_insert(0) += 1; } }
    let mut cats: Vec<(String, usize)> = freq.into_iter().collect();
    cats.sort_by(|a, b| b.1.cmp(&a.1));
    let top: Vec<String> = cats.into_iter().take(12).map(|(k, _)| k).collect();
    if top.is_empty() { return Err("Kolom tidak memiliki kategori non-null.".into()); }
    for cat in &top {
        df.headers.push(format!("{}_{}", col, cat.replace(' ', "_")));
        df.dtypes.push(ColumnType::Integer);
    }
    for row in &mut df.rows {
        let val = row[idx].to_display_string();
        for cat in &top { row.push(CellValue::Int(if &val == cat { 1 } else { 0 })); }
    }
    Ok(format!("One-Hot Encoding selesai: +{} kolom biner dari '{}'.", top.len(), col))
}

fn op_window(df: &mut DataFrame, req: &EngineeringRequest) -> Result<String, String> {
    let (col, idx) = require_col(df, req.column.as_deref())?;
    let func = req.param.as_deref().unwrap_or("cumsum");
    let out = format!("{}_{}", col, func);
    df.headers.push(out.clone()); df.dtypes.push(ColumnType::Float);
    let total: f64 = df.rows.iter().filter_map(|r| r[idx].as_f64()).sum();
    if func == "rank" {
        let mut pairs: Vec<(usize, f64)> = df.rows.iter().enumerate().filter_map(|(i, r)| r[idx].as_f64().map(|v| (i, v))).collect();
        pairs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        let mut ranks = vec![CellValue::Null; df.rows.len()];
        for (rk, (ri, _)) in pairs.into_iter().enumerate() { ranks[ri] = CellValue::Int((rk + 1) as i64); }
        df.dtypes.pop(); df.dtypes.push(ColumnType::Integer);
        for (row, v) in df.rows.iter_mut().zip(ranks.into_iter()) { row.push(v); }
    } else {
        let mut acc = 0.0;
        for row in &mut df.rows {
            let v = match row[idx].as_f64() {
                Some(x) => { acc += x; CellValue::Float(if func == "pct_total" && total.abs() > 1e-12 { (x / total) * 100.0 } else { acc }) }
                None => CellValue::Null,
            };
            row.push(v);
        }
    }
    Ok(format!("Window function ({}) ditambahkan ke kolom '{}'.", func, out))
}

fn op_train_test(df: &mut DataFrame, req: &EngineeringRequest) -> Result<String, String> {
    let train_pct: f64 = req.param.as_deref().and_then(|s| s.parse::<f64>().ok()).unwrap_or(80.0).clamp(50.0, 95.0);
    let out = req.new_name.as_deref().map(|s| s.trim()).filter(|s| !s.is_empty()).unwrap_or("dataset_split").to_string();
    df.headers.push(out.clone()); df.dtypes.push(ColumnType::Text);
    let (mut tr, mut te) = (0usize, 0usize);
    for (i, row) in df.rows.iter_mut().enumerate() {
        // Deterministic fast hash (Knuth multiplicative) for reproducible Train/Test split
        let h = ((i as u64).wrapping_mul(2654435761) >> 16) % 100;
        let is_train = (h as f64) < train_pct;
        if is_train { tr += 1; } else { te += 1; }
        row.push(CellValue::Text(Arc::from(if is_train { "Train" } else { "Test" })));
    }
    Ok(format!("Train/Test Split ditambahkan ke '{}': {} Train / {} Test.", out, tr, te))
}
