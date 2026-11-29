//! Excel / ODS spreadsheet reader via `calamine` with sheet selection & progress reporting.

use super::{detect_has_header, effective_row_limit, LoadOptions, LoadProgress};
use crate::dataframe::DataFrame;
use calamine::{open_workbook_auto, Data, Reader};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

fn excel_cell_to_string(cell: &Data) -> String {
    match cell {
        Data::Empty => String::new(),
        Data::String(s) => s.clone(),
        Data::Float(f) => {
            if f.fract() == 0.0 && f.abs() < 1e15 {
                format!("{}", *f as i64)
            } else {
                f.to_string()
            }
        }
        Data::Int(i) => i.to_string(),
        Data::Bool(b) => b.to_string(),
        Data::DateTime(dt) => dt
            .as_datetime()
            .map(|d| d.format("%Y-%m-%d %H:%M:%S").to_string())
            .unwrap_or_else(|| dt.to_string()),
        Data::DateTimeIso(s) | Data::DurationIso(s) => s.clone(),
        Data::Error(e) => format!("#ERR:{:?}", e),
    }
}

pub fn load_excel_streaming<F>(
    path: &Path,
    source_name: String,
    source_path: Option<String>,
    ext: &str,
    file_size: u64,
    opts: LoadOptions<'_>,
    cancel: &AtomicBool,
    on_progress: &mut F,
) -> Result<DataFrame, String>
where
    F: FnMut(LoadProgress),
{
    on_progress(LoadProgress {
        stage: "Reading Excel".to_string(),
        bytes_read: 0,
        total_bytes: file_size,
        rows_loaded: 0,
        percent: 15.0,
        message: "Decompressing spreadsheet workbook...".to_string(),
    });

    let mut workbook = open_workbook_auto(path).map_err(|e| format!("Failed to open spreadsheet: {}", e))?;
    if cancel.load(Ordering::Relaxed) {
        return Err("Loading cancelled by user.".to_string());
    }

    let sheet_names: Vec<String> = workbook.sheet_names().to_vec();
    if sheet_names.is_empty() {
        return Err("Workbook contains no sheets.".to_string());
    }

    let target_sheet = opts
        .sheet
        .filter(|s| sheet_names.iter().any(|n| n == s))
        .map(|s| s.to_string())
        .unwrap_or_else(|| sheet_names[0].clone());

    let range = workbook
        .worksheet_range(&target_sheet)
        .map_err(|e| format!("Failed to read sheet '{}': {}", target_sheet, e))?;

    let row_limit = effective_row_limit(file_size, opts.max_rows);
    let total_sheet_rows = range.height();
    let mut all_rows: Vec<Vec<String>> = Vec::new();
    let mut truncated = false;
    let mut last_emit = Instant::now();

    for (idx, r) in range.rows().enumerate() {
        if idx % 2048 == 0 {
            if cancel.load(Ordering::Relaxed) {
                return Err("Loading cancelled by user.".to_string());
            }
            if last_emit.elapsed() >= Duration::from_millis(80) {
                let pct = 20.0 + (idx as f64 / total_sheet_rows.max(1) as f64) * 75.0;
                on_progress(LoadProgress {
                    stage: "Parsing Sheet".to_string(),
                    bytes_read: file_size,
                    total_bytes: file_size,
                    rows_loaded: all_rows.len(),
                    percent: pct.min(98.0),
                    message: format!("Parsed {} / {} rows...", idx, total_sheet_rows),
                });
                last_emit = Instant::now();
            }
        }
        let row: Vec<String> = r.iter().map(excel_cell_to_string).collect();
        if row.iter().all(|s| s.trim().is_empty()) {
            continue;
        }
        if let Some(lim) = row_limit {
            if all_rows.len() > lim {
                truncated = true;
                break;
            }
        }
        all_rows.push(row);
    }

    if all_rows.is_empty() {
        return Err(format!("Sheet '{}' is empty.", target_sheet));
    }

    let has_header = opts.has_header_override.unwrap_or_else(|| detect_has_header(&all_rows));
    let (raw_headers, raw_rows) = if has_header {
        (all_rows.remove(0), all_rows)
    } else {
        (Vec::new(), all_rows)
    };

    let mut df = DataFrame::from_raw(
        source_name,
        source_path,
        ext.to_uppercase(),
        file_size,
        sheet_names,
        Some(target_sheet),
        has_header,
        None,
        raw_headers,
        raw_rows,
    );
    df.is_truncated = truncated;
    df.row_limit_applied = truncated.then_some(row_limit).flatten();
    Ok(df)
}
