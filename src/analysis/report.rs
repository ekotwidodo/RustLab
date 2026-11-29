//! Generates a self-contained, offline printable HTML Analysis Report (Print-to-PDF ready).

use crate::analysis::{compute_summary, format_num};
use crate::dataframe::DataFrame;
use std::fs;
use std::path::Path;

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

pub fn export_html_report(df: &DataFrame, indices: &[usize], path: &Path) -> Result<String, String> {
    let sum = compute_summary(df, indices);
    let now = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

    let mut rows_html = String::new();
    for c in &sum.columns {
        let opt = |v: Option<f64>| v.map(format_num).unwrap_or_else(|| "—".into());
        rows_html.push_str(&format!(
            "<tr><td><strong>{}</strong></td><td>{}</td><td class='n'>{}</td><td class='n'>{}</td><td class='n'>{}</td><td class='n'>{}</td><td class='n'>{}</td><td class='n'>{}</td><td class='n'>{}</td><td class='n'>{}</td></tr>\n",
            esc(&c.name), format!("{:?}", c.dtype), c.count, c.null_count, c.unique_count,
            opt(c.mean), opt(c.std), opt(c.min), opt(c.median), opt(c.max)
        ));
    }

    let html = format!(
        r#"<!DOCTYPE html>
<html lang="id"><head><meta charset="utf-8"><title>Laporan Analisis — {title}</title>
<style>
body{{font-family:"Segoe UI",system-ui,sans-serif;color:#1e293b;margin:28px;font-size:13px;line-height:1.45;}}
h1{{margin:0 0 4px;font-size:20px;}} .sub{{color:#64748b;margin-bottom:18px;font-size:12px;}}
.kpis{{display:grid;grid-template-columns:repeat(4,1fr);gap:10px;margin-bottom:20px;}}
.kpi{{border:1px solid #cbd5e1;border-radius:8px;padding:10px 12px;background:#f8fafc;}}
.kpi .l{{font-size:11px;color:#64748b;text-transform:uppercase;}} .kpi .v{{font-size:18px;font-weight:700;}}
table{{width:100%;border-collapse:collapse;margin-top:8px;font-size:12px;}}
th,td{{border:1px solid #cbd5e1;padding:6px 8px;text-align:left;}} th{{background:#f1f5f9;}}
td.n{{text-align:right;font-variant-numeric:tabular-nums;}}
footer{{margin-top:24px;color:#64748b;font-size:11px;border-top:1px solid #e2e8f0;padding-top:8px;}}
@media print{{body{{margin:10mm;}} .no-print{{display:none;}}}}
</style></head><body>
<h1>Laporan Analisis Data — {title}</h1>
<div class="sub">Dibuat oleh <strong>RustLab</strong> (Eko Teguh Widodo) &bull; {now} &bull; <button class="no-print" onclick="window.print()">Cetak / Simpan PDF</button></div>
<div class="kpis">
  <div class="kpi"><div class="l">Baris Aktif</div><div class="v">{rows}</div></div>
  <div class="kpi"><div class="l">Jumlah Kolom</div><div class="v">{cols}</div></div>
  <div class="kpi"><div class="l">Total Null</div><div class="v">{nulls}</div></div>
  <div class="kpi"><div class="l">Baris Duplikat</div><div class="v">{dups}</div></div>
</div>
<h2>Statistik Deskriptif (df.describe)</h2>
<table><thead><tr><th>Kolom</th><th>Tipe</th><th>Count</th><th>Null</th><th>Unik</th><th>Mean</th><th>Std</th><th>Min</th><th>Median</th><th>Max</th></tr></thead>
<tbody>{rows_html}</tbody></table>
<footer>RustLab Offline Data Studio &bull; {title}</footer>
</body></html>"#,
        title = esc(&df.source_name), now = now,
        rows = sum.row_count, cols = sum.col_count, nulls = sum.total_nulls, dups = sum.duplicate_rows,
        rows_html = rows_html
    );

    fs::write(path, html).map_err(|e| format!("Gagal menyimpan laporan HTML: {}", e))?;
    Ok(format!("Laporan analisis tersimpan ke {}", path.display()))
}
