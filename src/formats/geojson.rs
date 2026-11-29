//! Offline GeoJSON parser (.geojson / FeatureCollection .json) into both
//! a tabular DataFrame (properties + centroid) and a lightweight MapPayload for Canvas rendering.

use crate::dataframe::DataFrame;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MapFeature {
    pub id: usize,
    pub geom_type: String,
    /// Normalized coordinates: Point => [[[x,y]]], LineString => [[[x,y],...]], Polygon => rings [[[x,y],...],...]
    pub rings: Vec<Vec<[f64; 2]>>,
    pub properties: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MapPayload {
    pub features: Vec<MapFeature>,
    pub bbox: [f64; 4], // [min_lon, min_lat, max_lon, max_lat]
    pub property_keys: Vec<String>,
    pub total_features: usize,
    pub is_sampled: bool,
}

fn val_to_str(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// Extract coordinate rings from any standard GeoJSON geometry object.
fn extract_rings(geom: &Value) -> (String, Vec<Vec<[f64; 2]>>) {
    let gtype = geom.get("type").and_then(|v| v.as_str()).unwrap_or("Unknown").to_string();
    let coords = match geom.get("coordinates") { Some(c) => c, None => return (gtype, Vec::new()) };

    let parse_pt = |v: &Value| -> Option<[f64; 2]> {
        let arr = v.as_array()?;
        Some([arr.first()?.as_f64()?, arr.get(1)?.as_f64()?])
    };
    let parse_line = |v: &Value| -> Vec<[f64; 2]> {
        v.as_array().map(|a| a.iter().filter_map(parse_pt).collect()).unwrap_or_default()
    };

    let mut rings = Vec::new();
    match gtype.as_str() {
        "Point" => { if let Some(pt) = parse_pt(coords) { rings.push(vec![pt]); } }
        "MultiPoint" | "LineString" => { let l = parse_line(coords); if !l.is_empty() { rings.push(l); } }
        "MultiLineString" | "Polygon" => {
            if let Some(arr) = coords.as_array() {
                for sub in arr { let l = parse_line(sub); if !l.is_empty() { rings.push(l); } }
            }
        }
        "MultiPolygon" => {
            if let Some(polys) = coords.as_array() {
                for poly in polys {
                    if let Some(r_arr) = poly.as_array() {
                        for ring in r_arr { let l = parse_line(ring); if !l.is_empty() { rings.push(l); } }
                    }
                }
            }
        }
        _ => {}
    }
    (gtype, rings)
}

pub fn is_geojson_content(content: &str) -> bool {
    let sample = &content[..content.len().min(2048)];
    sample.contains("\"FeatureCollection\"") || (sample.contains("\"Feature\"") && sample.contains("\"geometry\""))
}

pub fn parse_geojson(
    content: &str,
    source_name: String,
    source_path: Option<String>,
    file_size_bytes: u64,
    max_features: usize,
) -> Result<(DataFrame, MapPayload), String> {
    let root: Value = serde_json::from_str(content.trim_start_matches('\u{feff}'))
        .map_err(|e| format!("Invalid GeoJSON: {}", e))?;

    let feat_list: Vec<&Value> = match root.get("type").and_then(|v| v.as_str()) {
        Some("FeatureCollection") => root.get("features").and_then(|v| v.as_array()).map(|a| a.iter().collect()).unwrap_or_default(),
        Some("Feature") => vec![&root],
        _ => return Err("File is not a valid GeoJSON FeatureCollection or Feature.".into()),
    };
    if feat_list.is_empty() {
        return Err("GeoJSON contains no features.".into());
    }

    let total_features = feat_list.len();
    let visual_cap = max_features.min(5000);
    let is_sampled = total_features > visual_cap;

    let mut prop_keys_set = BTreeSet::new();
    let mut prop_keys = Vec::new();
    let mut map_features = Vec::with_capacity(total_features.min(visual_cap));
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);

    for (idx, feat) in feat_list.iter().take(visual_cap).enumerate() {
        let (geom_type, rings) = feat.get("geometry").map(extract_rings).unwrap_or_else(|| ("None".into(), Vec::new()));
        for ring in &rings {
            for &[x, y] in ring {
                if x < min_x { min_x = x; }
                if x > max_x { max_x = x; }
                if y < min_y { min_y = y; }
                if y > max_y { max_y = y; }
            }
        }
        let mut props = HashMap::new();
        if let Some(obj) = feat.get("properties").and_then(|v| v.as_object()) {
            for (k, v) in obj {
                if prop_keys_set.insert(k.clone()) { prop_keys.push(k.clone()); }
                props.insert(k.clone(), val_to_str(v));
            }
        }
        map_features.push(MapFeature { id: idx + 1, geom_type, rings, properties: props });
    }

    if !min_x.is_finite() { min_x = -180.0; max_x = 180.0; min_y = -90.0; max_y = 90.0; }

    // Build tabular DataFrame from GeoJSON attributes + geometry summary
    let mut headers = vec!["feature_id".into(), "geom_type".into(), "centroid_lon".into(), "centroid_lat".into()];
    headers.extend(prop_keys.iter().cloned());

    let raw_rows: Vec<Vec<String>> = map_features.iter().map(|f| {
        let (mut sx, mut sy, mut cnt) = (0.0, 0.0, 0usize);
        for ring in &f.rings { for &[x, y] in ring { sx += x; sy += y; cnt += 1; } }
        let (cx, cy) = if cnt > 0 { (format!("{:.5}", sx / cnt as f64), format!("{:.5}", sy / cnt as f64)) } else { (String::new(), String::new()) };
        let mut row = vec![f.id.to_string(), f.geom_type.clone(), cx, cy];
        for k in &prop_keys { row.push(f.properties.get(k).cloned().unwrap_or_default()); }
        row
    }).collect();

    let df = DataFrame::from_raw(source_name, source_path, "GEOJSON".into(), file_size_bytes, Vec::new(), None, true, None, headers, raw_rows);
    let map = MapPayload { features: map_features, bbox: [min_x, min_y, max_x, max_y], property_keys: prop_keys, total_features, is_sampled };
    Ok((df, map))
}
