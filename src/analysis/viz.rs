//! Pearson correlation matrix (`df.corr()`) and Chart.js data preparation
//! (Bar, Line, Pie/Doughnut, Histogram, and Scatter with Pearson r).

use super::{format_num, ChartRequest, ChartResponse, CorrelationResult, ScatterPoint};
use crate::dataframe::{ColumnType, DataFrame};
use std::collections::BTreeMap;

fn pearson_r(xs: &[f64], ys: &[f64]) -> Option<f64> {
    if xs.len() != ys.len() || xs.len() < 2 { return None; }
    let n = xs.len() as f64;
    let (mx, my) = (xs.iter().sum::<f64>() / n, ys.iter().sum::<f64>() / n);
    let (mut cov, mut vx, mut vy) = (0.0, 0.0, 0.0);
    for (&x, &y) in xs.iter().zip(ys.iter()) {
        let (dx, dy) = (x - mx, y - my);
        cov += dx * dy; vx += dx * dx; vy += dy * dy;
    }
    let denom = (vx * vy).sqrt();
    (denom >= 1e-12).then(|| (cov / denom).clamp(-1.0, 1.0))
}

pub fn compute_correlation(df: &DataFrame, row_indices: &[usize]) -> CorrelationResult {
    let num_cols: Vec<usize> = df.dtypes.iter().enumerate()
        .filter(|(_, d)| matches!(d, ColumnType::Integer | ColumnType::Float))
        .map(|(i, _)| i)
        .collect();
    let columns: Vec<String> = num_cols.iter().map(|&i| df.headers[i].clone()).collect();
    let k = num_cols.len();
    let mut matrix = vec![vec![None; k]; k];

    for i in 0..k {
        matrix[i][i] = Some(1.0);
        for j in (i + 1)..k {
            let (mut xs, mut ys) = (Vec::new(), Vec::new());
            for &r in row_indices {
                if let (Some(x), Some(y)) = (df.rows[r][num_cols[i]].as_f64(), df.rows[r][num_cols[j]].as_f64()) {
                    xs.push(x); ys.push(y);
                }
            }
            let r = pearson_r(&xs, &ys);
            matrix[i][j] = r;
            matrix[j][i] = r;
        }
    }
    CorrelationResult { columns, matrix }
}

pub fn compute_chart_data(df: &DataFrame, row_indices: &[usize], req: &ChartRequest) -> Result<ChartResponse, String> {
    let x_idx = df.col_index(&req.x_col).ok_or_else(|| format!("Column '{}' not found.", req.x_col))?;

    match req.chart_type.as_str() {
        "histogram" => {
            let mut vals: Vec<f64> = row_indices.iter().filter_map(|&r| df.rows[r][x_idx].as_f64()).collect();
            if vals.is_empty() { return Err(format!("Column '{}' has no numeric values for histogram.", req.x_col)); }
            vals.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let (min_v, max_v) = (vals[0], vals[vals.len() - 1]);
            let bins = req.bins.unwrap_or(15).clamp(3, 60);
            let width = if (max_v - min_v).abs() < 1e-12 { 1.0 } else { (max_v - min_v) / bins as f64 };

            let mut counts = vec![0usize; bins];
            for v in vals {
                let b = (((v - min_v) / width).floor() as usize).min(bins - 1);
                counts[b] += 1;
            }
            let labels = (0..bins).map(|i| {
                let lo = min_v + i as f64 * width;
                format!("{} – {}", format_num(lo), format_num(lo + width))
            }).collect();
            Ok(ChartResponse {
                chart_type: "histogram".into(), title: format!("Distribution of {}", req.x_col),
                x_label: req.x_col.clone(), y_label: "Frequency".into(),
                labels, values: counts.into_iter().map(|c| c as f64).collect(),
                scatter_points: Vec::new(), correlation_r: None,
            })
        }
        "scatter" => {
            let y_name = req.y_col.as_deref().ok_or_else(|| "Select a Y column for scatter plot.".to_string())?;
            let y_idx = df.col_index(y_name).ok_or_else(|| format!("Column '{}' not found.", y_name))?;
            let (mut xs, mut ys) = (Vec::new(), Vec::new());
            for &r in row_indices {
                if let (Some(x), Some(y)) = (df.rows[r][x_idx].as_f64(), df.rows[r][y_idx].as_f64()) {
                    xs.push(x); ys.push(y);
                }
            }
            if xs.is_empty() { return Err("Selected X and Y columns must contain numeric values.".into()); }
            let r_val = pearson_r(&xs, &ys);
            let step = (xs.len() / 2500).max(1);
            let scatter_points = xs.iter().zip(ys.iter()).step_by(step).map(|(&x, &y)| ScatterPoint { x, y }).collect();
            Ok(ChartResponse {
                chart_type: "scatter".into(), title: format!("{} vs {}", y_name, req.x_col),
                x_label: req.x_col.clone(), y_label: y_name.into(),
                labels: Vec::new(), values: Vec::new(), scatter_points, correlation_r: r_val,
            })
        }
        _ => {
            let agg = req.agg_func.as_deref().unwrap_or("count");
            let y_idx = req.y_col.as_deref().and_then(|n| df.col_index(n));
            let top_n = req.top_n.unwrap_or(20).clamp(3, 100);
            let mut groups: BTreeMap<String, Vec<usize>> = BTreeMap::new();
            for &r in row_indices {
                let k = { let s = df.rows[r][x_idx].to_display_string(); if s.is_empty() { "(null)".into() } else { s } };
                groups.entry(k).or_default().push(r);
            }
            let mut pairs: Vec<(String, f64)> = groups.into_iter().map(|(k, rows)| {
                let v = if agg == "count" || y_idx.is_none() { rows.len() as f64 } else {
                    let nums: Vec<f64> = rows.iter().filter_map(|&r| df.rows[r][y_idx.unwrap()].as_f64()).collect();
                    if nums.is_empty() { 0.0 } else {
                        match agg {
                            "sum" => nums.iter().sum(),
                            "mean" => nums.iter().sum::<f64>() / nums.len() as f64,
                            "min" => nums.iter().copied().fold(f64::INFINITY, f64::min),
                            "max" => nums.iter().copied().fold(f64::NEG_INFINITY, f64::max),
                            _ => nums.len() as f64,
                        }
                    }
                };
                (k, v)
            }).collect();
            if req.chart_type != "line" {
                pairs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
            }
            pairs.truncate(top_n);
            let y_label = if agg == "count" || req.y_col.is_none() { "Count".into() } else { format!("{}({})", agg, req.y_col.as_deref().unwrap_or("")) };
            Ok(ChartResponse {
                chart_type: req.chart_type.clone(), title: format!("{} by {}", y_label, req.x_col),
                x_label: req.x_col.clone(), y_label,
                labels: pairs.iter().map(|(k, _)| k.clone()).collect(),
                values: pairs.iter().map(|(_, v)| *v).collect(),
                scatter_points: Vec::new(), correlation_r: None,
            })
        }
    }
}
