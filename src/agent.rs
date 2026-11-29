//! 100% Offline, Context-Aware Data Analyst AI Agent with strict scope guardrails.
//! Only answers data-analysis questions grounded in the currently loaded DataFrame;
//! explicitly refuses non-analysis requests (e.g. creating projects, system commands, general trivia).

use crate::analysis::{compute_correlation, compute_summary, run_group_by, AggSpec, GroupByRequest};
use crate::dataframe::{ColumnType, DataFrame};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentResponse {
    pub allowed: bool,
    pub title: String,
    pub answer: String,
    pub suggestions: Vec<String>,
}

/// Reject out-of-scope requests (project creation, system tasks, general non-data queries).
fn is_out_of_scope(q: &str) -> bool {
    let blocked = [
        "buat project", "buatkan project", "bikin project", "create project", "new project",
        "buat proyek", "bikin proyek", "hapus file", "delete file", "buka browser",
        "open website", "buat website", "tulis kode html", "siapa presiden", "cuaca hari ini",
        "resep masakan", "ceritakan lelucon", "tell me a joke",
    ];
    blocked.iter().any(|b| q.contains(b))
}

fn is_analysis_intent(q: &str, mentioned_cols: &[String]) -> bool {
    if !mentioned_cols.is_empty() {
        return true;
    }
    let allowed = [
        "ringkasan", "summary", "insight", "analisis", "analyze", "statistik", "stats",
        "describe", "info", "rata", "mean", "median", "min", "max", "sum", "total", "std",
        "korelasi", "correlation", "corr", "hubungan", "outlier", "anomali", "anomaly",
        "null", "kosong", "missing", "duplikat", "duplicate", "kualitas", "quality",
        "tertinggi", "terbesar", "terendah", "top", "ranking", "distribusi", "distribution",
        "grafik", "chart", "visualisasi", "visualization", "crosstab", "tabulasi",
        "kolom", "column", "baris", "row", "data", "bandingkan", "compare",
    ];
    allowed.iter().any(|k| q.contains(k))
}

/// Answer a user prompt strictly within the context of the active dataset.
pub fn answer_data_question(df: &DataFrame, row_indices: &[usize], prompt: &str) -> AgentResponse {
    let q = prompt.trim().to_lowercase();
    let default_suggestions = vec![
        "Ringkasan & insight utama data ini".into(),
        "Cek korelasi terkuat antar kolom numerik".into(),
        "Deteksi outlier / anomali (IQR)".into(),
        "Audit kualitas data (missing & duplikat)".into(),
        "Rekomendasi grafik & Cross-Tab terbaik".into(),
    ];

    if q.is_empty() || is_out_of_scope(&q) {
        return AgentResponse {
            allowed: false,
            title: "Di Luar Cakupan Data Analyst Agent".into(),
            answer: "Maaf, saya adalah **RustLab Data Analyst Agent**. Saya **hanya** dapat menganalisis dataset yang sedang terbuka (ringkasan, statistik, korelasi, outlier, kualitas data, ranking, dan rekomendasi visualisasi).\n\nSaya tidak dapat membuat project, mengubah file sistem, atau menjawab topik di luar konteks data aktif.".into(),
            suggestions: default_suggestions,
        };
    }

    // Detect any column names from the active dataset referenced in the prompt
    let mentioned_cols: Vec<String> = df
        .headers
        .iter()
        .filter(|h| q.contains(&h.to_lowercase()))
        .cloned()
        .collect();

    if !is_analysis_intent(&q, &mentioned_cols) {
        return AgentResponse {
            allowed: false,
            title: "Pertanyaan Tidak Berkaitan dengan Analisis Data".into(),
            answer: format!(
                "Pertanyaan Anda tidak merujuk pada analisis statistik maupun kolom pada dataset **{}**.\n\nKolom yang tersedia: `{}`.",
                df.source_name,
                df.headers.iter().take(12).cloned().collect::<Vec<_>>().join("`, `")
            ),
            suggestions: default_suggestions,
        };
    }

    let summary = compute_summary(df, row_indices);

    // 1. Correlation analysis
    if q.contains("korelasi") || q.contains("corr") || q.contains("hubungan") {
        let corr = compute_correlation(df, row_indices);
        let mut pairs = Vec::new();
        for i in 0..corr.columns.len() {
            for j in (i + 1)..corr.columns.len() {
                if let Some(r) = corr.matrix[i][j] {
                    pairs.push((corr.columns[i].clone(), corr.columns[j].clone(), r));
                }
            }
        }
        pairs.sort_by(|a, b| b.2.abs().partial_cmp(&a.2.abs()).unwrap_or(std::cmp::Ordering::Equal));
        let lines = if pairs.is_empty() {
            "Dataset ini memiliki kurang dari 2 kolom numerik sehingga korelasi Pearson tidak dapat dihitung.".to_string()
        } else {
            pairs.iter().take(6).map(|(a, b, r)| {
                let strength = if r.abs() >= 0.7 { "Sangat Kuat" } else if r.abs() >= 0.4 { "Sedang" } else { "Lemah" };
                format!("- **{}** ↔ **{}**: `r = {:.3}` ({})", a, b, r, strength)
            }).collect::<Vec<_>>().join("\n")
        };
        return AgentResponse { allowed: true, title: "Analisis Korelasi Pearson".into(), answer: lines, suggestions: default_suggestions };
    }

    // 2. IQR Outlier detection
    if q.contains("outlier") || q.contains("anomali") || q.contains("anomaly") {
        let mut findings = Vec::new();
        for (c_idx, col) in summary.columns.iter().enumerate() {
            if let (Some(q1), Some(q3)) = (col.q25, col.q75) {
                let iqr = q3 - q1;
                if iqr <= 1e-12 { continue; }
                let (lo, hi) = (q1 - 1.5 * iqr, q3 + 1.5 * iqr);
                let out_cnt = row_indices.iter().filter_map(|&r| df.rows[r][c_idx].as_f64()).filter(|&v| v < lo || v > hi).count();
                if out_cnt > 0 {
                    findings.push(format!("- **{}**: **{} outlier** (batas normal `{:.2}` – `{:.2}`)", col.name, out_cnt, lo, hi));
                }
            }
        }
        let ans = if findings.is_empty() {
            "Tidak ditemukan outlier signifikan (metode 1.5× IQR) pada kolom numerik dataset aktif.".into()
        } else {
            format!("Hasil deteksi outlier (metode 1.5× IQR):\n{}", findings.join("\n"))
        };
        return AgentResponse { allowed: true, title: "Deteksi Outlier (IQR)".into(), answer: ans, suggestions: default_suggestions };
    }

    // 3. Data quality audit (nulls + duplicates)
    if q.contains("null") || q.contains("kosong") || q.contains("missing") || q.contains("duplikat") || q.contains("kualitas") || q.contains("quality") {
        let null_cols: Vec<String> = summary.columns.iter().filter(|c| c.null_count > 0)
            .map(|c| format!("- **{}**: {} null ({:.1}%)", c.name, c.null_count, c.null_pct)).collect();
        let mut ans = format!("**Audit Kualitas Data ({} baris × {} kolom):**\n- Total sel kosong (null): **{}**\n- Baris duplikat: **{}**\n", summary.row_count, summary.col_count, summary.total_nulls, summary.duplicate_rows);
        if !null_cols.is_empty() { ans.push_str("\nKolom dengan nilai kosong:\n"); ans.push_str(&null_cols.join("\n")); }
        ans.push_str("\n\n**Rekomendasi:** Buka tab **Transform** untuk menjalankan `Fill Nulls`, `Drop Nulls`, atau `Dedup`.");
        return AgentResponse { allowed: true, title: "Audit Kualitas Data".into(), answer: ans, suggestions: default_suggestions };
    }

    // 4. Visualization / Cross-Tab recommendation
    if q.contains("grafik") || q.contains("chart") || q.contains("visualisasi") || q.contains("crosstab") || q.contains("tabulasi") {
        let cats: Vec<&str> = summary.columns.iter().filter(|c| matches!(c.dtype, ColumnType::Text | ColumnType::Boolean | ColumnType::Date) && c.unique_count <= 30).map(|c| c.name.as_str()).collect();
        let nums: Vec<&str> = summary.columns.iter().filter(|c| matches!(c.dtype, ColumnType::Integer | ColumnType::Float)).map(|c| c.name.as_str()).collect();
        let mut recs = Vec::new();
        if let (Some(c), Some(n)) = (cats.first(), nums.first()) {
            recs.push(format!("- **Bar Chart**: X = `{}` × Y = `sum({})` untuk membandingkan kategori.", c, n));
        }
        if nums.len() >= 2 {
            recs.push(format!("- **Scatter Plot**: `{}` vs `{}` untuk melihat korelasi numerik.", nums[0], nums[1]));
        }
        if cats.len() >= 2 {
            recs.push(format!("- **Multi-Variable Cross-Tab**: drag `{}` ke *Rows* dan `{}` ke *Columns* di tab **Cross-Tab**.", cats[0], cats[1]));
        }
        if let Some(n) = nums.first() {
            recs.push(format!("- **Histogram**: cek distribusi nilai kolom `{}`.", n));
        }
        return AgentResponse { allowed: true, title: "Rekomendasi Visualisasi & Tabulasi".into(), answer: recs.join("\n"), suggestions: default_suggestions };
    }

    // 5. Column-specific or GroupBy ranking query
    if !mentioned_cols.is_empty() {
        let cat_col = mentioned_cols.iter().find(|n| df.col_index(n).map(|i| !matches!(df.dtypes[i], ColumnType::Integer | ColumnType::Float)).unwrap_or(false));
        let num_col = mentioned_cols.iter().find(|n| df.col_index(n).map(|i| matches!(df.dtypes[i], ColumnType::Integer | ColumnType::Float)).unwrap_or(false));
        if let (Some(cat), Some(num)) = (cat_col, num_col) {
            if let Ok(gb) = run_group_by(df, row_indices, &GroupByRequest { group_cols: vec![cat.clone()], aggs: vec![AggSpec { column: num.clone(), func: "sum".into() }] }) {
                let mut rows = gb.rows;
                rows.sort_by(|a, b| b[2].parse::<f64>().unwrap_or(0.0).partial_cmp(&a[2].parse::<f64>().unwrap_or(0.0)).unwrap_or(std::cmp::Ordering::Equal));
                let top = rows.iter().take(6).map(|r| format!("- **{}**: total `{}` ({} baris)", r[0], r[2], r[1])).collect::<Vec<_>>().join("\n");
                return AgentResponse { allowed: true, title: format!("Ranking {} berdasarkan {}", cat, num), answer: top, suggestions: default_suggestions };
            }
        }
        let target = &mentioned_cols[0];
        if let Some(col) = summary.columns.iter().find(|c| &c.name == target) {
            let mut ans = format!("**Profil Kolom `{}` ({})**:\n- Terisi: **{}** | Null: **{}** ({:.1}%) | Unik: **{}**", col.name, col.dtype, col.count, col.null_count, col.null_pct, col.unique_count);
            if let (Some(m), Some(med), Some(mn), Some(mx)) = (col.mean, col.median, col.min, col.max) {
                ans.push_str(&format!("\n- Mean: `{:.2}` | Median: `{:.2}` | Min: `{:.2}` | Max: `{:.2}`", m, med, mn, mx));
            }
            if !col.top_values.is_empty() {
                ans.push_str("\n- Nilai terbanyak: ");
                ans.push_str(&col.top_values.iter().take(4).map(|v| format!("`{}` ({})", v.value, v.count)).collect::<Vec<_>>().join(", "));
            }
            return AgentResponse { allowed: true, title: format!("Analisis Kolom {}", col.name), answer: ans, suggestions: default_suggestions };
        }
    }

    // 6. Default Executive Summary & Key Insights
    let num_names: Vec<&str> = summary.columns.iter().filter(|c| matches!(c.dtype, ColumnType::Integer | ColumnType::Float)).take(5).map(|c| c.name.as_str()).collect();
    let num_joined = if num_names.is_empty() { "-".to_string() } else { num_names.join("`, `") };
    let ans = format!(
        "**Ringkasan Dataset `{}`:**\n- Dimensi: **{} baris × {} kolom** ({} numerik, {} kategorikal/teks)\n- Kualitas: **{}** sel null, **{}** baris duplikat\n- Kolom numerik utama: `{}`\n\nTanyakan analisis spesifik (mis. *\"korelasi\"*, *\"deteksi outlier\"*, atau sebutkan nama kolom seperti *\"analisis {}\"*).",
        df.source_name, summary.row_count, summary.col_count, summary.numeric_cols, summary.categorical_cols,
        summary.total_nulls, summary.duplicate_rows,
        num_joined,
        df.headers.first().map(|s| s.as_str()).unwrap_or("kolom")
    );
    AgentResponse { allowed: true, title: "Ringkasan & Insight Dataset".into(), answer: ans, suggestions: default_suggestions }
}
