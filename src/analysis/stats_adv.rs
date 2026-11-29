//! Advanced pure-Rust statistics: Multiple Linear Regression (OLS),
//! Mann-Whitney U, Kruskal-Wallis H, and Jarque-Bera Normality Test.

use super::math_dist::{chi2_upper_p, f_upper_p, invert_matrix, normal_two_tailed_p, t_two_tailed_p};
use super::stats::{StatMetric, StatsRequest, StatsResult};
use crate::analysis::format_num;
use crate::dataframe::DataFrame;
use std::collections::BTreeMap;

fn compute_ranks(vals: &[(f64, usize)]) -> Vec<(f64, usize)> {
    let mut sorted = vals.to_vec();
    sorted.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    let mut out = Vec::with_capacity(sorted.len());
    let mut i = 0;
    while i < sorted.len() {
        let mut j = i;
        while j + 1 < sorted.len() && (sorted[j + 1].0 - sorted[i].0).abs() < 1e-12 { j += 1; }
        let avg_rank = (i + j + 2) as f64 / 2.0;
        for k in i..=j { out.push((avg_rank, sorted[k].1)); }
        i = j + 1;
    }
    out
}

pub(crate) fn run_normality(df: &DataFrame, indices: &[usize], val_idx: usize, col: &str) -> Result<StatsResult, String> {
    let xs: Vec<f64> = indices.iter().filter_map(|&r| df.rows[r][val_idx].as_f64()).collect();
    if xs.len() < 8 { return Err("Uji Normalitas (Jarque-Bera) membutuhkan minimal 8 nilai numerik.".into()); }
    let n = xs.len() as f64;
    let m = xs.iter().sum::<f64>() / n;
    let m2 = xs.iter().map(|x| (x - m).powi(2)).sum::<f64>() / n;
    if m2 <= 1e-18 { return Err(format!("Kolom '{}' konstan (variansi nol).", col)); }
    let m3 = xs.iter().map(|x| (x - m).powi(3)).sum::<f64>() / n;
    let m4 = xs.iter().map(|x| (x - m).powi(4)).sum::<f64>() / n;
    let skew = m3 / m2.powf(1.5);
    let kurt = (m4 / (m2 * m2)) - 3.0; // excess kurtosis
    let jb = (n / 6.0) * (skew * skew + 0.25 * kurt * kurt);
    let p = chi2_upper_p(jb, 2.0);
    let sig = p < 0.05;

    Ok(StatsResult {
        test_name: format!("Uji Normalitas Jarque-Bera ({})", col),
        summary: format!("Distribusi '{}' {} (JB = {:.3}, p = {:.5}, Skew = {:.3}, Excess Kurtosis = {:.3}).",
            col, if sig { "TIDAK NORMAL (tolak H₀, p < 0.05)" } else { "cenderung NORMAL (p ≥ 0.05)" }, jb, p, skew, kurt),
        significant: sig, p_value: p,
        metrics: vec![
            StatMetric { label: "JB Statistic".into(), value: format!("{:.4}", jb) }, StatMetric { label: "p-Value".into(), value: format!("{:.5}", p) },
            StatMetric { label: "Skewness".into(), value: format!("{:.4}", skew) }, StatMetric { label: "Excess Kurtosis".into(), value: format!("{:.4}", kurt) },
        ],
        headers: vec!["Ukuran".into(), "Nilai".into()],
        rows: vec![
            vec!["Jumlah Sampel (n)".into(), xs.len().to_string()], vec!["Mean".into(), format_num(m)],
            vec!["Std Dev".into(), format_num(m2.sqrt())], vec!["Skewness".into(), format!("{:.4}", skew)], vec!["Excess Kurtosis".into(), format!("{:.4}", kurt)],
        ],
    })
}

pub(crate) fn run_mann_whitney(df: &DataFrame, indices: &[usize], val_idx: usize, grp_idx: usize, col: &str) -> Result<StatsResult, String> {
    let mut map: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for &r in indices {
        let g = df.rows[r][grp_idx].to_display_string();
        if !g.is_empty() { if let Some(v) = df.rows[r][val_idx].as_f64() { map.entry(g).or_default().push(v); } }
    }
    let mut groups: Vec<(String, Vec<f64>)> = map.into_iter().filter(|(_, v)| v.len() >= 2).collect();
    groups.sort_by(|a, b| b.1.len().cmp(&a.1.len()));
    if groups.len() < 2 { return Err("Mann-Whitney U membutuhkan minimal 2 kelompok dengan ≥ 2 nilai numerik.".into()); }
    let ((ka, va), (kb, vb)) = (&groups[0], &groups[1]);
    let combined: Vec<(f64, usize)> = va.iter().map(|&v| (v, 0)).chain(vb.iter().map(|&v| (v, 1))).collect();
    let ranked = compute_ranks(&combined);
    let r1: f64 = ranked.iter().filter(|(_, g)| *g == 0).map(|(r, _)| *r).sum();
    let (n1, n2) = (va.len() as f64, vb.len() as f64);
    let u1 = r1 - n1 * (n1 + 1.0) / 2.0;
    let u = u1.min(n1 * n2 - u1);
    let (mu, sd) = (n1 * n2 / 2.0, (n1 * n2 * (n1 + n2 + 1.0) / 12.0).sqrt());
    let z = if sd > 1e-12 { (u - mu) / sd } else { 0.0 };
    let p = normal_two_tailed_p(z);
    let sig = p < 0.05;

    Ok(StatsResult {
        test_name: format!("Mann-Whitney U ({} vs {})", ka, kb),
        summary: format!("Perbedaan distribusi '{}' antara '{}' dan '{}' {} (U = {:.1}, Z = {:.3}, p = {:.5}).",
            col, ka, kb, if sig { "SIGNIFIKAN (p < 0.05)" } else { "tidak signifikan (p ≥ 0.05)" }, u, z, p),
        significant: sig, p_value: p,
        metrics: vec![
            StatMetric { label: "U-Statistic".into(), value: format_num(u) }, StatMetric { label: "Z-Score".into(), value: format!("{:.4}", z) },
            StatMetric { label: "p-Value (2-tailed)".into(), value: format!("{:.5}", p) }, StatMetric { label: "Total n".into(), value: format!("{}", va.len() + vb.len()) },
        ],
        headers: vec!["Kelompok".into(), "n".into(), "Mean Rank".into()],
        rows: vec![
            vec![ka.clone(), va.len().to_string(), format!("{:.2}", r1 / n1)],
            vec![kb.clone(), vb.len().to_string(), format!("{:.2}", (ranked.iter().filter(|(_, g)| *g == 1).map(|(r, _)| *r).sum::<f64>()) / n2)],
        ],
    })
}

pub(crate) fn run_kruskal_wallis(df: &DataFrame, indices: &[usize], val_idx: usize, grp_idx: usize, col: &str) -> Result<StatsResult, String> {
    let mut map: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for &r in indices {
        let g = df.rows[r][grp_idx].to_display_string();
        if !g.is_empty() { if let Some(v) = df.rows[r][val_idx].as_f64() { map.entry(g).or_default().push(v); } }
    }
    let groups: Vec<(String, Vec<f64>)> = map.into_iter().filter(|(_, v)| !v.is_empty()).collect();
    if groups.len() < 2 { return Err("Kruskal-Wallis H membutuhkan minimal 2 kelompok.".into()); }
    let mut combined = Vec::new();
    for (gi, (_, vals)) in groups.iter().enumerate() { for &v in vals { combined.push((v, gi)); } }
    let n = combined.len() as f64;
    let ranked = compute_ranks(&combined);
    let mut r_sums = vec![0.0; groups.len()];
    for (rk, gi) in ranked { r_sums[gi] += rk; }
    let sum_term: f64 = r_sums.iter().enumerate().map(|(i, &rs)| rs * rs / groups[i].1.len() as f64).sum();
    let h = (12.0 / (n * (n + 1.0))) * sum_term - 3.0 * (n + 1.0);
    let df_k = (groups.len() - 1) as f64;
    let p = chi2_upper_p(h, df_k);
    let sig = p < 0.05;

    Ok(StatsResult {
        test_name: format!("Kruskal-Wallis H ({} kelompok)", groups.len()),
        summary: format!("Perbedaan ranking '{}' lintas {} kelompok {} (H = {:.3}, df = {}, p = {:.5}).",
            col, groups.len(), if sig { "SIGNIFIKAN (p < 0.05)" } else { "tidak signifikan (p ≥ 0.05)" }, h, df_k as usize, p),
        significant: sig, p_value: p,
        metrics: vec![
            StatMetric { label: "H-Statistic".into(), value: format!("{:.4}", h) },
            StatMetric { label: "p-Value".into(), value: format!("{:.5}", p) },
            StatMetric { label: "df".into(), value: format!("{}", df_k as usize) },
            StatMetric { label: "Total n".into(), value: format!("{}", n as usize) },
        ],
        headers: vec!["Kelompok".into(), "n".into(), "Mean Rank".into()],
        rows: groups.iter().enumerate().map(|(i, (nm, v))| vec![nm.clone(), v.len().to_string(), format!("{:.2}", r_sums[i] / v.len() as f64)]).collect(),
    })
}

pub(crate) fn run_multi_regression(df: &DataFrame, indices: &[usize], val_idx: usize, req: &StatsRequest) -> Result<StatsResult, String> {
    let x_names: Vec<String> = req.x_cols.iter().filter(|c| !c.is_empty() && *c != &req.value_col).cloned().collect();
    if x_names.is_empty() { return Err("Pilih minimal 1 variabel prediktor numerik (X) untuk Regresi Berganda.".into()); }
    let x_idxs: Vec<usize> = x_names.iter().map(|c| df.col_index(c).ok_or_else(|| format!("Kolom '{}' tidak ditemukan.", c))).collect::<Result<_, _>>()?;
    let p_dim = x_idxs.len() + 1;

    let mut xs_rows: Vec<Vec<f64>> = Vec::new();
    let mut ys: Vec<f64> = Vec::new();
    for &r in indices {
        let Some(y) = df.rows[r][val_idx].as_f64() else { continue; };
        let mut xrow = Vec::with_capacity(p_dim);
        xrow.push(1.0); // intercept
        let mut ok = true;
        for &xi in &x_idxs {
            if let Some(v) = df.rows[r][xi].as_f64() { xrow.push(v); } else { ok = false; break; }
        }
        if ok { xs_rows.push(xrow); ys.push(y); }
    }
    let n = ys.len();
    if n <= p_dim + 1 { return Err(format!("Regresi Berganda membutuhkan > {} baris numerik lengkap.", p_dim + 1)); }

    let mut xtx = vec![vec![0.0; p_dim]; p_dim];
    let mut xty = vec![0.0; p_dim];
    for (xr, &y) in xs_rows.iter().zip(ys.iter()) {
        for i in 0..p_dim {
            xty[i] += xr[i] * y;
            for j in 0..p_dim { xtx[i][j] += xr[i] * xr[j]; }
        }
    }
    let inv = invert_matrix(&xtx).ok_or_else(|| "Matriks prediktor singular (kolinearitas sempurna / kolom konstan).".to_string())?;
    let beta: Vec<f64> = (0..p_dim).map(|i| (0..p_dim).map(|j| inv[i][j] * xty[j]).sum()).collect();

    let my = ys.iter().sum::<f64>() / n as f64;
    let sst: f64 = ys.iter().map(|y| (y - my).powi(2)).sum();
    let sse: f64 = xs_rows.iter().zip(ys.iter()).map(|(xr, &y)| {
        let yhat: f64 = xr.iter().zip(beta.iter()).map(|(a, b)| a * b).sum();
        (y - yhat).powi(2)
    }).sum();
    let r2 = if sst > 1e-18 { (1.0 - sse / sst).clamp(0.0, 1.0) } else { 0.0 };
    let df_res = (n - p_dim) as f64;
    let adj_r2 = 1.0 - (1.0 - r2) * ((n - 1) as f64 / df_res);
    let mse = sse / df_res;
    let k = (p_dim - 1) as f64;
    let f_stat = if mse > 1e-18 { ((sst - sse) / k) / mse } else { 0.0 };
    let f_p = f_upper_p(f_stat, k, df_res);

    let mut rows = Vec::with_capacity(p_dim);
    for i in 0..p_dim {
        let label = if i == 0 { "(Intercept)".to_string() } else { x_names[i - 1].clone() };
        let se = (mse * inv[i][i].max(0.0)).sqrt();
        let t = if se > 1e-18 { beta[i] / se } else { 0.0 };
        let pv = t_two_tailed_p(t, df_res);
        rows.push(vec![label, format_num(beta[i]), format_num(se), format!("{:.3}", t), format!("{:.5}", pv)]);
    }

    Ok(StatsResult {
        test_name: format!("Regresi Linear Berganda ({} ~ {} prediktor)", req.value_col, x_names.len()),
        summary: format!("Model menjelaskan {:.1}% variansi '{}' (R² = {:.4}, Adj R² = {:.4}, F = {:.3}, p = {:.5}, n = {}).",
            r2 * 100.0, req.value_col, r2, adj_r2, f_stat, f_p, n),
        significant: f_p < 0.05, p_value: f_p,
        metrics: vec![
            StatMetric { label: "R²".into(), value: format!("{:.4}", r2) },
            StatMetric { label: "Adjusted R²".into(), value: format!("{:.4}", adj_r2) },
            StatMetric { label: "F-Statistic".into(), value: format!("{:.3}", f_stat) },
            StatMetric { label: "p-Value (Model)".into(), value: format!("{:.5}", f_p) },
        ],
        headers: vec!["Variabel".into(), "Koefisien (β)".into(), "Std Error".into(), "t-Stat".into(), "p-Value".into()],
        rows,
    })
}
