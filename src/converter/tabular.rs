//! Tabular & Knowledge Graph format conversions (CSV, TSV, JSON, NDJSON, Markdown, Gzip).

use super::gzip_level_for_quality;
use crate::dataframe::{CellValue, DataFrame};
use crate::formats::{parse_dot_graph, parse_rdf_xml, parse_turtle_or_nt};
use crate::loader::{load_file_streaming, LoadOptions};
use flate2::write::GzEncoder;
use serde_json::Value;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;
use std::sync::atomic::AtomicBool;

fn float_decimals(quality: &str) -> Option<usize> {
    match quality { "high" => Some(4), "balanced" => Some(2), "compact" => Some(1), _ => None }
}

fn format_cell(cell: &CellValue, decimals: Option<usize>) -> String {
    match (cell, decimals) {
        (CellValue::Float(v), Some(d)) if !v.is_nan() && !v.is_infinite() => {
            let s = format!("{:.*}", d, v);
            if d > 0 { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
        }
        _ => cell.to_display_string(),
    }
}

fn load_any_tabular(path: &Path, sheet: Option<&str>) -> Result<DataFrame, String> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("file").to_string();
    let spath = Some(path.to_string_lossy().to_string());
    let size = fs::metadata(path).map(|m| m.len()).unwrap_or(0);

    match ext.as_str() {
        "ttl" | "nt" | "nq" => Ok(parse_turtle_or_nt(&fs::read_to_string(path).map_err(|e| e.to_string())?, name, spath, ext.to_uppercase(), size, 1_000_000)?.0),
        "rdf" | "owl" => Ok(parse_rdf_xml(&fs::read_to_string(path).map_err(|e| e.to_string())?, name, spath, ext.to_uppercase(), size, 1_000_000)?.0),
        "dot" | "gv" => Ok(parse_dot_graph(&fs::read_to_string(path).map_err(|e| e.to_string())?, name, spath, ext.to_uppercase(), size, 1_000_000)?.0),
        _ => load_file_streaming(path, LoadOptions { sheet, max_rows: Some(0), ..Default::default() }, &AtomicBool::new(false), |_| {}),
    }
}

fn write_delim<W: Write>(df: &DataFrame, writer: W, delim: u8, dec: Option<usize>) -> Result<(), String> {
    let mut wtr = csv::WriterBuilder::new().delimiter(delim).from_writer(writer);
    wtr.write_record(&df.headers).map_err(|e| format!("Write error: {}", e))?;
    for row in &df.rows {
        let rec: Vec<String> = row.iter().map(|c| format_cell(c, dec)).collect();
        wtr.write_record(&rec).map_err(|e| format!("Write error: {}", e))?;
    }
    wtr.flush().map_err(|e| format!("Flush error: {}", e))
}

fn row_obj(df: &DataFrame, row: &[CellValue], dec: Option<usize>) -> Value {
    let mut map = serde_json::Map::new();
    for (i, h) in df.headers.iter().enumerate() {
        let val = match &row[i] {
            CellValue::Null => Value::Null,
            CellValue::Int(v) => Value::from(*v),
            CellValue::Float(f) => {
                let r = dec.map(|d| { let p = 10f64.powi(d as i32); (f * p).round() / p }).unwrap_or(*f);
                serde_json::Number::from_f64(r).map(Value::Number).unwrap_or(Value::Null)
            }
            CellValue::Bool(b) => Value::Bool(*b),
            CellValue::Text(s) => Value::String(s.to_string()),
        };
        map.insert(h.clone(), val);
    }
    Value::Object(map)
}

fn write_json<W: Write>(df: &DataFrame, mut w: W, ndjson: bool, pretty: bool, dec: Option<usize>) -> Result<(), String> {
    if ndjson {
        for row in &df.rows {
            serde_json::to_writer(&mut w, &row_obj(df, row, dec)).map_err(|e| e.to_string())?;
            w.write_all(b"\n").map_err(|e| e.to_string())?;
        }
    } else {
        let arr: Vec<Value> = df.rows.iter().map(|r| row_obj(df, r, dec)).collect();
        if pretty { serde_json::to_writer_pretty(&mut w, &arr).map_err(|e| e.to_string())?; }
        else { serde_json::to_writer(&mut w, &arr).map_err(|e| e.to_string())?; }
    }
    w.flush().map_err(|e| e.to_string())
}

pub(crate) fn convert_tabular(
    input: &Path,
    output: &Path,
    target: &str,
    quality: &str,
    sheet: Option<&str>,
) -> Result<(String, String), String> {
    let df = load_any_tabular(input, sheet)?;
    let dec = float_decimals(quality);
    let buf = BufWriter::with_capacity(64 * 1024, File::create(output).map_err(|e| e.to_string())?);

    let algo = match target {
        "csv" => { write_delim(&df, buf, b',', dec)?; if let Some(d) = dec { format!("Compact CSV ({} dec)", d) } else { "Lossless RFC-4180 CSV".into() } }
        "tsv" => { write_delim(&df, buf, b'\t', dec)?; "Lossless TSV".into() }
        "json" => { let pretty = quality == "lossless"; write_json(&df, buf, false, pretty, dec)?; if pretty { "Lossless Formatted JSON".into() } else { "Minified Compact JSON".into() } }
        "ndjson" => { write_json(&df, buf, true, false, dec)?; "Streaming Compact NDJSON".into() }
        "md" => {
            let mut w = buf;
            writeln!(w, "| {} |", df.headers.join(" | ")).map_err(|e| e.to_string())?;
            writeln!(w, "| {} |", vec!["---"; df.headers.len()].join(" | ")).map_err(|e| e.to_string())?;
            for row in &df.rows {
                let cells: Vec<String> = row.iter().map(|c| format_cell(c, dec).replace('|', "\\|")).collect();
                writeln!(w, "| {} |", cells.join(" | ")).map_err(|e| e.to_string())?;
            }
            w.flush().map_err(|e| e.to_string())?;
            "GitHub-Flavored Markdown Table".into()
        }
        "csv.gz" => {
            let mut gz = GzEncoder::new(buf, gzip_level_for_quality(quality));
            write_delim(&df, &mut gz, b',', dec)?;
            gz.finish().map_err(|e| e.to_string())?;
            "CSV + Gzip Deflate Level 9".into()
        }
        "json.gz" => {
            let mut gz = GzEncoder::new(buf, gzip_level_for_quality(quality));
            write_json(&df, &mut gz, true, false, dec)?;
            gz.finish().map_err(|e| e.to_string())?;
            "Compact NDJSON + Gzip Deflate Level 9".into()
        }
        _ => return Err(format!("Unsupported tabular target '{}'", target)),
    };
    Ok((algo, format!("Converted {} rows × {} columns", df.rows.len(), df.headers.len())))
}
