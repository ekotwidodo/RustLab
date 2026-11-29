//! Data Quality Assurance: Outlier / Anomaly Detection (IQR & Z-Score)
//! and Exact / Subset-Column Duplicate Detection.

use crate::analysis::{format_num, percentile};
use crate::dataframe::DataFrame;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnomalyRequest {
    pub column: String,
    pub method: String,          // "iqr" | "zscore"
    pub threshold: Option<f64>,  // default 1.5 for IQR, 3.0 for Z-Score
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnomalyResult {
    pub column: String,
    pub method: String,
    pub total_checked: usize,
    pub outlier_count: usize,
    pub outlier_pct: f64,
    pub lower_bound: f64,
    pub upper_bound: f64,
    pub mean: f64,
    pub std: f64,
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DuplicateRequest {
    #[serde(default)]
    pub columns: Vec<String>, // empty => check all columns
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DuplicateResult {
    pub total_rows: usize,
    pub duplicate_groups: usize,
    pub redundant_rows: usize,
    pub duplicate_pct: f64,
    pub checked_scope: String,
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

/// Detect numeric outliers using IQR (Tukey fences) or Z-Score.
pub fn detect_anomalies(df: &DataFrame, indices: &[usize], req: &AnomalyRequest) -> Result<AnomalyResult, String> {
    let col_idx = df.col_index(&req.column).ok_or_else(|| format!("Kolom '{}' tidak ditemukan.", req.column))?;
    let vals: Vec<(usize, f64)> = indices.iter()
        .filter_map(|&r| df.rows[r][col_idx].as_f64().map(|v| (r, v)))
        .collect();
    if vals.len() < 4 {
        return Err(format!("Kolom '{}' membutuhkan minimal 4 nilai numerik untuk deteksi anomali.", req.column));
    }

    let n = vals.len() as f64;
    let mean = vals.iter().map(|(_, v)| *v).sum::<f64>() / n;
    let std = (vals.iter().map(|(_, v)| (v - mean).powi(2)).sum::<f64>() / (n - 1.0)).sqrt();

    let is_z = req.method.eq_ignore_ascii_case("zscore");
    let thresh = req.threshold.unwrap_or(if is_z { 3.0 } else { 1.5 }).max(0.1);
    let (lower, upper) = if is_z {
        if std <= 1e-12 { return Err(format!("Standar deviasi '{}' adalah 0 (semua nilai sama).", req.column)); }
        (mean - thresh * std, mean + thresh * std)
    } else {
        let mut sorted: Vec<f64> = vals.iter().map(|(_, v)| *v).collect();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let (q1, q3) = (percentile(&sorted, 0.25), percentile(&sorted, 0.75));
        let iqr = q3 - q1;
        (q1 - thresh * iqr, q3 + thresh * iqr)
    };

    // Include up to 3 extra context columns so the user can recognize which record is anomalous
    let ctx_cols: Vec<usize> = (0..df.headers.len()).filter(|&i| i != col_idx).take(3).collect();
    let mut headers = vec!["Baris #".into(), req.column.clone(), "Z-Score".into(), "Status".into()];
    for &ci in &ctx_cols { headers.push(df.headers[ci].clone()); }

    let mut anomalies: Vec<(f64, Vec<String>)> = Vec::new();
    for (r, v) in &vals {
        if *v < lower || *v > upper {
            let z = if std > 1e-12 { (*v - mean) / std } else { 0.0 };
            let status = if *v > upper { "Tinggi (High)" } else { "Rendah (Low)" };
            let mut row = vec![(r + 1).to_string(), format_num(*v), format!("{:+.2}", z), status.into()];
            for &ci in &ctx_cols { row.push(df.rows[*r][ci].to_display_string()); }
            anomalies.push((z.abs(), row));
        }
    }
    anomalies.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

    let outlier_count = anomalies.len();
    let rows = anomalies.into_iter().take(500).map(|(_, r)| r).collect();
    Ok(AnomalyResult {
        column: req.column.clone(),
        method: if is_z { format!("Z-Score (|z| > {:.1})", thresh) } else { format!("IQR ({:.1}×)", thresh) },
        total_checked: vals.len(),
        outlier_count,
        outlier_pct: (outlier_count as f64 / n) * 100.0,
        lower_bound: lower,
        upper_bound: upper,
        mean,
        std,
        headers,
        rows,
    })
}

/// Detect exact full-row duplicates or duplicates on a chosen subset of key columns.
pub fn detect_duplicates(df: &DataFrame, indices: &[usize], req: &DuplicateRequest) -> Result<DuplicateResult, String> {
    let key_indices: Vec<usize> = if req.columns.is_empty() {
        (0..df.headers.len()).collect()
    } else {
        req.columns.iter()
            .map(|c| df.col_index(c).ok_or_else(|| format!("Kolom '{}' tidak ditemukan.", c)))
            .collect::<Result<Vec<_>, _>>()?
    };

    let mut groups: HashMap<String, Vec<usize>> = HashMap::with_capacity(indices.len().min(131_072));
    for &r in indices {
        let mut key = String::new();
        for &ci in &key_indices {
            key.push_str(&df.rows[r][ci].to_display_string());
            key.push('\u{1f}');
        }
        groups.entry(key).or_default().push(r);
    }

    let mut dup_groups: Vec<Vec<usize>> = groups.into_values().filter(|v| v.len() > 1).collect();
    dup_groups.sort_by(|a, b| b.len().cmp(&a.len()));

    let duplicate_groups = dup_groups.len();
    let redundant_rows: usize = dup_groups.iter().map(|g| g.len() - 1).sum();

    let preview_cols: Vec<usize> = key_indices.iter().copied().take(6).collect();
    let mut headers = vec!["Baris #".into(), "Jumlah Duplikat".into()];
    for &ci in &preview_cols { headers.push(df.headers[ci].clone()); }

    let mut rows = Vec::new();
    'outer: for grp in dup_groups {
        let freq = grp.len().to_string();
        for r in grp {
            let mut row = vec![(r + 1).to_string(), freq.clone()];
            for &ci in &preview_cols { row.push(df.rows[r][ci].to_display_string()); }
            rows.push(row);
            if rows.len() >= 500 { break 'outer; }
        }
    }

    let total_rows = indices.len();
    Ok(DuplicateResult {
        total_rows,
        duplicate_groups,
        redundant_rows,
        duplicate_pct: if total_rows > 0 { (redundant_rows as f64 / total_rows as f64) * 100.0 } else { 0.0 },
        checked_scope: if req.columns.is_empty() { "Semua Kolom".into() } else { req.columns.join(", ") },
        headers,
        rows,
    })
}
