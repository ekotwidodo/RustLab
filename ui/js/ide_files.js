// Sidebar Workspace Explorer: open folders/files, inline New File, and right-click Context Menu
// (Open, Open in Editor, Copy Path, Close File / Project, Close Folder / Workspace).

window.RLIdeFiles = (() => {
  const DATA_EXTS = new Set(["csv", "tsv", "psv", "xlsx", "xls", "xlsb", "ods", "json", "geojson", "jsonl", "ndjson", "xml", "log", "ttl", "nt", "nq", "rdf", "owl", "dot", "gv", "png", "jpg", "jpeg", "gif", "webp", "svg", "bmp"]);
  const openedFiles = [];
  let rootFolder = null, ctxMenu = null;

  function hideCtx() { if (ctxMenu) { ctxMenu.remove(); ctxMenu = null; } }

  function showCtxMenu(x, y, items) {
    hideCtx();
    const ul = document.createElement("ul");
    ul.className = "ide-menu-popup";
    ul.style.cssText = `display:block;visibility:visible;opacity:1;transform:none;pointer-events:auto;position:fixed;left:${Math.min(x, window.innerWidth - 220)}px;top:${Math.min(y, window.innerHeight - 190)}px;z-index:9999;min-width:195px;`;
    items.forEach((it) => {
      const li = document.createElement("li");
      if (it.sep) li.innerHTML = `<hr class="dropdown-divider">`;
      else { const a = document.createElement("a"); a.href = "#"; a.className = `dropdown-item small ${it.danger ? "text-danger" : ""}`; a.textContent = it.label; a.addEventListener("click", (e) => { e.preventDefault(); hideCtx(); it.action(); }); li.appendChild(a); }
      ul.appendChild(li);
    });
    document.body.appendChild(ul); ctxMenu = ul;
  }

  function renderEmptyExplorer() {
    const { $ } = window.RL;
    $("ideFolderLabel").textContent = "No folder open"; $("ideFolderLabel").title = "";
    $("sidebarFilesTree").innerHTML = `<div class="text-muted small mb-2">Open a folder, data/script file, or <code>.rlab</code> project:</div><button type="button" class="btn btn-primary btn-sm w-100 mb-1" onclick="window.RLIdeFiles.openFolder()">Open Workspace Folder</button><button type="button" class="btn btn-outline-primary btn-sm w-100 mb-1" onclick="window.RL.$('btnOpenFile').click()">Open File (Data / Script)</button><button type="button" class="btn btn-outline-secondary btn-sm w-100 mb-1" onclick="window.RL.$('menuOpenProject').click()">Open Project (.rlab)</button><button type="button" class="btn btn-outline-secondary btn-sm w-100" onclick="window.RLIdeFiles.promptNewFile()">New File (.py / .R / .sql / ...)</button>`;
  }

  async function openEntry(path, ext, name) {
    if (ext === "rlab") { await window.RLProject.openByPath(path); return; }
    if (DATA_EXTS.has(ext)) {
      window.RL.showLoading("Opening File...", name, true);
      try { await window.RLMain.onFileLoaded(await window.RL.invoke("load_file_path", { path, sheet: null, hasHeader: null, delimiter: null, maxRows: window.RL.getSelectedMaxRows() })); }
      catch (err) { window.RL.showToast(String(err), "danger"); } finally { window.RL.hideLoading(); }
      return;
    }
    await window.RLIdeEditor.openFile(path, name);
  }

  async function closeFileEntry(path) {
    const { state } = window.RL;
    const idx = openedFiles.findIndex((f) => f.path === path);
    if (idx >= 0) openedFiles.splice(idx, 1);
    window.RLIdeEditor?.closeByPath?.(path);
    if (state.meta?.source_path === path || state.projectPath === path) await window.RL.$("menuCloseProject")?.click();
    if (!rootFolder) { if (openedFiles.length) renderEntries(window.RL.$("sidebarFilesTree"), openedFiles); else renderEmptyExplorer(); }
  }

  function closeWorkspace() { rootFolder = null; openedFiles.length = 0; renderEmptyExplorer(); window.RL.showToast("Workspace Explorer ditutup.", "info"); }

  function renderEntries(container, entries) {
    const { escapeHtml } = window.RL;
    const ic = window.RLIcons.get;
    if (!entries.length) { container.innerHTML = `<div class="text-muted small px-2 py-1">(Empty folder)</div>`; return; }
    container.innerHTML = entries.map((e) => `
      <div class="file-node" data-path="${escapeHtml(e.path)}" data-dir="${e.is_dir ? "1" : "0"}" data-ext="${escapeHtml(e.ext)}" data-name="${escapeHtml(e.name)}">
        <div class="file-tree-row">
          <span class="${e.is_dir ? "text-warning" : DATA_EXTS.has(e.ext) ? "text-primary" : "text-secondary"}">${ic(e.is_dir ? "folder" : DATA_EXTS.has(e.ext) ? "table" : "code", 13)}</span>
          <span class="text-truncate flex-grow-1" title="${escapeHtml(e.path)}">${escapeHtml(e.name)}</span>
          ${!e.is_dir && e.ext ? `<span class="tiny-label text-muted text-uppercase" style="font-size:0.65rem;">${escapeHtml(e.ext)}</span>` : ""}
        </div>
        ${e.is_dir ? `<div class="file-tree-children d-none"></div>` : ""}
      </div>
    `).join("");

    container.querySelectorAll(":scope > .file-node").forEach((node) => {
      const row = node.querySelector(":scope > .file-tree-row");
      const path = node.dataset.path, isDir = node.dataset.dir === "1", ext = node.dataset.ext, name = node.dataset.name;
      row.addEventListener("click", async () => {
        if (isDir) {
          const box = node.querySelector(":scope > .file-tree-children");
          if (box.classList.contains("d-none")) {
            box.classList.remove("d-none");
            if (!box.dataset.loaded) {
              try { renderEntries(box, await window.RL.invoke("list_dir_entries", { path })); box.dataset.loaded = "1"; }
              catch (err) { window.RL.showToast(String(err), "danger"); }
            }
          } else { box.classList.add("d-none"); }
          return;
        }
        await openEntry(path, ext, name);
      });
      row.addEventListener("contextmenu", (e) => {
        e.preventDefault(); e.stopPropagation();
        if (isDir) {
          showCtxMenu(e.clientX, e.clientY, [
            { label: "New File Here...", action: () => promptNewFile(path) },
            { label: "Copy Folder Path", action: () => { navigator.clipboard?.writeText?.(path); window.RL.showToast("Path disalin.", "info"); } },
            { sep: true },
            { label: "Close Workspace Folder", danger: true, action: closeWorkspace },
          ]);
        } else {
          showCtxMenu(e.clientX, e.clientY, [
            { label: "Open", action: () => openEntry(path, ext, name) },
            { label: "Open in Script Editor", action: () => window.RLIdeEditor.openFile(path, name) },
            { label: "Copy Path", action: () => { navigator.clipboard?.writeText?.(path); window.RL.showToast("Path disalin.", "info"); } },
            { sep: true },
            { label: "Close File / Project", danger: true, action: () => closeFileEntry(path) },
          ]);
        }
      });
    });
  }

  async function openFolder() {
    const { $, invoke, showToast } = window.RL;
    try {
      const payload = await invoke("pick_folder_dialog");
      if (!payload) return;
      rootFolder = payload.path;
      $("ideFolderLabel").textContent = payload.name;
      $("ideFolderLabel").title = payload.path;
      window.RLIdeChrome?.toggleLeftSidebar?.(true);
      renderEntries($("sidebarFilesTree"), payload.entries);
    } catch (err) { showToast(String(err), "danger"); }
  }

  async function syncFolderFromFile(filePath) {
    if (!filePath || rootFolder) return;
    const name = filePath.split(/[\\/]/).pop() || filePath;
    const ext = (name.split(".").pop() || "").toLowerCase();
    if (!openedFiles.some((f) => f.path === filePath)) openedFiles.unshift({ name, path: filePath, is_dir: false, ext, size_bytes: 0 });
    window.RL.$("ideFolderLabel").textContent = "OPEN FILES";
    window.RL.$("ideFolderLabel").title = filePath;
    renderEntries(window.RL.$("sidebarFilesTree"), openedFiles);
  }

  async function refreshFolder() {
    if (!rootFolder) return;
    try { renderEntries(window.RL.$("sidebarFilesTree"), await window.RL.invoke("list_dir_entries", { path: rootFolder })); }
    catch (err) { window.RL.showToast(String(err), "danger"); }
  }

  function promptNewFile(targetDir = null) {
    const { $, invoke, showToast } = window.RL;
    const tree = $("sidebarFilesTree");
    if (tree.querySelector("#ideNewFileInline")) { tree.querySelector("#ideNewFileInline").focus(); return; }
    const wrap = document.createElement("div");
    wrap.className = "p-1 mb-1";
    wrap.innerHTML = `<input id="ideNewFileInline" type="text" class="form-control form-control-sm" placeholder="nama_file.py / .R / .sql / .md..." />`;
    tree.prepend(wrap);
    const inp = wrap.querySelector("input"); inp.focus();
    const finish = async (commit) => {
      const name = inp.value.trim(); wrap.remove();
      if (!commit || !name) return;
      const baseDir = targetDir || rootFolder;
      if (baseDir) {
        const sep = baseDir.includes("\\") ? "\\" : "/";
        const fullPath = `${baseDir}${baseDir.endsWith(sep) ? "" : sep}${name}`;
        try {
          await invoke("save_script_file", { path: fullPath, content: "", defaultName: name });
          await refreshFolder();
          await window.RLIdeEditor.openFile(fullPath, name);
          showToast(`File '${name}' dibuat.`, "success");
        } catch (err) { showToast(String(err), "danger"); }
      } else { window.RLIdeEditor.newNamedTab(name); }
    };
    inp.addEventListener("keydown", (e) => { if (e.key === "Enter") finish(true); else if (e.key === "Escape") finish(false); });
    inp.addEventListener("blur", () => finish(false));
  }

  function bindEvents() {
    const { $ } = window.RL;
    $("btnIdeOpenFolder")?.addEventListener("click", openFolder);
    $("btnIdeRefreshFolder")?.addEventListener("click", refreshFolder);
    $("btnIdeNewFileSide")?.addEventListener("click", () => promptNewFile());
    $("btnIdeCloseFolder")?.addEventListener("click", closeWorkspace);
    $("ideFolderLabel")?.addEventListener("contextmenu", (e) => {
      if (!rootFolder && !openedFiles.length) return;
      e.preventDefault();
      showCtxMenu(e.clientX, e.clientY, [
        { label: "New File...", action: () => promptNewFile() },
        { label: "Refresh", action: refreshFolder },
        { sep: true },
        { label: "Close Folder / Clear Explorer", danger: true, action: closeWorkspace },
      ]);
    });
    document.addEventListener("click", hideCtx);
    document.addEventListener("keydown", (e) => { if (e.key === "Escape") hideCtx(); });
  }

  return { bindEvents, getRootFolder: () => rootFolder, openFolder, promptNewFile, syncFolderFromFile, closeWorkspace };
})();
