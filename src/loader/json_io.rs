//! Streaming JSONL/NDJSON and standard JSON array/object loader.

use super::{effective_row_limit, CountingReader, LoadOptions, LoadProgress};
use crate::dataframe::DataFrame;
use serde_json::Value;
use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

fn json_value_to_string(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

pub fn load_json_streaming<F>(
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
    let row_limit = effective_row_limit(file_size, opts.max_rows);

    // Line-by-line streaming for JSONL / NDJSON
    if ext == "jsonl" || ext == "ndjson" {
        let file = File::open(path).map_err(|e| format!("Failed to open file: {}", e))?;
        let mut reader = BufReader::with_capacity(64 * 1024, CountingReader::new(file));
        let mut headers: Vec<String> = Vec::new();
        let mut seen = BTreeSet::new();
        let mut objects: Vec<serde_json::Map<String, Value>> = Vec::new();
        let mut line = String::new();
        let mut truncated = false;
        let mut last_emit = Instant::now();

        loop {
            line.clear();
            if reader.read_line(&mut line).map_err(|e| format!("Read error: {}", e))? == 0 {
                break;
            }
            let trimmed = line.trim_start_matches('\u{feff}').trim();
            if trimmed.is_empty() {
                continue;
            }
            if row_limit.map(|lim| objects.len() >= lim).unwrap_or(false) {
                truncated = true;
                break;
            }
            if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(trimmed) {
                for k in map.keys() {
                    if seen.insert(k.clone()) {
                        headers.push(k.clone());
                    }
                }
                objects.push(map);
            }
            if objects.len() % 2048 == 0 {
                if cancel.load(Ordering::Relaxed) {
                    return Err("Loading cancelled by user.".to_string());
                }
                if last_emit.elapsed() >= Duration::from_millis(80) {
                    let br = reader.get_ref().bytes_read;
                    let pct = if file_size > 0 { ((br as f64 / file_size as f64) * 100.0).min(99.0) } else { 0.0 };
                    on_progress(LoadProgress {
                        stage: "Streaming JSONL".to_string(),
                        bytes_read: br,
                        total_bytes: file_size,
                        rows_loaded: objects.len(),
                        percent: pct,
                        message: format!("Loaded {} JSON records...", objects.len()),
                    });
                    last_emit = Instant::now();
                }
            }
        }
        if objects.is_empty() {
            return Err("No JSONL records found.".to_string());
        }
        let raw_rows: Vec<Vec<String>> = objects
            .iter()
            .map(|o| headers.iter().map(|h| o.get(h).map(json_value_to_string).unwrap_or_default()).collect())
            .collect();
        let mut df = DataFrame::from_raw(source_name, source_path, ext.to_uppercase(), file_size, Vec::new(), None, true, None, headers, raw_rows);
        df.is_truncated = truncated;
        df.row_limit_applied = truncated.then_some(row_limit).flatten();
        return Ok(df);
    }

    if file_size > 512 * 1024 * 1024 && row_limit.is_some() {
        return Err("Single-array JSON exceeds 512 MB. Convert to NDJSON/CSV for low-memory streaming.".to_string());
    }
    on_progress(LoadProgress {
        stage: "Reading JSON".to_string(),
        bytes_read: 0,
        total_bytes: file_size,
        rows_loaded: 0,
        percent: 25.0,
        message: "Parsing JSON file...".to_string(),
    });
    let content = fs::read_to_string(path).map_err(|e| format!("Failed to read JSON: {}", e))?;
    if cancel.load(Ordering::Relaxed) {
        return Err("Loading cancelled by user.".to_string());
    }
    let mut df = load_json_content(&content, source_name, source_path, ext.to_uppercase())?;
    df.file_size_bytes = file_size;
    if let Some(lim) = row_limit {
        if df.rows.len() > lim {
            df.rows.truncate(lim);
            df.is_truncated = true;
            df.row_limit_applied = Some(lim);
        }
    }
    Ok(df)
}

pub fn load_json_content(
    content: &str,
    source_name: String,
    source_path: Option<String>,
    file_format: String,
) -> Result<DataFrame, String> {
    let trimmed = content.trim_start_matches('\u{feff}').trim();
    let objects: Vec<serde_json::Map<String, Value>> = if trimmed.starts_with('[') {
        match serde_json::from_str::<Value>(trimmed).map_err(|e| format!("Invalid JSON array: {}", e))? {
            Value::Array(arr) => arr
                .into_iter()
                .map(|v| match v {
                    Value::Object(m) => m,
                    other => {
                        let mut m = serde_json::Map::new();
                        m.insert("value".to_string(), other);
                        m
                    }
                })
                .collect(),
            _ => return Err("Expected JSON array.".to_string()),
        }
    } else if trimmed.starts_with('{') {
        if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(trimmed) {
            if let Some(arr) = map.values().find_map(|v| v.as_array()) {
                arr.iter().filter_map(|v| v.as_object().cloned()).collect()
            } else {
                vec![map]
            }
        } else {
            trimmed
                .lines()
                .filter(|l| !l.trim().is_empty())
                .filter_map(|l| serde_json::from_str::<Value>(l).ok())
                .filter_map(|v| v.as_object().cloned())
                .collect()
        }
    } else {
        return Err("Unsupported JSON structure.".to_string());
    };

    if objects.is_empty() {
        return Err("No JSON records found.".to_string());
    }
    let mut headers = Vec::new();
    let mut seen = BTreeSet::new();
    for obj in &objects {
        for k in obj.keys() {
            if seen.insert(k.clone()) {
                headers.push(k.clone());
            }
        }
    }
    let raw_rows: Vec<Vec<String>> = objects
        .iter()
        .map(|o| headers.iter().map(|h| o.get(h).map(json_value_to_string).unwrap_or_default()).collect())
        .collect();
    Ok(DataFrame::from_raw(source_name, source_path, file_format, content.len() as u64, Vec::new(), None, true, None, headers, raw_rows))
}
