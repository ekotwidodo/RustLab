//! Tauri commands for `.rlab` project lifecycle (new/open/save/close/exit) and File Converter.

use crate::converter::{run_conversion, ConvertRequest, ConvertResult};
use crate::project::{encode_df_portable, load_project_from_path, save_project_to_path, ProjectFilePayload, RustLabProject};
use crate::state::AppState;
use serde::Serialize;
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, State};

#[derive(Debug, Clone, Serialize)]
pub struct ConvertInputInfo {
    pub path: String,
    pub name: String,
    pub ext: String,
    pub size_bytes: u64,
}

#[tauri::command]
pub async fn pick_convert_input_dialog() -> Result<Option<ConvertInputInfo>, String> {
    let picked = tauri::async_runtime::spawn_blocking(|| {
        rfd::FileDialog::new()
            .set_title("Select File to Convert / Optimize — RustLab")
            .add_filter("All Convertible Files", &["xlsx","xls","xlsb","ods","csv","tsv","json","jsonl","ndjson","ttl","nt","rdf","owl","dot","pdf","png","jpg","jpeg","bmp","gif","webp","gz"])
            .add_filter("All Files", &["*"])
            .pick_file()
    }).await.map_err(|e| e.to_string())?;
    let Some(path) = picked else { return Ok(None); };

    Ok(Some(ConvertInputInfo {
        name: path.file_name().and_then(|n| n.to_str()).unwrap_or("file").into(),
        ext: path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase(),
        size_bytes: fs::metadata(&path).map(|m| m.len()).unwrap_or(0),
        path: path.to_string_lossy().to_string(),
    }))
}

#[tauri::command]
pub async fn convert_file_dialog_cmd(
    input_path: String, target_format: String, quality: String, max_width: Option<u32>,
) -> Result<Option<ConvertResult>, String> {
    let in_p = PathBuf::from(&input_path);
    let stem = in_p.file_stem().and_then(|s| s.to_str()).unwrap_or("converted").to_string();
    let (default_name, label, ext) = match target_format.as_str() {
        "csv" => (format!("{}.csv", stem), "CSV", "csv"),
        "tsv" => (format!("{}.tsv", stem), "TSV", "tsv"),
        "json" => (format!("{}.json", stem), "JSON", "json"),
        "ndjson" => (format!("{}.ndjson", stem), "NDJSON", "ndjson"),
        "md" => (format!("{}.md", stem), "Markdown", "md"),
        "csv.gz" => (format!("{}.csv.gz", stem), "Compressed CSV", "gz"),
        "json.gz" => (format!("{}.json.gz", stem), "Compressed JSON", "gz"),
        "pdf_opt" => (format!("{}_optimized.pdf", stem), "Optimized PDF", "pdf"),
        "jpg" => (format!("{}.jpg", stem), "JPEG Image", "jpg"),
        "png" => (format!("{}_opt.png", stem), "Optimized PNG", "png"),
        "webp" => (format!("{}.webp", stem), "WebP Image", "webp"),
        "gz" => (format!("{}.gz", in_p.file_name().and_then(|n| n.to_str()).unwrap_or("file")), "Gzip", "gz"),
        "ungz" => (stem.clone(), "Decompressed File", "*"),
        _ => (format!("{}.out", stem), "All Files", "*"),
    };

    let picked = tauri::async_runtime::spawn_blocking(move || {
        rfd::FileDialog::new().set_title("Save Converted File — RustLab")
            .set_file_name(&default_name).add_filter(label, &[ext]).save_file()
    }).await.map_err(|e| e.to_string())?;
    let Some(out_path) = picked else { return Ok(None); };

    let req = ConvertRequest {
        input_path, output_path: out_path.to_string_lossy().to_string(),
        target_format, quality, sheet: None, max_width,
    };
    Ok(Some(tauri::async_runtime::spawn_blocking(move || run_conversion(&req)).await.map_err(|e| e.to_string())??))
}

#[tauri::command]
pub async fn create_blank_project_dialog(name: Option<String>) -> Result<Option<ProjectFilePayload>, String> {
    let base = name.as_deref().map(|s| s.trim()).filter(|s| !s.is_empty()).unwrap_or("my_project").to_string();
    let filename = if base.ends_with(".rlab") { base.clone() } else { format!("{}.rlab", base) };
    let picked = tauri::async_runtime::spawn_blocking(move || {
        rfd::FileDialog::new().set_title("Create New Blank Project — RustLab")
            .set_file_name(&filename).add_filter("RustLab Project (*.rlab)", &["rlab"]).save_file()
    }).await.map_err(|e| e.to_string())?;
    let Some(path) = picked else { return Ok(None); };

    let proj_name = path.file_stem().and_then(|s| s.to_str()).unwrap_or(&base).to_string();
    let mut project = RustLabProject::new_blank(proj_name);
    save_project_to_path(&path, &mut project)?;
    Ok(Some(ProjectFilePayload { path: path.to_string_lossy().to_string(), project }))
}

#[tauri::command]
pub async fn save_project_cmd(
    path: Option<String>,
    mut project: RustLabProject,
    embed_data: Option<bool>,
    state: State<'_, AppState>,
) -> Result<Option<ProjectFilePayload>, String> {
    let target = if let Some(p) = path.filter(|s| !s.trim().is_empty()) {
        PathBuf::from(p)
    } else {
        let base = if project.name.trim().is_empty() { "untitled_project" } else { project.name.trim() };
        let fname = if base.ends_with(".rlab") { base.to_string() } else { format!("{}.rlab", base) };
        let picked = tauri::async_runtime::spawn_blocking(move || {
            rfd::FileDialog::new().set_title(if embed_data == Some(true) { "Save Portable Project (.rlab) — RustLab" } else { "Save Project As — RustLab" })
                .set_file_name(&fname).add_filter("RustLab Project (*.rlab)", &["rlab"]).save_file()
        }).await.map_err(|e| e.to_string())?;
        let Some(p) = picked else { return Ok(None); };
        p
    };
    if let Some(stem) = target.file_stem().and_then(|s| s.to_str()) {
        project.name = stem.to_string();
    }
    // Always capture active transform recipe for reproducibility; optionally embed compressed data
    let (transforms, df_opt) = {
        let store = state.store.lock().map_err(|_| "State lock poisoned")?;
        (store.transform_log.clone(), if embed_data == Some(true) { store.current.clone() } else { None })
    };
    project.transforms = transforms;
    if let Some(df) = df_opt {
        project.embedded_csv_gz_b64 = Some(
            tauri::async_runtime::spawn_blocking(move || encode_df_portable(&df))
                .await.map_err(|e| e.to_string())??,
        );
    } else {
        project.embedded_csv_gz_b64 = None;
    }
    save_project_to_path(&target, &mut project)?;
    Ok(Some(ProjectFilePayload { path: target.to_string_lossy().to_string(), project }))
}

#[tauri::command]
pub async fn open_project_dialog() -> Result<Option<ProjectFilePayload>, String> {
    let picked = tauri::async_runtime::spawn_blocking(|| {
        rfd::FileDialog::new().set_title("Open RustLab Project (*.rlab)")
            .add_filter("RustLab Project (*.rlab)", &["rlab"]).pick_file()
    }).await.map_err(|e| e.to_string())?;
    let Some(path) = picked else { return Ok(None); };
    let project = load_project_from_path(&path)?;
    Ok(Some(ProjectFilePayload { path: path.to_string_lossy().to_string(), project }))
}

#[tauri::command]
pub async fn load_project_path(path: String) -> Result<ProjectFilePayload, String> {
    let project = load_project_from_path(&PathBuf::from(&path))?;
    Ok(ProjectFilePayload { path, project })
}

#[tauri::command]
pub fn close_project_cmd(state: State<'_, AppState>) -> Result<(), String> {
    state.store.lock().map_err(|_| "State lock poisoned")?.clear();
    Ok(())
}

#[tauri::command]
pub fn exit_app_cmd(app: AppHandle, state: State<'_, AppState>) {
    if let Ok(mut store) = state.store.lock() {
        store.clear();
    }
    app.exit(0);
}
