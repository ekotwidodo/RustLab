// Controller for SQL & Labs tab: Local SQL Query Console, Time-Series Resampling, and K-Means Clustering.

window.RLSqlLabs = (() => {
  let lastSql = null, lastTs = null, lastKm = null;

  function renderTable(wrapId, res) {
    const { $, escapeHtml, fmtThousands } = window.RL;
    if (!res.rows.length) {
      $(wrapId).innerHTML = `<div class="text-muted small py-2">Tidak ada baris hasil.</div>`;
      return;
    }
    const ths = res.headers.map((h) => `<th>${escapeHtml(h)}</th>`).join("");
    const trs = res.rows.map((r) => `<tr>${r.map((c, i) => `<td>${escapeHtml(fmtThousands(c, res.headers[i]))}</td>`).join("")}</tr>`).join("");
    $(wrapId).innerHTML = `<table class="table table-sm table-striped table-bordered mb-0 small"><thead class="sticky-top"><tr>${ths}</tr></thead><tbody>${trs}</tbody></table>`;
    window.RLSortTable.attach($(wrapId).querySelector("table"));
  }

  function populateHelpers() {
    const { $, state, escapeHtml } = window.RL;
    if (!state.meta) return;
    const cols = state.meta.columns;
    const numCols = cols.filter((c) => c.dtype === "Integer" || c.dtype === "Float");
    const catCols = cols.filter((c) => c.dtype === "Text" || c.dtype === "Date");

    const kmBox = $("kmColList");
    if (kmBox) {
      kmBox.innerHTML = numCols.map((c) => `
        <label class="d-inline-flex align-items-center gap-1 px-2 py-1 rounded border bg-body small" style="cursor:pointer;">
          <input type="checkbox" class="form-check-input m-0 km-col-chk" value="${escapeHtml(c.name)}" />
          <span>${escapeHtml(c.name)}</span>
        </label>
      `).join("") || `<span class="text-muted small">Tidak ada kolom numerik.</span>`;
    }

    const chips = $("sqlExampleChips");
    if (chips) {
      const c1 = catCols[0]?.name || cols[0]?.name || "col1";
      const n1 = numCols[0]?.name || cols[0]?.name || "col2";
      const examples = [
        { label: "Top 25 Baris", q: "SELECT * FROM data LIMIT 25" },
        { label: `Ringkas per ${c1}`, q: `SELECT ${c1}, COUNT(*) AS n, SUM(${n1}) AS total FROM data GROUP BY ${c1} ORDER BY total DESC LIMIT 20` },
        { label: `Rata-rata ${n1}`, q: `SELECT ${c1}, AVG(${n1}) AS rata_rata, MAX(${n1}) AS maks FROM data GROUP BY ${c1} ORDER BY rata_rata DESC` },
      ];
      chips.innerHTML = examples.map((ex) => `<button type="button" class="btn btn-outline-secondary btn-sm py-0 px-2 sql-ex-btn" data-q="${escapeHtml(ex.q)}" style="font-size:0.75rem;">${escapeHtml(ex.label)}</button>`).join("");
      chips.querySelectorAll(".sql-ex-btn").forEach((b) => b.addEventListener("click", () => { $("sqlInput").value = b.dataset.q; }));
    }
  }

  async function runSql() {
    const { $, invoke, withBtn, showToast } = window.RL;
    const query = $("sqlInput").value.trim();
    if (!query) { showToast("Ketik query SQL terlebih dahulu.", "warning"); return; }
    await withBtn("btnRunSql", "Menjalankan...", async () => {
      try {
        const res = await invoke("run_sql_cmd", { query });
        lastSql = res;
        $("btnExportSql").classList.toggle("d-none", res.rows.length === 0);
        $("sqlInfoBar").textContent = `Menampilkan ${res.row_count.toLocaleString("en-US")} baris × ${res.headers.length} kolom.`;
        renderTable("sqlResultWrap", res);
      } catch (err) { showToast(String(err), "danger"); }
    });
  }

  async function runTs() {
    const { $, invoke, state, activeFiltersPayload, withBtn, showToast } = window.RL;
    const date_col = $("tsDateCol").value, value_col = $("tsValCol").value;
    if (!date_col || !value_col) { showToast("Pilih kolom tanggal dan kolom nilai numerik terlebih dahulu.", "warning"); return; }
    await withBtn("btnRunTs", "Menghitung...", async () => {
      try {
        const res = await invoke("run_timeseries_cmd", {
          req: { date_col, value_col, freq: $("tsFreq").value, agg: $("tsAgg").value, ma_window: Number($("tsMa").value) || 3 },
          search: state.search || null, filters: activeFiltersPayload(), filterLogic: state.filterLogic,
        });
        lastTs = res;
        $("btnExportTs").classList.toggle("d-none", res.rows.length === 0);
        renderTable("tsResultWrap", res);
      } catch (err) { showToast(String(err), "danger"); }
    });
  }

  async function runKm() {
    const { $, invoke, state, withBtn, showToast } = window.RL;
    const columns = [...document.querySelectorAll(".km-col-chk:checked")].map((el) => el.value);
    if (!columns.length) { showToast("Centang minimal 1 kolom numerik untuk K-Means.", "warning"); return; }
    await withBtn("btnRunKm", "Clustering...", async () => {
      try {
        const [meta, summary] = await invoke("run_kmeans_cmd", {
          req: { columns, k: Number($("kmK").value) || 3, col_name: $("kmOutCol").value.trim() || "cluster_id" },
        });
        state.meta = meta;
        lastKm = summary;
        $("btnExportKm").classList.remove("d-none");
        window.RLTable.renderSidebarMeta();
        window.RLMain.populateColumnSelects();
        renderTable("kmResultWrap", summary);
        showToast(`K-Means selesai! Kolom '${$("kmOutCol").value.trim() || "cluster_id"}' ditambahkan ke dataset.`, "success");
      } catch (err) { showToast(String(err), "danger"); }
    });
  }

  async function exportTbl(res) {
    if (!res) return;
    try { const m = await window.RL.invoke("export_table_dialog", { headers: res.headers, rows: res.rows }); if (m) window.RL.showToast(m, "success"); }
    catch (err) { window.RL.showToast(String(err), "danger"); }
  }

  function bindEvents() {
    const { $ } = window.RL;
    $("btnRunSql").addEventListener("click", runSql);
    $("btnRunTs").addEventListener("click", runTs);
    $("btnRunKm").addEventListener("click", runKm);
    $("btnExportSql").addEventListener("click", () => exportTbl(lastSql));
    $("btnExportTs").addEventListener("click", () => exportTbl(lastTs));
    $("btnExportKm").addEventListener("click", () => exportTbl(lastKm));
  }

  return { populateHelpers, bindEvents };
})();
