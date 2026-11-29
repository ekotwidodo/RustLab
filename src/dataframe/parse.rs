//! Header cleaning, automatic column type inference, and interned cell parsing.

use super::{CellValue, ColumnType, StringInterner};
use std::collections::HashSet;
use std::sync::Arc;

pub fn is_null_token(s: &str) -> bool {
    let t = s.trim();
    t.is_empty()
        || t.eq_ignore_ascii_case("null")
        || t.eq_ignore_ascii_case("na")
        || t.eq_ignore_ascii_case("n/a")
        || t.eq_ignore_ascii_case("nan")
        || t.eq_ignore_ascii_case("none")
        || t == "-"
}

fn looks_like_bool(s: &str) -> Option<bool> {
    match s.trim().to_ascii_lowercase().as_str() {
        "true" | "yes" | "y" => Some(true),
        "false" | "no" | "n" => Some(false),
        _ => None,
    }
}

fn looks_like_date(s: &str) -> bool {
    let t = s.trim();
    if t.len() < 8 || t.len() > 32 { return false; }
    let fmts = ["%Y-%m-%d", "%Y/%m/%d", "%d-%m-%Y", "%d/%m/%Y", "%m/%d/%Y", "%Y-%m-%d %H:%M:%S", "%Y-%m-%dT%H:%M:%S"];
    fmts.iter().any(|f| chrono::NaiveDate::parse_from_str(t, f).is_ok() || chrono::NaiveDateTime::parse_from_str(t, f).is_ok())
}

pub fn clean_headers(raw: Vec<String>, col_count: usize) -> Vec<String> {
    let (mut result, mut seen) = (Vec::with_capacity(col_count), HashSet::new());
    for i in 0..col_count {
        let base = raw.get(i).map(|s| s.trim().trim_start_matches('\u{feff}').to_string())
            .filter(|s| !s.is_empty()).unwrap_or_else(|| format!("col_{}", i + 1));
        let (mut cand, mut suffix) = (base.clone(), 2usize);
        while seen.contains(&cand) { cand = format!("{}_{}", base, suffix); suffix += 1; }
        seen.insert(cand.clone());
        result.push(cand);
    }
    result
}

pub fn infer_column_type(raw_rows: &[Vec<String>], col_idx: usize) -> ColumnType {
    let (mut non_null, mut int_ok, mut float_ok, mut bool_ok, mut date_ok) = (0, 0, 0, 0, 0);
    for row in raw_rows.iter().take(2000) {
        let val = row.get(col_idx).map(|s| s.as_str()).unwrap_or("");
        if is_null_token(val) { continue; }
        non_null += 1;
        let cleaned = val.trim().replace(',', "");
        if cleaned.parse::<i64>().is_ok() { int_ok += 1; float_ok += 1; }
        else if cleaned.parse::<f64>().is_ok() { float_ok += 1; }
        if looks_like_bool(val).is_some() { bool_ok += 1; }
        if looks_like_date(val) { date_ok += 1; }
    }
    if non_null == 0 { return ColumnType::Text; }
    let threshold = ((non_null as f64) * 0.92).ceil() as usize;
    if int_ok >= threshold { ColumnType::Integer }
    else if float_ok >= threshold { ColumnType::Float }
    else if bool_ok >= threshold { ColumnType::Boolean }
    else if date_ok >= threshold { ColumnType::Date }
    else { ColumnType::Text }
}

pub fn parse_cell(raw: &str, dtype: ColumnType) -> CellValue {
    parse_cell_interned(raw, dtype, None)
}

pub fn parse_cell_interned(raw: &str, dtype: ColumnType, interner: Option<&mut StringInterner>) -> CellValue {
    if is_null_token(raw) { return CellValue::Null; }
    let trimmed = raw.trim();
    let make_text = |s: &str, int: Option<&mut StringInterner>| -> CellValue {
        match int { Some(i) => CellValue::Text(i.intern(s)), None => CellValue::Text(Arc::from(s)) }
    };
    match dtype {
        ColumnType::Integer => trimmed.replace(',', "").parse::<i64>().map(CellValue::Int)
            .or_else(|_| trimmed.replace(',', "").parse::<f64>().map(|f| CellValue::Int(f.round() as i64)))
            .unwrap_or_else(|_| make_text(trimmed, interner)),
        ColumnType::Float => trimmed.replace(',', "").parse::<f64>().map(CellValue::Float)
            .unwrap_or_else(|_| make_text(trimmed, interner)),
        ColumnType::Boolean => looks_like_bool(trimmed).map(CellValue::Bool)
            .unwrap_or_else(|| make_text(trimmed, interner)),
        ColumnType::Date | ColumnType::Text => make_text(trimmed, interner),
    }
}
