//! Unit tests for Data Engineering (ETL/Feature Prep), Pareto/ABC, Binary Logistic Regression, and PCA.

use crate::analysis::{run_logistic_regression, run_pareto, run_pca, LogRegRequest, ParetoRequest, PcaRequest};
use crate::commands::files::SAMPLE_SALES_CSV;
use crate::loader::load_csv_content;
use crate::transform::{run_engineering_op, EngineeringRequest};

#[test]
fn test_data_engineering_etl_pipeline() {
    let df = load_csv_content(SAMPLE_SALES_CSV, "sales.csv".into(), None, "CSV".into(), None, None).unwrap();

    // 1. Z-Score scaling
    let (df1, r1) = run_engineering_op(&df, &EngineeringRequest {
        op: "scale_z".into(), column: Some("revenue".into()), column2: None, param: None, new_name: None,
    }).unwrap();
    assert!(df1.col_index("revenue_zscore").is_some());
    assert_eq!(r1.cols_after, df.headers.len() + 1);

    // 2. Quantile Binning
    let (df2, _) = run_engineering_op(&df1, &EngineeringRequest {
        op: "bin".into(), column: Some("revenue".into()), column2: None, param: Some("4".into()), new_name: None,
    }).unwrap();
    assert!(df2.col_index("revenue_bin").is_some());

    // 3. One-Hot Encoding
    let (df3, r3) = run_engineering_op(&df2, &EngineeringRequest {
        op: "one_hot".into(), column: Some("customer_segment".into()), column2: None, param: None, new_name: None,
    }).unwrap();
    assert!(r3.cols_after >= df2.headers.len() + 2);

    // 4. Window Function (cumsum) & Train/Test split
    let (df4, _) = run_engineering_op(&df3, &EngineeringRequest {
        op: "window".into(), column: Some("revenue".into()), column2: None, param: Some("cumsum".into()), new_name: None,
    }).unwrap();
    assert!(df4.col_index("revenue_cumsum").is_some());

    let (df5, _) = run_engineering_op(&df4, &EngineeringRequest {
        op: "train_test".into(), column: None, column2: None, param: Some("80".into()), new_name: Some("split_flag".into()),
    }).unwrap();
    assert!(df5.col_index("split_flag").is_some());
}

#[test]
fn test_pareto_logreg_and_pca() {
    let df = load_csv_content(SAMPLE_SALES_CSV, "sales.csv".into(), None, "CSV".into(), None, None).unwrap();
    let idx: Vec<usize> = (0..df.rows.len()).collect();

    // 1. Pareto / ABC Analysis
    let pr = run_pareto(&df, &idx, &ParetoRequest { category_col: "category".into(), value_col: "revenue".into() }).unwrap();
    assert!(pr.row_count >= 2);
    assert_eq!(pr.headers[5], "Kelas ABC");

    // 2. Binary Logistic Regression: bin revenue into 2 classes (Q1/Q2), then predict from quantity & unit_price
    let (df_bin, _) = run_engineering_op(&df, &EngineeringRequest {
        op: "bin".into(), column: Some("revenue".into()), column2: None, param: Some("2".into()), new_name: None,
    }).unwrap();
    let (df_lr, lr_res) = run_logistic_regression(&df_bin, &LogRegRequest {
        target_col: "revenue_bin".into(),
        feature_cols: vec!["quantity".into(), "unit_price".into()],
        train_ratio: Some(0.8),
    }).unwrap();
    assert!(df_lr.col_index("pred_revenue_bin").is_some());
    assert_eq!(lr_res.metrics.len(), 4);
    assert_eq!(lr_res.rows.len(), 3); // Intercept + 2 features

    // 3. PCA (3 numeric features -> 2 components)
    let (df_pca, pca_res) = run_pca(&df, &PcaRequest {
        feature_cols: vec!["revenue".into(), "quantity".into(), "unit_price".into()],
        n_components: Some(2),
    }).unwrap();
    assert!(df_pca.col_index("PC1").is_some() && df_pca.col_index("PC2").is_some());
    assert_eq!(pca_res.rows.len(), 2);
}

#[test]
fn test_crawler_html_article_and_table_extraction() {
    let html = "<html><head><title>Harga Komoditas</title><script>var x=1;</script></head><body><h1>Berita</h1><p>Harga beras stabil.</p><a href=\"/a\">Link</a><table><tr><th>Kota</th><th>Harga</th></tr><tr><td>Jakarta</td><td>14500</td></tr><tr><td>Bandung</td><td>14200</td></tr></table></body></html>";
    let (title, clean, links) = crate::crawler::clean_html_article(html);
    assert_eq!(title, "Harga Komoditas");
    assert!(clean.contains("Harga beras stabil.") && !clean.contains("var x=1"));
    assert_eq!(links, 1);

    let df = crate::crawler::extract_html_table_df(html, "test.html").unwrap();
    assert_eq!(df.headers, vec!["Kota", "Harga"]);
    assert_eq!(df.rows.len(), 2);
}
