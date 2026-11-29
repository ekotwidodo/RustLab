//! File Converter & Size Optimizer router: Tabular/Graph -> CSV/JSON/MD/Gzip,
//! PDF FlateDecode optimization, Image JPEG/PNG/WebP compression, and Gzip archive.

mod media;
mod tabular;

use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter, Write};
use std::path::Path;
use std::time::Instant;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConvertRequest {
    pub input_path: String,
    pub output_path: String,
    pub target_format: String,
    pub quality: String, // "lossless" | "high" | "balanced" | "compact"
    pub sheet: Option<String>,
    pub max_width: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConvertResult {
    pub input_path: String,
    pub output_path: String,
    pub input_bytes: u64,
    pub output_bytes: u64,
    pub saved_bytes: i64,
    pub savings_pct: f64,
    pub algorithm: String,
    pub elapsed_ms: u128,
    pub details: String,
}

pub(crate) fn gzip_level_for_quality(quality: &str) -> Compression {
    match quality {
        "lossless" | "compact" => Compression::best(),
        "high" => Compression::new(7),
        _ => Compression::default(),
    }
}

pub fn run_conversion(req: &ConvertRequest) -> Result<ConvertResult, String> {
    let start = Instant::now();
    let (input, output) = (Path::new(&req.input_path), Path::new(&req.output_path));
    if !input.exists() {
        return Err(format!("Input file not found: {}", req.input_path));
    }
    let input_bytes = fs::metadata(input).map(|m| m.len()).unwrap_or(0);
    let quality = req.quality.as_str();
    let target = req.target_format.to_lowercase();

    let (algorithm, details) = match target.as_str() {
        "gz" => {
            let mut reader = BufReader::with_capacity(64 * 1024, File::open(input).map_err(|e| format!("Open error: {}", e))?);
            let mut enc = GzEncoder::new(BufWriter::new(File::create(output).map_err(|e| format!("Create error: {}", e))?), gzip_level_for_quality(quality));
            io::copy(&mut reader, &mut enc).map_err(|e| format!("Compress error: {}", e))?;
            enc.finish().map_err(|e| format!("Finish error: {}", e))?;
            (format!("Lossless Gzip Deflate ({})", quality), "Streaming byte-for-byte lossless compression".into())
        }
        "ungz" => {
            let mut dec = GzDecoder::new(BufReader::with_capacity(64 * 1024, File::open(input).map_err(|e| format!("Open error: {}", e))?));
            let mut wtr = BufWriter::with_capacity(64 * 1024, File::create(output).map_err(|e| format!("Create error: {}", e))?);
            io::copy(&mut dec, &mut wtr).map_err(|e| format!("Decompress error: {}", e))?;
            wtr.flush().map_err(|e| format!("Flush error: {}", e))?;
            ("Gzip Inflate Decompressor".into(), "Restored original uncompressed file".into())
        }
        "pdf_opt" => media::optimize_pdf(input, output, quality)?,
        "jpg" | "jpeg" | "png" | "webp" => media::convert_image(input, output, &target, quality, req.max_width)?,
        "csv" | "tsv" | "json" | "ndjson" | "md" | "csv.gz" | "json.gz" => {
            tabular::convert_tabular(input, output, &target, quality, req.sheet.as_deref())?
        }
        other => return Err(format!("Unsupported conversion target '{}'", other)),
    };

    let output_bytes = fs::metadata(output).map(|m| m.len()).unwrap_or(0);
    let saved_bytes = input_bytes as i64 - output_bytes as i64;
    let savings_pct = if input_bytes > 0 { (saved_bytes as f64 / input_bytes as f64) * 100.0 } else { 0.0 };

    Ok(ConvertResult {
        input_path: req.input_path.clone(),
        output_path: req.output_path.clone(),
        input_bytes,
        output_bytes,
        saved_bytes,
        savings_pct,
        algorithm,
        elapsed_ms: start.elapsed().as_millis(),
        details,
    })
}
