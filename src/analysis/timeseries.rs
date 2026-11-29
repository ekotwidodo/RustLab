//! Time-Series resampling (Day, Month, Quarter, Year), Moving Average, and Period Growth (%).

use crate::analysis::{format_num, TableResult};
use crate::dataframe::DataFrame;
use chrono::{Datelike, NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeSeriesRequest {
    pub date_col: String,
    pub value_col: String,
    pub freq: String,       // "day" | "month" | "quarter" | "year"
    pub agg: String,        // "sum" | "mean" | "count"
    pub ma_window: Option<usize>,
}

fn parse_any_date(raw: &str) -> Option<NaiveDate> {
    let t = raw.trim();
    if t.len() < 8 { return None; }
    let d_fmts = ["%Y-%m-%d", "%Y/%m/%d", "%d-%m-%Y", "%d/%m/%Y", "%m/%d/%Y"];
    for f in d_fmts {
        if let Ok(d) = NaiveDate::parse_from_str(t, f) { return Some(d); }
    }
    let dt_fmts = ["%Y-%m-%d %H:%M:%S", "%Y-%m-%dT%H:%M:%S", "%d/%m/%Y %H:%M:%S"];
    for f in dt_fmts {
        if let Ok(dt) = NaiveDateTime::parse_from_str(t, f) { return Some(dt.date()); }
    }
    if t.len() >= 10 {
        if let Ok(d) = NaiveDate::parse_from_str(&t[..10], "%Y-%m-%d") { return Some(d); }
    }
    None
}

fn bucket_key(d: NaiveDate, freq: &str) -> String {
    match freq {
        "day" => format!("{:04}-{:02}-{:02}", d.year(), d.month(), d.day()),
        "quarter" => format!("{:04}-Q{}", d.year(), (d.month() - 1) / 3 + 1),
        "year" => format!("{:04}", d.year()),
        _ => format!("{:04}-{:02}", d.year(), d.month()),
    }
}

pub fn run_timeseries(df: &DataFrame, indices: &[usize], req: &TimeSeriesRequest) -> Result<TableResult, String> {
    let d_idx = df.col_index(&req.date_col).ok_or_else(|| format!("Kolom tanggal '{}' tidak ditemukan.", req.date_col))?;
    let v_idx = df.col_index(&req.value_col).ok_or_else(|| format!("Kolom nilai '{}' tidak ditemukan.", req.value_col))?;

    let mut buckets: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for &r in indices {
        let ds = df.rows[r][d_idx].to_display_string();
        let Some(date) = parse_any_date(&ds) else { continue; };
        let val = if req.agg == "count" { 1.0 } else {
            let Some(v) = df.rows[r][v_idx].as_f64() else { continue; };
            v
        };
        buckets.entry(bucket_key(date, &req.freq)).or_default().push(val);
    }
    if buckets.is_empty() {
        return Err(format!("Tidak ada tanggal valid yang terbaca di kolom '{}'.", req.date_col));
    }

    let win = req.ma_window.unwrap_or(3).clamp(2, 24);
    let series: Vec<(String, f64, usize)> = buckets.into_iter().map(|(k, vals)| {
        let agg_v = match req.agg.as_str() {
            "mean" => vals.iter().sum::<f64>() / vals.len() as f64,
            "count" => vals.len() as f64,
            _ => vals.iter().sum(),
        };
        (k, agg_v, vals.len())
    }).collect();

    let mut rows = Vec::with_capacity(series.len());
    for i in 0..series.len() {
        let (ref period, val, cnt) = series[i];
        let ma = if i + 1 >= win {
            let sum: f64 = series[(i + 1 - win)..=i].iter().map(|x| x.1).sum();
            format_num(sum / win as f64)
        } else { String::new() };
        let growth = if i > 0 && series[i - 1].1.abs() > 1e-12 {
            format!("{:+.2}%", ((val - series[i - 1].1) / series[i - 1].1.abs()) * 100.0)
        } else { String::new() };
        rows.push(vec![period.clone(), cnt.to_string(), format_num(val), ma, growth]);
    }

    let row_count = rows.len();
    Ok(TableResult {
        headers: vec!["Periode".into(), "Baris (n)".into(), format!("{}({})", req.agg, req.value_col), format!("MA-{}", win), "Growth (%)".into()],
        rows,
        row_count,
    })
}
