// Drag & Drop Multi-Variable Cross-Tab Studio + live Stacked/Grouped Bar Chart.
// Starts empty by default (no heavy auto-run on tab switch); supports 100s of variables via search.

window.RLCrosstab = (() => {
  function init() {
    const { $, state } = window.RL;
    if (!state.meta) return;
    state.ctRowCols = [];
    state.ctColCols = [];
    state.ctValueCol = null;
    state.lastCrosstabResult = null;
    $("ctAgg").value = "count";
    $("ctDisplay").value = "value";
    if ($("ctVarSearch")) $("ctVarSearch").value = "";
    $("ctTableWrap").innerHTML = `<div class="text-muted small p-3">Seret variabel ke zona <strong>Rows</strong> / <strong>Columns</strong> / <strong>Value</strong>, lalu klik <strong>Hitung</strong>.</div>`;
    $("ctStatsBadge").innerHTML = "";
    $("btnCtExport").classList.add("d-none");
    if (state.ctChartInstance) { state.ctChartInstance.destroy(); state.ctChartInstance = null; }
    renderPalette("");
    renderShelves();
  }

  function renderPalette(query = "") {
    const { $, state, escapeHtml } = window.RL;
    if (!state.meta) return;
    const q = query.trim().toLowerCase();
    const matched = q ? state.meta.columns.filter((c) => c.name.toLowerCase().includes(q)) : state.meta.columns;
    if ($("ctVarCount")) $("ctVarCount").textContent = `${matched.length}/${state.meta.columns.length}`;
    const shown = matched.slice(0, 120);
    $("ctVarPalette").innerHTML = shown.map((c) => `
      <div class="ct-var-chip" data-col="${escapeHtml(c.name)}" title="Seret ke Rows / Columns / Value">
        <span>${escapeHtml(c.name)}</span>
        <span class="dtype-badge dtype-${c.dtype}">${c.dtype}</span>
      </div>
    `).join("") + (matched.length > 120 ? `<div class="w-100 small text-muted mt-1">Menampilkan 120 dari ${matched.length} variabel — gunakan kotak pencarian di atas untuk menyaring.</div>` : "");
  }

  function addVar(zone, col) {
    const { $, state } = window.RL;
    if (!col) return;
    if (zone === "rows" && !state.ctRowCols.includes(col)) state.ctRowCols.push(col);
    else if (zone === "cols" && !state.ctColCols.includes(col)) state.ctColCols.push(col);
    else if (zone === "val") {
      state.ctValueCol = col;
      if ($("ctAgg").value === "count") $("ctAgg").value = "sum";
    }
    renderShelves();
  }

  function renderShelves() {
    const { $, state, escapeHtml } = window.RL;
    const draw = (el, items, zone) => {
      const box = el.querySelector(".ct-zone-chips");
      if (!items.length) { box.innerHTML = `<span class="text-muted small fst-italic">Drop variabel di sini...</span>`; return; }
      box.innerHTML = items.map((n, i) => `<span class="ct-shelf-chip"><span>${escapeHtml(n)}</span><button type="button" data-zone="${zone}" data-idx="${i}">&times;</button></span>`).join("");
      box.querySelectorAll("button").forEach((btn) => {
        btn.addEventListener("click", () => {
          const z = btn.dataset.zone, i = Number(btn.dataset.idx);
          if (z === "rows") state.ctRowCols.splice(i, 1);
          else if (z === "cols") state.ctColCols.splice(i, 1);
          else { state.ctValueCol = null; $("ctAgg").value = "count"; }
          renderShelves();
        });
      });
    };
    draw($("ctZoneRows"), state.ctRowCols, "rows");
    draw($("ctZoneCols"), state.ctColCols, "cols");
    draw($("ctZoneVal"), state.ctValueCol ? [state.ctValueCol] : [], "val");
  }

  async function runLive() {
    const { $, invoke, state, activeFiltersPayload, withBtn, showToast } = window.RL;
    if (!state.meta) return;
    if (!state.ctRowCols.length && !state.ctColCols.length) {
      showToast("Pilih atau drag minimal 1 variabel ke Rows atau Columns terlebih dahulu.", "warning");
      return;
    }
    await withBtn("btnCtRun", "Menghitung...", async () => {
      try {
        const res = await invoke("run_crosstab_cmd", {
          req: { row_cols: state.ctRowCols, col_cols: state.ctColCols, value_col: state.ctValueCol, weight_col: $("ctWeight")?.value || null, agg_func: $("ctAgg").value, display_mode: $("ctDisplay").value },
          search: state.search || null, filters: activeFiltersPayload(), filterLogic: state.filterLogic,
        });
        state.lastCrosstabResult = res;
        renderOutput(res);
      } catch (err) {
        showToast(String(err), "danger");
      }
    });
  }

  function renderOutput(res) {
    const { $, state, escapeHtml, fmtThousands, CHART_PALETTE } = window.RL;
    $("btnCtExport").classList.remove("d-none");
    const heat = $("ctHeatmap").checked, maxV = res.max_cell_value || 1;
    const dims = state.ctRowCols.length + state.ctColCols.length;
    const dimBadge = `<span class="badge text-bg-primary me-1">${dims}-Arah (${state.ctRowCols.length}R × ${state.ctColCols.length}C)</span>`;
    $("ctStatsBadge").innerHTML = dimBadge + (res.chi_square != null
      ? `<span class="badge text-bg-info me-1">&chi;&sup2;=${res.chi_square.toFixed(2)} (df=${res.degrees_of_freedom})</span><span class="badge text-bg-secondary">V=${res.cramers_v.toFixed(3)}</span>`
      : `<span class="badge text-bg-secondary">${res.row_keys.length} × ${res.col_headers.length}</span>`);

    const head = `<tr>${res.row_headers.map((h) => `<th class="bg-body-tertiary">${escapeHtml(h)}</th>`).join("")}${res.col_headers.map((h) => `<th class="text-end bg-body-tertiary">${escapeHtml(h)}</th>`).join("")}<th class="text-end ct-total-cell">Total</th></tr>`;
    const body = res.row_keys.map((rk, ri) => `<tr>${rk.map((k) => `<td class="fw-medium">${escapeHtml(k)}</td>`).join("")}${res.cells[ri].map((val, ci) => {
      const num = res.numeric_cells[ri][ci] || 0;
      const st = heat && num > 0 ? `style="background:rgba(59,130,246,${Math.min(0.45, (Math.abs(num) / maxV) * 0.42).toFixed(2)});"` : "";
      return `<td class="num-cell" ${st}>${escapeHtml(fmtThousands(val))}</td>`;
    }).join("")}<td class="num-cell ct-total-cell">${escapeHtml(fmtThousands(res.row_totals[ri]))}</td></tr>`).join("");
    const tot = `<tr class="pinned-total"><td colspan="${res.row_headers.length}" class="ct-total-cell">Total</td>${res.col_totals.map((t) => `<td class="num-cell ct-total-cell">${escapeHtml(fmtThousands(t))}</td>`).join("")}<td class="num-cell ct-total-cell">${escapeHtml(fmtThousands(res.grand_total))}</td></tr>`;
    $("ctTableWrap").innerHTML = `<table class="table table-sm table-bordered mb-0 small"><thead class="sticky-top">${head}</thead><tbody>${body}${tot}</tbody></table>`;
    window.RLSortTable.attach($("ctTableWrap").querySelector("table"));

    if (state.ctChartInstance) state.ctChartInstance.destroy();
    const stacked = $("ctChartMode").value === "stacked";
    const isDark = document.documentElement.getAttribute("data-bs-theme") === "dark";
    const tc = isDark ? "#cbd5e1" : "#334155", gc = isDark ? "rgba(255,255,255,0.08)" : "rgba(0,0,0,0.08)";
    state.ctChartInstance = new Chart($("ctChartCanvas").getContext("2d"), {
      type: "bar",
      data: { labels: res.chart_labels, datasets: res.chart_series.map((s, i) => ({ label: s.label, data: s.data, backgroundColor: CHART_PALETTE[i % CHART_PALETTE.length], borderRadius: 3 })) },
      options: { responsive: true, maintainAspectRatio: false, plugins: { legend: { position: "top", labels: { color: tc } } }, scales: { x: { stacked, ticks: { color: tc }, grid: { color: gc } }, y: { stacked, ticks: { color: tc }, grid: { color: gc }, beginAtZero: true } } },
    });
  }

  function bindEvents() {
    const { $, invoke, state, showToast } = window.RL;
    $("ctVarSearch").addEventListener("input", (e) => renderPalette(e.target.value));
    $("btnCtRun").addEventListener("click", runLive);
    $("ctChartMode").addEventListener("change", () => state.lastCrosstabResult && renderOutput(state.lastCrosstabResult));
    $("ctHeatmap").addEventListener("change", () => state.lastCrosstabResult && renderOutput(state.lastCrosstabResult));
    $("btnCtClear").addEventListener("click", init);
    $("btnCtExport").addEventListener("click", async () => {
      const r = state.lastCrosstabResult; if (!r) return;
      const headers = [...r.row_headers, ...r.col_headers, "Total"];
      const rows = r.row_keys.map((rk, i) => [...rk, ...r.cells[i], r.row_totals[i]]);
      rows.push(["Total", ...Array(Math.max(0, r.row_headers.length - 1)).fill(""), ...r.col_totals, r.grand_total]);
      try { const msg = await invoke("export_table_dialog", { headers, rows }); if (msg) showToast(msg, "success"); } catch (err) { showToast(String(err), "danger"); }
    });
  }

  return { init, addVar, renderPalette, renderShelves, runLive, bindEvents };
})();
