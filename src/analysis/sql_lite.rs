//! Lightweight pure-Rust SQL Query Engine over the active in-memory DataFrame.
//! Supports SELECT (*, columns, COUNT/SUM/AVG/MIN/MAX, AS), WHERE (AND), GROUP BY, ORDER BY, LIMIT.

use crate::analysis::{format_num, TableResult};
use crate::dataframe::DataFrame;
use std::collections::BTreeMap;

#[derive(Clone)]
enum SelectItem {
    Star,
    Col(String, String),
    Agg(String, Option<String>, String), // func, col_opt, alias
}

fn find_kw(upper: &str, kw: &str) -> Option<usize> {
    let needle = format!(" {} ", kw);
    upper.find(&needle).map(|i| i + 1)
}

fn eval_where_clause(df: &DataFrame, row_idx: usize, cond: &str) -> bool {
    let ops = [">=", "<=", "!=", "<>", "=", ">", "<", " LIKE ", " like "];
    for op in ops {
        if let Some(pos) = cond.find(op) {
            let lhs = cond[..pos].trim().trim_matches('"').trim_matches('`');
            let rhs = cond[pos + op.len()..].trim().trim_matches('\'').trim_matches('"');
            let Some(ci) = df.col_index(lhs) else { return false; };
            let cell = &df.rows[row_idx][ci];
            let s = cell.to_display_string();
            let op_t = op.trim().to_ascii_uppercase();
            if op_t == "LIKE" {
                let pat = rhs.replace('%', "").to_ascii_lowercase();
                return s.to_ascii_lowercase().contains(&pat);
            }
            if let (Some(a), Ok(b)) = (cell.as_f64(), rhs.parse::<f64>()) {
                return match op_t.as_str() {
                    "=" => (a - b).abs() < 1e-9, "!=" | "<>" => (a - b).abs() >= 1e-9,
                    ">" => a > b, ">=" => a >= b, "<" => a < b, "<=" => a <= b, _ => false,
                };
            }
            return match op_t.as_str() {
                "=" => s.eq_ignore_ascii_case(rhs),
                "!=" | "<>" => !s.eq_ignore_ascii_case(rhs),
                ">" => s > rhs.to_string(), ">=" => s >= rhs.to_string(),
                "<" => s < rhs.to_string(), "<=" => s <= rhs.to_string(), _ => false,
            };
        }
    }
    true
}

fn parse_select_items(sel: &str) -> Vec<SelectItem> {
    sel.split(',').filter_map(|raw| {
        let part = raw.trim();
        if part.is_empty() { return None; }
        if part == "*" { return Some(SelectItem::Star); }
        let (expr, alias) = if let Some(idx) = part.to_ascii_uppercase().rfind(" AS ") {
            (part[..idx].trim(), part[idx + 4..].trim().trim_matches('"').to_string())
        } else { (part, part.to_string()) };
        if let (Some(lp), Some(rp)) = (expr.find('('), expr.rfind(')')) {
            let func = expr[..lp].trim().to_ascii_uppercase();
            let inner = expr[lp + 1..rp].trim().trim_matches('"').trim_matches('`');
            let col = if inner == "*" || inner.is_empty() { None } else { Some(inner.to_string()) };
            return Some(SelectItem::Agg(func, col, alias));
        }
        Some(SelectItem::Col(expr.trim_matches('"').trim_matches('`').to_string(), alias))
    }).collect()
}

pub fn run_sql_query(df: &DataFrame, query: &str) -> Result<TableResult, String> {
    // Strip `-- ...` line comments before parsing SQL
    let no_comments: String = query.lines()
        .map(|l| l.split("--").next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join(" ");
    let clean = no_comments.trim().trim_end_matches(';').split_whitespace().collect::<Vec<_>>().join(" ");
    let upper = clean.to_ascii_uppercase();
    if !upper.starts_with("SELECT ") {
        return Err("Query harus diawali dengan SELECT (contoh: SELECT * FROM data LIMIT 50).".into());
    }

    let p_from = find_kw(&upper, "FROM").unwrap_or(clean.len());
    let p_where = find_kw(&upper, "WHERE");
    let p_group = find_kw(&upper, "GROUP BY");
    let p_order = find_kw(&upper, "ORDER BY");
    let p_limit = find_kw(&upper, "LIMIT");

    let slice_between = |start: usize, kw_len: usize| -> String {
        let mut end = clean.len();
        for opt in [p_where, p_group, p_order, p_limit].into_iter().flatten() {
            if opt > start && opt < end { end = opt; }
        }
        clean[start + kw_len..end].trim().to_string()
    };

    let sel_str = clean[7..p_from].trim();
    let items = parse_select_items(sel_str);
    if items.is_empty() { return Err("Daftar kolom SELECT kosong.".into()); }

    // 1. WHERE filtering
    let mut rows_idx: Vec<usize> = (0..df.rows.len()).collect();
    if let Some(pw) = p_where {
        let wclause = slice_between(pw, 5);
        let conds: Vec<String> = wclause.split(" AND ").flat_map(|s| s.split(" and ")).map(|s| s.trim().to_string()).collect();
        rows_idx.retain(|&ri| conds.iter().all(|c| eval_where_clause(df, ri, c)));
    }

    let has_agg = items.iter().any(|it| matches!(it, SelectItem::Agg(_, _, _)));
    let group_cols: Vec<String> = p_group.map(|pg| slice_between(pg, 8).split(',').map(|s| s.trim().trim_matches('"').to_string()).filter(|s| !s.is_empty()).collect()).unwrap_or_default();

    let (mut headers, mut out_rows) = if has_agg || !group_cols.is_empty() {
        let g_idxs: Vec<usize> = group_cols.iter().map(|c| df.col_index(c).ok_or_else(|| format!("Kolom GROUP BY '{}' tidak ditemukan.", c))).collect::<Result<_, _>>()?;
        let mut groups: BTreeMap<Vec<String>, Vec<usize>> = BTreeMap::new();
        for ri in rows_idx {
            let key: Vec<String> = g_idxs.iter().map(|&ci| df.rows[ri][ci].to_display_string()).collect();
            groups.entry(key).or_default().push(ri);
        }
        let hdrs: Vec<String> = items.iter().map(|it| match it {
            SelectItem::Star => "*".into(), SelectItem::Col(_, a) | SelectItem::Agg(_, _, a) => a.clone(),
        }).collect();
        let mut res = Vec::with_capacity(groups.len());
        for (_, grp) in groups {
            let mut r = Vec::with_capacity(items.len());
            for it in &items {
                match it {
                    SelectItem::Col(c, _) => {
                        let ci = df.col_index(c).ok_or_else(|| format!("Kolom '{}' tidak ditemukan.", c))?;
                        r.push(df.rows[grp[0]][ci].to_display_string());
                    }
                    SelectItem::Agg(func, col_opt, _) => {
                        let val = match func.as_str() {
                            "COUNT" => match col_opt {
                                Some(c) => { let ci = df.col_index(c).ok_or_else(|| format!("Kolom '{}' tidak ditemukan.", c))?; grp.iter().filter(|&&ri| !df.rows[ri][ci].is_null()).count() as f64 }
                                None => grp.len() as f64,
                            },
                            _ => {
                                let c = col_opt.as_deref().ok_or_else(|| format!("{}() membutuhkan nama kolom.", func))?;
                                let ci = df.col_index(c).ok_or_else(|| format!("Kolom '{}' tidak ditemukan.", c))?;
                                let nums: Vec<f64> = grp.iter().filter_map(|&ri| df.rows[ri][ci].as_f64()).collect();
                                if nums.is_empty() { 0.0 } else { match func.as_str() {
                                    "SUM" => nums.iter().sum(),
                                    "AVG" | "MEAN" => nums.iter().sum::<f64>() / nums.len() as f64,
                                    "MIN" => nums.iter().copied().fold(f64::INFINITY, f64::min),
                                    "MAX" => nums.iter().copied().fold(f64::NEG_INFINITY, f64::max),
                                    _ => return Err(format!("Fungsi '{}' tidak didukung.", func)),
                                }}
                            }
                        };
                        r.push(format_num(val));
                    }
                    SelectItem::Star => r.push(grp.len().to_string()),
                }
            }
            res.push(r);
        }
        (hdrs, res)
    } else {
        let mut hdrs = Vec::new();
        let mut col_idxs = Vec::new();
        for it in &items {
            match it {
                SelectItem::Star => { for (i, h) in df.headers.iter().enumerate() { hdrs.push(h.clone()); col_idxs.push(i); } }
                SelectItem::Col(c, a) => {
                    let ci = df.col_index(c).ok_or_else(|| format!("Kolom '{}' tidak ditemukan.", c))?;
                    hdrs.push(a.clone()); col_idxs.push(ci);
                }
                _ => {}
            }
        }
        let res = rows_idx.into_iter().take(5000).map(|ri| col_idxs.iter().map(|&ci| df.rows[ri][ci].to_display_string()).collect()).collect();
        (hdrs, res)
    };

    // 2. ORDER BY
    if let Some(po) = p_order {
        let ord = slice_between(po, 8);
        let parts: Vec<&str> = ord.split_whitespace().collect();
        if let Some(&col) = parts.first() {
            let desc = parts.get(1).map(|s| s.eq_ignore_ascii_case("DESC")).unwrap_or(false);
            if let Some(oi) = headers.iter().position(|h| h.eq_ignore_ascii_case(col.trim_matches('"'))) {
                out_rows.sort_by(|a, b| {
                    let ord = match (a[oi].parse::<f64>(), b[oi].parse::<f64>()) {
                        (Ok(x), Ok(y)) => x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal),
                        _ => a[oi].to_lowercase().cmp(&b[oi].to_lowercase()),
                    };
                    if desc { ord.reverse() } else { ord }
                });
            }
        }
    }

    // 3. LIMIT
    let limit = p_limit.and_then(|pl| slice_between(pl, 5).parse::<usize>().ok()).unwrap_or(500).min(5000);
    out_rows.truncate(limit);
    let row_count = out_rows.len();
    headers.shrink_to_fit();
    Ok(TableResult { headers, rows: out_rows, row_count })
}
