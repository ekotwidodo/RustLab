// Controller for Data Engineering ETL, Logistic Regression, PCA, and Pareto/ABC Analysis.

window.RLMlLab = (() => {
  let lastLog = null, lastPca = null, lastPareto = null;

  function renderTable(wrapId, headers, rows) {
    const { $, escapeHtml, fmtThousands } = window.RL;
    if (!rows.length) { $(wrapId).innerHTML = `<div class="text-muted small py-2">No rows.</div>`; return; }
    const ths = headers.map((h) => `<th>${escapeHtml(h)}</th>`).join("");
    const trs = rows.map((r) => `<tr>${r.map((c, i) => `<td>${escapeHtml(fmtThousands(c, headers[i]))}</td>`).join("")}</tr>`).join("");
    $(wrapId).innerHTML = `<table class="table table-sm table-striped table-bordered mb-0 small"><thead class="sticky-top"><tr>${ths}</tr></thead><tbody>${trs}</tbody></table>`;
    window.RLSortTable.attach($(wrapId).querySelector("table"));
  }

  function populateHelpers() {
    const { $, state, escapeHtml } = window.RL;
    if (!state.meta) return;
    const cols = state.meta.columns;
    const numCols = cols.filter((c) => c.dtype === "Integer" || c.dtype === "Float");
    const ph = `<option value="">-- Pilih Kolom --</option>`;
    const allOpts = ph + cols.map((c) => `<option value="${escapeHtml(c.name)}">${escapeHtml(c.name)} (${c.dtype})</option>`).join("");
    const numOpts = ph + (numCols.length ? numCols : cols).map((c) => `<option value="${escapeHtml(c.name)}">${escapeHtml(c.name)}</option>`).join("");
    ["engCol1", "engCol2", "mlLogTarget", "mlParetoCat"].forEach((id) => { if ($(id)) $(id).innerHTML = allOpts; });
    if ($("mlParetoVal")) $("mlParetoVal").innerHTML = numOpts;

    const makeChks = (cls) => numCols.map((c) => `<label class="d-inline-flex align-items-center gap-1 px-2 py-1 rounded border bg-body small" style="cursor:pointer;"><input type="checkbox" class="form-check-input m-0 ${cls}" value="${escapeHtml(c.name)}" /><span>${escapeHtml(c.name)}</span></label>`).join("") || `<span class="text-muted small">Tidak ada kolom numerik.</span>`;
    if ($("mlLogFeatBox")) $("mlLogFeatBox").innerHTML = makeChks("ml-log-chk");
    if ($("mlPcaFeatBox")) $("mlPcaFeatBox").innerHTML = makeChks("ml-pca-chk");
  }

  function updateEngFields() {
    const { $ } = window.RL;
    const op = $("engOp").value;
    $("engCol1Wrap").classList.toggle("d-none", op === "train_test");
    $("engCol2Wrap").classList.toggle("d-none", op !== "concat");
    const hints = {
      split: ["Delimiter", "-"], concat: ["Separator", " - "], text_clean: ["Mode (trim/lower/upper/title)", "trim"],
      scale_z: ["Param (tidak perlu)", ""], scale_minmax: ["Param (tidak perlu)", ""],
      bin: ["Jumlah Kuantil (2–10)", "4"], one_hot: ["Param (maks 12 kelas)", ""],
      window: ["Fungsi (cumsum/rank/pct_total)", "cumsum"], train_test: ["Train Ratio (%)", "80"],
    };
    const [lbl, def] = hints[op] || ["Param", ""];
    $("engParamLbl").textContent = lbl;
    $("engParam").value = def;
  }

  async function runEng() {
    const { $, invoke, state, withBtn, showToast } = window.RL;
    const op = $("engOp").value;
    if (op !== "train_test" && !$("engCol1").value) { showToast("Pilih kolom target terlebih dahulu.", "warning"); return; }
    await withBtn("btnRunEng", "Memproses...", async () => {
      try {
        const [meta, res] = await invoke("run_engineering_cmd", {
          req: { op, column: $("engCol1").value || null, column2: $("engCol2").value || null, param: $("engParam").value || null, new_name: $("engNewName").value || null },
        });
        state.meta = meta;
        window.RLTable.renderSidebarMeta(); window.RLMain.populateColumnSelects();
        showToast(res.message, "success");
      } catch (err) { showToast(String(err), "danger"); }
    });
  }

  async function runLogReg() {
    const { $, invoke, state, withBtn, showToast, escapeHtml } = window.RL;
    const target_col = $("mlLogTarget").value;
    const feature_cols = [...document.querySelectorAll(".ml-log-chk:checked")].map((el) => el.value);
    if (!target_col || !feature_cols.length) { showToast("Pilih target biner dan minimal 1 fitur numerik.", "warning"); return; }
    await withBtn("btnRunLogReg", "Training...", async () => {
      try {
        const [meta, res] = await invoke("run_logreg_cmd", { req: { target_col, feature_cols, train_ratio: (Number($("mlLogTrain").value) || 80) / 100 } });
        state.meta = meta; lastLog = res;
        window.RLTable.renderSidebarMeta(); window.RLMain.populateColumnSelects();
        $("btnExportLogReg").classList.remove("d-none");
        $("mlLogSummary").className = "alert alert-info py-2 px-3 small mb-2";
        $("mlLogSummary").innerHTML = `<strong>${escapeHtml(res.model_name)}:</strong> ${escapeHtml(res.summary)}`;
        $("mlLogMetrics").innerHTML = res.metrics.map(([k, v]) => `<div class="col-6 col-md-3"><div class="p-2 rounded border bg-body-tertiary"><div class="tiny-label text-muted">${escapeHtml(k)}</div><div class="fw-bold">${escapeHtml(v)}</div></div></div>`).join("");
        renderTable("mlLogTableWrap", res.headers, res.rows);
      } catch (err) { showToast(String(err), "danger"); }
    });
  }

  async function runPca() {
    const { $, invoke, state, withBtn, showToast, escapeHtml } = window.RL;
    const feature_cols = [...document.querySelectorAll(".ml-pca-chk:checked")].map((el) => el.value);
    if (feature_cols.length < 2) { showToast("Centang minimal 2 fitur numerik untuk PCA.", "warning"); return; }
    await withBtn("btnRunPca", "Computing...", async () => {
      try {
        const [meta, res] = await invoke("run_pca_cmd", { req: { feature_cols, n_components: Number($("mlPcaK").value) || 2 } });
        state.meta = meta; lastPca = res;
        window.RLTable.renderSidebarMeta(); window.RLMain.populateColumnSelects();
        $("btnExportPca").classList.remove("d-none");
        $("mlPcaSummary").innerHTML = `<div class="alert alert-success py-1 px-2 mb-2">${escapeHtml(res.summary)}</div>`;
        renderTable("mlPcaTableWrap", res.headers, res.rows);
      } catch (err) { showToast(String(err), "danger"); }
    });
  }

  async function runPareto() {
    const { $, invoke, state, activeFiltersPayload, withBtn, showToast } = window.RL;
    const category_col = $("mlParetoCat").value, value_col = $("mlParetoVal").value;
    if (!category_col || !value_col) { showToast("Pilih kolom kategori dan kolom nilai numerik.", "warning"); return; }
    await withBtn("btnRunPareto", "Menghitung...", async () => {
      try {
        const res = await invoke("run_pareto_cmd", {
          req: { category_col, value_col },
          search: state.search || null, filters: activeFiltersPayload(), filterLogic: state.filterLogic,
        });
        lastPareto = res;
        $("btnExportPareto").classList.toggle("d-none", !res.rows.length);
        renderTable("mlParetoTableWrap", res.headers, res.rows);
      } catch (err) { showToast(String(err), "danger"); }
    });
  }

  async function exportRes(res) {
    if (!res) return;
    try { const m = await window.RL.invoke("export_table_dialog", { headers: res.headers, rows: res.rows }); if (m) window.RL.showToast(m, "success"); }
    catch (err) { window.RL.showToast(String(err), "danger"); }
  }

  function bindEvents() {
    const { $ } = window.RL;
    $("engOp").addEventListener("change", updateEngFields);
    $("btnRunEng").addEventListener("click", runEng);
    $("btnRunLogReg").addEventListener("click", runLogReg);
    $("btnRunPca").addEventListener("click", runPca);
    $("btnRunPareto").addEventListener("click", runPareto);
    $("btnExportLogReg").addEventListener("click", () => exportRes(lastLog));
    $("btnExportPca").addEventListener("click", () => exportRes(lastPca));
    $("btnExportPareto").addEventListener("click", () => exportRes(lastPareto));
    updateEngFields();
  }

  return { populateHelpers, bindEvents };
})();
