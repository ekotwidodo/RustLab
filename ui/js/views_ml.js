// Appends the Data Engineering & ML Lab tab: ETL Feature Prep, Logistic Regression, PCA, and Pareto/ABC.

window.RLViewsMl = (() => {
  const ic = (name, sz = 14) => window.RLIcons.get(name, sz);

  function mount() {
    const sec = document.createElement("section");
    sec.id = "tab-ml";
    sec.className = "tab-pane-custom flex-grow-1 overflow-auto p-3 d-none";
    sec.innerHTML = `
      <div class="row g-3">
        <!-- 1. DATA ENGINEERING & FEATURE PREP (ETL) -->
        <div class="col-12">
          <div class="card">
            <div class="card-header fw-semibold">Data Engineering &amp; Feature Preparation (ETL)</div>
            <div class="card-body">
              <div class="row g-2 align-items-end">
                <div class="col-md-3">
                  <label for="engOp" class="form-label tiny-label text-muted mb-1">Operasi ETL / Feature Prep</label>
                  <select id="engOp" class="form-select form-select-sm">
                    <option value="split">Split Column (Delimiter)</option>
                    <option value="concat">Concat 2 Columns</option>
                    <option value="text_clean">Text Clean (Trim / Case)</option>
                    <option value="scale_z">Standardize (Z-Score)</option>
                    <option value="scale_minmax">Normalize (Min-Max 0–1)</option>
                    <option value="bin">Quantile Binning (Q1..QN)</option>
                    <option value="one_hot">One-Hot Encoding (0/1)</option>
                    <option value="window">Window Function (CumSum / Rank / %)</option>
                    <option value="train_test">Train / Test Split Column</option>
                  </select>
                </div>
                <div class="col-md-2" id="engCol1Wrap"><label for="engCol1" class="form-label tiny-label text-muted mb-1">Kolom 1</label><select id="engCol1" class="form-select form-select-sm"></select></div>
                <div class="col-md-2 d-none" id="engCol2Wrap"><label for="engCol2" class="form-label tiny-label text-muted mb-1">Kolom 2</label><select id="engCol2" class="form-select form-select-sm"></select></div>
                <div class="col-md-2"><label for="engParam" id="engParamLbl" class="form-label tiny-label text-muted mb-1">Delimiter / Param</label><input id="engParam" type="text" class="form-control form-control-sm" value="-" placeholder="Delimiter / param..." /></div>
                <div class="col-md-2"><label for="engNewName" class="form-label tiny-label text-muted mb-1">Nama Kolom (Opsional)</label><input id="engNewName" type="text" class="form-control form-control-sm" placeholder="Otomatis..." /></div>
                <div class="col-md-3"><button id="btnRunEng" type="button" class="btn btn-primary btn-sm w-100 btn-icon">${ic("play")} Jalankan ETL</button></div>
              </div>
            </div>
          </div>
        </div>

        <!-- 2. LOGISTIC REGRESSION (BINARY CLASSIFICATION) -->
        <div class="col-12">
          <div class="card">
            <div class="card-header d-flex justify-content-between align-items-center">
              <span class="fw-semibold">Machine Learning — Binary Logistic Regression (Train/Test + Confusion Matrix)</span>
              <button id="btnExportLogReg" class="btn btn-outline-success btn-sm btn-icon-only d-none" title="Export Model Weights">${ic("download")}</button>
            </div>
            <div class="card-body">
              <div class="row g-2 align-items-end mb-2">
                <div class="col-md-4"><label for="mlLogTarget" class="form-label tiny-label text-muted mb-1">Target Biner (2 Kelas)</label><select id="mlLogTarget" class="form-select form-select-sm"></select></div>
                <div class="col-md-2"><label for="mlLogTrain" class="form-label tiny-label text-muted mb-1">Train Split (%)</label><input id="mlLogTrain" type="number" class="form-control form-control-sm" value="80" min="50" max="95" /></div>
                <div class="col-md-3"><button id="btnRunLogReg" type="button" class="btn btn-primary btn-sm w-100 btn-icon">${ic("play")} Train &amp; Evaluate</button></div>
              </div>
              <div class="tiny-label text-muted fw-semibold mb-1">Pilih Fitur Numerik (X)</div>
              <div id="mlLogFeatBox" class="d-flex flex-wrap gap-1 p-2 rounded border bg-body-tertiary overflow-auto mb-2" style="max-height:86px;"></div>
              <div id="mlLogSummary" class="d-none mb-2"></div>
              <div id="mlLogMetrics" class="row g-2 mb-2"></div>
              <div id="mlLogTableWrap" class="table-responsive" style="max-height:220px;"></div>
            </div>
          </div>
        </div>

        <!-- 3. PCA & PARETO / ABC ANALYSIS -->
        <div class="col-12 col-xl-6">
          <div class="card h-100">
            <div class="card-header d-flex justify-content-between align-items-center">
              <span class="fw-semibold">PCA — Principal Component Analysis</span>
              <button id="btnExportPca" class="btn btn-outline-success btn-sm btn-icon-only d-none" title="Export PCA Table">${ic("download")}</button>
            </div>
            <div class="card-body">
              <div class="tiny-label text-muted fw-semibold mb-1">Pilih &ge;2 Fitur Numerik</div>
              <div id="mlPcaFeatBox" class="d-flex flex-wrap gap-1 p-2 rounded border bg-body-tertiary overflow-auto mb-2" style="max-height:86px;"></div>
              <div class="row g-2 align-items-end mb-2">
                <div class="col-4"><label for="mlPcaK" class="form-label tiny-label text-muted mb-1">Komponen</label><input id="mlPcaK" type="number" class="form-control form-control-sm" value="2" min="2" max="4" /></div>
                <div class="col-8"><button id="btnRunPca" type="button" class="btn btn-primary btn-sm w-100 btn-icon">${ic("play")} Hitung PCA &amp; Tambah PC1/PC2</button></div>
              </div>
              <div id="mlPcaSummary" class="small mb-2"></div>
              <div id="mlPcaTableWrap" class="table-responsive" style="max-height:240px;"></div>
            </div>
          </div>
        </div>

        <div class="col-12 col-xl-6">
          <div class="card h-100">
            <div class="card-header d-flex justify-content-between align-items-center">
              <span class="fw-semibold">Pareto / ABC Analysis (Aturan 80/20)</span>
              <button id="btnExportPareto" class="btn btn-outline-success btn-sm btn-icon-only d-none" title="Export Pareto Table">${ic("download")}</button>
            </div>
            <div class="card-body">
              <div class="row g-2 align-items-end mb-3">
                <div class="col-4"><label for="mlParetoCat" class="form-label tiny-label text-muted mb-1">Kategori</label><select id="mlParetoCat" class="form-select form-select-sm"></select></div>
                <div class="col-4"><label for="mlParetoVal" class="form-label tiny-label text-muted mb-1">Nilai Numerik</label><select id="mlParetoVal" class="form-select form-select-sm"></select></div>
                <div class="col-4"><button id="btnRunPareto" type="button" class="btn btn-primary btn-sm w-100 btn-icon">${ic("play")} Hitung Pareto</button></div>
              </div>
              <div id="mlParetoTableWrap" class="table-responsive" style="max-height:280px;"></div>
            </div>
          </div>
        </div>
      </div>
    `;
    document.getElementById("workspace").appendChild(sec);
  }

  return { mount };
})();
