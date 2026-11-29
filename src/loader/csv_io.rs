//! Streaming CSV/TSV/delimited reader using 64 KB BufReader + StringInterner.

use super::{
    detect_delimiter, detect_has_header, effective_row_limit, CountingReader, LoadOptions,
    LoadProgress,
};
use crate::dataframe::{
    clean_headers, infer_column_type, parse_cell_interned, CellValue, DataFrame, StringInterner,
};
use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

pub fn load_csv_streaming<F>(
    path: &Path,
    source_name: String,
    source_path: Option<String>,
    file_format: String,
    file_size: u64,
    opts: LoadOptions<'_>,
    cancel: &AtomicBool,
    on_progress: &mut F,
) -> Result<DataFrame, String>
where
    F: FnMut(LoadProgress),
{
    // Pass 1: Read small 128 KB sample to detect delimiter & UTF-8 BOM
    let mut file = File::open(path).map_err(|e| format!("Failed to open file: {}", e))?;
    let mut sample_buf = vec![0u8; 128 * 1024];
    let n = file.read(&mut sample_buf).map_err(|e| format!("Sample read error: {}", e))?;
    sample_buf.truncate(n);

    let sample_str = String::from_utf8_lossy(&sample_buf);
    let delim = opts
        .delimiter_override
        .unwrap_or_else(|| detect_delimiter(sample_str.trim_start_matches('\u{feff}')));
    let bom_offset: u64 = if sample_buf.starts_with(&[0xEF, 0xBB, 0xBF]) { 3 } else { 0 };
    file.seek(SeekFrom::Start(bom_offset)).map_err(|e| format!("Seek error: {}", e))?;

    let row_limit = effective_row_limit(file_size, opts.max_rows);
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(delim as u8)
        .has_headers(false)
        .flexible(true)
        .from_reader(CountingReader::new(BufReader::with_capacity(64 * 1024, file)));

    // Read up to 2,000 rows for header detection & column type inference
    let mut sample_rows: Vec<Vec<String>> = Vec::with_capacity(2048);
    let mut record = csv::StringRecord::new();
    let sample_target = row_limit.map(|l| l.min(2000) + 1).unwrap_or(2001);

    while sample_rows.len() < sample_target {
        if cancel.load(Ordering::Relaxed) {
            return Err("Loading cancelled by user.".to_string());
        }
        match reader.read_record(&mut record) {
            Ok(true) if !record.iter().all(|s| s.trim().is_empty()) => {
                sample_rows.push(record.iter().map(|s| s.to_string()).collect());
            }
            Ok(true) => continue,
            Ok(false) => break,
            Err(e) => return Err(format!("CSV parse error: {}", e)),
        }
    }
    if sample_rows.is_empty() {
        return Err("File contains no readable rows.".to_string());
    }

    let has_header = opts.has_header_override.unwrap_or_else(|| detect_has_header(&sample_rows));
    let raw_headers = if has_header { sample_rows.remove(0) } else { Vec::new() };
    let max_cols = raw_headers.len().max(sample_rows.iter().map(|r| r.len()).max().unwrap_or(0));
    let headers = clean_headers(raw_headers, max_cols);
    let dtypes: Vec<_> = (0..max_cols).map(|c| infer_column_type(&sample_rows, c)).collect();

    let mut interners: Vec<StringInterner> = (0..max_cols).map(|_| StringInterner::new()).collect();
    let mut rows: Vec<Vec<CellValue>> = Vec::with_capacity(sample_rows.len().min(65536));
    for r in sample_rows {
        if row_limit.map(|lim| rows.len() >= lim).unwrap_or(false) {
            break;
        }
        let mut parsed = Vec::with_capacity(max_cols);
        for c in 0..max_cols {
            let s = r.get(c).map(|v| v.as_str()).unwrap_or("");
            parsed.push(parse_cell_interned(s, dtypes[c], Some(&mut interners[c])));
        }
        rows.push(parsed);
    }

    // Stream remaining rows directly into compact CellValue rows
    let mut truncated = false;
    let mut last_emit = Instant::now();
    loop {
        if let Some(lim) = row_limit {
            if rows.len() >= lim {
                if matches!(reader.read_record(&mut record), Ok(true)) {
                    truncated = true;
                }
                break;
            }
        }
        if rows.len() % 2048 == 0 {
            if cancel.load(Ordering::Relaxed) {
                return Err("Loading cancelled by user.".to_string());
            }
            if last_emit.elapsed() >= Duration::from_millis(80) {
                let br = reader.get_ref().bytes_read + bom_offset;
                let pct = row_limit
                    .map(|lim| ((rows.len() as f64 / lim as f64) * 100.0).min(99.0))
                    .unwrap_or_else(|| if file_size > 0 { ((br as f64 / file_size as f64) * 100.0).min(99.0) } else { 0.0 });
                on_progress(LoadProgress {
                    stage: "Streaming CSV".to_string(),
                    bytes_read: br,
                    total_bytes: file_size,
                    rows_loaded: rows.len(),
                    percent: pct,
                    message: format!("Loaded {} rows ({:.1} / {:.1} MB)...", rows.len(), br as f64 / 1_048_576.0, file_size as f64 / 1_048_576.0),
                });
                last_emit = Instant::now();
            }
        }
        match reader.read_record(&mut record) {
            Ok(true) if !record.iter().all(|s| s.trim().is_empty()) => {
                let mut parsed = Vec::with_capacity(max_cols);
                for c in 0..max_cols {
                    parsed.push(parse_cell_interned(record.get(c).unwrap_or(""), dtypes[c], Some(&mut interners[c])));
                }
                rows.push(parsed);
            }
            Ok(true) => continue,
            Ok(false) => break,
            Err(e) => return Err(format!("CSV parse error at row {}: {}", rows.len() + 1, e)),
        }
    }

    rows.shrink_to_fit();
    on_progress(LoadProgress {
        stage: "Done".to_string(),
        bytes_read: file_size,
        total_bytes: file_size,
        rows_loaded: rows.len(),
        percent: 100.0,
        message: format!("Finished loading {} rows.", rows.len()),
    });

    Ok(DataFrame {
        source_name,
        source_path,
        file_format,
        file_size_bytes: file_size,
        is_truncated: truncated,
        row_limit_applied: truncated.then_some(row_limit).flatten(),
        sheet_names: Vec::new(),
        active_sheet: None,
        has_header,
        detected_delimiter: Some(delim),
        headers,
        dtypes,
        rows,
    })
}

pub fn load_csv_content(
    content: &str,
    source_name: String,
    source_path: Option<String>,
    file_format: String,
    has_header_override: Option<bool>,
    delimiter_override: Option<char>,
) -> Result<DataFrame, String> {
    let cleaned = content.trim_start_matches('\u{feff}');
    let delim = delimiter_override.unwrap_or_else(|| detect_delimiter(cleaned));
    let mut reader = csv::ReaderBuilder::new().delimiter(delim as u8).has_headers(false).flexible(true).from_reader(cleaned.as_bytes());
    let mut all_rows = Vec::new();
    for rec in reader.records() {
        let record = rec.map_err(|e| format!("CSV parse error: {}", e))?;
        let row: Vec<String> = record.iter().map(|s| s.to_string()).collect();
        if !row.iter().all(|s| s.trim().is_empty()) {
            all_rows.push(row);
        }
    }
    if all_rows.is_empty() {
        return Err("File contains no readable rows.".to_string());
    }
    let has_header = has_header_override.unwrap_or_else(|| detect_has_header(&all_rows));
    let (raw_headers, raw_rows) = if has_header { (all_rows.remove(0), all_rows) } else { (Vec::new(), all_rows) };
    Ok(DataFrame::from_raw(source_name, source_path, file_format, content.len() as u64, Vec::new(), None, has_header, Some(delim), raw_headers, raw_rows))
}
