//! Imputation (`fill_nulls`) and formula-based computed column (`add_column`) operations.

use super::TransformRequest;
use crate::dataframe::{parse_cell, CellValue, ColumnType, DataFrame};
use crate::expr::eval_expression;
use std::collections::HashMap;
use std::sync::Arc;

pub(crate) fn fill_nulls_op(next: &mut DataFrame, req: &TransformRequest) -> Result<String, String> {
    let col = req.column.as_deref().ok_or_else(|| "Select a column for fill_nulls.".to_string())?;
    let idx = next.col_index(col).ok_or_else(|| format!("Column '{}' not found.", col))?;
    let strategy = req.strategy.as_deref().unwrap_or("custom");
    let dtype = next.dtypes[idx];

    let mut filled = 0usize;
    if strategy == "ffill" {
        let mut last = CellValue::Null;
        for row in &mut next.rows {
            if row[idx].is_null() {
                if !last.is_null() { row[idx] = last.clone(); filled += 1; }
            } else {
                last = row[idx].clone();
            }
        }
        return Ok(format!("Filled {} null value(s) in '{}' using ffill.", filled, col));
    }

    let fill_val = match strategy {
        "zero" => if dtype == ColumnType::Integer { CellValue::Int(0) } else { CellValue::Float(0.0) },
        "mean" => {
            let nums: Vec<f64> = next.rows.iter().filter_map(|r| r[idx].as_f64()).collect();
            if nums.is_empty() { return Err(format!("Column '{}' has no numeric values for mean.", col)); }
            let m = nums.iter().sum::<f64>() / nums.len() as f64;
            if dtype == ColumnType::Integer { CellValue::Int(m.round() as i64) } else { CellValue::Float(m) }
        }
        "median" => {
            let mut nums: Vec<f64> = next.rows.iter().filter_map(|r| r[idx].as_f64()).collect();
            if nums.is_empty() { return Err(format!("Column '{}' has no numeric values for median.", col)); }
            nums.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let mid = nums[nums.len() / 2];
            if dtype == ColumnType::Integer { CellValue::Int(mid.round() as i64) } else { CellValue::Float(mid) }
        }
        "mode" => {
            let mut counts: HashMap<String, usize> = HashMap::new();
            for r in &next.rows {
                if !r[idx].is_null() { *counts.entry(r[idx].to_display_string()).or_insert(0) += 1; }
            }
            let mode_str = counts.into_iter().max_by_key(|(_, c)| *c).map(|(k, _)| k)
                .ok_or_else(|| "No non-null values found for mode.".to_string())?;
            parse_cell(&mode_str, dtype)
        }
        _ => parse_cell(req.value.as_deref().unwrap_or(""), dtype),
    };

    for row in &mut next.rows {
        if row[idx].is_null() {
            row[idx] = fill_val.clone();
            filled += 1;
        }
    }
    Ok(format!("Filled {} null value(s) in '{}' using {}.", filled, col, strategy))
}

pub(crate) fn add_column_op(next: &mut DataFrame, req: &TransformRequest) -> Result<String, String> {
    let new_name = req.new_name.as_deref().map(|s| s.trim()).filter(|s| !s.is_empty())
        .ok_or_else(|| "Provide a name for the new column.".to_string())?;
    let expr = req.expression.as_deref().map(|s| s.trim()).filter(|s| !s.is_empty())
        .ok_or_else(|| "Provide a formula expression.".to_string())?;
    if next.col_index(new_name).is_some() {
        return Err(format!("Column '{}' already exists.", new_name));
    }

    let mut computed = Vec::with_capacity(next.rows.len());
    let mut valid_count = 0usize;
    for row in &next.rows {
        let mut vars: HashMap<String, f64> = HashMap::new();
        for (i, h) in next.headers.iter().enumerate() {
            if let Some(v) = row[i].as_f64() { vars.insert(h.clone(), v); }
        }
        match eval_expression(expr, &vars) {
            Ok(v) => { computed.push(CellValue::Float(v)); valid_count += 1; }
            Err(_) => computed.push(CellValue::Null),
        }
    }

    // Surface syntax or unknown-column error if zero rows succeeded
    if valid_count == 0 && !next.rows.is_empty() {
        let mut vars = HashMap::new();
        for (i, h) in next.headers.iter().enumerate() {
            if let Some(v) = next.rows[0][i].as_f64() { vars.insert(h.clone(), v); }
        }
        eval_expression(expr, &vars)?;
    }

    next.headers.push(new_name.to_string());
    next.dtypes.push(ColumnType::Float);
    for (row, val) in next.rows.iter_mut().zip(computed.into_iter()) {
        row.push(val);
    }
    Ok(format!("Added computed column '{}' ({} valid values).", new_name, valid_count))
}

/// Convert one or multiple columns to a new `ColumnType` (Integer, Float, Text, Boolean, Date).
pub(crate) fn cast_column_op(next: &mut DataFrame, req: &TransformRequest) -> Result<String, String> {
    let mut cols: Vec<String> = req.columns.clone().unwrap_or_default()
        .into_iter().filter(|s| !s.trim().is_empty()).collect();
    if cols.is_empty() {
        if let Some(c) = req.column.as_deref().filter(|s| !s.trim().is_empty()) {
            cols.push(c.to_string());
        }
    }
    if cols.is_empty() { return Err("Pilih minimal 1 variabel yang akan diubah tipe datanya.".to_string()); }

    let target_str = req.value.as_deref().unwrap_or("").trim();
    let target = match target_str.to_ascii_lowercase().as_str() {
        "integer" | "int" => ColumnType::Integer,
        "float" | "double" | "number" => ColumnType::Float,
        "boolean" | "bool" => ColumnType::Boolean,
        "date" => ColumnType::Date,
        "text" | "string" | "str" => ColumnType::Text,
        _ => return Err(format!("Tipe data target '{}' tidak dikenal.", target_str)),
    };

    let indices: Vec<usize> = cols.iter()
        .map(|c| next.col_index(c).ok_or_else(|| format!("Kolom '{}' tidak ditemukan.", c)))
        .collect::<Result<Vec<_>, _>>()?;

    let (mut ok_cnt, mut null_cnt) = (0usize, 0usize);
    for &idx in &indices {
        for row in &mut next.rows {
            let cell = &row[idx];
            if cell.is_null() { continue; }
            let raw = cell.to_display_string();
            let cleaned = raw.trim().replace(',', "").replace("Rp", "").replace('$', "").replace('%', "");
            let converted = match target {
                ColumnType::Text | ColumnType::Date => Some(CellValue::Text(Arc::from(raw))),
                ColumnType::Integer => match cell {
                    CellValue::Int(i) => Some(CellValue::Int(*i)),
                    CellValue::Float(f) => Some(CellValue::Int(f.round() as i64)),
                    CellValue::Bool(b) => Some(CellValue::Int(if *b { 1 } else { 0 })),
                    _ => cleaned.trim().parse::<i64>().ok()
                        .or_else(|| cleaned.trim().parse::<f64>().ok().map(|f| f.round() as i64))
                        .map(CellValue::Int),
                },
                ColumnType::Float => match cell {
                    CellValue::Int(i) => Some(CellValue::Float(*i as f64)),
                    CellValue::Float(f) => Some(CellValue::Float(*f)),
                    CellValue::Bool(b) => Some(CellValue::Float(if *b { 1.0 } else { 0.0 })),
                    _ => cleaned.trim().parse::<f64>().ok().map(CellValue::Float),
                },
                ColumnType::Boolean => match cell {
                    CellValue::Bool(b) => Some(CellValue::Bool(*b)),
                    CellValue::Int(i) => Some(CellValue::Bool(*i != 0)),
                    CellValue::Float(f) => Some(CellValue::Bool(*f != 0.0)),
                    _ => match raw.trim().to_ascii_lowercase().as_str() {
                        "true" | "yes" | "y" | "1" | "ya" | "benar" => Some(CellValue::Bool(true)),
                        "false" | "no" | "n" | "0" | "tidak" | "salah" => Some(CellValue::Bool(false)),
                        _ => None,
                    },
                },
            };
            match converted {
                Some(v) => { row[idx] = v; ok_cnt += 1; }
                None => { row[idx] = CellValue::Null; null_cnt += 1; }
            }
        }
        next.dtypes[idx] = target;
    }

    let extra = if null_cnt > 0 { format!(" ({} nilai gagal -> null)", null_cnt) } else { String::new() };
    if cols.len() == 1 {
        Ok(format!("Tipe data '{}' diubah ke {:?} ({} nilai berhasil){}.", cols[0], target, ok_cnt, extra))
    } else {
        Ok(format!("{} variabel diubah ke {:?} ({} nilai berhasil){}.", cols.len(), target, ok_cnt, extra))
    }
}
