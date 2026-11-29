// Offline lightweight Syntax Highlighter (SQL, Python, R, JS, Markdown) + Ctrl+F Find & Replace.

window.RLIdeHighlight = (() => {
  const KW = {
    sql: /\b(SELECT|FROM|WHERE|GROUP|BY|ORDER|ASC|DESC|LIMIT|AS|AND|OR|NOT|IN|IS|NULL|LIKE|COUNT|SUM|AVG|MEAN|MIN|MAX|JOIN|LEFT|INNER|OUTER|ON|HAVING|DISTINCT)\b/gi,
    python: /\b(import|from|as|def|class|return|if|elif|else|for|while|in|try|except|with|True|False|None|and|or|not|print|lambda|pass|break|continue)\b/g,
    r: /\b(library|require|function|return|if|else|for|while|in|TRUE|FALSE|NULL|NA|c|data\.frame|read\.csv|summary|mean|sum|cat|print)\b/g,
    js: /\b(const|let|var|function|return|if|else|for|while|async|await|try|catch|new|class|true|false|null|undefined|console)\b/g,
  };

  function esc(s) {
    return s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
  }

  function highlight(code, lang) {
    let html = esc(code);
    if (lang === "md") {
      return html
        .replace(/^(#{1,6}\s.*)$/gm, '<span class="hl-kw">$1</span>')
        .replace(/`([^`]+)`/g, '<span class="hl-str">`$1`</span>');
    }
    const tokens = [];
    const stash = (cls, match) => {
      const id = `\u0000T${tokens.length}\u0000`;
      tokens.push(`<span class="${cls}">${match}</span>`);
      return id;
    };
    // 1. Stash comments & strings first so keywords inside them aren't touched
    if (lang === "sql") html = html.replace(/--[^\n]*/g, (m) => stash("hl-cmt", m));
    else if (lang === "python" || lang === "r") html = html.replace(/#[^\n]*/g, (m) => stash("hl-cmt", m));
    else if (lang === "js") html = html.replace(/\/\/[^\n]*/g, (m) => stash("hl-cmt", m));

    html = html.replace(/('(?:\\.|[^'\\])*'|"(?:\\.|[^"\\])*")/g, (m) => stash("hl-str", m));
    if (KW[lang]) html = html.replace(KW[lang], '<span class="hl-kw">$&</span>');
    html = html.replace(/\b(\d+(?:\.\d+)?)\b/g, '<span class="hl-num">$1</span>');
    return html.replace(/\u0000T(\d+)\u0000/g, (_, i) => tokens[Number(i)]);
  }

  function render() {
    const ta = document.getElementById("ideCodeArea");
    const pre = document.getElementById("ideHighlight");
    const lang = document.getElementById("ideLangSelect")?.value || "sql";
    if (!ta || !pre) return;
    pre.innerHTML = highlight(ta.value, lang) + "\n";
    pre.scrollTop = ta.scrollTop;
    pre.scrollLeft = ta.scrollLeft;
  }

  function toggleFind(show) {
    const bar = document.getElementById("ideFindBar");
    if (!bar) return;
    const open = show !== undefined ? show : bar.classList.contains("d-none");
    bar.classList.toggle("d-none", !open);
    if (open) document.getElementById("ideFindInput")?.focus();
  }

  function bindFindEvents() {
    const { $, showToast } = window.RL;
    const ta = $("ideCodeArea");
    $("btnIdeFindNext")?.addEventListener("click", () => {
      const q = $("ideFindInput").value; if (!q) return;
      const start = ta.selectionEnd || 0;
      let idx = ta.value.toLowerCase().indexOf(q.toLowerCase(), start);
      if (idx < 0) idx = ta.value.toLowerCase().indexOf(q.toLowerCase(), 0);
      if (idx >= 0) { ta.focus(); ta.setSelectionRange(idx, idx + q.length); }
      else showToast(`"${q}" not found.`, "info");
    });
    $("btnIdeReplaceAll")?.addEventListener("click", () => {
      const q = $("ideFindInput").value, rep = $("ideReplaceInput").value;
      if (!q) return;
      const parts = ta.value.split(q);
      if (parts.length <= 1) { showToast(`"${q}" not found.`, "info"); return; }
      ta.value = parts.join(rep);
      ta.dispatchEvent(new Event("input"));
      showToast(`Replaced ${parts.length - 1} occurrence(s).`, "success");
    });
    $("btnIdeFindClose")?.addEventListener("click", () => toggleFind(false));
  }

  return { render, toggleFind, bindFindEvents };
})();
