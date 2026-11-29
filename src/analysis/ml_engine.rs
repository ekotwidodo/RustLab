//! Pure-Rust Data Science & ML Engine:
//! 1. Binary Logistic Regression (L2 Gradient Descent + Train/Test Confusion Matrix, Precision/Recall/F1)
//! 2. Principal Component Analysis (PCA via Jacobi Eigendecomposition + PC1..PCk columns)

use crate::dataframe::{CellValue, ColumnType, DataFrame};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogRegRequest { pub target_col: String, pub feature_cols: Vec<String>, pub train_ratio: Option<f64> }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PcaRequest { pub feature_cols: Vec<String>, pub n_components: Option<usize> }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MlResult { pub model_name: String, pub summary: String, pub metrics: Vec<(String, String)>, pub headers: Vec<String>, pub rows: Vec<Vec<String>> }

/// Binary Logistic Regression (L2-regularized gradient descent on standardized features).
pub fn run_logistic_regression(df: &DataFrame, req: &LogRegRequest) -> Result<(DataFrame, MlResult), String> {
    let ti = df.col_index(&req.target_col).ok_or_else(|| format!("Target '{}' tidak ditemukan.", req.target_col))?;
    if req.feature_cols.is_empty() { return Err("Pilih minimal 1 fitur numerik (X).".into()); }
    let f_idxs: Vec<usize> = req.feature_cols.iter().map(|c| df.col_index(c).ok_or_else(|| format!("Fitur '{}' tidak ditemukan.", c))).collect::<Result<_, _>>()?;

    let mut classes: Vec<String> = Vec::new();
    let mut samples: Vec<(usize, Vec<f64>, f64)> = Vec::new();
    for (ri, row) in df.rows.iter().enumerate() {
        let t_str = row[ti].to_display_string();
        if t_str.is_empty() { continue; }
        if !classes.contains(&t_str) { classes.push(t_str.clone()); }
        if classes.len() > 2 { return Err(format!("Logistic Regression membutuhkan target biner (tepat 2 kelas); '{}' memiliki >2 kelas.", req.target_col)); }
        let mut x = Vec::with_capacity(f_idxs.len());
        let mut ok = true;
        for &fi in &f_idxs { if let Some(v) = row[fi].as_f64() { x.push(v); } else { ok = false; break; } }
        if ok { samples.push((ri, x, if t_str == classes[0] { 0.0 } else { 1.0 })); }
    }
    if classes.len() != 2 || samples.len() < 10 { return Err("Target harus memiliki tepat 2 kelas dan minimal 10 baris numerik lengkap.".into()); }

    let d = f_idxs.len();
    let n = samples.len() as f64;
    let means: Vec<f64> = (0..d).map(|j| samples.iter().map(|s| s.1[j]).sum::<f64>() / n).collect();
    let stds: Vec<f64> = (0..d).map(|j| (samples.iter().map(|s| (s.1[j] - means[j]).powi(2)).sum::<f64>() / n).sqrt().max(1e-12)).collect();

    let tr_cut = req.train_ratio.unwrap_or(0.8).clamp(0.5, 0.95);
    let mut train = Vec::new();
    let mut test = Vec::new();
    for (i, (ri, x, y)) in samples.iter().enumerate() {
        let xn: Vec<f64> = (0..d).map(|j| (x[j] - means[j]) / stds[j]).collect();
        let h = (((i as u64).wrapping_mul(2654435761) >> 16) % 100) as f64 / 100.0;
        if h < tr_cut { train.push((*ri, xn, *y)); } else { test.push((*ri, xn, *y)); }
    }
    if test.is_empty() { test.push(train.pop().unwrap()); }

    let (mut w, mut bias) = (vec![0.0; d], 0.0);
    let (lr, lambda) = (0.15, 0.005);
    let nt = train.len() as f64;
    for _ in 0..350 {
        let (mut gw, mut gb) = (vec![0.0; d], 0.0);
        for (_, x, y) in &train {
            let z: f64 = bias + w.iter().zip(x.iter()).map(|(a, b)| a * b).sum::<f64>();
            let p = 1.0 / (1.0 + (-z.clamp(-30.0, 30.0)).exp());
            let err = p - y;
            gb += err;
            for j in 0..d { gw[j] += err * x[j]; }
        }
        bias -= lr * gb / nt;
        for j in 0..d { w[j] -= lr * (gw[j] / nt + lambda * w[j]); }
    }

    let (mut tp, mut fp, mut tn, mut fn_c) = (0usize, 0usize, 0usize, 0usize);
    for (_, x, y) in &test {
        let z: f64 = bias + w.iter().zip(x.iter()).map(|(a, b)| a * b).sum::<f64>();
        let pred = if 1.0 / (1.0 + (-z).exp()) >= 0.5 { 1.0 } else { 0.0 };
        match (pred > 0.5, *y > 0.5) { (true, true) => tp += 1, (true, false) => fp += 1, (false, false) => tn += 1, (false, true) => fn_c += 1 }
    }
    let acc = (tp + tn) as f64 / test.len() as f64;
    let prec = if tp + fp > 0 { tp as f64 / (tp + fp) as f64 } else { 0.0 };
    let rec = if tp + fn_c > 0 { tp as f64 / (tp + fn_c) as f64 } else { 0.0 };
    let f1 = if prec + rec > 1e-12 { 2.0 * prec * rec / (prec + rec) } else { 0.0 };

    // Append prediction probability column to DataFrame
    let mut next = df.clone();
    let mut preds = vec![CellValue::Null; next.rows.len()];
    for (ri, x, _) in &samples {
        let z: f64 = bias + (0..d).map(|j| w[j] * (x[j] - means[j]) / stds[j]).sum::<f64>();
        let p = 1.0 / (1.0 + (-z).exp());
        preds[*ri] = CellValue::Text(Arc::from(if p >= 0.5 { classes[1].as_str() } else { classes[0].as_str() }));
    }
    next.headers.push(format!("pred_{}", req.target_col));
    next.dtypes.push(ColumnType::Text);
    for (row, pr) in next.rows.iter_mut().zip(preds.into_iter()) { row.push(pr); }

    let mut rows = vec![vec!["(Intercept)".into(), format!("{:.4}", bias), "—".into()]];
    for (j, col) in req.feature_cols.iter().enumerate() {
        rows.push(vec![col.clone(), format!("{:.4}", w[j]), format!("{:.3}", w[j].exp())]);
    }
    Ok((next, MlResult {
        model_name: format!("Logistic Regression: {} (Positif: {})", req.target_col, classes[1]),
        summary: format!("Test Set (n={}): Accuracy {:.1}%, Precision {:.1}%, Recall {:.1}%, F1 {:.3}. Confusion: TP={}, FP={}, TN={}, FN={}. Kolom 'pred_{}' ditambahkan.",
            test.len(), acc * 100.0, prec * 100.0, rec * 100.0, f1, tp, fp, tn, fn_c, req.target_col),
        metrics: vec![
            ("Accuracy".into(), format!("{:.1}%", acc * 100.0)), ("Precision".into(), format!("{:.1}%", prec * 100.0)),
            ("Recall".into(), format!("{:.1}%", rec * 100.0)), ("F1-Score".into(), format!("{:.3}", f1)),
        ],
        headers: vec!["Fitur".into(), "Bobot (β Std)".into(), "Odds Ratio".into()],
        rows,
    }))
}

/// Principal Component Analysis (PCA) via Jacobi eigendecomposition on standardized covariance matrix.
pub fn run_pca(df: &DataFrame, req: &PcaRequest) -> Result<(DataFrame, MlResult), String> {
    if req.feature_cols.len() < 2 { return Err("PCA membutuhkan minimal 2 fitur numerik.".into()); }
    let f_idxs: Vec<usize> = req.feature_cols.iter().map(|c| df.col_index(c).ok_or_else(|| format!("Fitur '{}' tidak ditemukan.", c))).collect::<Result<_, _>>()?;
    let d = f_idxs.len().min(15);
    let f_idxs = &f_idxs[..d];
    let mut pts: Vec<(usize, Vec<f64>)> = Vec::new();
    for (ri, row) in df.rows.iter().enumerate() {
        let mut x = Vec::with_capacity(d);
        let mut ok = true;
        for &fi in f_idxs { if let Some(v) = row[fi].as_f64() { x.push(v); } else { ok = false; break; } }
        if ok { pts.push((ri, x)); }
    }
    if pts.len() < 3 { return Err("Minimal 3 baris numerik lengkap dibutuhkan untuk PCA.".into()); }

    let n = pts.len() as f64;
    let means: Vec<f64> = (0..d).map(|j| pts.iter().map(|p| p.1[j]).sum::<f64>() / n).collect();
    let stds: Vec<f64> = (0..d).map(|j| (pts.iter().map(|p| (p.1[j] - means[j]).powi(2)).sum::<f64>() / n).sqrt().max(1e-12)).collect();
    let z: Vec<Vec<f64>> = pts.iter().map(|p| (0..d).map(|j| (p.1[j] - means[j]) / stds[j]).collect()).collect();

    // Symmetric correlation/covariance matrix
    let mut a = vec![vec![0.0; d]; d];
    for r in &z { for i in 0..d { for j in i..d { a[i][j] += r[i] * r[j]; } } }
    for i in 0..d { for j in i..d { a[i][j] /= n - 1.0; a[j][i] = a[i][j]; } }

    // Jacobi eigenvalue iterations for symmetric matrix
    let mut v = vec![vec![0.0; d]; d];
    for i in 0..d { v[i][i] = 1.0; }
    for _ in 0..(50 * d) {
        let (mut p, mut q, mut max_v) = (0, 1, 0.0);
        for i in 0..d { for j in (i + 1)..d { if a[i][j].abs() > max_v { max_v = a[i][j].abs(); p = i; q = j; } } }
        if max_v < 1e-10 { break; }
        let tau = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
        let t = if tau >= 0.0 { 1.0 / (tau + (1.0 + tau * tau).sqrt()) } else { -1.0 / (-tau + (1.0 + tau * tau).sqrt()) };
        let c = 1.0 / (1.0 + t * t).sqrt();
        let s = t * c;
        let (app, aqq, apq) = (a[p][p], a[q][q], a[p][q]);
        a[p][p] = app - t * apq; a[q][q] = aqq + t * apq; a[p][q] = 0.0; a[q][p] = 0.0;
        for k in 0..d {
            if k != p && k != q {
                let (akp, akq) = (a[k][p], a[k][q]);
                a[k][p] = c * akp - s * akq; a[p][k] = a[k][p];
                a[k][q] = s * akp + c * akq; a[q][k] = a[k][q];
            }
            let (vkp, vkq) = (v[k][p], v[k][q]);
            v[k][p] = c * vkp - s * vkq; v[k][q] = s * vkp + c * vkq;
        }
    }

    let mut order: Vec<usize> = (0..d).collect();
    order.sort_by(|&i, &j| a[j][j].partial_cmp(&a[i][i]).unwrap_or(std::cmp::Ordering::Equal));
    let total_var: f64 = order.iter().map(|&i| a[i][i].max(0.0)).sum::<f64>().max(1e-12);
    let k_out = req.n_components.unwrap_or(2).clamp(2, d.min(4));

    let mut next = df.clone();
    for pc in 0..k_out {
        let eig_i = order[pc];
        next.headers.push(format!("PC{}", pc + 1));
        next.dtypes.push(ColumnType::Float);
        let mut col_vals = vec![CellValue::Null; next.rows.len()];
        for ((ri, _), zr) in pts.iter().zip(z.iter()) {
            let score: f64 = (0..d).map(|j| zr[j] * v[j][eig_i]).sum();
            col_vals[*ri] = CellValue::Float(score);
        }
        for (row, val) in next.rows.iter_mut().zip(col_vals.into_iter()) { row.push(val); }
    }

    let mut rows = Vec::new();
    let mut cum = 0.0;
    for (pc, &eig_i) in order.iter().take(k_out).enumerate() {
        let pct = (a[eig_i][eig_i].max(0.0) / total_var) * 100.0;
        cum += pct;
        let top_load: String = req.feature_cols.iter().take(d).enumerate()
            .map(|(j, nm)| format!("{} ({:+.2})", nm, v[j][eig_i])).take(4).collect::<Vec<_>>().join(", ");
        rows.push(vec![format!("PC{}", pc + 1), format!("{:.3}", a[eig_i][eig_i]), format!("{:.1}%", pct), format!("{:.1}%", cum), top_load]);
    }
    Ok((next, MlResult {
        model_name: format!("PCA ({} fitur → {} komponen)", d, k_out),
        summary: format!("{} komponen utama menjelaskan {:.1}% total variansi. Kolom PC1..PC{} ditambahkan ke dataset (siap untuk Scatter Plot).", k_out, cum, k_out),
        metrics: vec![("PC1 Variance".into(), format!("{:.1}%", (a[order[0]][order[0]].max(0.0) / total_var) * 100.0)), ("Kumulatif".into(), format!("{:.1}%", cum))],
        headers: vec!["Komponen".into(), "Eigenvalue".into(), "Variansi (%)".into(), "Kumulatif (%)".into(), "Loadings Utama".into()],
        rows,
    }))
}
