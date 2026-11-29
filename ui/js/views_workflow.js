// Mounts the End-to-End Visual Node-Graph Workflow Studio (#tab-workflow) into #workspace.

window.RLViewsWorkflow = (() => {
  const ic = (name, sz = 14) => window.RLIcons.get(name, sz);

  function mount() {
    const ws = document.getElementById("workspace");
    if (!ws) return;
    ws.insertAdjacentHTML("beforeend", `
      <section id="tab-workflow" class="tab-pane-custom p-3 overflow-auto flex-grow-1 d-none">
        <div class="card border-0 shadow-sm mb-3">
          <div class="card-body py-2 px-3">
            <div class="d-flex flex-wrap align-items-center justify-content-between gap-2 mb-2">
              <div class="d-flex align-items-center gap-2">
                <span class="badge text-bg-primary">Visual DAG Pipeline</span>
                <h6 class="fw-bold mb-0">Workflow Studio</h6>
              </div>
              <div class="d-flex flex-wrap align-items-center gap-1">
                <button id="btnWfTplCrawl" type="button" class="btn btn-outline-secondary btn-sm btn-icon" title="Template: Web Crawl -> Clean -> Analyze">${ic("sparkles", 13)} Web Crawl</button>
                <button id="btnWfTplMl" type="button" class="btn btn-outline-secondary btn-sm btn-icon" title="Template: ETL -> Branching Analysis & ML">${ic("sliders", 13)} ETL &amp; ML</button>
                <button id="btnWfCheckEng" type="button" class="btn btn-outline-info btn-sm btn-icon" title="Check Crawler Engines">${ic("info", 13)} Engines</button>
                <button id="btnWfOpen" type="button" class="btn btn-outline-secondary btn-sm btn-icon">${ic("folder", 13)} Open</button>
                <button id="btnWfSave" type="button" class="btn btn-outline-secondary btn-sm btn-icon">${ic("save", 13)} Save</button>
                <button id="btnWfRunAll" type="button" class="btn btn-primary btn-sm btn-icon">${ic("play", 13)} Run End-to-End</button>
              </div>
            </div>
            <div class="row g-2">
              <div class="col-md-4"><input id="wfName" type="text" class="form-control form-control-sm fw-semibold" placeholder="Nama Workflow..." /></div>
              <div class="col-md-8"><input id="wfDesc" type="text" class="form-control form-control-sm" placeholder="Deskripsi tujuan workflow dari pengumpulan data hingga analisis/ML..." /></div>
            </div>
            <div id="wfEngineStatus" class="d-none mt-2 small"></div>
          </div>
        </div>

        <div class="row g-3">
          <div class="col-lg-8">
            <div class="card border-0 shadow-sm mb-3">
              <div class="card-body p-2 px-3">
                <div class="d-flex flex-wrap align-items-center justify-content-between gap-2 mb-2">
                  <div class="d-flex align-items-center gap-1">
                    <select id="wfAddType" class="form-select form-select-sm" style="width:215px;">
                      <optgroup label="1. Data Collection">
                        <option value="crawl_web">Web Crawling (Native / Trafilatura / Crawl4AI)</option>
                        <option value="load_file">Load Local Data File...</option>
                        <option value="load_sample">Load Sample Dataset (Sales)</option>
                      </optgroup>
                      <optgroup label="2. Cleaning &amp; Engineering">
                        <option value="drop_nulls">Drop Missing Rows (Nulls)</option>
                        <option value="drop_duplicates">Drop Duplicate Rows</option>
                        <option value="eng_text_clean">Text Cleaning (Trim / Lower / Squish)</option>
                        <option value="eng_scale_z">Z-Score Standardization</option>
                        <option value="eng_scale_minmax">Min-Max Normalization</option>
                        <option value="eng_bin">Quantile Binning (Q1..QN)</option>
                        <option value="eng_one_hot">One-Hot Encoding</option>
                        <option value="eng_train_test">Train / Test Split Column</option>
                      </optgroup>
                      <optgroup label="3. Analysis &amp; Data Science">
                        <option value="summary">Descriptive Summary (df.describe)</option>
                        <option value="sql_query">SQL Aggregation Query</option>
                        <option value="ml_pareto">Pareto / ABC Analysis (80/20)</option>
                        <option value="ml_kmeans">K-Means Clustering</option>
                        <option value="ml_pca">PCA Dimensionality Reduction</option>
                        <option value="ml_logreg">Binary Logistic Regression</option>
                      </optgroup>
                    </select>
                    <button id="btnWfAddStep" type="button" class="btn btn-outline-primary btn-sm btn-icon">${ic("plus", 13)} Add Node</button>
                  </div>
                  <div class="d-flex align-items-center gap-1">
                    <button id="btnWfAutoLayout" type="button" class="btn btn-outline-secondary btn-sm btn-icon" title="Rapikan posisi node otomatis">${ic("grid", 13)} Auto-Layout</button>
                    <button id="btnWfClearEdges" type="button" class="btn btn-outline-danger btn-sm btn-icon" title="Hapus semua panah koneksi">${ic("x", 13)} Clear Arrows</button>
                  </div>
                </div>
                <div id="wfGraphCanvas" class="wf-canvas"></div>
                <div class="tiny-label text-muted mt-1">
                  <strong>Tips:</strong> Klik node untuk konfigurasi &middot; Drag node untuk geser posisi &middot; Drag/klik titik kanan (<strong>&bull;</strong>) ke node lain untuk tarik panah &middot; Klik garis panah untuk hapus.
                </div>
              </div>
            </div>

            <div class="card border-0 shadow-sm">
              <div class="card-body p-3">
                <div class="d-flex align-items-center justify-content-between mb-2">
                  <span class="tiny-label text-uppercase text-muted fw-semibold">Execution Log &amp; Output</span>
                  <div class="d-flex gap-1">
                    <button id="btnWfViewData" type="button" class="btn btn-outline-success btn-sm btn-icon d-none">${ic("table", 13)} Inspect Data Table</button>
                    <button id="btnWfClearLog" type="button" class="btn btn-outline-secondary btn-sm btn-icon">${ic("trash", 12)} Clear</button>
                  </div>
                </div>
                <div id="wfRunLog" class="small text-muted">Klik <strong>Run End-to-End</strong> untuk menjalankan pipeline mengikuti arah panah graph.</div>
                <div id="wfPreviewWrap" class="table-responsive mt-2 d-none" style="max-height:220px;"></div>
              </div>
            </div>
          </div>

          <div class="col-lg-4">
            <div class="card border-0 shadow-sm sticky-top" style="top:8px;">
              <div class="card-body p-3">
                <div class="d-flex align-items-center justify-content-between mb-2">
                  <span class="tiny-label text-uppercase text-muted fw-semibold">Node Configuration</span>
                  <button id="btnWfRunOne" type="button" class="btn btn-outline-primary btn-sm btn-icon d-none">${ic("play", 13)} Run Node</button>
                </div>
                <div id="wfStepConfig" class="small text-muted">Klik salah satu node di kanvas graph untuk mengatur parameternya.</div>
              </div>
            </div>
          </div>
        </div>
      </section>
    `);
  }

  return { mount };
})();
