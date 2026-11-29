//! DataFrame construction, metadata calculation, filtering, sorting, and pagination.

use super::filter::eval_condition;
use super::{
    clean_headers, hash_cell, infer_column_type, parse_cell_interned, CellValue, ColumnMeta,
    ColumnType, DataFrame, DatasetMeta, FilterCondition, QueryRequest, QueryResponse,
    StringInterner,
};
use regex::Regex;
use std::collections::HashSet;

impl DataFrame {
    pub fn from_raw(
        source_name: String,
        source_path: Option<String>,
        file_format: String,
        file_size_bytes: u64,
        sheet_names: Vec<String>,
        active_sheet: Option<String>,
        has_header: bool,
        detected_delimiter: Option<char>,
        raw_headers: Vec<String>,
        raw_rows: Vec<Vec<String>>,
    ) -> Self {
        let max_cols = raw_headers.len().max(raw_rows.iter().map(|r| r.len()).max().unwrap_or(0));
        let headers = clean_headers(raw_headers, max_cols);
        let dtypes: Vec<ColumnType> = (0..max_cols).map(|c| infer_column_type(&raw_rows, c)).collect();

        let mut interners: Vec<StringInterner> = (0..max_cols).map(|_| StringInterner::new()).collect();
        let mut rows: Vec<Vec<CellValue>> = raw_rows
            .into_iter()
            .map(|r| {
                let mut row = Vec::with_capacity(max_cols);
                for c in 0..max_cols {
                    let s = r.get(c).map(|v| v.as_str()).unwrap_or("");
                    row.push(parse_cell_interned(s, dtypes[c], Some(&mut interners[c])));
                }
                row
            })
            .collect();
        rows.shrink_to_fit();

        Self {
            source_name, source_path, file_format, file_size_bytes,
            is_truncated: false, row_limit_applied: None,
            sheet_names, active_sheet, has_header, detected_delimiter, headers, dtypes, rows,
        }
    }

    pub fn col_index(&self, name: &str) -> Option<usize> {
        self.headers.iter().position(|h| h == name)
    }

    pub fn build_meta(&self, can_undo: bool, is_modified: bool) -> DatasetMeta {
        let columns: Vec<ColumnMeta> = (0..self.headers.len())
            .map(|idx| {
                let (mut null_count, mut uniques) = (0usize, HashSet::<u64>::new());
                for row in &self.rows {
                    if row[idx].is_null() { null_count += 1; } else { uniques.insert(hash_cell(&row[idx])); }
                }
                ColumnMeta {
                    index: idx, name: self.headers[idx].clone(), dtype: self.dtypes[idx],
                    non_null_count: self.rows.len().saturating_sub(null_count), null_count, unique_count: uniques.len(),
                }
            })
            .collect();

        DatasetMeta {
            source_name: self.source_name.clone(), source_path: self.source_path.clone(),
            file_format: self.file_format.clone(), file_size_bytes: self.file_size_bytes,
            is_truncated: self.is_truncated, row_limit_applied: self.row_limit_applied,
            sheet_names: self.sheet_names.clone(), active_sheet: self.active_sheet.clone(),
            has_header: self.has_header,
            detected_delimiter: self.detected_delimiter.map(|c| if c == '\t' { "TAB".into() } else { c.to_string() }),
            row_count: self.rows.len(), col_count: self.headers.len(), columns, can_undo, is_modified,
        }
    }

    /// Return row indices matching global search and multi-condition filters (AND/OR).
    pub fn filter_indices(&self, search: Option<&str>, filters: &[FilterCondition], filter_logic: Option<&str>) -> Vec<usize> {
        let search_lower = search.map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty());
        let use_or = filter_logic.map(|l| l.eq_ignore_ascii_case("OR")).unwrap_or(false);
        let compiled: Vec<(usize, &FilterCondition, Option<Regex>)> = filters
            .iter()
            .filter_map(|f| {
                let idx = self.col_index(&f.column)?;
                let re = (f.operator == "regex").then(|| Regex::new(&f.value).ok()).flatten();
                Some((idx, f, re))
            })
            .collect();

        let mut indices = Vec::with_capacity(self.rows.len());
        for (row_idx, row) in self.rows.iter().enumerate() {
            if let Some(ref q) = search_lower {
                if !row.iter().any(|c| c.to_display_string().to_lowercase().contains(q)) { continue; }
            }
            if !compiled.is_empty() {
                let ok = if use_or {
                    compiled.iter().any(|(ci, f, re)| eval_condition(&row[*ci], f, re.as_ref()))
                } else {
                    compiled.iter().all(|(ci, f, re)| eval_condition(&row[*ci], f, re.as_ref()))
                };
                if !ok { continue; }
            }
            indices.push(row_idx);
        }
        indices
    }

    pub fn query(&self, req: &QueryRequest) -> QueryResponse {
        let mut indices = self.filter_indices(req.search.as_deref(), &req.filters, req.filter_logic.as_deref());
        if let Some(col_idx) = req.sort_col.as_deref().and_then(|c| self.col_index(c)) {
            let desc = req.sort_dir.as_deref().map(|d| d.eq_ignore_ascii_case("desc")).unwrap_or(false);
            indices.sort_by(|&a, &b| {
                let ord = self.rows[a][col_idx].cmp_value(&self.rows[b][col_idx]);
                if desc { ord.reverse() } else { ord }
            });
        }

        let filtered_rows = indices.len();
        let page_size = req.page_size.clamp(10, 500);
        let page = req.page.max(1);
        let start = (page - 1).saturating_mul(page_size);
        let end = (start + page_size).min(filtered_rows);

        let (mut out_rows, mut row_numbers) = (Vec::with_capacity(end.saturating_sub(start)), Vec::with_capacity(end.saturating_sub(start)));
        if start < filtered_rows {
            for &idx in &indices[start..end] {
                row_numbers.push(idx + 1);
                out_rows.push(self.rows[idx].iter().map(|c| c.to_display_string()).collect());
            }
        }

        QueryResponse {
            total_rows: self.rows.len(), filtered_rows, page, page_size,
            headers: self.headers.clone(), dtypes: self.dtypes.clone(), rows: out_rows, row_numbers,
        }
    }
}
