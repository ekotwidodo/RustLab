//! Pareto / ABC (80/20) Analysis: ranks categories by descending total, cumulative %, and class A/B/C.

use crate::analysis::{format_num, TableResult};
use crate::dataframe::DataFrame;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParetoRequest {
    pub category_col: String,
    pub value_col: String,
}

pub fn run_pareto(df: &DataFrame, indices: &[usize], req: &ParetoRequest) -> Result<TableResult, String> {
    let ci = df.col_index(&req.category_col).ok_or_else(|| format!("Kolom '{}' tidak ditemukan.", req.category_col))?;
    let vi = df.col_index(&req.value_col).ok_or_else(|| format!("Kolom '{}' tidak ditemukan.", req.value_col))?;
    let mut totals: HashMap<String, f64> = HashMap::new();
    for &r in indices {
        let k = df.rows[r][ci].to_display_string();
        if k.is_empty() { continue; }
        if let Some(v) = df.rows[r][vi].as_f64() { *totals.entry(k).or_insert(0.0) += v.max(0.0); }
    }
    let mut ranked: Vec<(String, f64)> = totals.into_iter().collect();
    ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    let grand: f64 = ranked.iter().map(|(_, v)| *v).sum();
    if grand <= 1e-12 { return Err("Total nilai positif nol; Pareto tidak dapat dihitung.".into()); }

    let mut cum = 0.0;
    let mut rows = Vec::new();
    for (i, (cat, val)) in ranked.into_iter().take(200).enumerate() {
        let share = (val / grand) * 100.0;
        cum += share;
        let abc = if cum <= 80.5 { "A (Vital 80%)" } else if cum <= 95.5 { "B (Sedang 15%)" } else { "C (Minor 5%)" };
        rows.push(vec![(i + 1).to_string(), cat, format_num(val), format!("{:.2}%", share), format!("{:.2}%", cum.min(100.0)), abc.into()]);
    }
    let rc = rows.len();
    Ok(TableResult {
        headers: vec!["Rank".into(), req.category_col.clone(), format!("Total {}", req.value_col), "Share (%)".into(), "Kumulatif (%)".into(), "Kelas ABC".into()],
        rows, row_count: rc,
    })
}
