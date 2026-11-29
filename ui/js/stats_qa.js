// Logic for Stats & QA tab: Inferential Statistics (t-test, ANOVA, Linear Regression),
// Anomaly / Outlier Detection (IQR & Z-Score), and Duplicate Detection.

window.RLStatsQA = (() => {
  let lastStats = null, lastAnomaly = null, lastDup = null;

  function renderTable(wrapId, headers, rows) {
    const { $, escapeHtml, fmtThousands } = window.RL;
    if (!rows.length) {
      $(wrapId).innerHTML = `<div class="text-muted small py-2">Tidak ada baris yang perlu ditampilkan.</div>`;
      return;
    }
    const ths = headers.map((h) => `<th>${escapeHtml(h)}</th>`).join("");
    const trs = rows.map((r) => `<tr>${r.map((c, i) => `<td>${escapeHtml(fmtThousands(c, headers[i]))}</td>`).join("")}</tr>`).join("");
    $(wrapId).innerHTML = `<table class="table table-sm table-striped table-bordered mb-0 small"><thead class="sticky-top"><tr>${ths}</tr></thead><tbody>${trs}</tbody></table>`;
    window.RLSortTable.attach($(wrapId).querySelector("table"));
  }

  function populateMultiX() {
    const { $, state, escapeHtml } = window.RL;
    const box = $("stMultiXBox");
    if (!box || !state.meta) return;
    const nums = state.meta.columns.filter((c) => c.dtype === "Integer" || c.dtype === "Float");
    box.innerHTML = nums.map((c) => `<label class="d-inline-flex align-items-center gap-1 px-2 py-1 rounded border bg-body small" style="cursor:pointer;"><input type="checkbox" class="form-check-input m-0 st-x-chk" value="${escapeHtml(c.name)}" /><span>${escapeHtml(c.name)}</span></label>`).join("");
  }

  async function runStats() {
    const { $, invoke, state, activeFiltersPayload, withBtn, showToast, escapeHtml } = window.RL;
    const test_type = $("stType").value, value_col = $("stValCol").value, group_col = $("stGrpCol").value;
    const x_cols = [...document.querySelectorAll(".st-x-chk:checked")].map((el) => el.value);
    if (!value_col) { showToast("Pilih variabel target numerik (Y) terlebih dahulu.", "warning"); return; }
    if (test_type === "multi_reg" && !x_cols.length) { showToast("Centang minimal 1 prediktor (X) untuk Regresi Berganda.", "warning"); return; }
    if (!["normality", "multi_reg"].includes(test_type) && !group_col) { showToast("Pilih variabel kelompok/X terlebih dahulu.", "warning"); return; }
    await withBtn("btnRunStats", "Menghitung...", async () => {
      try {
        const res = await invoke("run_stats_cmd", {
          req: { test_type, value_col, group_col: group_col || null, x_cols, group_a: null, group_b: null },
          search: state.search || null, filters: activeFiltersPayload(), filterLogic: state.filterLogic,
        });
        lastStats = res;
        $("btnExportStats").classList.remove("d-none");
        const box = $("stSummaryBox");
        box.className = `alert py-2 px-3 small mb-3 ${res.significant ? "alert-success" : "alert-secondary"}`;
        box.innerHTML = `<strong>${escapeHtml(res.test_name)}:</strong> ${escapeHtml(res.summary)}`;
        $("stMetricsRow").innerHTML = res.metrics.map((m) => `
          <div class="col-6 col-md-3"><div class="p-2 rounded border bg-body-tertiary">
            <div class="tiny-label text-muted">${escapeHtml(m.label)}</div>
            <div class="fw-bold">${escapeHtml(m.value)}</div>
          </div></div>
        `).join("");
        renderTable("stTableWrap", res.headers, res.rows);
      } catch (err) { showToast(String(err), "danger"); }
    });
  }

  async function runAnomaly() {
    const { $, invoke, state, activeFiltersPayload, withBtn, showToast, fmtThousands } = window.RL;
    const column = $("anCol").value;
    if (!column) { showToast("Pilih kolom numerik terlebih dahulu.", "warning"); return; }
    const [method, thStr] = $("anMethod").value.split(":");
    await withBtn("btnRunAnomaly", "Memeriksa...", async () => {
      try {
        const res = await invoke("detect_anomalies_cmd", {
          req: { column, method, threshold: Number(thStr) },
          search: state.search || null, filters: activeFiltersPayload(), filterLogic: state.filterLogic,
        });
        lastAnomaly = res;
        $("btnExportAnomaly").classList.toggle("d-none", res.rows.length === 0);
        const cls = res.outlier_count > 0 ? "alert-warning" : "alert-success";
        $("anSummaryBox").innerHTML = `<div class="alert ${cls} py-2 px-3 mb-2">
          <strong>${res.outlier_count.toLocaleString("en-US")} anomali</strong> (${res.outlier_pct.toFixed(2)}%) dari ${res.total_checked.toLocaleString("en-US")} nilai — metode <strong>${res.method}</strong>.<br>
          <span class="text-muted">Rentang normal: [${fmtThousands(res.lower_bound.toFixed(2))} .. ${fmtThousands(res.upper_bound.toFixed(2))}] • Mean: ${fmtThousands(res.mean.toFixed(2))}</span>
        </div>`;
        renderTable("anTableWrap", res.headers, res.rows);
      } catch (err) { showToast(String(err), "danger"); }
    });
  }

  async function runDuplicates() {
    const { $, invoke, state, activeFiltersPayload, withBtn, showToast } = window.RL;
    const picked = $("dupCol").value;
    const columns = picked && picked !== "__ALL__" ? [picked] : [];
    await withBtn("btnRunDup", "Memeriksa...", async () => {
      try {
        const res = await invoke("detect_duplicates_cmd", {
          req: { columns },
          search: state.search || null, filters: activeFiltersPayload(), filterLogic: state.filterLogic,
        });
        lastDup = res;
        $("btnExportDup").classList.toggle("d-none", res.rows.length === 0);
        $("btnRemoveDupQuick").classList.toggle("d-none", res.redundant_rows === 0 || columns.length > 0);
        const cls = res.redundant_rows > 0 ? "alert-warning" : "alert-success";
        $("dupSummaryBox").innerHTML = `<div class="alert ${cls} py-2 px-3 mb-2">
          <strong>${res.redundant_rows.toLocaleString("en-US")} baris duplikat</strong> (${res.duplicate_pct.toFixed(2)}%) dalam ${res.duplicate_groups.toLocaleString("en-US")} grup — cakupan: <strong>${res.checked_scope}</strong>.
        </div>`;
        renderTable("dupTableWrap", res.headers, res.rows);
      } catch (err) { showToast(String(err), "danger"); }
    });
  }

  async function exportRes(res) {
    if (!res) return;
    try {
      const msg = await window.RL.invoke("export_table_dialog", { headers: res.headers, rows: res.rows });
      if (msg) window.RL.showToast(msg, "success");
    } catch (err) { window.RL.showToast(String(err), "danger"); }
  }

  function bindEvents() {
    const { $ } = window.RL;
    $("stType").addEventListener("change", (e) => {
      const t = e.target.value;
      $("stMultiXWrap").classList.toggle("d-none", t !== "multi_reg");
      $("stGrpWrap").classList.toggle("d-none", t === "normality" || t === "multi_reg");
      $("stGrpLabel").textContent = t === "regression" ? "Variabel Prediktor Numerik (X)" : "Variabel Kelompok (Kategori)";
    });
    $("btnRunStats").addEventListener("click", runStats);
    $("btnRunAnomaly").addEventListener("click", runAnomaly);
    $("btnRunDup").addEventListener("click", runDuplicates);
    $("btnExportStats").addEventListener("click", () => exportRes(lastStats));
    $("btnExportAnomaly").addEventListener("click", () => exportRes(lastAnomaly));
    $("btnExportDup").addEventListener("click", () => exportRes(lastDup));
    $("btnRemoveDupQuick").addEventListener("click", async () => {
      await window.RLTransform.dropDuplicatesNow();
      await runDuplicates();
    });
  }

  return { bindEvents, populateMultiX };
})();
