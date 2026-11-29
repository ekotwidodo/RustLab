//! RDF Turtle (.ttl) and N-Triples (.nt/.nq) tokenizer and triple extractor.

use super::{build_graph_and_df, GraphPayload};
use crate::dataframe::DataFrame;
use std::collections::HashMap;

fn tokenize_turtle(input: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let (n, mut i) = (chars.len(), 0);

    while i < n {
        let c = chars[i];
        if c.is_whitespace() { i += 1; continue; }
        if c == '#' { while i < n && chars[i] != '\n' { i += 1; } continue; }
        if c == '<' {
            let start = i;
            i += 1;
            while i < n && chars[i] != '>' { i += 1; }
            if i < n { i += 1; }
            tokens.push(chars[start..i].iter().collect());
            continue;
        }
        if c == '"' {
            let start = i;
            if i + 2 < n && chars[i + 1] == '"' && chars[i + 2] == '"' {
                i += 3;
                while i + 2 < n && !(chars[i] == '"' && chars[i + 1] == '"' && chars[i + 2] == '"') {
                    i += if chars[i] == '\\' && i + 1 < n { 2 } else { 1 };
                }
                i = (i + 3).min(n);
            } else {
                i += 1;
                while i < n && chars[i] != '"' {
                    i += if chars[i] == '\\' && i + 1 < n { 2 } else { 1 };
                }
                if i < n { i += 1; }
            }
            if i < n && chars[i] == '@' {
                while i < n && !chars[i].is_whitespace() && !matches!(chars[i], ';' | ',' | '.') { i += 1; }
            } else if i + 1 < n && chars[i] == '^' && chars[i + 1] == '^' {
                i += 2;
                if i < n && chars[i] == '<' {
                    while i < n && chars[i] != '>' { i += 1; }
                    if i < n { i += 1; }
                } else {
                    while i < n && !chars[i].is_whitespace() && !matches!(chars[i], ';' | ',' | '.') { i += 1; }
                }
            }
            tokens.push(chars[start..i].iter().collect());
            continue;
        }
        if matches!(c, ';' | ',' | '[' | ']' | '(' | ')') {
            tokens.push(c.to_string());
            i += 1;
            continue;
        }
        if c == '.' && (i + 1 >= n || chars[i + 1].is_whitespace() || chars[i + 1] == '#') {
            tokens.push(".".to_string());
            i += 1;
            continue;
        }
        let start = i;
        while i < n && !chars[i].is_whitespace() && !matches!(chars[i], ';' | ',' | '[' | ']' | '(' | ')' | '#') {
            if chars[i] == '.' && (i + 1 >= n || chars[i + 1].is_whitespace() || chars[i + 1] == '#') {
                break;
            }
            i += 1;
        }
        tokens.push(chars[start..i].iter().collect());
    }
    tokens
}

pub fn parse_turtle_or_nt(
    content: &str,
    source_name: String,
    source_path: Option<String>,
    file_format: String,
    file_size_bytes: u64,
    max_triples: usize,
) -> Result<(DataFrame, GraphPayload), String> {
    let tokens = tokenize_turtle(content);
    let mut prefixes: HashMap<String, String> = HashMap::new();
    let mut triples: Vec<(String, String, String)> = Vec::new();
    let mut i = 0;

    while i < tokens.len() && triples.len() < max_triples {
        let t = tokens[i].as_str();
        if t.eq_ignore_ascii_case("@prefix") || t.eq_ignore_ascii_case("PREFIX") {
            if i + 2 < tokens.len() {
                prefixes.insert(
                    tokens[i + 1].trim_end_matches(':').to_string(),
                    tokens[i + 2].trim_matches(|c| c == '<' || c == '>').to_string(),
                );
                i += 3;
                if i < tokens.len() && tokens[i] == "." { i += 1; }
                continue;
            }
        } else if t.eq_ignore_ascii_case("@base") || t.eq_ignore_ascii_case("BASE") {
            i += 2;
            if i < tokens.len() && tokens[i] == "." { i += 1; }
            continue;
        }
        if matches!(t, "." | ";" | "," | "[" | "]" | "(" | ")") {
            i += 1;
            continue;
        }

        let subject = tokens[i].clone();
        i += 1;
        while i < tokens.len() && tokens[i] != "." && triples.len() < max_triples {
            if tokens[i] == ";" { i += 1; continue; }
            let predicate = if tokens[i] == "a" { "rdf:type".to_string() } else { tokens[i].clone() };
            i += 1;
            while i < tokens.len() && tokens[i] != ";" && tokens[i] != "." && triples.len() < max_triples {
                if tokens[i] == "," { i += 1; continue; }
                if tokens[i] == "[" {
                    let (mut depth, mut parts) = (1, Vec::new());
                    i += 1;
                    while i < tokens.len() && depth > 0 {
                        if tokens[i] == "[" { depth += 1; }
                        else if tokens[i] == "]" { depth -= 1; if depth == 0 { i += 1; break; } }
                        else { parts.push(tokens[i].clone()); }
                        i += 1;
                    }
                    triples.push((subject.clone(), predicate.clone(), format!("_:bnode({})", parts.join(" "))));
                    continue;
                }
                triples.push((subject.clone(), predicate.clone(), tokens[i].clone()));
                i += 1;
            }
        }
        if i < tokens.len() && tokens[i] == "." { i += 1; }
    }

    if triples.is_empty() {
        return Err("No RDF triples found in file.".to_string());
    }
    build_graph_and_df(triples, prefixes, source_name, source_path, file_format, file_size_bytes)
}
