// User customization & editor settings persisted offline in localStorage.

window.RLSettings = (() => {
  const KEY = "rustlab_settings_v1";
  const DEFAULTS = {
    lang: "en",
    theme: "light",
    accent: "#2563eb",
    font: "segoe",
    fontSize: "14.5px",
    density: "comfortable",
    pageSize: 50,
  };

  const FONT_STACKS = {
    segoe: '"Segoe UI", -apple-system, BlinkMacSystemFont, Roboto, sans-serif',
    calibri: 'Calibri, "Helvetica Neue", Helvetica, Arial, sans-serif',
    arial: 'Arial, "Liberation Sans", sans-serif',
    verdana: 'Verdana, Geneva, sans-serif',
    tahoma: 'Tahoma, "DejaVu Sans", sans-serif',
    trebuchet: '"Trebuchet MS", "Lucida Sans", sans-serif',
    consolas: 'Consolas, "Cascadia Mono", "Courier New", monospace',
    georgia: 'Georgia, Cambria, "Times New Roman", serif',
  };

  function load() {
    try { return { ...DEFAULTS, ...JSON.parse(localStorage.getItem(KEY) || "{}") }; }
    catch { return { ...DEFAULTS }; }
  }

  function save(cfg) {
    localStorage.setItem(KEY, JSON.stringify(cfg));
  }

  function apply(cfg) {
    const { $, state } = window.RL;
    const root = document.documentElement;
    root.style.setProperty("--rl-accent", cfg.accent || DEFAULTS.accent);
    root.style.setProperty("--rl-font", FONT_STACKS[cfg.font] || FONT_STACKS.segoe);
    root.style.setProperty("--rl-font-size", cfg.fontSize || DEFAULTS.fontSize);
    document.body.classList.toggle("density-compact", cfg.density === "compact");

    if (window.RLMain?.setTheme) window.RLMain.setTheme(cfg.theme || "light");
    if (window.RLI18n?.apply) window.RLI18n.apply(cfg.lang || "en");
    window.RLIdeChrome?.updateStatusBar?.();
    state.pageSize = Number(cfg.pageSize) || 50;
    if ($("pageSizeSelect")) $("pageSizeSelect").value = String(state.pageSize);

    // Sync Settings modal inputs
    if ($("setLang")) $("setLang").value = cfg.lang || "en";
    if ($("setTheme")) $("setTheme").value = cfg.theme;
    if ($("setAccent")) $("setAccent").value = cfg.accent;
    if ($("setFont")) $("setFont").value = cfg.font;
    if ($("setFontSize")) $("setFontSize").value = cfg.fontSize;
    if ($("setDensity")) $("setDensity").value = cfg.density;
    if ($("setPageSize")) $("setPageSize").value = String(cfg.pageSize);
  }

  function bindEvents() {
    const { $, showToast } = window.RL;
    let cfg = load();
    apply(cfg);

    const onChange = () => {
      cfg = {
        lang: $("setLang").value,
        theme: $("setTheme").value,
        accent: $("setAccent").value,
        font: $("setFont").value,
        fontSize: $("setFontSize").value,
        density: $("setDensity").value,
        pageSize: Number($("setPageSize").value) || 50,
      };
      save(cfg);
      apply(cfg);
      if (window.RL.state.meta && window.RL.state.activeTab === "explorer") window.RLTable.loadPage();
    };

    ["setLang", "setTheme", "setAccent", "setFont", "setFontSize", "setDensity", "setPageSize"]
      .forEach((id) => $(id).addEventListener("change", onChange));

    $("btnResetSettings").addEventListener("click", () => {
      cfg = { ...DEFAULTS };
      save(cfg);
      apply(cfg);
      showToast("Pengaturan dikembalikan ke default.", "info");
    });
  }

  return { bindEvents, load, apply };
})();
