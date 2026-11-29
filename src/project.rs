//! `.rlab` project serialization with reproducible transform recipes and optional portable
//! gzip+base64 embedded data snapshots (zero extra dependencies).

use crate::dataframe::{DataFrame, FilterCondition};
use crate::loader::load_csv_content;
use crate::transform::TransformRequest;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{Read, Write};
use std::path::Path;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CrosstabConfig {
    pub row_cols: Vec<String>,
    pub col_cols: Vec<String>,
    pub value_col: Option<String>,
    pub agg_func: String,
    pub display_mode: String,
    pub chart_mode: String,
    pub heatmap: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VizConfig {
    pub chart_type: String,
    pub x_col: String,
    pub y_col: String,
    pub agg_func: String,
    pub bins: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RustLabProject {
    pub version: u32,
    pub name: String,
    pub description: String,
    pub created_at: String,
    pub updated_at: String,
    pub source_path: Option<String>,
    pub sample_name: Option<String>,
    pub sheet: Option<String>,
    pub has_header: Option<bool>,
    pub active_tab: String,
    pub search: String,
    pub filters: Vec<FilterCondition>,
    pub filter_logic: String,
    pub sort_col: Option<String>,
    pub sort_dir: String,
    pub crosstab: CrosstabConfig,
    pub viz: VizConfig,
    pub theme: String,
    #[serde(default)]
    pub transforms: Vec<TransformRequest>,
    #[serde(default)]
    pub embedded_csv_gz_b64: Option<String>,
}

impl RustLabProject {
    pub fn new_blank(name: String) -> Self {
        let now = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        Self {
            version: 2, name, description: String::new(), created_at: now.clone(), updated_at: now,
            source_path: None, sample_name: None, sheet: None, has_header: None,
            active_tab: "explorer".into(), search: String::new(), filters: Vec::new(),
            filter_logic: "AND".into(), sort_col: None, sort_dir: "asc".into(),
            crosstab: CrosstabConfig {
                row_cols: Vec::new(), col_cols: Vec::new(), value_col: None,
                agg_func: "count".into(), display_mode: "value".into(), chart_mode: "stacked".into(), heatmap: true,
            },
            viz: VizConfig { chart_type: "bar".into(), x_col: String::new(), y_col: String::new(), agg_func: "sum".into(), bins: 15 },
            theme: "light".into(), transforms: Vec::new(), embedded_csv_gz_b64: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectFilePayload {
    pub path: String,
    pub project: RustLabProject,
}

pub fn save_project_to_path(path: &Path, project: &mut RustLabProject) -> Result<(), String> {
    project.version = 2;
    project.updated_at = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    if project.created_at.is_empty() { project.created_at = project.updated_at.clone(); }
    let json = serde_json::to_string_pretty(project).map_err(|e| format!("Serialize error: {}", e))?;
    fs::write(path, json).map_err(|e| format!("Failed to save .rlab project: {}", e))
}

pub fn load_project_from_path(path: &Path) -> Result<RustLabProject, String> {
    let raw = fs::read_to_string(path).map_err(|e| format!("Failed to read .rlab project: {}", e))?;
    serde_json::from_str::<RustLabProject>(&raw).map_err(|e| format!("Invalid .rlab project file: {}", e))
}

/// Compress a DataFrame into gzipped CSV encoded as Base64 for portable `.rlab` sharing.
pub fn encode_df_portable(df: &DataFrame) -> Result<String, String> {
    let mut csv_buf = Vec::new();
    {
        let mut wtr = csv::Writer::from_writer(&mut csv_buf);
        wtr.write_record(&df.headers).map_err(|e| e.to_string())?;
        for row in &df.rows {
            let vals: Vec<String> = row.iter().map(|c| c.to_display_string()).collect();
            wtr.write_record(&vals).map_err(|e| e.to_string())?;
        }
        wtr.flush().map_err(|e| e.to_string())?;
    }
    let mut enc = GzEncoder::new(Vec::new(), Compression::best());
    enc.write_all(&csv_buf).map_err(|e| e.to_string())?;
    let gz = enc.finish().map_err(|e| e.to_string())?;
    Ok(b64_encode(&gz))
}

/// Decode a portable `.rlab` gzip+Base64 CSV snapshot back into a typed `DataFrame`.
pub fn decode_df_portable(b64: &str, name: &str) -> Result<DataFrame, String> {
    let gz = b64_decode(b64)?;
    let mut dec = GzDecoder::new(&gz[..]);
    let mut csv_text = String::new();
    dec.read_to_string(&mut csv_text).map_err(|e| format!("Corrupt embedded data: {}", e))?;
    load_csv_content(&csv_text, format!("{} (Portable)", name), None, "RLAB".into(), Some(true), Some(','))
}

const B64_TBL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn b64_encode(input: &[u8]) -> String {
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64_TBL[((n >> 18) & 63) as usize] as char);
        out.push(B64_TBL[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { B64_TBL[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { B64_TBL[(n & 63) as usize] as char } else { '=' });
    }
    out
}

fn b64_decode(s: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let mut buf: u32 = 0;
    let mut bits: u8 = 0;
    for b in s.bytes() {
        let val = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' | b'\n' | b'\r' | b' ' => continue,
            _ => return Err("Invalid base64 character in .rlab".into()),
        };
        buf = (buf << 6) | (val as u32);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xff) as u8);
        }
    }
    Ok(out)
}
