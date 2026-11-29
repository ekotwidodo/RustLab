// Shared application state, Tauri IPC helpers, loading/busy indicators, and formatters.
// NOTE: All methods reference `RL` directly (never `this`) so destructuring works safely.

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

// Low-GPU/CPU Chart.js defaults: no heavy animations and cap HiDPI texture at 2x
if (window.Chart) {
  Chart.defaults.animation = false;
  Chart.defaults.devicePixelRatio = Math.min(window.devicePixelRatio || 1, 2);
}

const RL = {
  invoke,
  listen,
  $: (id) => document.getElementById(id),
  CHART_PALETTE: [
    "#3b82f6", "#10b981", "#f59e0b", "#ef4444", "#8b5cf6",
    "#06b6d4", "#ec4899", "#84cc16", "#f97316", "#6366f1",
    "#14b8a6", "#eab308", "#e11d48", "#a855f7", "#0ea5e9",
  ],
  state: {
    projectPath: null,
    projectName: null,
    sampleName: null,
    viewMode: null,
    meta: null,
    graph: null,
    map: null,
    textDoc: null,
    imageDoc: null,
    imgZoom: 1,
    activeTab: "explorer",
    search: "",
    filters: [],
    filterLogic: "AND",
    sortCol: null,
    sortDir: "asc",
    page: 1,
    pageSize: 50,
    chartInstance: null,
    ctChartInstance: null,
    ctRowCols: [],
    ctColCols: [],
    ctValueCol: null,
    lastCrosstabResult: null,
    lastGroupByResult: null,
    lastPivotResult: null,
  },
  busyDepth: 0,

  escapeHtml(str) {
    return String(str ?? "")
      .replace(/&/g, "&amp;").replace(/</g, "&lt;")
      .replace(/>/g, "&gt;").replace(/"/g, "&quot;");
  },

  fmtNum(v, decimals = 2) {
    if (v === null || v === undefined || Number.isNaN(v)) return "—";
    return Number(v).toLocaleString("en-US", { maximumFractionDigits: decimals });
  },

  /// Format numeric strings with thousand separators (e.g. 123456.78 -> 123,456.78).
  /// Leaves percentages, non-numeric strings, and ID/year columns untouched.
  fmtThousands(val, colName = "") {
    if (val === null || val === undefined || val === "") return "";
    const s = String(val).trim();
    if (s.endsWith("%")) return s;
    if (colName && /(^id$|_id$|year|tahun|kode|zip|phone|telp|nik|nip)/i.test(colName)) return s;
    if (!/^-?\d+(?:\.\d+)?$/.test(s)) return s;
    const [intPart, decPart] = s.split(".");
    const formattedInt = intPart.replace(/\B(?=(\d{3})+(?!\d))/g, ",");
    return decPart !== undefined ? `${formattedInt}.${decPart}` : formattedInt;
  },

  fmtBytes(bytes) {
    if (!bytes) return "";
    if (bytes >= 1073741824) return `${(bytes / 1073741824).toFixed(2)} GB`;
    if (bytes >= 1048576) return `${(bytes / 1048576).toFixed(1)} MB`;
    if (bytes >= 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${bytes} B`;
  },

  getSelectedMaxRows() {
    const val = document.getElementById("loadLimitSelect").value;
    return val === "auto" ? null : Number(val);
  },

  activeFiltersPayload() {
    return RL.state.filters
      .filter((f) => f.column && (f.operator === "is_null" || f.operator === "is_not_null" || f.value !== ""))
      .map((f) => ({ column: f.column, operator: f.operator, value: f.value, value2: f.value2 || null }));
  },

  showToast(msg, type = "primary") {
    const el = RL.$("appToast");
    if (!el) return;
    el.className = `toast align-items-center text-bg-${type} border-0`;
    RL.$("appToastBody").textContent = msg;
    bootstrap.Toast.getOrCreateInstance(el, { delay: 3200 }).show();
  },

  showLoading(stage = "Loading...", message = "Working in background...", allowCancel = true) {
    RL.$("loadingStage").textContent = stage;
    RL.$("loadingMessage").textContent = message;
    RL.$("loadingBar").style.width = allowCancel ? "8%" : "100%";
    RL.$("loadingRows").textContent = allowCancel ? "0 rows" : "";
    RL.$("loadingPercent").textContent = allowCancel ? "0%" : "";
    RL.$("btnCancelLoad").classList.toggle("d-none", !allowCancel);
    RL.$("loadingOverlay").classList.remove("d-none");
  },

  hideLoading() {
    RL.$("loadingOverlay").classList.add("d-none");
  },

  startBusy(label = "Loading...") {
    RL.busyDepth++;
    RL.$("topBusyBar").classList.remove("d-none");
    const ind = RL.$("tabBusyIndicator");
    if (ind) {
      RL.$("tabBusyText").textContent = label;
      ind.classList.remove("d-none");
      ind.classList.add("d-flex");
    }
  },

  endBusy() {
    RL.busyDepth = Math.max(0, RL.busyDepth - 1);
    if (RL.busyDepth === 0) {
      RL.$("topBusyBar").classList.add("d-none");
      const ind = RL.$("tabBusyIndicator");
      if (ind) { ind.classList.add("d-none"); ind.classList.remove("d-flex"); }
    }
  },

  async withBusy(label, fn) {
    RL.startBusy(label);
    try { return await fn(); } finally { RL.endBusy(); }
  },

  /// Show inline spinner on an action button + top busy bar while async work runs.
  async withBtn(btnId, label, fn) {
    const btn = RL.$(btnId);
    const origHtml = btn ? btn.innerHTML : null;
    if (btn) {
      btn.disabled = true;
      btn.innerHTML = `<span class="spinner-border spinner-border-sm" role="status"></span> ${label}`;
    }
    RL.startBusy(label);
    try { return await fn(); } finally {
      RL.endBusy();
      if (btn) { btn.disabled = false; btn.innerHTML = origHtml; }
    }
  },
};

window.RL = RL;
