// Chart.js Interactive Visualization Studio + Pearson Correlation Heatmap (`df.corr()`).

window.RLViz = (() => {
  function updateControls() {
    const { $ } = window.RL;
    const t = $("vizType").value;
    $("vizYWrap").classList.toggle("d-none", t === "histogram");
    $("vizAggWrap").classList.toggle("d-none", t === "histogram" || t === "scatter");
    $("vizBinsWrap").classList.toggle("d-none", t !== "histogram");
  }

  async function renderChart() {
    const { $, invoke, state, activeFiltersPayload, CHART_PALETTE, showToast } = window.RL;
    if (!state.meta) return;
    const chart_type = $("vizType").value, x_col = $("vizX").value, y_col = $("vizY").value;
    if (!x_col) { showToast("Pilih kolom Sumbu X terlebih dahulu.", "warning"); return; }
    if (chart_type === "scatter" && !y_col) { showToast("Pilih kolom Sumbu Y untuk Scatter Plot.", "warning"); return; }
    try {
      const res = await invoke("get_chart_data", {
        req: {
          chart_type, x_col,
          y_col: chart_type === "histogram" || !y_col ? null : y_col,
          agg_func: $("vizAgg").value, bins: Number($("vizBins").value) || 15, top_n: 20,
        },
        search: state.search || null, filters: activeFiltersPayload(), filterLogic: state.filterLogic,
      });

      if (state.chartInstance) state.chartInstance.destroy();
      const cb = $("scatterCorrBadge");
      if (res.correlation_r != null) { cb.textContent = `Pearson r = ${res.correlation_r.toFixed(4)}`; cb.classList.remove("d-none"); }
      else { cb.classList.add("d-none"); }

      const isDark = document.documentElement.getAttribute("data-bs-theme") === "dark";
      const gc = isDark ? "rgba(255,255,255,0.08)" : "rgba(0,0,0,0.08)", tc = isDark ? "#cbd5e1" : "#334155";
      const ctx = $("mainChartCanvas").getContext("2d");

      let cfg;
      if (res.chart_type === "scatter") {
        cfg = {
          type: "scatter",
          data: { datasets: [{ label: res.title, data: res.scatter_points, backgroundColor: "rgba(59,130,246,0.75)", pointRadius: 4 }] },
          options: { responsive: true, maintainAspectRatio: false, plugins: { title: { display: true, text: res.title, color: tc }, legend: { labels: { color: tc } } }, scales: { x: { title: { display: true, text: res.x_label, color: tc }, ticks: { color: tc }, grid: { color: gc } }, y: { title: { display: true, text: res.y_label, color: tc }, ticks: { color: tc }, grid: { color: gc } } } },
        };
      } else if (res.chart_type === "pie" || res.chart_type === "doughnut") {
        cfg = {
          type: res.chart_type,
          data: { labels: res.labels, datasets: [{ label: res.y_label, data: res.values, backgroundColor: res.labels.map((_, i) => CHART_PALETTE[i % CHART_PALETTE.length]), borderWidth: 1 }] },
          options: { responsive: true, maintainAspectRatio: false, plugins: { title: { display: true, text: res.title, color: tc }, legend: { position: "right", labels: { color: tc } } } },
        };
      } else {
        const t = res.chart_type === "histogram" ? "bar" : res.chart_type;
        cfg = {
          type: t,
          data: { labels: res.labels, datasets: [{ label: res.y_label, data: res.values, backgroundColor: t === "line" ? "rgba(59,130,246,0.2)" : "rgba(59,130,246,0.78)", borderColor: "#3b82f6", borderWidth: 2, fill: t === "line", tension: 0.25 }] },
          options: { responsive: true, maintainAspectRatio: false, plugins: { title: { display: true, text: res.title, color: tc }, legend: { labels: { color: tc } } }, scales: { x: { title: { display: true, text: res.x_label, color: tc }, ticks: { color: tc }, grid: { color: gc } }, y: { title: { display: true, text: res.y_label, color: tc }, ticks: { color: tc }, grid: { color: gc }, beginAtZero: true } } },
        };
      }
      state.chartInstance = new Chart(ctx, cfg);
    } catch (err) {
      showToast(String(err), "danger");
    }
  }

  async function loadCorrelation() {
    const { $, invoke, state, activeFiltersPayload, escapeHtml, showToast } = window.RL;
    if (!state.meta) return;
    try {
      const corr = await invoke("get_correlation", {
        search: state.search || null, filters: activeFiltersPayload(), filterLogic: state.filterLogic,
      });
      if (corr.columns.length < 2) {
        $("corrMatrixWrap").innerHTML = `<div class="text-muted small">Need at least 2 numeric columns for correlation matrix.</div>`;
        return;
      }
      const head = corr.columns.map((c) => `<th class="small">${escapeHtml(c)}</th>`).join("");
      const body = corr.columns.map((rn, i) => `<tr><th class="small">${escapeHtml(rn)}</th>${corr.matrix[i].map((v) => {
        if (v == null) return `<td class="corr-cell text-muted">—</td>`;
        const a = (Math.min(1, Math.abs(v)) * 0.72).toFixed(2);
        return `<td class="corr-cell" style="background:${v >= 0 ? `rgba(16,185,129,${a})` : `rgba(239,68,68,${a})`};">${v.toFixed(2)}</td>`;
      }).join("")}</tr>`).join("");
      $("corrMatrixWrap").innerHTML = `<table class="table table-sm table-bordered mb-0"><thead><tr><th></th>${head}</tr></thead><tbody>${body}</tbody></table>`;
    } catch (err) {
      showToast(String(err), "danger");
    }
  }

  function bindEvents() {
    const { $, state, withBtn } = window.RL;
    $("vizType").addEventListener("change", updateControls);
    $("btnRenderChart").addEventListener("click", () => withBtn("btnRenderChart", "Memproses...", renderChart));
    $("btnRefreshCorr").addEventListener("click", () => withBtn("btnRefreshCorr", "", loadCorrelation));
    $("btnDownloadChart").addEventListener("click", () => {
      if (!state.chartInstance) return;
      const a = document.createElement("a");
      a.href = $("mainChartCanvas").toDataURL("image/png");
      a.download = "rustlab-chart.png";
      a.click();
    });
  }

  return { updateControls, renderChart, loadCorrelation, bindEvents };
})();
