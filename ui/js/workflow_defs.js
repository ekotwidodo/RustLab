// Step catalog, default configs, and starter templates for End-to-End Workflow Studio.

window.RLWorkflowDefs = (() => {
  const META = {
    crawl_web: { stage: "1. Collect", badge: "text-bg-info", label: "Web Crawling" },
    load_file: { stage: "1. Collect", badge: "text-bg-info", label: "Load Local File" },
    load_sample: { stage: "1. Collect", badge: "text-bg-info", label: "Load Sample Dataset" },
    drop_nulls: { stage: "2. Clean", badge: "text-bg-warning", label: "Drop Null Rows" },
    drop_duplicates: { stage: "2. Clean", badge: "text-bg-warning", label: "Drop Duplicates" },
    eng_text_clean: { stage: "2. Clean", badge: "text-bg-warning", label: "Text Cleaning" },
    eng_scale_z: { stage: "2. Clean", badge: "text-bg-warning", label: "Z-Score Scaling" },
    eng_scale_minmax: { stage: "2. Clean", badge: "text-bg-warning", label: "Min-Max Scaling" },
    eng_bin: { stage: "2. Clean", badge: "text-bg-warning", label: "Quantile Binning" },
    eng_one_hot: { stage: "2. Clean", badge: "text-bg-warning", label: "One-Hot Encoding" },
    eng_train_test: { stage: "2. Clean", badge: "text-bg-warning", label: "Train/Test Split" },
    summary: { stage: "3. Analyze", badge: "text-bg-success", label: "Summary Statistics" },
    sql_query: { stage: "3. Analyze", badge: "text-bg-success", label: "SQL Aggregation" },
    ml_pareto: { stage: "3. Analyze", badge: "text-bg-success", label: "Pareto / ABC (80/20)" },
    ml_kmeans: { stage: "3. ML", badge: "text-bg-primary", label: "K-Means Clustering" },
    ml_pca: { stage: "3. ML", badge: "text-bg-primary", label: "PCA Reduction" },
    ml_logreg: { stage: "3. ML", badge: "text-bg-primary", label: "Logistic Regression" },
  };

  function createStep(type, overrides = {}) {
    const base = {
      id: `st_${Date.now()}_${Math.random().toString(36).slice(2, 6)}`,
      type, enabled: true, status: "pending", note: "",
      x: overrides.x ?? 40, y: overrides.y ?? 40, cfg: {},
    };
    const defaults = {
      crawl_web: { engine: "native_article", urls: "https://example.com\nhttps://www.rust-lang.org" },
      load_file: { path: "" },
      load_sample: { sample: "sales" },
      drop_nulls: { column: "" },
      drop_duplicates: {},
      eng_text_clean: { column: "clean_text", param: "squish" },
      eng_scale_z: { column: "revenue" },
      eng_scale_minmax: { column: "revenue" },
      eng_bin: { column: "revenue", param: "2" },
      eng_one_hot: { column: "category" },
      eng_train_test: { param: "80", new_name: "dataset_split" },
      summary: {},
      sql_query: { sql: "SELECT * FROM data LIMIT 20" },
      ml_pareto: { category_col: "category", value_col: "revenue" },
      ml_kmeans: { columns: "revenue, quantity", k: 3 },
      ml_pca: { columns: "revenue, quantity, unit_price", n_components: 2 },
      ml_logreg: { target_col: "revenue_bin", columns: "quantity, unit_price", train_ratio: 0.8 },
    };
    base.cfg = { ...(defaults[type] || {}), ...(overrides.cfg || {}) };
    if (overrides.note) base.note = overrides.note;
    return base;
  }

  const TEMPLATES = {
    crawl_clean_analyze: () => ({
      name: "Web Crawling → Cleaning → Content Analysis",
      description: "Ambil artikel/data web dengan Native Crawler (atau Trafilatura / Crawl4AI), bersihkan teks, lalu buat ringkasan statistik & SQL.",
      steps: [
        createStep("crawl_web", { note: "Crawl halaman web target", cfg: { engine: "native_article", urls: "https://example.com\nhttps://www.rust-lang.org" } }),
        createStep("drop_nulls", { note: "Hapus baris tanpa teks", cfg: { column: "clean_text" } }),
        createStep("eng_text_clean", { note: "Rapikan spasi & trim clean_text", cfg: { column: "clean_text", param: "squish" } }),
        createStep("summary", { note: "Hitung statistik panjang kata & link" }),
      ],
    }),
    etl_ml_pipeline: () => {
      const s1 = createStep("load_sample", { note: "Muat dataset Retail Sales", cfg: { sample: "sales" } });
      const s2 = createStep("drop_nulls", { note: "Bersihkan baris kosong", cfg: { column: "" } });
      const s3 = createStep("eng_scale_z", { note: "Standardisasi Z-Score revenue", cfg: { column: "revenue" } });
      const s4 = createStep("eng_bin", { note: "Buat kelas biner revenue (Q1/Q2)", cfg: { column: "revenue", param: "2" } });
      const s5 = createStep("ml_pareto", { note: "Analisis Pareto/ABC kategori", cfg: { category_col: "category", value_col: "revenue" } });
      const s6 = createStep("ml_pca", { note: "Reduksi dimensi PCA (PC1, PC2)", cfg: { columns: "revenue, quantity, unit_price", n_components: 2 } });
      const s7 = createStep("ml_logreg", { note: "Prediksi kelas revenue_bin", cfg: { target_col: "revenue_bin", columns: "quantity, unit_price", train_ratio: 0.8 } });
      return {
        name: "End-to-End Retail ETL → Branching Analysis & ML",
        description: "Muat dataset, cleaning & feature engineering, lalu bercabang ke Pareto 80/20, PCA, dan Logistic Regression.",
        steps: [s1, s2, s3, s4, s5, s6, s7],
        edges: [
          { from: s1.id, to: s2.id }, { from: s2.id, to: s3.id }, { from: s3.id, to: s4.id },
          { from: s4.id, to: s5.id }, { from: s4.id, to: s6.id }, { from: s4.id, to: s7.id },
        ],
      };
    },
  };

  function autoLayout(steps, edges) {
    const depth = Object.fromEntries(steps.map((s) => [s.id, 0]));
    for (let pass = 0; pass < steps.length; pass++) {
      edges.forEach((e) => { if (depth[e.from] != null && depth[e.to] != null) depth[e.to] = Math.max(depth[e.to], depth[e.from] + 1); });
    }
    const cols = {};
    steps.forEach((s) => { const d = depth[s.id] || 0; (cols[d] = cols[d] || []).push(s); });
    Object.entries(cols).forEach(([d, arr]) => arr.forEach((s, r) => { s.x = 32 + (+d) * 235; s.y = 32 + r * 116; }));
  }

  function ensureGraph(wf) {
    if (!Array.isArray(wf.edges)) {
      wf.edges = [];
      for (let i = 0; i < wf.steps.length - 1; i++) wf.edges.push({ from: wf.steps[i].id, to: wf.steps[i + 1].id });
    }
    if (wf.steps.some((s) => typeof s.x !== "number" || typeof s.y !== "number" || (s.x === 40 && s.y === 40))) autoLayout(wf.steps, wf.edges);
  }

  function topoSort(steps, edges) {
    const byId = Object.fromEntries(steps.map((s) => [s.id, s]));
    const indeg = Object.fromEntries(steps.map((s) => [s.id, 0]));
    const adj = Object.fromEntries(steps.map((s) => [s.id, []]));
    edges.forEach((e) => { if (byId[e.from] && byId[e.to]) { adj[e.from].push(e.to); indeg[e.to]++; } });
    const q = steps.filter((s) => indeg[s.id] === 0).map((s) => s.id);
    const out = [];
    while (q.length) {
      const id = q.shift(); out.push(byId[id]);
      for (const nxt of adj[id]) { if (--indeg[nxt] === 0) q.push(nxt); }
    }
    steps.forEach((s) => { if (!out.includes(s)) out.push(s); });
    return out;
  }

  async function execStep(s, syncMeta) {
    const { invoke } = window.RL;
    const c = s.cfg;
    const splitCols = (str) => String(str || "").split(",").map((x) => x.trim()).filter(Boolean);
    if (s.type === "crawl_web") {
      const urls = String(c.urls || "").split(/\r?\n/).map((u) => u.trim()).filter(Boolean);
      const r = await invoke("run_crawl_cmd", { req: { urls, engine: c.engine || "native_article" } });
      await syncMeta(r.meta); return { msg: r.message };
    }
    if (s.type === "load_sample") {
      const r = await invoke("load_sample_dataset", { name: c.sample || "sales" });
      await syncMeta(r.dataset); return { msg: `Sample '${c.sample || "sales"}' dimuat (${r.dataset.row_count} baris).` };
    }
    if (s.type === "load_file") {
      const r = c.path ? await invoke("load_file_path", { path: c.path, sheet: null, hasHeader: true, delimiter: null, maxRows: null }) : await invoke("open_file_dialog", { maxRows: null });
      if (!r?.dataset) throw new Error("Tidak ada file tabular yang dipilih.");
      await syncMeta(r.dataset); return { msg: `File '${r.dataset.source_name}' dimuat (${r.dataset.row_count} baris).` };
    }
    if (s.type === "drop_nulls" || s.type === "drop_duplicates") {
      const r = await invoke("apply_transform_cmd", { req: { action: s.type, column: c.column || null, columns: null, new_name: null, strategy: null, value: null, expression: null } });
      await syncMeta(await invoke("get_dataset_meta")); return { msg: r.message };
    }
    if (s.type.startsWith("eng_")) {
      const op = s.type.replace("eng_", "");
      const r = await invoke("run_engineering_cmd", { req: { op, column: c.column || null, column2: null, param: c.param || null, new_name: c.new_name || null } });
      await syncMeta(await invoke("get_dataset_meta")); return { msg: r.message };
    }
    if (s.type === "summary") {
      const sum = await invoke("get_summary", { search: null, filters: [], filterLogic: "AND" });
      return { msg: `Summary: ${sum.row_count} baris, ${sum.col_count} kolom (${sum.numeric_cols} numerik, ${sum.total_nulls} nulls).`, headers: ["Kolom", "Tipe", "Non-Null", "Unique", "Mean"], rows: sum.columns.map((x) => [x.name, x.dtype, x.count, x.unique_count, x.mean != null ? x.mean.toFixed(2) : "—"]) };
    }
    if (s.type === "sql_query") {
      const r = await invoke("run_sql_cmd", { sql: c.sql || "SELECT * FROM data LIMIT 20" });
      return { msg: `SQL selesai (${r.row_count} baris).`, headers: r.headers, rows: r.rows };
    }
    if (s.type === "ml_pareto") {
      const r = await invoke("run_pareto_cmd", { search: null, filters: [], filterLogic: "AND", req: { category_col: c.category_col, value_col: c.value_col } });
      return { msg: `Pareto selesai (${r.row_count} kategori).`, headers: r.headers, rows: r.rows };
    }
    if (s.type === "ml_kmeans") {
      const r = await invoke("run_kmeans_cmd", { req: { columns: splitCols(c.columns), k: parseInt(c.k, 10) || 3, col_name: "cluster_id" } });
      await syncMeta(await invoke("get_dataset_meta")); return { msg: `K-Means (K=${c.k || 3}) selesai.`, headers: r.headers, rows: r.rows };
    }
    if (s.type === "ml_pca") {
      const r = await invoke("run_pca_cmd", { req: { feature_cols: splitCols(c.columns), n_components: parseInt(c.n_components, 10) || 2 } });
      await syncMeta(await invoke("get_dataset_meta")); return { msg: r.summary, headers: r.headers, rows: r.rows };
    }
    if (s.type === "ml_logreg") {
      const r = await invoke("run_logreg_cmd", { req: { target_col: c.target_col, feature_cols: splitCols(c.columns), train_ratio: parseFloat(c.train_ratio) || 0.8 } });
      await syncMeta(await invoke("get_dataset_meta")); return { msg: r.summary, headers: r.headers, rows: r.rows };
    }
    throw new Error(`Tipe langkah '${s.type}' belum didukung.`);
  }

  return { META, createStep, TEMPLATES, execStep, autoLayout, ensureGraph, topoSort };
})();
