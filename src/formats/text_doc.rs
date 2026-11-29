//! Tabular XML, structured Log parser, safe 2 MB Text/Markdown reader, and Image preview encoder.

use super::{ImageDocPayload, TextDocPayload};
use crate::dataframe::DataFrame;
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read};
use std::path::Path;

pub fn parse_xml_tabular(
    content: &str,
    source_name: String,
    source_path: Option<String>,
    file_size_bytes: u64,
    max_rows: usize,
) -> Result<DataFrame, String> {
    let elem_re = regex::Regex::new(r"<([A-Za-z0-9_:\-]+)>([^<]+)</([A-Za-z0-9_:\-]+)>").unwrap();
    let (mut rows, mut headers, mut seen) = (Vec::new(), Vec::new(), HashSet::new());
    let mut current: HashMap<String, String> = HashMap::new();

    for cap in elem_re.captures_iter(content) {
        let (open, val, close) = (cap.get(1).unwrap().as_str(), cap.get(2).unwrap().as_str().trim(), cap.get(3).unwrap().as_str());
        if open != close { continue; }
        if current.contains_key(open) {
            rows.push(std::mem::take(&mut current));
            if rows.len() >= max_rows { break; }
        }
        if seen.insert(open.to_string()) { headers.push(open.to_string()); }
        current.insert(open.to_string(), val.to_string());
    }
    if !current.is_empty() && rows.len() < max_rows { rows.push(current); }
    if rows.is_empty() {
        return Err("No tabular elements found in XML.".to_string());
    }

    let raw_rows: Vec<Vec<String>> = rows
        .into_iter()
        .map(|r| headers.iter().map(|h| r.get(h).cloned().unwrap_or_default()).collect())
        .collect();
    Ok(DataFrame::from_raw(source_name, source_path, "XML".to_string(), file_size_bytes, Vec::new(), None, true, None, headers, raw_rows))
}

pub fn parse_log_tabular(
    path: &Path,
    source_name: String,
    source_path: Option<String>,
    file_size_bytes: u64,
    max_rows: usize,
) -> Result<DataFrame, String> {
    let reader = BufReader::with_capacity(64 * 1024, File::open(path).map_err(|e| format!("Open log error: {}", e))?);
    let ts_re = regex::Regex::new(r"(\d{4}-\d{2}-\d{2}[T ]\d{2}:\d{2}:\d{2}(?:\.\d+)?)").unwrap();
    let lvl_re = regex::Regex::new(r"\b(TRACE|DEBUG|INFO|WARN|WARNING|ERROR|FATAL|CRITICAL)\b").unwrap();

    let (mut raw_rows, mut truncated) = (Vec::new(), false);
    for (idx, line_res) in reader.lines().enumerate() {
        let line = line_res.map_err(|e| format!("Read error: {}", e))?;
        if line.trim().is_empty() { continue; }
        if raw_rows.len() >= max_rows { truncated = true; break; }
        let ts = ts_re.captures(&line).and_then(|c| c.get(1)).map(|m| m.as_str().to_string()).unwrap_or_default();
        let lvl = lvl_re.captures(&line).and_then(|c| c.get(1)).map(|m| m.as_str().to_string()).unwrap_or_else(|| "INFO".to_string());
        raw_rows.push(vec![(idx + 1).to_string(), ts, lvl, line]);
    }

    let mut df = DataFrame::from_raw(
        source_name, source_path, "LOG".to_string(), file_size_bytes, Vec::new(), None, true, None,
        vec!["line_no".into(), "timestamp".into(), "level".into(), "message".into()], raw_rows,
    );
    df.is_truncated = truncated;
    df.row_limit_applied = truncated.then_some(max_rows);
    Ok(df)
}

/// Safe text/markdown preview capped at 2 MB so huge text files never spike RAM.
pub fn load_text_document(path: &Path, ext: &str) -> Result<TextDocPayload, String> {
    let source_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("document").to_string();
    let file_size_bytes = fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let max_bytes: usize = 2 * 1024 * 1024;

    let mut buf = Vec::with_capacity((file_size_bytes as usize).min(max_bytes));
    File::open(path)
        .map_err(|e| format!("Failed to open file: {}", e))?
        .take(max_bytes as u64)
        .read_to_end(&mut buf)
        .map_err(|e| format!("Failed to read file: {}", e))?;

    let content = String::from_utf8_lossy(&buf).trim_start_matches('\u{feff}').to_string();
    Ok(TextDocPayload {
        source_name,
        source_path: Some(path.to_string_lossy().to_string()),
        file_format: ext.to_uppercase(),
        file_size_bytes,
        line_count: content.lines().count(),
        word_count: content.split_whitespace().count(),
        char_count: content.chars().count(),
        is_truncated: file_size_bytes as usize > max_bytes,
        language: ext.to_lowercase(),
        content,
    })
}

pub fn load_image_document(path: &Path, ext: &str) -> Result<ImageDocPayload, String> {
    let source_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("image").to_string();
    let bytes = fs::read(path).map_err(|e| format!("Failed to read image: {}", e))?;
    let file_size_bytes = bytes.len() as u64;
    if file_size_bytes > 25 * 1024 * 1024 {
        return Err("Image file exceeds 25 MB preview limit.".to_string());
    }
    let mime = match ext {
        "png" => "image/png", "jpg" | "jpeg" => "image/jpeg", "gif" => "image/gif",
        "webp" => "image/webp", "svg" => "image/svg+xml", "bmp" => "image/bmp",
        "ico" => "image/x-icon", _ => "application/octet-stream",
    };
    Ok(ImageDocPayload {
        source_name,
        source_path: Some(path.to_string_lossy().to_string()),
        file_format: ext.to_uppercase(),
        file_size_bytes,
        data_url: format!("data:{};base64,{}", mime, encode_base64(&bytes)),
    })
}

fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let t = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((t >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((t >> 12) & 0x3F) as usize] as char);
        out.push(if chunk.len() > 1 { TABLE[((t >> 6) & 0x3F) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[(t & 0x3F) as usize] as char } else { '=' });
    }
    out
}
