//! Pure-Rust inferential statistics: Welch's t-test, One-Way ANOVA, and Simple Linear Regression.
//! Uses Lanczos ln_gamma + Lentz continued-fraction regularized incomplete beta for exact p-values.

use super::math_dist::{f_upper_p, mean_var, t_two_tailed_p};
use super::stats_adv::{run_kruskal_wallis, run_mann_whitney, run_multi_regression, run_normality};
use crate::analysis::format_num;
use crate::dataframe::DataFrame;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatsRequest {
    pub test_type: String,           // "ttest" | "anova" | "regression" | "multi_reg" | "mann_whitney" | "kruskal" | "normality"
    pub value_col: String,           // numeric target (Y)
    pub group_col: Option<String>,   // categorical grouping or single X
    #[serde(default)]
    pub x_cols: Vec<String>,         // multiple X predictors for multi_reg
    pub group_a: Option<String>,
    pub group_b: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatMetric {
    pub label: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatsResult {
    pub test_name: String,
    pub summary: String,
    pub significant: bool,
    pub p_value: f64,
    pub metrics: Vec<StatMetric>,
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

pub fn run_inferential_stats(df: &DataFrame, indices: &[usize], req: &StatsRequest) -> Result<StatsResult, String> {
    let val_idx = df.col_index(&req.value_col).ok_or_else(|| format!("Kolom nilai '{}' tidak ditemukan.", req.value_col))?;
    if req.test_type == "normality" {
        return run_normality(df, indices, val_idx, &req.value_col);
    }
    if req.test_type == "multi_reg" {
        return run_multi_regression(df, indices, val_idx, req);
    }
    let grp_name = req.group_col.as_deref().filter(|s| !s.is_empty())
        .ok_or_else(|| "Pilih kolom kelompok / prediktor (X) terlebih dahulu.".to_string())?;
    let grp_idx = df.col_index(grp_name).ok_or_else(|| format!("Kolom '{}' tidak ditemukan.", grp_name))?;

    match req.test_type.as_str() {
        "ttest" => run_ttest(df, indices, val_idx, grp_idx, req),
        "anova" => run_anova(df, indices, val_idx, grp_idx, req),
        "regression" => run_regression(df, indices, grp_idx, val_idx, grp_name, &req.value_col),
        "mann_whitney" => run_mann_whitney(df, indices, val_idx, grp_idx, &req.value_col),
        "kruskal" => run_kruskal_wallis(df, indices, val_idx, grp_idx, &req.value_col),
        other => Err(format!("Jenis uji statistik '{}' tidak dikenal.", other)),
    }
}

fn group_values(df: &DataFrame, indices: &[usize], grp_idx: usize, val_idx: usize) -> BTreeMap<String, Vec<f64>> {
    let mut map: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for &r in indices {
        let g = df.rows[r][grp_idx].to_display_string();
        if g.is_empty() { continue; }
        if let Some(v) = df.rows[r][val_idx].as_f64() { map.entry(g).or_default().push(v); }
    }
    map
}

fn run_ttest(df: &DataFrame, indices: &[usize], val_idx: usize, grp_idx: usize, req: &StatsRequest) -> Result<StatsResult, String> {
    let groups = group_values(df, indices, grp_idx, val_idx);
    let mut sorted: Vec<(String, Vec<f64>)> = groups.into_iter().filter(|(_, v)| v.len() >= 2).collect();
    sorted.sort_by(|a, b| b.1.len().cmp(&a.1.len()));
    if sorted.len() < 2 { return Err("Welch t-test membutuhkan minimal 2 kelompok dengan ≥ 2 nilai numerik.".into()); }

    let (ka, va) = req.group_a.as_deref().filter(|s| !s.is_empty())
        .and_then(|k| sorted.iter().find(|(n, _)| n == k).cloned()).unwrap_or_else(|| sorted[0].clone());
    let (kb, vb) = req.group_b.as_deref().filter(|s| !s.is_empty())
        .and_then(|k| sorted.iter().find(|(n, _)| n == k).cloned())
        .unwrap_or_else(|| sorted.iter().find(|(n, _)| n != &ka).cloned().unwrap());

    let ((ma, s2a), (mb, s2b)) = (mean_var(&va), mean_var(&vb));
    let (na, nb) = (va.len() as f64, vb.len() as f64);
    let se2 = s2a / na + s2b / nb;
    if se2 <= 1e-18 { return Err("Variansi kedua kelompok nol; t-test tidak dapat dihitung.".into()); }
    let t = (ma - mb) / se2.sqrt();
    let df_w = se2.powi(2) / ((s2a / na).powi(2) / (na - 1.0) + (s2b / nb).powi(2) / (nb - 1.0));
    let p = t_two_tailed_p(t, df_w);
    let pooled = (((na - 1.0) * s2a + (nb - 1.0) * s2b) / (na + nb - 2.0)).sqrt();
    let cohens_d = if pooled > 1e-12 { (ma - mb) / pooled } else { 0.0 };
    let sig = p < 0.05;

    Ok(StatsResult {
        test_name: format!("Welch's t-Test ({} vs {})", ka, kb),
        summary: format!("Perbedaan rata-rata '{}' antara '{}' ({}) dan '{}' ({}) {} secara statistik (t = {:.3}, p = {:.4}).",
            req.value_col, ka, format_num(ma), kb, format_num(mb), if sig { "SIGNIFIKAN (p < 0.05)" } else { "tidak signifikan (p ≥ 0.05)" }, t, p),
        significant: sig, p_value: p,
        metrics: vec![
            StatMetric { label: "t-Statistic".into(), value: format!("{:.4}", t) },
            StatMetric { label: "p-Value (2-tailed)".into(), value: format!("{:.5}", p) },
            StatMetric { label: "Derajat Bebas (df)".into(), value: format!("{:.2}", df_w) },
            StatMetric { label: "Cohen's d (Effect)".into(), value: format!("{:.3}", cohens_d) },
        ],
        headers: vec!["Kelompok".into(), "n".into(), "Mean".into(), "Std Dev".into()],
        rows: vec![
            vec![ka, va.len().to_string(), format_num(ma), format_num(s2a.sqrt())],
            vec![kb, vb.len().to_string(), format_num(mb), format_num(s2b.sqrt())],
        ],
    })
}

fn run_anova(df: &DataFrame, indices: &[usize], val_idx: usize, grp_idx: usize, req: &StatsRequest) -> Result<StatsResult, String> {
    let groups: Vec<(String, Vec<f64>)> = group_values(df, indices, grp_idx, val_idx).into_iter().filter(|(_, v)| !v.is_empty()).collect();
    if groups.len() < 2 { return Err("One-Way ANOVA membutuhkan minimal 2 kelompok.".into()); }
    let n_total: usize = groups.iter().map(|(_, v)| v.len()).sum();
    if n_total <= groups.len() { return Err("Jumlah sampel terlalu sedikit untuk ANOVA.".into()); }
    let grand_mean = groups.iter().flat_map(|(_, v)| v.iter()).sum::<f64>() / n_total as f64;

    let (mut ssb, mut ssw) = (0.0, 0.0);
    let mut rows = Vec::new();
    for (name, vals) in &groups {
        let (m, var) = mean_var(vals);
        ssb += vals.len() as f64 * (m - grand_mean).powi(2);
        ssw += vals.iter().map(|x| (x - m).powi(2)).sum::<f64>();
        rows.push(vec![name.clone(), vals.len().to_string(), format_num(m), format_num(var.sqrt())]);
    }
    let (df1, df2) = ((groups.len() - 1) as f64, (n_total - groups.len()) as f64);
    let (msb, msw) = (ssb / df1, ssw / df2);
    let f = if msw > 1e-18 { msb / msw } else { 0.0 };
    let p = f_upper_p(f, df1, df2);
    let eta2 = if (ssb + ssw) > 1e-18 { ssb / (ssb + ssw) } else { 0.0 };
    let sig = p < 0.05;

    Ok(StatsResult {
        test_name: format!("One-Way ANOVA ({} kelompok)", groups.len()),
        summary: format!("Perbedaan '{}' lintas {} kelompok {} secara statistik (F = {:.3}, p = {:.4}, η² = {:.3}).",
            req.value_col, groups.len(), if sig { "SIGNIFIKAN (p < 0.05)" } else { "tidak signifikan (p ≥ 0.05)" }, f, p, eta2),
        significant: sig, p_value: p,
        metrics: vec![
            StatMetric { label: "F-Statistic".into(), value: format!("{:.4}", f) },
            StatMetric { label: "p-Value".into(), value: format!("{:.5}", p) },
            StatMetric { label: "df (Between / Within)".into(), value: format!("{} / {}", df1 as usize, df2 as usize) },
            StatMetric { label: "Eta-Squared (η²)".into(), value: format!("{:.4}", eta2) },
        ],
        headers: vec!["Kelompok".into(), "n".into(), "Mean".into(), "Std Dev".into()],
        rows,
    })
}

fn run_regression(df: &DataFrame, indices: &[usize], x_idx: usize, y_idx: usize, x_name: &str, y_name: &str) -> Result<StatsResult, String> {
    let pairs: Vec<(f64, f64)> = indices.iter().filter_map(|&r| Some((df.rows[r][x_idx].as_f64()?, df.rows[r][y_idx].as_f64()?))).collect();
    if pairs.len() < 3 { return Err("Regresi Linear membutuhkan minimal 3 pasangan nilai numerik (X dan Y).".into()); }
    let n = pairs.len() as f64;
    let (mx, my) = (pairs.iter().map(|p| p.0).sum::<f64>() / n, pairs.iter().map(|p| p.1).sum::<f64>() / n);
    let (mut sxx, mut syy, mut sxy) = (0.0, 0.0, 0.0);
    for (x, y) in &pairs { sxx += (x - mx).powi(2); syy += (y - my).powi(2); sxy += (x - mx) * (y - my); }
    if sxx <= 1e-18 { return Err(format!("Kolom X '{}' bernilai konstan; regresi tidak dapat dihitung.", x_name)); }

    let slope = sxy / sxx;
    let intercept = my - slope * mx;
    let r = if syy > 1e-18 { (sxy / (sxx * syy).sqrt()).clamp(-1.0, 1.0) } else { 0.0 };
    let r2 = r * r;
    let sse: f64 = pairs.iter().map(|(x, y)| (y - (intercept + slope * x)).powi(2)).sum();
    let se_slope = (sse / (n - 2.0) / sxx).sqrt();
    let t = if se_slope > 1e-18 { slope / se_slope } else { 0.0 };
    let p = t_two_tailed_p(t, n - 2.0);
    let sig = p < 0.05;

    Ok(StatsResult {
        test_name: format!("Regresi Linear: {} ~ {}", y_name, x_name),
        summary: format!("Persamaan: {} = {} + ({}) × {}. R² = {:.4} ({:.1}% variansi dijelaskan), p = {:.4} ({}).",
            y_name, format_num(intercept), format_num(slope), x_name, r2, r2 * 100.0, p, if sig { "signifikan" } else { "tidak signifikan" }),
        significant: sig, p_value: p,
        metrics: vec![
            StatMetric { label: "R² (Determinasi)".into(), value: format!("{:.4}", r2) },
            StatMetric { label: "Pearson r".into(), value: format!("{:.4}", r) },
            StatMetric { label: "Slope (b)".into(), value: format_num(slope) },
            StatMetric { label: "p-Value (Slope)".into(), value: format!("{:.5}", p) },
        ],
        headers: vec!["Parameter".into(), "Nilai".into()],
        rows: vec![
            vec!["Jumlah Pasangan (n)".into(), pairs.len().to_string()],
            vec!["Intercept (a)".into(), format_num(intercept)],
            vec!["Slope (b)".into(), format_num(slope)],
            vec!["Std Error (Slope)".into(), format_num(se_slope)],
            vec!["t-Statistic".into(), format!("{:.4}", t)],
            vec!["p-Value".into(), format!("{:.5}", p)],
            vec!["R-Squared (R²)".into(), format!("{:.4}", r2)],
        ],
    })
}
