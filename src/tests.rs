//! Unit test suite covering CSV/JSON loading, streaming limits, GroupBy, Crosstab,
//! RDF/DOT/XML parsers, Converter/Gzip, and `.rlab` project serialization.

use crate::analysis::{compute_correlation, run_crosstab, run_group_by, AggSpec, CrosstabRequest, GroupByRequest};
use crate::commands::files::{SAMPLE_EMPLOYEES_JSON, SAMPLE_SALES_CSV};
use crate::converter::{run_conversion, ConvertRequest};
use crate::dataframe::{ColumnType, FilterCondition};
use crate::formats::{parse_dot_graph, parse_turtle_or_nt, parse_xml_tabular};
use crate::loader::{load_csv_content, load_file_streaming, load_json_content, LoadOptions};
use crate::project::{load_project_from_path, save_project_to_path, RustLabProject};
use crate::transform::{apply_transform, TransformRequest};
use std::sync::atomic::AtomicBool;

#[test]
fn test_csv_load_and_type_inference() {
    let df = load_csv_content(SAMPLE_SALES_CSV, "sales.csv".into(), None, "CSV".into(), None, None).unwrap();
    assert!(df.rows.len() >= 30);
    assert_eq!(df.headers[0], "order_id");
    assert_eq!(df.dtypes[df.col_index("quantity").unwrap()], ColumnType::Integer);
    assert_eq!(df.dtypes[df.col_index("unit_price").unwrap()], ColumnType::Float);
}

#[test]
fn test_filter_groupby_and_transform() {
    let df = load_csv_content(SAMPLE_SALES_CSV, "sales.csv".into(), None, "CSV".into(), None, None).unwrap();
    let filters = vec![FilterCondition { column: "region".into(), operator: "eq".into(), value: "Jakarta".into(), value2: None }];
    let idxs = df.filter_indices(None, &filters, Some("AND"));
    assert!(!idxs.is_empty());

    let gb = run_group_by(&df, &idxs, &GroupByRequest {
        group_cols: vec!["category".into()],
        aggs: vec![AggSpec { column: "revenue".into(), func: "sum".into() }],
    }).unwrap();
    assert!(gb.row_count > 0);

    let (df2, res) = apply_transform(&df, &TransformRequest {
        action: "add_column".into(), column: None, columns: None, new_name: Some("net_margin".into()),
        strategy: None, value: None, expression: Some("revenue - cost".into()),
    }).unwrap();
    assert_eq!(df2.headers.len(), df.headers.len() + 1);
    assert_eq!(res.cols_after, df.headers.len() + 1);

    let (df3, _) = apply_transform(&df2, &TransformRequest {
        action: "cast_column".into(), column: None, columns: Some(vec!["quantity".into(), "unit_price".into()]),
        new_name: None, strategy: None, value: Some("Text".into()), expression: None,
    }).unwrap();
    assert_eq!(df3.dtypes[df3.col_index("quantity").unwrap()], ColumnType::Text);
    assert_eq!(df3.dtypes[df3.col_index("unit_price").unwrap()], ColumnType::Text);
    let (df4, _) = apply_transform(&df3, &TransformRequest {
        action: "cast_column".into(), column: Some("quantity".into()), columns: None,
        new_name: None, strategy: None, value: Some("Float".into()), expression: None,
    }).unwrap();
    assert_eq!(df4.dtypes[df4.col_index("quantity").unwrap()], ColumnType::Float);
}

#[test]
fn test_json_load_and_correlation() {
    let df = load_json_content(SAMPLE_EMPLOYEES_JSON, "employees.json".into(), None, "JSON".into()).unwrap();
    assert!(df.rows.len() >= 15);
    let corr = compute_correlation(&df, &(0..df.rows.len()).collect::<Vec<_>>());
    assert!(corr.columns.len() >= 3);
}

#[test]
fn test_streaming_csv_row_limit_and_cancel() {
    let tmp = std::env::temp_dir().join("rustlab_stream_test.csv");
    std::fs::write(&tmp, SAMPLE_SALES_CSV).unwrap();
    let mut hits = 0usize;
    let df = load_file_streaming(&tmp, LoadOptions { max_rows: Some(10), ..Default::default() }, &AtomicBool::new(false), |_| hits += 1).unwrap();
    let _ = std::fs::remove_file(&tmp);
    assert_eq!(df.rows.len(), 10);
    assert!(df.is_truncated && hits >= 1);
}

#[test]
fn test_turtle_graph_parser() {
    let ttl = "@prefix ex: <http://example.org/> .\nex:Rust a ex:Language ; ex:usedBy ex:RustLab .\nex:RustLab a ex:App .\n";
    let (df, graph) = parse_turtle_or_nt(ttl, "ontology.ttl".into(), None, "TTL".into(), ttl.len() as u64, 1000).unwrap();
    assert_eq!(df.headers, vec!["subject", "predicate", "object"]);
    assert!(graph.total_triples >= 3 && graph.nodes.len() >= 4);
    assert!(graph.predicates.contains(&"rdf:type".to_string()));
}

#[test]
fn test_dot_and_xml_parsers() {
    let (df_dot, g_dot) = parse_dot_graph("digraph G { A -> B [label=\"uses\"]; B -> C; }", "g.dot".into(), None, "DOT".into(), 50, 100).unwrap();
    assert_eq!(df_dot.rows.len(), 2);
    assert_eq!(g_dot.nodes.len(), 3);

    let df_xml = parse_xml_tabular("<items><item><id>1</id><name>Alpha</name></item><item><id>2</id><name>Beta</name></item></items>", "items.xml".into(), None, 100, 100).unwrap();
    assert_eq!(df_xml.rows.len(), 2);
    assert_eq!(df_xml.headers, vec!["id", "name"]);
}

#[test]
fn test_converter_csv_to_gzip_and_json() {
    let dir = std::env::temp_dir();
    let (in_csv, out_gz, out_json) = (dir.join("rl_in.csv"), dir.join("rl_out.csv.gz"), dir.join("rl_out.json"));
    std::fs::write(&in_csv, SAMPLE_SALES_CSV).unwrap();
    let res_gz = run_conversion(&ConvertRequest { input_path: in_csv.to_string_lossy().into(), output_path: out_gz.to_string_lossy().into(), target_format: "csv.gz".into(), quality: "lossless".into(), sheet: None, max_width: None }).unwrap();
    assert!(res_gz.output_bytes < res_gz.input_bytes);
    let res_json = run_conversion(&ConvertRequest { input_path: in_csv.to_string_lossy().into(), output_path: out_json.to_string_lossy().into(), target_format: "json".into(), quality: "balanced".into(), sheet: None, max_width: None }).unwrap();
    assert!(res_json.output_bytes > 0);
    let _ = (std::fs::remove_file(&in_csv), std::fs::remove_file(&out_gz), std::fs::remove_file(&out_json));
}

#[test]
fn test_multi_variable_crosstab() {
    let df = load_csv_content(SAMPLE_SALES_CSV, "sales.csv".into(), None, "CSV".into(), None, None).unwrap();
    let ct = run_crosstab(&df, &(0..df.rows.len()).collect::<Vec<_>>(), &CrosstabRequest { row_cols: vec!["region".into(), "customer_segment".into()], col_cols: vec!["category".into()], value_col: None, weight_col: Some("quantity".into()), agg_func: "count".into(), display_mode: "value".into() }).unwrap();
    assert_eq!(ct.row_headers, vec!["region", "customer_segment"]);
    assert!(ct.col_headers.len() >= 3 && ct.chi_square.is_some() && ct.cramers_v.is_some());
}

#[test]
fn test_rlab_project_save_and_load() {
    let p = std::env::temp_dir().join("rustlab_unit_test.rlab");
    let mut proj = RustLabProject::new_blank("Sales Study".into());
    proj.sample_name = Some("sales".into());
    proj.active_tab = "crosstab".into();
    proj.crosstab.row_cols = vec!["region".into(), "category".into()];

    save_project_to_path(&p, &mut proj).unwrap();
    let loaded = load_project_from_path(&p).unwrap();
    let _ = std::fs::remove_file(&p);
    assert_eq!(loaded.name, "Sales Study");
    assert_eq!(loaded.crosstab.row_cols.len(), 2);
}

#[test]
fn test_data_agent_guardrails_and_analysis() {
    let df = load_csv_content(SAMPLE_SALES_CSV, "sales.csv".into(), None, "CSV".into(), None, None).unwrap();
    let all_idx: Vec<usize> = (0..df.rows.len()).collect();

    // Must reject out-of-scope requests like creating a project
    let blocked = crate::agent::answer_data_question(&df, &all_idx, "tolong buatkan project baru");
    assert!(!blocked.allowed);

    // Must answer context-aware data analysis questions
    let ok = crate::agent::answer_data_question(&df, &all_idx, "cek korelasi terkuat");
    assert!(ok.allowed);
    assert!(ok.answer.contains("r ="));
}

#[test]
fn test_geojson_parser() {
    let raw = r#"{"type":"FeatureCollection","features":[{"type":"Feature","properties":{"name":"Jakarta"},"geometry":{"type":"Point","coordinates":[106.8456,-6.2088]}},{"type":"Feature","properties":{"name":"Bandung"},"geometry":{"type":"Point","coordinates":[107.6191,-6.9175]}}]}"#;
    let (df, map) = crate::formats::parse_geojson(raw, "id.geojson".into(), None, raw.len() as u64, 5000).unwrap();
    assert_eq!(df.rows.len(), 2);
    assert_eq!(map.features.len(), 2);
    assert!(map.property_keys.contains(&"name".to_string()));
}

#[test]
fn test_inferential_stats_anomaly_merge_and_portable_rlab() {
    use crate::analysis::{detect_anomalies, detect_duplicates, run_inferential_stats, AnomalyRequest, DuplicateRequest, StatsRequest};
    use crate::project::{decode_df_portable, encode_df_portable};
    use crate::transform::{merge_dataframes, MergeRequest};

    let df = load_csv_content(SAMPLE_SALES_CSV, "sales.csv".into(), None, "CSV".into(), None, None).unwrap();
    let idx: Vec<usize> = (0..df.rows.len()).collect();

    let tt = run_inferential_stats(&df, &idx, &StatsRequest { test_type: "ttest".into(), value_col: "revenue".into(), group_col: Some("customer_segment".into()), x_cols: vec![], group_a: None, group_b: None }).unwrap();
    assert!(tt.p_value >= 0.0 && tt.p_value <= 1.0);
    let av = run_inferential_stats(&df, &idx, &StatsRequest { test_type: "anova".into(), value_col: "revenue".into(), group_col: Some("region".into()), x_cols: vec![], group_a: None, group_b: None }).unwrap();
    assert!(av.rows.len() >= 2);
    let rg = run_inferential_stats(&df, &idx, &StatsRequest { test_type: "multi_reg".into(), value_col: "revenue".into(), group_col: None, x_cols: vec!["quantity".into(), "unit_price".into()], group_a: None, group_b: None }).unwrap();
    assert!(rg.rows.len() == 3);
    let nm = run_inferential_stats(&df, &idx, &StatsRequest { test_type: "normality".into(), value_col: "revenue".into(), group_col: None, x_cols: vec![], group_a: None, group_b: None }).unwrap();
    assert!(nm.p_value >= 0.0);
    let mw = run_inferential_stats(&df, &idx, &StatsRequest { test_type: "mann_whitney".into(), value_col: "revenue".into(), group_col: Some("customer_segment".into()), x_cols: vec![], group_a: None, group_b: None }).unwrap();
    assert!(mw.p_value >= 0.0);
    let kw = run_inferential_stats(&df, &idx, &StatsRequest { test_type: "kruskal".into(), value_col: "revenue".into(), group_col: Some("region".into()), x_cols: vec![], group_a: None, group_b: None }).unwrap();
    assert!(kw.p_value >= 0.0);

    let ts = crate::analysis::run_timeseries(&df, &idx, &crate::analysis::TimeSeriesRequest { date_col: "order_date".into(), value_col: "revenue".into(), freq: "month".into(), agg: "sum".into(), ma_window: Some(2) }).unwrap();
    assert!(!ts.rows.is_empty());
    let (df_km, km_sum) = crate::analysis::run_kmeans(&df, &crate::analysis::KMeansRequest { columns: vec!["revenue".into(), "quantity".into()], k: 3, col_name: Some("cluster_id".into()) }).unwrap();
    assert_eq!(km_sum.row_count, 3);
    assert!(df_km.col_index("cluster_id").is_some());
    let sql = crate::analysis::run_sql_query(&df, "SELECT region, COUNT(*) AS n, SUM(revenue) AS rev FROM data GROUP BY region ORDER BY rev DESC LIMIT 5").unwrap();
    assert!(!sql.rows.is_empty());

    let an = detect_anomalies(&df, &idx, &AnomalyRequest { column: "revenue".into(), method: "iqr".into(), threshold: Some(1.5) }).unwrap();
    assert_eq!(an.total_checked, df.rows.len());
    let dp = detect_duplicates(&df, &idx, &DuplicateRequest { columns: vec!["region".into()] }).unwrap();
    assert!(dp.redundant_rows > 0);

    let (appended, _) = merge_dataframes(&df, &df, &MergeRequest { mode: "append".into(), right_path: String::new(), left_key: None, right_key: None }).unwrap();
    assert_eq!(appended.rows.len(), df.rows.len() * 2);

    let b64 = encode_df_portable(&df).unwrap();
    let restored = decode_df_portable(&b64, "sales").unwrap();
    assert_eq!(restored.rows.len(), df.rows.len());
    assert_eq!(restored.headers, df.headers);
}
