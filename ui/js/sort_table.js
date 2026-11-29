// Lightweight click-to-sort helper for any generated analysis table (Cross-Tab, GroupBy, Pivot, Describe).
// Smartly compares numeric values (including %, commas) vs text, and keeps `.pinned-total` rows at the bottom.

window.RLSortTable = (() => {
  function parseSortVal(str) {
    const cleaned = String(str ?? "").trim().replace(/,/g, "").replace(/%$/, "");
    if (cleaned === "" || cleaned === "—") return { isNum: false, num: 0, str: "" };
    const n = Number(cleaned);
    return Number.isFinite(n) ? { isNum: true, num: n, str: cleaned } : { isNum: false, num: 0, str: cleaned.toLowerCase() };
  }

  function attach(tableEl) {
    if (!tableEl) return;
    const thead = tableEl.querySelector("thead");
    const tbody = tableEl.querySelector("tbody");
    if (!thead || !tbody) return;

    // Bind click on the leaf header row (last <tr> in <thead>)
    const leafRow = thead.rows[thead.rows.length - 1];
    if (!leafRow) return;

    Array.from(leafRow.cells).forEach((th, colIdx) => {
      th.style.cursor = "pointer";
      th.title = "Klik untuk mengurutkan (ASC / DESC)";
      th.dataset.baseLabel = th.textContent.trim();

      th.addEventListener("click", () => {
        const nextDir = th.dataset.sortDir === "asc" ? "desc" : "asc";
        Array.from(leafRow.cells).forEach((c) => {
          c.dataset.sortDir = "";
          if (c.dataset.baseLabel) c.textContent = c.dataset.baseLabel;
        });
        th.dataset.sortDir = nextDir;
        th.textContent = `${th.dataset.baseLabel} ${nextDir === "asc" ? "▲" : "▼"}`;

        const allRows = Array.from(tbody.rows);
        const pinned = allRows.filter((r) => r.classList.contains("pinned-total"));
        const sortable = allRows.filter((r) => !r.classList.contains("pinned-total"));

        sortable.sort((a, b) => {
          const av = parseSortVal(a.cells[colIdx]?.textContent);
          const bv = parseSortVal(b.cells[colIdx]?.textContent);
          let cmp = 0;
          if (av.isNum && bv.isNum) cmp = av.num - bv.num;
          else cmp = av.str.localeCompare(bv.str);
          return nextDir === "asc" ? cmp : -cmp;
        });

        sortable.forEach((r) => tbody.appendChild(r));
        pinned.forEach((r) => tbody.appendChild(r));
      });
    });
  }

  return { attach };
})();
