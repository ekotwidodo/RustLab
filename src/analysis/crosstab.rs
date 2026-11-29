//! Multi-variable N-dimensional Cross-Tabulation engine with Row/Col/Grand Totals,
//! percentage modes, Chi-Square / Cramér's V test, and stacked/grouped chart series.

use super::{format_num, percentile, CrosstabRequest, CrosstabResult, CrosstabSeries};
use crate::dataframe::DataFrame;
use std::collections::{BTreeSet, HashMap};

fn aggregate_f64(df: &DataFrame, rows: &[usize], col_idx: Option<usize>, w_idx: Option<usize>, func: &str) -> f64 {
    let weight_of = |r: usize| w_idx.and_then(|wi| df.rows[r][wi].as_f64()).unwrap_or(1.0).max(0.0);
    if func == "count" || col_idx.is_none() {
        return match col_idx {
            Some(c) => rows.iter().filter(|&&r| !df.rows[r][c].is_null()).map(|&r| weight_of(r)).sum(),
            None => rows.iter().map(|&r| weight_of(r)).sum(),
        };
    }
    let ci = col_idx.unwrap();
    let pairs: Vec<(f64, f64)> = rows.iter().filter_map(|&r| Some((df.rows[r][ci].as_f64()?, weight_of(r)))).collect();
    if pairs.is_empty() { return 0.0; }
    match func {
        "sum" => pairs.iter().map(|(v, w)| v * w).sum(),
        "mean" => {
            let sw: f64 = pairs.iter().map(|(_, w)| *w).sum();
            if sw > 1e-12 { pairs.iter().map(|(v, w)| v * w).sum::<f64>() / sw } else { 0.0 }
        }
        "min" => pairs.iter().map(|(v, _)| *v).fold(f64::INFINITY, f64::min),
        "max" => pairs.iter().map(|(v, _)| *v).fold(f64::NEG_INFINITY, f64::max),
        "median" => {
            let mut vals: Vec<f64> = pairs.iter().map(|(v, _)| *v).collect();
            vals.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            percentile(&vals, 0.5)
        }
        _ => pairs.iter().map(|(_, w)| *w).sum(),
    }
}

pub fn run_crosstab(df: &DataFrame, row_indices: &[usize], req: &CrosstabRequest) -> Result<CrosstabResult, String> {
    if req.row_cols.is_empty() && req.col_cols.is_empty() {
        return Err("Drag at least one variable into Rows or Columns.".to_string());
    }
    let r_idxs: Vec<usize> = req.row_cols.iter()
        .map(|c| df.col_index(c).ok_or_else(|| format!("Row column '{}' not found.", c)))
        .collect::<Result<_, _>>()?;
    let c_idxs: Vec<usize> = req.col_cols.iter()
        .map(|c| df.col_index(c).ok_or_else(|| format!("Column variable '{}' not found.", c)))
        .collect::<Result<_, _>>()?;
    let val_idx = match req.value_col.as_deref().filter(|s| !s.is_empty()) {
        Some(v) => Some(df.col_index(v).ok_or_else(|| format!("Value column '{}' not found.", v))?),
        None => None,
    };
    let w_idx = match req.weight_col.as_deref().filter(|s| !s.is_empty()) {
        Some(w) => Some(df.col_index(w).ok_or_else(|| format!("Weight column '{}' not found.", w))?),
        None => None,
    };

    let (mut row_key_set, mut col_key_set) = (BTreeSet::new(), BTreeSet::new());
    let mut buckets: HashMap<(Vec<String>, String), Vec<usize>> = HashMap::new();
    for &r in row_indices {
        let r_key: Vec<String> = if r_idxs.is_empty() {
            vec!["All".to_string()]
        } else {
            r_idxs.iter().map(|&ci| {
                let s = df.rows[r][ci].to_display_string();
                if s.is_empty() { "(null)".into() } else { s }
            }).collect()
        };
        let c_key = if c_idxs.is_empty() {
            match (&req.value_col, req.agg_func.as_str()) {
                (Some(v), f) if !v.is_empty() => format!("{}({})", f, v),
                _ => "Count".to_string(),
            }
        } else {
            c_idxs.iter().map(|&ci| {
                let s = df.rows[r][ci].to_display_string();
                if s.is_empty() { "(null)".into() } else { s }
            }).collect::<Vec<_>>().join(" / ")
        };
        row_key_set.insert(r_key.clone());
        col_key_set.insert(c_key.clone());
        buckets.entry((r_key, c_key)).or_default().push(r);
    }

    let row_keys: Vec<Vec<String>> = row_key_set.into_iter().take(500).collect();
    let col_headers: Vec<String> = col_key_set.into_iter().take(100).collect();
    let (n_rows, n_cols) = (row_keys.len(), col_headers.len());

    let mut raw_matrix = vec![vec![0.0f64; n_cols]; n_rows];
    let mut r_totals_num = vec![0.0f64; n_rows];
    let mut c_totals_num = vec![0.0f64; n_cols];

    for (ri, rk) in row_keys.iter().enumerate() {
        let mut row_all = Vec::new();
        for (ci, ck) in col_headers.iter().enumerate() {
            if let Some(b) = buckets.get(&(rk.clone(), ck.clone())) {
                raw_matrix[ri][ci] = aggregate_f64(df, b, val_idx, w_idx, &req.agg_func);
                row_all.extend_from_slice(b);
            }
        }
        r_totals_num[ri] = if matches!(req.agg_func.as_str(), "count" | "sum") {
            raw_matrix[ri].iter().sum()
        } else {
            aggregate_f64(df, &row_all, val_idx, w_idx, &req.agg_func)
        };
    }

    for ci in 0..n_cols {
        c_totals_num[ci] = if matches!(req.agg_func.as_str(), "count" | "sum") {
            (0..n_rows).map(|ri| raw_matrix[ri][ci]).sum()
        } else {
            let mut col_all = Vec::new();
            for rk in &row_keys {
                if let Some(b) = buckets.get(&(rk.clone(), col_headers[ci].clone())) {
                    col_all.extend_from_slice(b);
                }
            }
            aggregate_f64(df, &col_all, val_idx, w_idx, &req.agg_func)
        };
    }

    let grand_num = if matches!(req.agg_func.as_str(), "count" | "sum") {
        r_totals_num.iter().sum()
    } else {
        aggregate_f64(df, row_indices, val_idx, w_idx, &req.agg_func)
    };

    let (mut cells, mut numeric_cells, mut max_cell_value) =
        (vec![vec![String::new(); n_cols]; n_rows], vec![vec![0.0; n_cols]; n_rows], 0.0f64);
    for ri in 0..n_rows {
        for ci in 0..n_cols {
            let raw = raw_matrix[ri][ci];
            let (dn, ds) = match req.display_mode.as_str() {
                "row_pct" => { let p = if r_totals_num[ri].abs() > 1e-12 { (raw / r_totals_num[ri]) * 100.0 } else { 0.0 }; (p, format!("{:.1}%", p)) }
                "col_pct" => { let p = if c_totals_num[ci].abs() > 1e-12 { (raw / c_totals_num[ci]) * 100.0 } else { 0.0 }; (p, format!("{:.1}%", p)) }
                "total_pct" => { let p = if grand_num.abs() > 1e-12 { (raw / grand_num) * 100.0 } else { 0.0 }; (p, format!("{:.1}%", p)) }
                _ => (raw, format_num(raw)),
            };
            numeric_cells[ri][ci] = dn;
            max_cell_value = max_cell_value.max(dn.abs());
            cells[ri][ci] = ds;
        }
    }

    let fmt_tot = |v: f64, is_row: bool| match req.display_mode.as_str() {
        "row_pct" if is_row => "100.0%".to_string(),
        "col_pct" if !is_row => "100.0%".to_string(),
        "row_pct" | "col_pct" | "total_pct" => format!("{:.1}%", if grand_num.abs() > 1e-12 { (v / grand_num) * 100.0 } else { 0.0 }),
        _ => format_num(v),
    };
    let row_totals = r_totals_num.iter().map(|&v| fmt_tot(v, true)).collect();
    let col_totals = c_totals_num.iter().map(|&v| fmt_tot(v, false)).collect();
    let grand_total = if matches!(req.display_mode.as_str(), "row_pct" | "col_pct" | "total_pct") {
        "100.0%".to_string()
    } else { format_num(grand_num) };

    // Chi-square & Cramér's V independence test for >= 2x2 frequency tables
    let (chi_square, cramers_v, degrees_of_freedom) =
        if req.agg_func == "count" && n_rows >= 2 && n_cols >= 2 && grand_num > 0.0 {
            let mut chi2 = 0.0;
            for ri in 0..n_rows {
                for ci in 0..n_cols {
                    let exp = (r_totals_num[ri] * c_totals_num[ci]) / grand_num;
                    if exp > 1e-12 { chi2 += (raw_matrix[ri][ci] - exp).powi(2) / exp; }
                }
            }
            let min_dim = (n_rows.min(n_cols) - 1).max(1) as f64;
            (Some(chi2), Some((chi2 / (grand_num * min_dim)).sqrt().min(1.0)), Some((n_rows - 1) * (n_cols - 1)))
        } else { (None, None, None) };

    let (cr, cc) = (n_rows.min(40), n_cols.min(25));
    let chart_labels = row_keys.iter().take(cr).map(|k| k.join(" › ")).collect();
    let chart_series = (0..cc).map(|ci| CrosstabSeries {
        label: col_headers[ci].clone(),
        data: (0..cr).map(|ri| numeric_cells[ri][ci]).collect(),
    }).collect();

    Ok(CrosstabResult {
        row_headers: if req.row_cols.is_empty() { vec!["Group".into()] } else { req.row_cols.clone() },
        col_headers, row_keys, cells, numeric_cells, row_totals, col_totals, grand_total,
        max_cell_value, chi_square, cramers_v, degrees_of_freedom, chart_labels, chart_series,
    })
}
