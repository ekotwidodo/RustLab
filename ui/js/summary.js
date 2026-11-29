// Summary & Stats tab (`df.info()` / `df.describe()` + Top Frequency cards).

window.RLSummary = (() => {
  let lastSummary = null;

  async function load() {
    const { $, invoke, state, activeFiltersPayload, escapeHtml, fmtNum, showToast } = window.RL;
    if (!state.meta) return;
    try {
      const sum = await invoke("get_summary", {
        search: state.search || null,
        filters: activeFiltersPayload(),
        filterLogic: state.filterLogic,
      });
      lastSummary = sum;
      $("btnExportSummary").classList.remove("d-none");

      $("summaryKpis").innerHTML = [
        { label: "Total Rows", value: sum.row_count.toLocaleString(), cls: "text-primary" },
        { label: "Columns", value: `${sum.col_count} (${sum.numeric_cols} num)`, cls: "text-success" },
        { label: "Missing Cells", value: sum.total_nulls.toLocaleString(), cls: sum.total_nulls > 0 ? "text-warning" : "text-success" },
        { label: "Duplicate Rows", value: sum.duplicate_rows.toLocaleString(), cls: sum.duplicate_rows > 0 ? "text-danger" : "text-success" },
      ].map((k) => `<div class="col-6 col-md-3"><div class="kpi-card border"><div class="tiny-label text-uppercase text-muted">${k.label}</div><div class="kpi-value ${k.cls} mt-1">${k.value}</div></div></div>`).join("");

      $("describeTable").querySelector("tbody").innerHTML = sum.columns.map((c) => `
        <tr>
          <td class="fw-semibold">${escapeHtml(c.name)}</td>
          <td><span class="dtype-badge dtype-${c.dtype}">${c.dtype}</span></td>
          <td class="num-cell">${c.count.toLocaleString()}</td>
          <td class="num-cell">${c.null_count} (${c.null_pct.toFixed(1)}%)</td>
          <td class="num-cell">${c.unique_count.toLocaleString()}</td>
          <td class="num-cell">${fmtNum(c.mean)}</td>
          <td class="num-cell">${fmtNum(c.std)}</td>
          <td class="num-cell">${fmtNum(c.min)}</td>
          <td class="num-cell">${fmtNum(c.q25)}</td>
          <td class="num-cell">${fmtNum(c.median)}</td>
          <td class="num-cell">${fmtNum(c.q75)}</td>
          <td class="num-cell">${fmtNum(c.max)}</td>
          <td class="num-cell">${fmtNum(c.sum)}</td>
          <td class="num-cell">${fmtNum(c.skewness, 3)}</td>
        </tr>
      `).join("");
      window.RLSortTable.attach($("describeTable"));

      $("columnProfilesGrid").innerHTML = sum.columns.map((c) => {
        const bars = c.top_values.slice(0, 5).map((tv) => `
          <div class="mb-1">
            <div class="d-flex justify-content-between small"><span class="text-truncate" style="max-width:68%;" title="${escapeHtml(tv.value)}">${escapeHtml(tv.value)}</span><span class="text-muted">${tv.count} (${tv.pct.toFixed(1)}%)</span></div>
            <div class="progress" style="height:5px;"><div class="progress-bar" style="width:${Math.max(2, tv.pct)}%"></div></div>
          </div>
        `).join("");
        return `<div class="col-12 col-md-6 col-xl-4"><div class="card h-100"><div class="card-body p-3">
          <div class="d-flex justify-content-between align-items-center mb-2"><span class="fw-semibold text-truncate">${escapeHtml(c.name)}</span><span class="dtype-badge dtype-${c.dtype}">${c.dtype}</span></div>
          <div class="text-muted small mb-2">${c.unique_count.toLocaleString()} unique • ${c.null_count} nulls</div>
          ${bars || `<div class="text-muted small">No values</div>`}
        </div></div></div>`;
      }).join("");
    } catch (err) {
      showToast(String(err), "danger");
    }
  }

  async function exportSummary() {
    if (!lastSummary) return;
    const { invoke, fmtNum, showToast } = window.RL;
    const headers = ["Column", "Type", "Count", "Nulls", "Unique", "Mean", "Std", "Min", "25%", "Median", "75%", "Max", "Sum", "Skew"];
    const rows = lastSummary.columns.map((c) => [
      c.name, c.dtype, String(c.count), String(c.null_count), String(c.unique_count),
      fmtNum(c.mean), fmtNum(c.std), fmtNum(c.min), fmtNum(c.q25), fmtNum(c.median), fmtNum(c.q75), fmtNum(c.max), fmtNum(c.sum), fmtNum(c.skewness, 3),
    ]);
    try { const msg = await invoke("export_table_dialog", { headers, rows }); if (msg) showToast(msg, "success"); }
    catch (err) { showToast(String(err), "danger"); }
  }

  return { load, exportSummary };
})();
