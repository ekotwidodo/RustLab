//! Multi-format exporter supporting Excel (.xlsx), CSV, TSV, JSON, and Markdown Table (.md)
//! for both filtered DataFrames and analysis result tables (Cross-Tab, GroupBy, Pivot, Summary).

use crate::dataframe::{CellValue, DataFrame};
use rust_xlsxwriter::{Format, Workbook};
use serde_json::Value;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

pub fn export_to_file(df: &DataFrame, row_indices: &[usize], path: &Path) -> Result<usize, String> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("csv").to_lowercase();
    match ext.as_str() {
        "xlsx" => write_df_xlsx(df, row_indices, path),
        "json" => write_df_json(df, row_indices, path),
        "md" => {
            let rows: Vec<Vec<String>> = row_indices.iter().map(|&i| df.rows[i].iter().map(|c| c.to_display_string()).collect()).collect();
            write_table_md(&df.headers, &rows, path)
        }
        "tsv" => write_df_delim(df, row_indices, path, b'\t'),
        _ => write_df_delim(df, row_indices, path, b','),
    }
}

pub fn export_table_any(headers: &[String], rows: &[Vec<String>], path: &Path) -> Result<usize, String> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("csv").to_lowercase();
    match ext.as_str() {
        "xlsx" => write_table_xlsx(headers, rows, path),
        "json" => write_table_json(headers, rows, path),
        "md" => write_table_md(headers, rows, path),
        "tsv" => write_table_delim(headers, rows, path, b'\t'),
        _ => write_table_delim(headers, rows, path, b','),
    }
}

pub fn export_table_csv(headers: &[String], rows: &[Vec<String>], path: &Path) -> Result<usize, String> {
    export_table_any(headers, rows, path)
}

fn write_df_xlsx(df: &DataFrame, row_indices: &[usize], path: &Path) -> Result<usize, String> {
    let mut wb = Workbook::new();
    let sheet = wb.add_worksheet();
    let bold = Format::new().set_bold();
    for (c, h) in df.headers.iter().enumerate() {
        sheet.write_string_with_format(0, c as u16, h, &bold).map_err(|e| e.to_string())?;
    }
    for (r_out, &idx) in row_indices.iter().enumerate() {
        let r = (r_out + 1) as u32;
        for (c, cell) in df.rows[idx].iter().enumerate() {
            match cell {
                CellValue::Int(i) => { sheet.write_number(r, c as u16, *i as f64).map_err(|e| e.to_string())?; }
                CellValue::Float(f) => { sheet.write_number(r, c as u16, *f).map_err(|e| e.to_string())?; }
                CellValue::Bool(b) => { sheet.write_boolean(r, c as u16, *b).map_err(|e| e.to_string())?; }
                CellValue::Text(s) => { sheet.write_string(r, c as u16, s.as_ref()).map_err(|e| e.to_string())?; }
                CellValue::Null => {}
            }
        }
    }
    wb.save(path).map_err(|e| format!("Failed to save XLSX: {}", e))?;
    Ok(row_indices.len())
}

fn write_table_xlsx(headers: &[String], rows: &[Vec<String>], path: &Path) -> Result<usize, String> {
    let mut wb = Workbook::new();
    let sheet = wb.add_worksheet();
    let bold = Format::new().set_bold();
    for (c, h) in headers.iter().enumerate() {
        sheet.write_string_with_format(0, c as u16, h, &bold).map_err(|e| e.to_string())?;
    }
    for (r_idx, row) in rows.iter().enumerate() {
        let r = (r_idx + 1) as u32;
        for (c, val) in row.iter().enumerate() {
            let cleaned = val.trim().replace(',', "");
            if let Ok(n) = cleaned.parse::<f64>() {
                sheet.write_number(r, c as u16, n).map_err(|e| e.to_string())?;
            } else {
                sheet.write_string(r, c as u16, val).map_err(|e| e.to_string())?;
            }
        }
    }
    wb.save(path).map_err(|e| format!("Failed to save XLSX: {}", e))?;
    Ok(rows.len())
}

fn write_df_json(df: &DataFrame, row_indices: &[usize], path: &Path) -> Result<usize, String> {
    let mut records = Vec::with_capacity(row_indices.len());
    for &idx in row_indices {
        let mut map = serde_json::Map::new();
        for (c, h) in df.headers.iter().enumerate() {
            let val = match &df.rows[idx][c] {
                CellValue::Null => Value::Null,
                CellValue::Int(i) => Value::from(*i),
                CellValue::Float(f) => serde_json::Number::from_f64(*f).map(Value::Number).unwrap_or(Value::Null),
                CellValue::Bool(b) => Value::Bool(*b),
                CellValue::Text(s) => Value::String(s.to_string()),
            };
            map.insert(h.clone(), val);
        }
        records.push(Value::Object(map));
    }
    let file = File::create(path).map_err(|e| format!("Create error: {}", e))?;
    serde_json::to_writer_pretty(BufWriter::new(file), &records).map_err(|e| e.to_string())?;
    Ok(row_indices.len())
}

fn write_table_json(headers: &[String], rows: &[Vec<String>], path: &Path) -> Result<usize, String> {
    let records: Vec<Value> = rows.iter().map(|r| {
        let mut map = serde_json::Map::new();
        for (i, h) in headers.iter().enumerate() {
            let raw = r.get(i).map(|s| s.as_str()).unwrap_or("");
            let cleaned = raw.trim().replace(',', "");
            let v = cleaned.parse::<f64>().ok().and_then(serde_json::Number::from_f64)
                .map(Value::Number).unwrap_or_else(|| Value::String(raw.to_string()));
            map.insert(h.clone(), v);
        }
        Value::Object(map)
    }).collect();
    let file = File::create(path).map_err(|e| format!("Create error: {}", e))?;
    serde_json::to_writer_pretty(BufWriter::new(file), &records).map_err(|e| e.to_string())?;
    Ok(rows.len())
}

fn write_df_delim(df: &DataFrame, row_indices: &[usize], path: &Path, delim: u8) -> Result<usize, String> {
    let file = File::create(path).map_err(|e| format!("Create error: {}", e))?;
    let mut wtr = csv::WriterBuilder::new().delimiter(delim).from_writer(BufWriter::new(file));
    wtr.write_record(&df.headers).map_err(|e| e.to_string())?;
    for &idx in row_indices {
        let rec: Vec<String> = df.rows[idx].iter().map(|c| c.to_display_string()).collect();
        wtr.write_record(&rec).map_err(|e| e.to_string())?;
    }
    wtr.flush().map_err(|e| e.to_string())?;
    Ok(row_indices.len())
}

fn write_table_delim(headers: &[String], rows: &[Vec<String>], path: &Path, delim: u8) -> Result<usize, String> {
    let file = File::create(path).map_err(|e| format!("Create error: {}", e))?;
    let mut wtr = csv::WriterBuilder::new().delimiter(delim).from_writer(BufWriter::new(file));
    wtr.write_record(headers).map_err(|e| e.to_string())?;
    for row in rows { wtr.write_record(row).map_err(|e| e.to_string())?; }
    wtr.flush().map_err(|e| e.to_string())?;
    Ok(rows.len())
}

fn write_table_md(headers: &[String], rows: &[Vec<String>], path: &Path) -> Result<usize, String> {
    let mut w = BufWriter::new(File::create(path).map_err(|e| format!("Create error: {}", e))?);
    writeln!(w, "| {} |", headers.join(" | ")).map_err(|e| e.to_string())?;
    writeln!(w, "| {} |", vec!["---"; headers.len()].join(" | ")).map_err(|e| e.to_string())?;
    for row in rows {
        let cells: Vec<String> = row.iter().map(|c| c.replace('|', "\\|")).collect();
        writeln!(w, "| {} |", cells.join(" | ")).map_err(|e| e.to_string())?;
    }
    w.flush().map_err(|e| e.to_string())?;
    Ok(rows.len())
}
