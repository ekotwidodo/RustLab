//! Streaming file loader entry point, delimiter/header heuristics, and byte-counting reader.

pub mod csv_io;
pub mod excel_io;
pub mod export;
pub mod json_io;

pub use csv_io::load_csv_content;
pub use export::{export_table_csv, export_to_file};
pub use json_io::load_json_content;

use crate::dataframe::{is_null_token, DataFrame};
use serde::Serialize;
use std::collections::BTreeSet;
use std::fs;
use std::io::{self, Read};
use std::path::Path;
use std::sync::atomic::AtomicBool;

#[derive(Debug, Clone, Serialize)]
pub struct LoadProgress {
    pub stage: String,
    pub bytes_read: u64,
    pub total_bytes: u64,
    pub rows_loaded: usize,
    pub percent: f64,
    pub message: String,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct LoadOptions<'a> {
    pub sheet: Option<&'a str>,
    pub has_header_override: Option<bool>,
    pub delimiter_override: Option<char>,
    /// None = Auto safe cap (>100 MB -> 250k rows), Some(0) = All rows, Some(n) = cap at n rows.
    pub max_rows: Option<usize>,
}

pub const AUTO_LARGE_FILE_BYTES: u64 = 250 * 1024 * 1024;
pub const AUTO_LARGE_FILE_ROW_CAP: usize = 500_000;

/// Wraps any `Read` to track exact bytes consumed for live progress bars.
pub struct CountingReader<R> {
    pub inner: R,
    pub bytes_read: u64,
}

impl<R: Read> CountingReader<R> {
    pub fn new(inner: R) -> Self {
        Self { inner, bytes_read: 0 }
    }
}

impl<R: Read> Read for CountingReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.bytes_read += n as u64;
        Ok(n)
    }
}

pub fn effective_row_limit(file_size: u64, max_rows: Option<usize>) -> Option<usize> {
    match max_rows {
        Some(0) => None,
        Some(n) => Some(n),
        None if file_size >= AUTO_LARGE_FILE_BYTES => Some(AUTO_LARGE_FILE_ROW_CAP),
        None => None,
    }
}

pub fn detect_delimiter(sample: &str) -> char {
    let lines: Vec<&str> = sample.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).take(15).collect();
    if lines.is_empty() {
        return ',';
    }
    let (mut best_delim, mut best_score) = (',', 0i64);
    for &delim in &[',', ';', '\t', '|'] {
        let counts: Vec<usize> = lines.iter().map(|l| l.matches(delim).count()).collect();
        if counts[0] == 0 {
            continue;
        }
        let consistent = counts.iter().filter(|&&c| c == counts[0]).count();
        let score = (consistent as i64) * 100 + (counts[0] as i64);
        if score > best_score {
            best_score = score;
            best_delim = delim;
        }
    }
    best_delim
}

pub fn detect_has_header(rows: &[Vec<String>]) -> bool {
    if rows.len() < 2 {
        return true;
    }
    let is_num = |s: &str| {
        let t = s.trim().replace(',', "");
        !t.is_empty() && t.parse::<f64>().is_ok()
    };
    let r0_num = rows[0].iter().filter(|s| is_num(s)).count();
    let r1_num = rows[1].iter().filter(|s| is_num(s)).count();
    if r0_num == 0 && r1_num > 0 {
        return true;
    }
    if !rows[0].is_empty() && r0_num * 2 > rows[0].len() {
        return false;
    }
    let non_empty: Vec<&str> = rows[0].iter().map(|s| s.trim()).filter(|s| !is_null_token(s)).collect();
    let unique: BTreeSet<&str> = non_empty.iter().copied().collect();
    !non_empty.is_empty() && unique.len() == non_empty.len()
}

/// Dispatch file loading by extension with streaming progress & cancellation.
pub fn load_file_streaming<F>(
    path: &Path,
    opts: LoadOptions<'_>,
    cancel: &AtomicBool,
    mut on_progress: F,
) -> Result<DataFrame, String>
where
    F: FnMut(LoadProgress),
{
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    let source_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("dataset").to_string();
    let source_path = Some(path.to_string_lossy().to_string());
    let file_size = fs::metadata(path).map(|m| m.len()).unwrap_or(0);

    on_progress(LoadProgress {
        stage: "Opening".to_string(),
        bytes_read: 0,
        total_bytes: file_size,
        rows_loaded: 0,
        percent: 0.0,
        message: format!("Opening {} ({:.1} MB)...", source_name, file_size as f64 / 1_048_576.0),
    });

    match ext.as_str() {
        "xlsx" | "xls" | "xlsb" | "ods" => excel_io::load_excel_streaming(
            path, source_name, source_path, &ext, file_size, opts, cancel, &mut on_progress,
        ),
        "json" | "jsonl" | "ndjson" => json_io::load_json_streaming(
            path, source_name, source_path, &ext, file_size, opts, cancel, &mut on_progress,
        ),
        _ => {
            let fmt = if ext.is_empty() { "CSV".to_string() } else { ext.to_uppercase() };
            csv_io::load_csv_streaming(
                path, source_name, source_path, fmt, file_size, opts, cancel, &mut on_progress,
            )
        }
    }
}
