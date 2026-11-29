//! RDF/XML, OWL, and GraphViz DOT (.dot/.gv) parsers into GraphPayload + DataFrame.

use super::{build_graph_and_df, GraphPayload};
use crate::dataframe::DataFrame;
use std::collections::HashMap;

pub fn parse_rdf_xml(
    content: &str,
    source_name: String,
    source_path: Option<String>,
    file_format: String,
    file_size_bytes: u64,
    max_triples: usize,
) -> Result<(DataFrame, GraphPayload), String> {
    let mut triples: Vec<(String, String, String)> = Vec::new();
    let mut current_subject: Option<String> = None;
    let about_re = regex::Regex::new(r#"(?:rdf:about|rdf:ID|rdf:nodeID)\s*=\s*"([^"]+)""#).unwrap();
    let res_re = regex::Regex::new(r#"rdf:resource\s*=\s*"([^"]+)""#).unwrap();
    let tag_re = regex::Regex::new(r#"<([A-Za-z0-9_:\-\.]+)([^>]*)>([^<]*)"#).unwrap();

    for cap in tag_re.captures_iter(content) {
        if triples.len() >= max_triples { break; }
        let tag = cap.get(1).map(|m| m.as_str()).unwrap_or("");
        let attrs = cap.get(2).map(|m| m.as_str()).unwrap_or("");
        let text = cap.get(3).map(|m| m.as_str().trim()).unwrap_or("");
        if tag.eq_ignore_ascii_case("rdf:RDF") || tag.starts_with('?') || tag.starts_with('!') {
            continue;
        }
        if let Some(m) = about_re.captures(attrs) {
            let subj = format!("<{}>", m.get(1).unwrap().as_str());
            current_subject = Some(subj.clone());
            if tag != "rdf:Description" {
                triples.push((subj, "rdf:type".to_string(), tag.to_string()));
            }
        } else if let Some(ref subj) = current_subject {
            if let Some(rm) = res_re.captures(attrs) {
                triples.push((subj.clone(), tag.to_string(), format!("<{}>", rm.get(1).unwrap().as_str())));
            } else if !text.is_empty() {
                triples.push((subj.clone(), tag.to_string(), format!("\"{}\"", text)));
            }
        }
    }

    if triples.is_empty() {
        return Err("No RDF/OWL triples could be extracted from XML.".to_string());
    }
    build_graph_and_df(triples, HashMap::new(), source_name, source_path, file_format, file_size_bytes)
}

pub fn parse_dot_graph(
    content: &str,
    source_name: String,
    source_path: Option<String>,
    file_format: String,
    file_size_bytes: u64,
    max_triples: usize,
) -> Result<(DataFrame, GraphPayload), String> {
    let edge_re = regex::Regex::new(
        r#""?([A-Za-z0-9_.\-:]+)"?\s*(?:->|--)\s*"?([A-Za-z0-9_.\-:]+)"?(?:\s*\[[^\]]*label\s*=\s*"([^"]+)"[^\]]*\])?"#,
    )
    .unwrap();

    let mut triples = Vec::new();
    for cap in edge_re.captures_iter(content) {
        if triples.len() >= max_triples { break; }
        let s = cap.get(1).unwrap().as_str().to_string();
        let o = cap.get(2).unwrap().as_str().to_string();
        let p = cap.get(3).map(|m| m.as_str().to_string()).unwrap_or_else(|| "links_to".to_string());
        triples.push((s, p, o));
    }

    if triples.is_empty() {
        return Err("No graph edges found in DOT file.".to_string());
    }
    build_graph_and_df(triples, HashMap::new(), source_name, source_path, file_format, file_size_bytes)
}
