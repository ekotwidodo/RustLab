//! Universal multi-format payloads (Knowledge Graph, Text/Markdown, Image)
//! and shared RDF triple -> DataFrame + GraphPayload builder.

pub mod geojson;
pub mod graph_other;
pub mod text_doc;
pub mod turtle;

pub use geojson::{is_geojson_content, parse_geojson, MapPayload};
pub use graph_other::{parse_dot_graph, parse_rdf_xml};
pub use text_doc::{load_image_document, load_text_document, parse_log_tabular, parse_xml_tabular};
pub use turtle::parse_turtle_or_nt;

use crate::dataframe::DataFrame;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphNode {
    pub id: String,
    pub label: String,
    pub kind: String, // "entity" | "class" | "literal"
    pub degree: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphEdge {
    pub source: String,
    pub target: String,
    pub predicate: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphPayload {
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
    pub total_triples: usize,
    pub total_nodes: usize,
    pub predicates: Vec<String>,
    pub prefixes: HashMap<String, String>,
    pub is_sampled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextDocPayload {
    pub source_name: String,
    pub source_path: Option<String>,
    pub file_format: String,
    pub file_size_bytes: u64,
    pub content: String,
    pub line_count: usize,
    pub word_count: usize,
    pub char_count: usize,
    pub is_truncated: bool,
    pub language: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageDocPayload {
    pub source_name: String,
    pub source_path: Option<String>,
    pub file_format: String,
    pub file_size_bytes: u64,
    pub data_url: String,
}

/// Shorten full IRIs using `@prefix` bindings or trailing `#`/`/` segment.
pub fn shorten_term(term: &str, prefixes: &HashMap<String, String>) -> String {
    let t = term.trim();
    if t.starts_with('"') {
        if let Some(end) = t[1..].find('"') {
            return t[1..1 + end].to_string();
        }
        return t.trim_matches('"').to_string();
    }
    if t.starts_with('<') && t.ends_with('>') {
        let inner = &t[1..t.len() - 1];
        for (pfx, uri) in prefixes {
            if let Some(rest) = inner.strip_prefix(uri.as_str()) {
                return if pfx.is_empty() { format!(":{}", rest) } else { format!("{}:{}", pfx, rest) };
            }
        }
        if let Some(pos) = inner.rfind(['#', '/']) {
            if !inner[pos + 1..].is_empty() {
                return inner[pos + 1..].to_string();
            }
        }
        return inner.to_string();
    }
    t.to_string()
}

/// Build both a tabular `(subject, predicate, object)` DataFrame and an interactive GraphPayload.
pub fn build_graph_and_df(
    triples: Vec<(String, String, String)>,
    prefixes: HashMap<String, String>,
    source_name: String,
    source_path: Option<String>,
    file_format: String,
    file_size_bytes: u64,
) -> Result<(DataFrame, GraphPayload), String> {
    let total_triples = triples.len();
    let raw_rows: Vec<Vec<String>> = triples
        .iter()
        .map(|(s, p, o)| vec![shorten_term(s, &prefixes), shorten_term(p, &prefixes), shorten_term(o, &prefixes)])
        .collect();

    let df = DataFrame::from_raw(
        source_name, source_path, file_format, file_size_bytes, Vec::new(), None, true, None,
        vec!["subject".to_string(), "predicate".to_string(), "object".to_string()], raw_rows,
    );

    // Cap rendered canvas edges at 450 for smooth 60fps interaction
    let max_visual = 450usize;
    let is_sampled = triples.len() > max_visual;
    let mut node_map: HashMap<String, GraphNode> = HashMap::new();
    let mut edges = Vec::with_capacity(triples.len().min(max_visual));
    let mut pred_set = HashSet::new();

    for (s_raw, p_raw, o_raw) in triples.iter().take(max_visual) {
        let s_lbl = shorten_term(s_raw, &prefixes);
        let p_lbl = shorten_term(p_raw, &prefixes);
        let o_lbl = shorten_term(o_raw, &prefixes);
        let target_kind = if o_raw.trim().starts_with('"') {
            "literal"
        } else if p_lbl == "rdf:type" || p_lbl.ends_with("subClassOf") {
            "class"
        } else {
            "entity"
        };
        pred_set.insert(p_lbl.clone());

        node_map.entry(s_lbl.clone()).and_modify(|n| n.degree += 1).or_insert_with(|| GraphNode {
            id: s_lbl.clone(), label: s_lbl.clone(), kind: "entity".to_string(), degree: 1,
        });
        node_map.entry(o_lbl.clone()).and_modify(|n| {
            n.degree += 1;
            if target_kind == "class" { n.kind = "class".to_string(); }
        }).or_insert_with(|| GraphNode {
            id: o_lbl.clone(), label: o_lbl.clone(), kind: target_kind.to_string(), degree: 1,
        });
        edges.push(GraphEdge { source: s_lbl, target: o_lbl, predicate: p_lbl });
    }

    let mut nodes: Vec<GraphNode> = node_map.into_values().collect();
    nodes.sort_by(|a, b| b.degree.cmp(&a.degree).then_with(|| a.label.cmp(&b.label)));
    let total_nodes = nodes.len();
    let mut predicates: Vec<String> = pred_set.into_iter().collect();
    predicates.sort();

    Ok((df, GraphPayload { nodes, edges, total_triples, total_nodes, predicates, prefixes, is_sampled }))
}
