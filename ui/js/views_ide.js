// Mounts the RStudio-style Multi-Tab Script Editor & Console Output pane inside #idePane.

window.RLViewsIde = (() => {
  const ic = (name, sz = 14) => window.RLIcons.get(name, sz);

  function mount() {
    document.getElementById("idePane").innerHTML = `
      <div class="ide-tabs-bar" id="ideTabsBar">
        <div id="ideTabList" class="d-flex align-items-center gap-1"></div>
        <button id="btnIdeNewTab" type="button" class="btn btn-outline-secondary btn-sm btn-icon-only ms-1 mb-1" style="width:24px;height:24px;" title="Tab Skrip Baru">${ic("plus", 12)}</button>
      </div>
      <div class="px-2 py-1 border-bottom bg-body-tertiary d-flex align-items-center gap-2 flex-wrap">
        <select id="ideLangSelect" class="form-select form-select-sm" style="width:118px;" title="Bahasa Skrip">
          <option value="sql">SQL (Built-in)</option>
          <option value="python">Python (.py)</option>
          <option value="r">R (.R)</option>
          <option value="js">JavaScript</option>
          <option value="md">Markdown</option>
          <option value="txt">Plain Text</option>
        </select>
        <button id="btnIdeRun" type="button" class="btn btn-primary btn-sm btn-icon" title="Jalankan Skrip (Ctrl+Enter)">${ic("play")} Run</button>
        <button id="btnIdeSave" type="button" class="btn btn-outline-secondary btn-sm btn-icon-only" title="Simpan Skrip (Ctrl+S)">${ic("save")}</button>
        <button id="btnIdeSaveAs" type="button" class="btn btn-outline-secondary btn-sm btn-icon-only" title="Simpan Sebagai...">${ic("export")}</button>
        <button id="btnIdeFindToggle" type="button" class="btn btn-outline-secondary btn-sm btn-icon-only" title="Find & Replace (Ctrl+F)">${ic("filter")}</button>
        <span id="ideCursorInfo" class="small text-muted ms-auto">Ln 1, Col 1</span>
        <button id="btnIdeClosePane" type="button" class="btn btn-outline-secondary btn-sm btn-icon-only" title="Sembunyikan Panel IDE">${ic("x")}</button>
      </div>
      <div id="ideFindBar" class="px-2 py-1 border-bottom bg-body d-flex align-items-center gap-1 flex-wrap d-none">
        <input id="ideFindInput" type="text" class="form-control form-control-sm" style="max-width:140px;" placeholder="Find..." />
        <input id="ideReplaceInput" type="text" class="form-control form-control-sm" style="max-width:140px;" placeholder="Replace..." />
        <button id="btnIdeFindNext" type="button" class="btn btn-outline-primary btn-sm py-0 px-2">Next</button>
        <button id="btnIdeReplaceAll" type="button" class="btn btn-outline-secondary btn-sm py-0 px-2">Replace All</button>
        <button id="btnIdeFindClose" type="button" class="btn btn-outline-secondary btn-sm btn-icon-only ms-auto" style="width:22px;height:22px;">${ic("x", 11)}</button>
      </div>
      <div class="ide-editor-wrap">
        <div id="ideGutter" class="ide-gutter">1</div>
        <div class="ide-code-stage">
          <pre id="ideHighlight" class="ide-highlight" aria-hidden="true"></pre>
          <textarea id="ideCodeArea" class="ide-textarea" spellcheck="false" placeholder="-- SQL (SELECT * FROM data LIMIT 20) or Python / R script...&#10;-- Ctrl+Enter to Run, Ctrl+S to Save, Ctrl+F to Find."></textarea>
        </div>
      </div>
    `;

    // Mount VS Code-style Bottom Panel Drawer (Console & Output)
    const bp = document.getElementById("bottomPanel");
    if (bp) {
      bp.innerHTML = `
        <div class="px-3 border-bottom d-flex align-items-center justify-content-between" style="background:var(--ide-tabbar-bg);height:30px;">
          <div class="d-flex align-items-center gap-3 h-100">
            <span class="right-pane-tab active" style="padding:0 2px;">Console &amp; Output</span>
            <span id="ideRunBadge" class="badge text-bg-secondary d-none" style="font-size:0.66rem;"></span>
          </div>
          <div class="d-flex align-items-center gap-1">
            <button id="btnIdeExportOut" type="button" class="ide-tb-icon text-success d-none" title="Export SQL Result Table">${ic("download", 13)}</button>
            <button id="btnIdeClearConsole" type="button" class="ide-tb-icon" title="Clear Console">${ic("trash", 13)}</button>
            <button id="btnIdeCloseBottom" type="button" class="ide-tb-icon" title="Hide Console (Ctrl+\`)">${ic("x", 13)}</button>
          </div>
        </div>
        <div id="ideConsoleOut" class="ide-console-out text-muted">Ready to run built-in SQL queries or local Python / R / Node scripts (Ctrl+Enter).</div>
      `;
    }
  }

  return { mount };
})();
