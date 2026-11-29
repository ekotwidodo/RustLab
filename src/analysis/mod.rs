//! Statistical analysis DTOs (`df.describe`, GroupBy, Pivot, Multi-Variable Crosstab,
//! Correlation, Charts) and shared numeric helpers.

pub mod anomaly;
pub mod crosstab;
pub mod groupby;
pub mod kmeans;
mod math_dist;
pub mod ml_engine;
pub mod pareto;
pub mod report;
pub mod sql_lite;
pub mod stats;
mod stats_adv;
pub mod summary;
pub mod timeseries;
pub mod viz;

pub use anomaly::{detect_anomalies, detect_duplicates, AnomalyRequest, AnomalyResult, DuplicateRequest, DuplicateResult};
pub use crosstab::run_crosstab;
pub use groupby::{run_group_by, run_pivot_table};
pub use kmeans::{run_kmeans, KMeansRequest};
pub use ml_engine::{run_logistic_regression, run_pca, LogRegRequest, MlResult, PcaRequest};
pub use pareto::{run_pareto, ParetoRequest};
pub use report::export_html_report;
pub use sql_lite::run_sql_query;
pub use stats::{run_inferential_stats, StatsRequest, StatsResult};
pub use summary::compute_summary;
pub use timeseries::{run_timeseries, TimeSeriesRequest};
pub use viz::{compute_chart_data, compute_correlation};

use crate::dataframe::ColumnType;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValueFreq {
    pub value: String,
    pub count: usize,
    pub pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColumnStats {
    pub name: String,
    pub dtype: ColumnType,
    pub count: usize,
    pub null_count: usize,
    pub null_pct: f64,
    pub unique_count: usize,
    pub mean: Option<f64>,
    pub std: Option<f64>,
    pub min: Option<f64>,
    pub q25: Option<f64>,
    pub median: Option<f64>,
    pub q75: Option<f64>,
    pub max: Option<f64>,
    pub sum: Option<f64>,
    pub skewness: Option<f64>,
    pub top_values: Vec<ValueFreq>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatasetSummary {
    pub row_count: usize,
    pub col_count: usize,
    pub total_nulls: usize,
    pub duplicate_rows: usize,
    pub numeric_cols: usize,
    pub categorical_cols: usize,
    pub columns: Vec<ColumnStats>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AggSpec {
    pub column: String,
    pub func: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupByRequest {
    pub group_cols: Vec<String>,
    pub aggs: Vec<AggSpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PivotRequest {
    pub index_col: String,
    pub pivot_col: String,
    pub value_col: String,
    pub agg_func: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrosstabRequest {
    pub row_cols: Vec<String>,
    pub col_cols: Vec<String>,
    pub value_col: Option<String>,
    #[serde(default)]
    pub weight_col: Option<String>, // optional survey weight column
    pub agg_func: String,
    pub display_mode: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrosstabSeries {
    pub label: String,
    pub data: Vec<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrosstabResult {
    pub row_headers: Vec<String>,
    pub col_headers: Vec<String>,
    pub row_keys: Vec<Vec<String>>,
    pub cells: Vec<Vec<String>>,
    pub numeric_cells: Vec<Vec<f64>>,
    pub row_totals: Vec<String>,
    pub col_totals: Vec<String>,
    pub grand_total: String,
    pub max_cell_value: f64,
    pub chi_square: Option<f64>,
    pub cramers_v: Option<f64>,
    pub degrees_of_freedom: Option<usize>,
    pub chart_labels: Vec<String>,
    pub chart_series: Vec<CrosstabSeries>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableResult {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub row_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrelationResult {
    pub columns: Vec<String>,
    pub matrix: Vec<Vec<Option<f64>>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChartRequest {
    pub chart_type: String,
    pub x_col: String,
    pub y_col: Option<String>,
    pub agg_func: Option<String>,
    pub bins: Option<usize>,
    pub top_n: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScatterPoint {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChartResponse {
    pub chart_type: String,
    pub title: String,
    pub x_label: String,
    pub y_label: String,
    pub labels: Vec<String>,
    pub values: Vec<f64>,
    pub scatter_points: Vec<ScatterPoint>,
    pub correlation_r: Option<f64>,
}

pub(crate) fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() { return 0.0; }
    if sorted.len() == 1 { return sorted[0]; }
    let idx = p * (sorted.len() - 1) as f64;
    let (lo, hi) = (idx.floor() as usize, idx.ceil() as usize);
    if lo == hi { sorted[lo] } else { sorted[lo] + (idx - lo as f64) * (sorted[hi] - sorted[lo]) }
}

pub(crate) fn format_num(v: f64) -> String {
    if v.is_nan() || v.is_infinite() {
        return String::new();
    }
    if v.fract().abs() < 1e-9 && v.abs() < 1e15 {
        format!("{}", v.round() as i64)
    } else {
        format!("{:.4}", v).trim_end_matches('0').trim_end_matches('.').to_string()
    }
}
