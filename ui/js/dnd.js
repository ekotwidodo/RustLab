// Pointer-based Drag & Drop engine (100% compatible with Tauri WebView2 / WebKit —
// never blocked by OS file drag-and-drop interception!).
// Drag any `.ct-var-chip` or sidebar `.col-item` onto Cross-Tab shelves, GroupBy, Pivot, Charts, Formula, or Filter.

window.RLDnd = (() => {
  const SELECT_TARGETS = {
    gbCol1: "Group By 1", gbCol2: "Group By 2", gbAggCol: "GroupBy Value",
    pivIndex: "Pivot Index", pivCol: "Pivot Column", pivVal: "Pivot Value",
    vizX: "Sumbu X", vizY: "Sumbu Y",
    tfFillCol: "Fill Null Column", tfDropNullCol: "Drop Null Column", tfManageCol: "Manage Column",
  };

  let dragCol = null, startX = 0, startY = 0, active = false, ghost = null, lastHi = null;
  let suppressClickUntil = 0;

  function ensureGhost() {
    if (ghost) return ghost;
    ghost = document.createElement("div");
    ghost.style.cssText = "position:fixed;z-index:99999;pointer-events:none;padding:4px 10px;border-radius:999px;background:#2563eb;color:#fff;font-size:13px;font-weight:600;box-shadow:0 6px 18px rgba(0,0,0,0.22);display:none;";
    document.body.appendChild(ghost);
    return ghost;
  }

  function findDropTarget(x, y) {
    const els = document.elementsFromPoint(x, y);
    for (const el of els) {
      const zone = el.closest?.(".ct-dropzone");
      if (zone) return { kind: "ct", el: zone, zone: zone.dataset.zone };
      if (el.id && SELECT_TARGETS[el.id]) return { kind: "select", el, label: SELECT_TARGETS[el.id] };
      if (el.id === "tfExpr") return { kind: "expr", el };
      if (el.id === "explorerFilterBar" || el.closest?.("#explorerFilterBar")) {
        return { kind: "filter", el: document.getElementById("explorerFilterBar") };
      }
    }
    return null;
  }

  function clearHighlight() {
    if (lastHi) { lastHi.classList.remove("drag-over", "border-primary", "shadow-sm"); lastHi = null; }
  }

  function bindAll() {
    document.addEventListener("pointerdown", (e) => {
      if (e.button !== 0 || e.target.closest("button, select, input")) return;
      const chip = e.target.closest(".ct-var-chip, .col-item");
      if (!chip || !chip.dataset.col) return;
      dragCol = chip.dataset.col;
      startX = e.clientX; startY = e.clientY; active = false;
    });

    document.addEventListener("pointermove", (e) => {
      if (!dragCol) return;
      if (!active && Math.hypot(e.clientX - startX, e.clientY - startY) < 6) return;
      if (!active) {
        active = true;
        const g = ensureGhost();
        g.textContent = dragCol;
        g.style.display = "block";
      }
      ghost.style.left = `${e.clientX + 12}px`;
      ghost.style.top = `${e.clientY + 12}px`;

      clearHighlight();
      const target = findDropTarget(e.clientX, e.clientY);
      if (target) {
        lastHi = target.el;
        lastHi.classList.add("drag-over", "border-primary", "shadow-sm");
      }
    });

    document.addEventListener("pointerup", (e) => {
      if (!dragCol) return;
      const col = dragCol, wasActive = active;
      dragCol = null; active = false;
      if (ghost) ghost.style.display = "none";
      clearHighlight();
      if (!wasActive) return;

      suppressClickUntil = Date.now() + 250;
      const target = findDropTarget(e.clientX, e.clientY);
      if (!target) return;

      if (target.kind === "ct") {
        window.RLCrosstab.addVar(target.zone, col);
      } else if (target.kind === "select") {
        const hasOpt = Array.from(target.el.options).some((o) => o.value === col);
        if (hasOpt) {
          target.el.value = col;
          target.el.dispatchEvent(new Event("change"));
          window.RL.showToast(`Kolom '${col}' dimasukkan ke ${target.label}.`, "info");
        }
      } else if (target.kind === "expr") {
        const tok = /^[A-Za-z_][A-Za-z0-9_]*$/.test(col) ? col : `[${col}]`;
        target.el.value = (target.el.value ? target.el.value + " " : "") + tok;
        target.el.focus();
      } else if (target.kind === "filter" && window.RL.state.meta) {
        window.RL.state.filters.push({ id: Date.now(), column: col, operator: "contains", value: "", value2: "" });
        window.RLTable.renderFilterRows();
        window.RL.showToast(`Filter baru ditambahkan untuk '${col}'.`, "info");
      }
    });
  }

  return { bindAll, wasJustDragged: () => Date.now() < suppressClickUntil };
})();
