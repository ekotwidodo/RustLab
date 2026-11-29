//! Pandas-like `df.info()` and `df.describe()` computation with low-RAM duplicate hashing.

use super::{percentile, ColumnStats, DatasetSummary, ValueFreq};
use crate::dataframe::{hash_row, ColumnType, DataFrame};
use std::collections::{HashMap, HashSet};

pub fn compute_summary(df: &DataFrame, row_indices: &[usize]) -> DatasetSummary {
    let (row_count, col_count) = (row_indices.len(), df.headers.len());
    let (mut total_nulls, mut numeric_cols, mut categorical_cols) = (0, 0, 0);

    // Count duplicates using 64-bit row hashes (8 bytes/row instead of cloning Strings)
    let mut seen_rows: HashSet<u64> = HashSet::with_capacity(row_count.min(262_144));
    let mut duplicate_rows = 0usize;
    for &r in row_indices {
        if !seen_rows.insert(hash_row(&df.rows[r])) {
            duplicate_rows += 1;
        }
    }

    let mut columns = Vec::with_capacity(col_count);
    for c in 0..col_count {
        let dtype = df.dtypes[c];
        let is_num = matches!(dtype, ColumnType::Integer | ColumnType::Float);
        if is_num { numeric_cols += 1; } else { categorical_cols += 1; }

        let mut null_count = 0usize;
        let mut freq_map: HashMap<String, usize> = HashMap::new();
        let mut nums: Vec<f64> = Vec::new();

        for &r in row_indices {
            let cell = &df.rows[r][c];
            if cell.is_null() {
                null_count += 1;
            } else {
                *freq_map.entry(cell.to_display_string()).or_insert(0) += 1;
                if is_num {
                    if let Some(v) = cell.as_f64() { nums.push(v); }
                }
            }
        }

        total_nulls += null_count;
        let count = row_count.saturating_sub(null_count);
        let null_pct = if row_count > 0 { (null_count as f64 / row_count as f64) * 100.0 } else { 0.0 };
        let unique_count = freq_map.len();

        let mut freq_vec: Vec<(String, usize)> = freq_map.into_iter().collect();
        freq_vec.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        let top_values = freq_vec
            .into_iter()
            .take(8)
            .map(|(value, cnt)| ValueFreq {
                value,
                count: cnt,
                pct: if count > 0 { (cnt as f64 / count as f64) * 100.0 } else { 0.0 },
            })
            .collect();

        let (mean, std, min, q25, median, q75, max, sum, skewness) = if !nums.is_empty() {
            nums.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let n = nums.len() as f64;
            let s: f64 = nums.iter().sum();
            let m = s / n;
            let var = if nums.len() > 1 {
                nums.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.0)
            } else { 0.0 };
            let sd = var.sqrt();
            let skew = (nums.len() > 2 && sd > 1e-12)
                .then(|| nums.iter().map(|x| ((x - m) / sd).powi(3)).sum::<f64>() / n);
            (
                Some(m), Some(sd), Some(nums[0]), Some(percentile(&nums, 0.25)),
                Some(percentile(&nums, 0.50)), Some(percentile(&nums, 0.75)),
                Some(nums[nums.len() - 1]), Some(s), skew,
            )
        } else {
            (None, None, None, None, None, None, None, None, None)
        };

        columns.push(ColumnStats {
            name: df.headers[c].clone(),
            dtype, count, null_count, null_pct, unique_count,
            mean, std, min, q25, median, q75, max, sum, skewness, top_values,
        });
    }

    DatasetSummary { row_count, col_count, total_nulls, duplicate_rows, numeric_cols, categorical_cols, columns }
}
