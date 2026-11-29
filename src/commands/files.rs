//! Tauri commands for opening files, streaming loads with progress/cancel, and loading samples.

use crate::dataframe::{DataFrame, DatasetMeta};
use crate::formats::{
    is_geojson_content, load_image_document, load_text_document, parse_dot_graph, parse_geojson,
    parse_log_tabular, parse_rdf_xml, parse_turtle_or_nt, parse_xml_tabular, GraphPayload,
    ImageDocPayload, MapPayload, TextDocPayload,
};
use crate::loader::{load_csv_content, load_file_streaming, load_json_content, LoadOptions, LoadProgress};
use crate::state::AppState;
use serde::Serialize;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, State};

pub const SAMPLE_SALES_CSV: &str = include_str!("../../samples/sales_data.csv");
pub const SAMPLE_EMPLOYEES_JSON: &str = include_str!("../../samples/employees.json");

#[derive(Debug, Clone, Serialize)]
pub struct LoadedFileResponse {
    pub view_mode: String, // "tabular" | "graph" | "map" | "markdown" | "text" | "image"
    pub dataset: Option<DatasetMeta>,
    pub graph: Option<GraphPayload>,
    pub map: Option<MapPayload>,
    pub text_doc: Option<TextDocPayload>,
    pub image_doc: Option<ImageDocPayload>,
}

#[tauri::command]
pub fn cancel_load(state: State<'_, AppState>) {
    state.cancel_load.store(true, Ordering::Relaxed);
}

#[tauri::command]
pub async fn open_file_dialog(
    app: AppHandle,
    max_rows: Option<usize>,
    state: State<'_, AppState>,
) -> Result<Option<LoadedFileResponse>, String> {
    let picked = tauri::async_runtime::spawn_blocking(|| {
        rfd::FileDialog::new()
            .set_title("Open Any File — RustLab")
            .add_filter(
                "All Supported Files",
                &["csv","tsv","psv","dat","xlsx","xls","xlsb","ods","json","geojson","jsonl","ndjson","xml","log",
                  "ttl","nt","nq","rdf","owl","dot","gv","md","markdown","txt","yaml","yml","toml","ini",
                  "sql","rs","py","js","ts","html","css","png","jpg","jpeg","gif","webp","svg","bmp"],
            )
            .add_filter("All Files", &["*"])
            .pick_file()
    })
    .await
    .map_err(|e| format!("Dialog failed: {}", e))?;

    let Some(path) = picked else { return Ok(None); };
    Ok(Some(load_path_universal(app, path, None, None, None, max_rows, &state).await?))
}

#[tauri::command]
pub async fn load_file_path(
    app: AppHandle,
    path: String,
    sheet: Option<String>,
    has_header: Option<bool>,
    delimiter: Option<String>,
    max_rows: Option<usize>,
    state: State<'_, AppState>,
) -> Result<LoadedFileResponse, String> {
    let delim = delimiter.as_deref().and_then(|d| match d { "TAB" | "\\t" => Some('\t'), s => s.chars().next() });
    load_path_universal(app, PathBuf::from(path), sheet, has_header, delim, max_rows, &state).await
}

/// Route any file path to its optimal view mode on a background thread.
async fn load_path_universal(
    app: AppHandle,
    path: PathBuf,
    sheet: Option<String>,
    has_header: Option<bool>,
    delimiter: Option<char>,
    max_rows: Option<usize>,
    state: &State<'_, AppState>,
) -> Result<LoadedFileResponse, String> {
    state.cancel_load.store(false, Ordering::Relaxed);
    let cancel = Arc::clone(&state.cancel_load);

    let (df_opt, resp) = tauri::async_runtime::spawn_blocking(move || {
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("file").to_string();
        let spath = Some(path.to_string_lossy().to_string());
        let size = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        let row_cap = match max_rows { Some(0) => 500_000, Some(n) => n, None => 250_000 };

        match ext.as_str() {
            "md" | "markdown" => Ok((None, LoadedFileResponse { view_mode: "markdown".into(), dataset: None, graph: None, map: None, text_doc: Some(load_text_document(&path, &ext)?), image_doc: None })),
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "bmp" | "ico" => Ok((None, LoadedFileResponse { view_mode: "image".into(), dataset: None, graph: None, map: None, text_doc: None, image_doc: Some(load_image_document(&path, &ext)?) })),
            "geojson" => {
                let (df, map) = parse_geojson(&fs::read_to_string(&path).map_err(|e| format!("Read GeoJSON error: {}", e))?, name, spath, size, row_cap)?;
                let m = df.build_meta(false, false);
                Ok((Some(df), LoadedFileResponse { view_mode: "map".into(), dataset: Some(m), graph: None, map: Some(map), text_doc: None, image_doc: None }))
            }
            "ttl" | "nt" | "nq" | "rdf" | "owl" | "dot" | "gv" => {
                let _ = app.emit("load-progress", LoadProgress { stage: "Parsing Graph".into(), bytes_read: 0, total_bytes: size, rows_loaded: 0, percent: 30.0, message: format!("Parsing {}...", name) });
                let content = fs::read_to_string(&path).map_err(|e| format!("Read error: {}", e))?;
                if cancel.load(Ordering::Relaxed) { return Err("Loading cancelled by user.".to_string()); }
                let (df, graph) = match ext.as_str() {
                    "rdf" | "owl" => parse_rdf_xml(&content, name, spath, ext.to_uppercase(), size, row_cap)?,
                    "dot" | "gv" => parse_dot_graph(&content, name, spath, ext.to_uppercase(), size, row_cap)?,
                    _ => parse_turtle_or_nt(&content, name, spath, ext.to_uppercase(), size, row_cap)?,
                };
                let meta = df.build_meta(false, false);
                Ok((Some(df), LoadedFileResponse { view_mode: "graph".into(), dataset: Some(meta), graph: Some(graph), map: None, text_doc: None, image_doc: None }))
            }
            "xml" => {
                let content = fs::read_to_string(&path).map_err(|e| format!("Read XML error: {}", e))?;
                match parse_xml_tabular(&content, name, spath, size, row_cap) {
                    Ok(df) => { let m = df.build_meta(false, false); Ok((Some(df), LoadedFileResponse { view_mode: "tabular".into(), dataset: Some(m), graph: None, map: None, text_doc: None, image_doc: None })) }
                    Err(_) => Ok((None, LoadedFileResponse { view_mode: "text".into(), dataset: None, graph: None, map: None, text_doc: Some(load_text_document(&path, "xml")?), image_doc: None })),
                }
            }
            "log" => {
                let df = parse_log_tabular(&path, name, spath, size, row_cap)?;
                let m = df.build_meta(false, false);
                Ok((Some(df), LoadedFileResponse { view_mode: "tabular".into(), dataset: Some(m), graph: None, map: None, text_doc: None, image_doc: None }))
            }
            "json" => {
                let content = fs::read_to_string(&path).map_err(|e| format!("Read JSON error: {}", e))?;
                if is_geojson_content(&content) {
                    let (df, map) = parse_geojson(&content, name, spath, size, row_cap)?;
                    let m = df.build_meta(false, false);
                    Ok((Some(df), LoadedFileResponse { view_mode: "map".into(), dataset: Some(m), graph: None, map: Some(map), text_doc: None, image_doc: None }))
                } else {
                    let df = load_json_content(&content, name, spath, "JSON".into())?;
                    let m = df.build_meta(false, false);
                    Ok((Some(df), LoadedFileResponse { view_mode: "tabular".into(), dataset: Some(m), graph: None, map: None, text_doc: None, image_doc: None }))
                }
            }
            "csv" | "tsv" | "psv" | "dat" | "xlsx" | "xls" | "xlsb" | "ods" | "jsonl" | "ndjson" => {
                let opts = LoadOptions { sheet: sheet.as_deref(), has_header_override: has_header, delimiter_override: delimiter, max_rows };
                let df = load_file_streaming(&path, opts, &cancel, |prog| { let _ = app.emit("load-progress", &prog); })?;
                let m = df.build_meta(false, false);
                Ok((Some(df), LoadedFileResponse { view_mode: "tabular".into(), dataset: Some(m), graph: None, map: None, text_doc: None, image_doc: None }))
            }
            _ => Ok((None, LoadedFileResponse { view_mode: "text".into(), dataset: None, graph: None, map: None, text_doc: Some(load_text_document(&path, if ext.is_empty() { "txt" } else { &ext })?), image_doc: None })),
        }
    })
    .await
    .map_err(|e| format!("Load worker failed: {}", e))??;

    if let Some(df) = df_opt {
        state.store.lock().map_err(|_| "State lock poisoned")?.set_new(df);
    }
    Ok(resp)
}

#[tauri::command]
pub async fn load_sample_dataset(name: String, state: State<'_, AppState>) -> Result<LoadedFileResponse, String> {
    let (df_opt, resp) = tauri::async_runtime::spawn_blocking(move || match name.as_str() {
        "employees" => {
            let df = load_json_content(SAMPLE_EMPLOYEES_JSON, "employees.json (Sample)".into(), None, "JSON".into())?;
            let m = df.build_meta(false, false);
            Ok::<(Option<DataFrame>, LoadedFileResponse), String>((Some(df), LoadedFileResponse { view_mode: "tabular".into(), dataset: Some(m), graph: None, map: None, text_doc: None, image_doc: None }))
        }
        _ => {
            let df = load_csv_content(SAMPLE_SALES_CSV, "sales_data.csv (Sample)".into(), None, "CSV".into(), Some(true), Some(','))?;
            let m = df.build_meta(false, false);
            Ok((Some(df), LoadedFileResponse { view_mode: "tabular".into(), dataset: Some(m), graph: None, map: None, text_doc: None, image_doc: None }))
        }
    })
    .await
    .map_err(|e| format!("Sample task failed: {}", e))??;

    if let Some(df) = df_opt {
        state.store.lock().map_err(|_| "State lock poisoned")?.set_new(df);
    }
    Ok(resp)
}
