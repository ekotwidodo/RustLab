//! Pure-Rust K-Means Clustering (Z-score standardized, deterministic spread init).
//! Appends a `cluster_id` column directly to the DataFrame and returns a cluster summary table.

use crate::analysis::{format_num, TableResult};
use crate::dataframe::{CellValue, ColumnType, DataFrame};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KMeansRequest {
    pub columns: Vec<String>,
    pub k: usize,
    pub col_name: Option<String>,
}

pub fn run_kmeans(df: &DataFrame, req: &KMeansRequest) -> Result<(DataFrame, TableResult), String> {
    let k = req.k.clamp(2, 12);
    if req.columns.is_empty() { return Err("Pilih minimal 1–2 kolom numerik untuk K-Means Clustering.".into()); }
    let idxs: Vec<usize> = req.columns.iter()
        .map(|c| df.col_index(c).ok_or_else(|| format!("Kolom '{}' tidak ditemukan.", c)))
        .collect::<Result<_, _>>()?;
    let d = idxs.len();

    // Extract complete numeric points
    let mut pts: Vec<(usize, Vec<f64>)> = Vec::new();
    for (ri, row) in df.rows.iter().enumerate() {
        let mut v = Vec::with_capacity(d);
        let mut ok = true;
        for &ci in &idxs {
            if let Some(x) = row[ci].as_f64() { v.push(x); } else { ok = false; break; }
        }
        if ok { pts.push((ri, v)); }
    }
    if pts.len() < k { return Err(format!("Minimal {} baris numerik lengkap dibutuhkan untuk {} cluster.", k, k)); }

    // Standardize features (Z-score) so columns with large scales don't dominate
    let n = pts.len() as f64;
    let mut means = vec![0.0; d];
    let mut stds = vec![1.0; d];
    for j in 0..d {
        let m = pts.iter().map(|(_, v)| v[j]).sum::<f64>() / n;
        let sd = (pts.iter().map(|(_, v)| (v[j] - m).powi(2)).sum::<f64>() / n).sqrt();
        means[j] = m;
        stds[j] = if sd > 1e-12 { sd } else { 1.0 };
    }
    let norm: Vec<Vec<f64>> = pts.iter().map(|(_, v)| (0..d).map(|j| (v[j] - means[j]) / stds[j]).collect()).collect();

    // Deterministic spread initialization across points
    let mut centroids: Vec<Vec<f64>> = (0..k).map(|ci| norm[(ci * norm.len()) / k].clone()).collect();
    let mut assign = vec![0usize; norm.len()];

    for _ in 0..50 {
        let mut changed = false;
        for (pi, p) in norm.iter().enumerate() {
            let (mut best_c, mut best_d) = (0, f64::INFINITY);
            for (ci, cen) in centroids.iter().enumerate() {
                let dist: f64 = p.iter().zip(cen.iter()).map(|(a, b)| (a - b).powi(2)).sum();
                if dist < best_d { best_d = dist; best_c = ci; }
            }
            if assign[pi] != best_c { assign[pi] = best_c; changed = true; }
        }
        if !changed { break; }

        let mut sums = vec![vec![0.0; d]; k];
        let mut cnts = vec![0usize; k];
        for (pi, &c) in assign.iter().enumerate() {
            cnts[c] += 1;
            for j in 0..d { sums[c][j] += norm[pi][j]; }
        }
        for ci in 0..k {
            if cnts[ci] > 0 {
                for j in 0..d { centroids[ci][j] = sums[ci][j] / cnts[ci] as f64; }
            }
        }
    }

    // Write cluster_id column into a cloned DataFrame
    let out_col = req.col_name.as_deref().map(|s| s.trim()).filter(|s| !s.is_empty()).unwrap_or("cluster_id").to_string();
    let mut next = df.clone();
    let mut labels = vec![CellValue::Null; next.rows.len()];
    let mut raw_sums = vec![vec![0.0; d]; k];
    let mut raw_cnts = vec![0usize; k];
    for ((ri, raw_v), &c) in pts.iter().zip(assign.iter()) {
        labels[*ri] = CellValue::Text(Arc::from(format!("Cluster {}", c + 1)));
        raw_cnts[c] += 1;
        for j in 0..d { raw_sums[c][j] += raw_v[j]; }
    }

    if let Some(existing) = next.col_index(&out_col) {
        next.dtypes[existing] = ColumnType::Text;
        for (row, lbl) in next.rows.iter_mut().zip(labels.into_iter()) { row[existing] = lbl; }
    } else {
        next.headers.push(out_col);
        next.dtypes.push(ColumnType::Text);
        for (row, lbl) in next.rows.iter_mut().zip(labels.into_iter()) { row.push(lbl); }
    }

    let mut headers = vec!["Cluster".into(), "Jumlah Baris (n)".into(), "Proporsi (%)".into()];
    for c in &req.columns { headers.push(format!("Mean {}", c)); }
    let mut rows = Vec::with_capacity(k);
    for ci in 0..k {
        let mut r = vec![
            format!("Cluster {}", ci + 1),
            raw_cnts[ci].to_string(),
            format!("{:.1}%", (raw_cnts[ci] as f64 / n) * 100.0),
        ];
        for j in 0..d {
            r.push(if raw_cnts[ci] > 0 { format_num(raw_sums[ci][j] / raw_cnts[ci] as f64) } else { String::new() });
        }
        rows.push(r);
    }

    Ok((next, TableResult { headers, rows, row_count: k }))
}
