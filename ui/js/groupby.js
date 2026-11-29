// GroupBy & Aggregate + 2D Pivot Table runner and CSV export.

window.RLGroupBy = (() => {
  function renderSimpleTable(container, result) {
    const { escapeHtml, fmtThousands } = window.RL;
    if (!result || !result.rows.length) {
      container.innerHTML = `<div class="text-muted small">No results.</div>`;
      return;
    }
    container.innerHTML = `
      <table class="table table-sm table-striped table-bordered small mb-0">
        <thead class="sticky-top"><tr>${result.headers.map((h) => `<th>${escapeHtml(h)}</th>`).join("")}</tr></thead>
        <tbody>${result.rows.map((r) => `<tr>${r.map((c, i) => `<td>${escapeHtml(fmtThousands(c, result.headers[i]))}</td>`).join("")}</tr>`).join("")}</tbody>
      </table>
    `;
    window.RLSortTable.attach(container.querySelector("table"));
  }

  async function runGroupBy() {
    const { $, invoke, state, activeFiltersPayload, withBtn, showToast } = window.RL;
    const g1 = $("gbCol1").value, g2 = $("gbCol2").value, aggCol = $("gbAggCol").value;
    if (!g1 || !aggCol) { showToast("Pilih Kolom 1 (Group By) dan Kolom Nilai terlebih dahulu.", "warning"); return; }
    const group_cols = g2 && g2 !== g1 ? [g1, g2] : [g1];
    await withBtn("btnRunGroupBy", "Memproses...", async () => {
      try {
        const res = await invoke("run_groupby_cmd", {
          req: { group_cols, aggs: [{ column: aggCol, func: $("gbAggFunc").value }] },
          search: state.search || null, filters: activeFiltersPayload(), filterLogic: state.filterLogic,
        });
        state.lastGroupByResult = res;
        renderSimpleTable($("gbResultWrap"), res);
        $("btnExportGroupBy").classList.remove("d-none");
      } catch (err) {
        showToast(String(err), "danger");
      }
    });
  }

  async function runPivot() {
    const { $, invoke, state, activeFiltersPayload, withBtn, showToast } = window.RL;
    const idx = $("pivIndex").value, col = $("pivCol").value, val = $("pivVal").value;
    if (!idx || !col || !val) { showToast("Pilih Baris (Index), Kolom (Pivot), dan Kolom Nilai terlebih dahulu.", "warning"); return; }
    await withBtn("btnRunPivot", "Memproses...", async () => {
      try {
        const res = await invoke("run_pivot_cmd", {
          req: { index_col: idx, pivot_col: col, value_col: val, agg_func: $("pivFunc").value },
          search: state.search || null, filters: activeFiltersPayload(), filterLogic: state.filterLogic,
        });
        state.lastPivotResult = res;
        renderSimpleTable($("pivResultWrap"), res);
        $("btnExportPivot").classList.remove("d-none");
      } catch (err) {
        showToast(String(err), "danger");
      }
    });
  }

  function bindEvents() {
    const { $, invoke, state, showToast } = window.RL;
    $("btnRunGroupBy").addEventListener("click", runGroupBy);
    $("btnRunPivot").addEventListener("click", runPivot);
    $("btnExportGroupBy").addEventListener("click", async () => {
      if (!state.lastGroupByResult) return;
      try { const msg = await invoke("export_table_dialog", { headers: state.lastGroupByResult.headers, rows: state.lastGroupByResult.rows }); if (msg) showToast(msg, "success"); } catch (e) { showToast(String(e), "danger"); }
    });
    $("btnExportPivot").addEventListener("click", async () => {
      if (!state.lastPivotResult) return;
      try { const msg = await invoke("export_table_dialog", { headers: state.lastPivotResult.headers, rows: state.lastPivotResult.rows }); if (msg) showToast(msg, "success"); } catch (e) { showToast(String(e), "danger"); }
    });
  }

  return { bindEvents };
})();
