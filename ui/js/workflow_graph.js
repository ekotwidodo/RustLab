// Interactive Visual Node-Graph Canvas for RustLab Workflow Studio (drag nodes, draw/delete Bezier arrows).

window.RLWorkflowGraph = (() => {
  const NODE_W = 192, NODE_H = 74;
  let connectFrom = null;
  let draftLine = null;
  let ctx = null; // { getWf, getSel, onSelect, onChange }

  function bezierPath(x1, y1, x2, y2) {
    const dx = Math.max(48, Math.abs(x2 - x1) * 0.45);
    return `M ${x1} ${y1} C ${x1 + dx} ${y1}, ${x2 - dx} ${y2}, ${x2} ${y2}`;
  }

  function addEdge(fromId, toId) {
    if (!fromId || !toId || fromId === toId) return;
    const wf = ctx.getWf();
    if (!wf.edges.some((e) => e.from === fromId && e.to === toId)) {
      wf.edges.push({ from: fromId, to: toId });
      ctx.onChange();
    }
  }

  function renderEdges(canvas, wf) {
    const svg = canvas.querySelector(".wf-svg");
    if (!svg) return;
    const byId = Object.fromEntries(wf.steps.map((s) => [s.id, s]));
    const maxX = Math.max(canvas.clientWidth, ...wf.steps.map((s) => s.x + NODE_W + 80));
    const maxY = Math.max(canvas.clientHeight, ...wf.steps.map((s) => s.y + NODE_H + 80));
    svg.setAttribute("width", maxX);
    svg.setAttribute("height", maxY);
    const layer = canvas.querySelector(".wf-nodes-layer");
    if (layer) { layer.style.width = `${maxX}px`; layer.style.height = `${maxY}px`; }

    let paths = `<defs><marker id="wfArrow" markerWidth="10" markerHeight="10" refX="8" refY="3.5" orient="auto"><path d="M0,0 L8,3.5 L0,7 Z" fill="var(--bs-primary)"/></marker><marker id="wfArrowDel" markerWidth="10" markerHeight="10" refX="8" refY="3.5" orient="auto"><path d="M0,0 L8,3.5 L0,7 Z" fill="#ef4444"/></marker></defs>`;
    wf.edges.forEach((e, idx) => {
      const a = byId[e.from], b = byId[e.to];
      if (!a || !b) return;
      const d = bezierPath(a.x + NODE_W, a.y + NODE_H / 2, b.x, b.y + NODE_H / 2);
      paths += `<g class="wf-edge-grp" data-idx="${idx}"><path class="wf-edge-line" d="${d}" marker-end="url(#wfArrow)"/><path class="wf-edge-hit" d="${d}"><title>Klik untuk hapus panah</title></path></g>`;
    });
    if (draftLine) {
      paths += `<path class="wf-edge-draft" d="${bezierPath(draftLine.x1, draftLine.y1, draftLine.x2, draftLine.y2)}" marker-end="url(#wfArrow)"/>`;
    }
    svg.innerHTML = paths;
    svg.querySelectorAll(".wf-edge-grp").forEach((g) => g.addEventListener("click", (ev) => {
      ev.stopPropagation();
      wf.edges.splice(+g.dataset.idx, 1);
      ctx.onChange();
    }));
  }

  function render(canvas, handlers) {
    ctx = handlers;
    if (!canvas) return;
    const wf = ctx.getWf(), selId = ctx.getSel();
    const { escapeHtml } = window.RL;
    const { META } = window.RLWorkflowDefs;
    const stColor = { pending: "secondary", running: "primary", done: "success", error: "danger" };

    if (!canvas.querySelector(".wf-svg")) {
      canvas.innerHTML = `<svg class="wf-svg"></svg><div class="wf-nodes-layer"></div>`;
      canvas.addEventListener("click", (e) => {
        if (e.target === canvas || e.target.classList.contains("wf-nodes-layer")) {
          if (connectFrom) { connectFrom = null; draftLine = null; render(canvas, ctx); }
        }
      });
    }

    const layer = canvas.querySelector(".wf-nodes-layer");
    layer.innerHTML = wf.steps.map((s) => {
      const m = META[s.type] || { stage: "Step", badge: "text-bg-secondary", label: s.type };
      const isSel = s.id === selId ? "selected" : "";
      const isConn = connectFrom === s.id ? "connecting" : "";
      const sub = s.note || Object.values(s.cfg || {}).filter(Boolean).join(" · ").slice(0, 38) || "Klik untuk konfigurasi";
      return `<div class="wf-node ${isSel} ${isConn} st-${s.status}" data-id="${s.id}" style="left:${s.x}px;top:${s.y}px;width:${NODE_W}px;min-height:${NODE_H}px;">
        <div class="wf-port wf-port-in" data-id="${s.id}" title="Input (tujuan panah)"></div>
        <div class="wf-node-hdr">
          <span class="badge ${m.badge}" style="font-size:0.62rem;">${escapeHtml(m.stage)}</span>
          <span class="badge text-bg-${stColor[s.status] || "secondary"} ms-auto" style="font-size:0.6rem;">${s.status}</span>
          <button type="button" class="wf-node-del" data-id="${s.id}" title="Hapus Node">&times;</button>
        </div>
        <div class="wf-node-title">${escapeHtml(m.label)}</div>
        <div class="wf-node-sub">${escapeHtml(sub)}</div>
        <div class="wf-port wf-port-out ${isConn}" data-id="${s.id}" title="Drag atau klik untuk tarik panah ke node lain"></div>
      </div>`;
    }).join("");

    renderEdges(canvas, wf);
    bindNodeInteractions(canvas, wf);
  }

  function bindNodeInteractions(canvas, wf) {
    const byId = Object.fromEntries(wf.steps.map((s) => [s.id, s]));

    // 1. Delete button
    canvas.querySelectorAll(".wf-node-del").forEach((b) => b.addEventListener("click", (ev) => {
      ev.stopPropagation();
      const id = b.dataset.id;
      wf.steps = wf.steps.filter((x) => x.id !== id);
      wf.edges = wf.edges.filter((e) => e.from !== id && e.to !== id);
      if (connectFrom === id) connectFrom = null;
      ctx.onSelect(wf.steps[0]?.id || null);
      ctx.onChange();
    }));

    // 2. Output port: click OR drag to connect arrow
    canvas.querySelectorAll(".wf-port-out").forEach((port) => {
      port.addEventListener("pointerdown", (ev) => {
        ev.stopPropagation();
        const fromId = port.dataset.id;
        const src = byId[fromId];
        if (!src) return;
        const rect = canvas.getBoundingClientRect();
        const sx = src.x + NODE_W, sy = src.y + NODE_H / 2;
        let moved = false;

        const onMove = (me) => {
          moved = true;
          draftLine = { x1: sx, y1: sy, x2: me.clientX - rect.left + canvas.scrollLeft, y2: me.clientY - rect.top + canvas.scrollTop };
          renderEdges(canvas, wf);
        };
        const onUp = (ue) => {
          window.removeEventListener("pointermove", onMove);
          window.removeEventListener("pointerup", onUp);
          draftLine = null;
          if (moved) {
            const target = document.elementFromPoint(ue.clientX, ue.clientY)?.closest(".wf-node");
            if (target && target.dataset.id !== fromId) addEdge(fromId, target.dataset.id);
            else renderEdges(canvas, wf);
          } else {
            connectFrom = connectFrom === fromId ? null : fromId;
            render(canvas, ctx);
          }
        };
        window.addEventListener("pointermove", onMove);
        window.addEventListener("pointerup", onUp);
      });
    });

    // 3. Node drag & click-to-select (or complete click-connect)
    canvas.querySelectorAll(".wf-node").forEach((el) => {
      el.addEventListener("pointerdown", (ev) => {
        if (ev.target.closest(".wf-port-out") || ev.target.closest(".wf-node-del")) return;
        const id = el.dataset.id, step = byId[id];
        if (!step) return;
        if (connectFrom && connectFrom !== id) {
          addEdge(connectFrom, id);
          connectFrom = null;
          return;
        }
        ctx.onSelect(id);
        const startX = ev.clientX, startY = ev.clientY, ox = step.x, oy = step.y;
        let dragged = false;
        const onMove = (me) => {
          const dx = me.clientX - startX, dy = me.clientY - startY;
          if (!dragged && Math.hypot(dx, dy) < 3) return;
          dragged = true;
          step.x = Math.max(12, Math.round(ox + dx));
          step.y = Math.max(12, Math.round(oy + dy));
          el.style.left = `${step.x}px`; el.style.top = `${step.y}px`;
          renderEdges(canvas, wf);
        };
        const onUp = () => {
          window.removeEventListener("pointermove", onMove);
          window.removeEventListener("pointerup", onUp);
          if (!dragged) render(canvas, ctx);
        };
        window.addEventListener("pointermove", onMove);
        window.addEventListener("pointerup", onUp);
      });
    });
  }

  return { render };
})();
