//! PDF lossless/compact optimizer (`lopdf` FlateDecode + object pruning)
//! and Image converter/compressor (`image` JPEG/PNG/WebP + Lanczos3 resize).

use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::ImageEncoder;
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

pub(crate) fn optimize_pdf(input: &Path, output: &Path, quality: &str) -> Result<(String, String), String> {
    let mut doc = lopdf::Document::load(input).map_err(|e| format!("Failed to load PDF: {}", e))?;
    let objects_before = doc.objects.len();
    let pruned = doc.prune_objects();

    // Strip optional metadata/PieceInfo only in balanced/compact presets
    let mut stripped_meta = false;
    if quality == "balanced" || quality == "compact" {
        doc.trailer.remove(b"Info");
        if let Ok(cat_id) = doc.trailer.get(b"Root").and_then(|o| o.as_reference()) {
            if let Ok(lopdf::Object::Dictionary(ref mut cat)) = doc.get_object_mut(cat_id) {
                cat.remove(b"Metadata");
                cat.remove(b"PieceInfo");
                stripped_meta = true;
            }
        }
        doc.prune_objects();
    }

    doc.compress();
    doc.renumber_objects();
    let objects_after = doc.objects.len();
    doc.save(output).map_err(|e| format!("Failed to save optimized PDF: {}", e))?;

    let algo = if stripped_meta {
        "FlateDecode (Zlib) + Dead Object Pruning + Metadata Strip"
    } else {
        "Lossless FlateDecode (Zlib) + Dead Object Pruning + Renumbering"
    };
    Ok((algo.into(), format!("Objects: {} -> {} (pruned {} unused)", objects_before, objects_after, pruned.len())))
}

pub(crate) fn convert_image(
    input: &Path,
    output: &Path,
    target_format: &str,
    quality: &str,
    max_width: Option<u32>,
) -> Result<(String, String), String> {
    let mut img = image::open(input).map_err(|e| format!("Failed to open image: {}", e))?;
    let orig_dims = (img.width(), img.height());

    let effective_max_w = max_width.or((quality == "compact" && img.width() > 1920).then_some(1920));
    if let Some(mw) = effective_max_w {
        if mw > 0 && img.width() > mw {
            let new_h = ((img.height() as f64) * (mw as f64 / img.width() as f64)).round() as u32;
            img = img.resize(mw, new_h.max(1), image::imageops::FilterType::Lanczos3);
        }
    }

    let final_dims = (img.width(), img.height());
    let mut writer = BufWriter::new(File::create(output).map_err(|e| format!("Create error: {}", e))?);

    let algo = match target_format {
        "jpg" | "jpeg" => {
            let q: u8 = match quality { "lossless" => 96, "high" => 88, "balanced" => 76, "compact" => 60, _ => 82 };
            let mut enc = JpegEncoder::new_with_quality(&mut writer, q);
            enc.encode_image(&img.to_rgb8()).map_err(|e| format!("JPEG encode error: {}", e))?;
            format!("DCT JPEG Encoder (Quality {}%)", q)
        }
        "png" => {
            let rgba = img.to_rgba8();
            let comp = match quality { "lossless" | "compact" | "high" => CompressionType::Best, _ => CompressionType::Default };
            PngEncoder::new_with_quality(&mut writer, comp, FilterType::Adaptive)
                .write_image(rgba.as_raw(), rgba.width(), rgba.height(), image::ExtendedColorType::Rgba8)
                .map_err(|e| format!("PNG encode error: {}", e))?;
            "Lossless Adaptive-Filter PNG (Best Deflate)".into()
        }
        "webp" => {
            img.save_with_format(output, image::ImageFormat::WebP).map_err(|e| format!("WebP encode error: {}", e))?;
            "Lossless WebP Encoder".into()
        }
        other => return Err(format!("Unsupported target image format '{}'", other)),
    };

    Ok((algo, format!("Dimensions: {}x{} -> {}x{}", orig_dims.0, orig_dims.1, final_dims.0, final_dims.1)))
}
