// Interactive HTML5 Canvas Knowledge Graph (zero idle GPU loop — repaints only on interaction).

window.RLGraph = (() => {
  const g = {
    raw: null, nodes: [], edges: [], scale: 1, offsetX: 0, offsetY: 0,
    draggingNode: null, isPanning: false, panStartX: 0, panStartY: 0,
    selectedNode: null, searchQuery: "", predicateFilter: "",
    canvas: null, ctx: null, bound: false,
  };

  function init(graphPayload, onSelectNode) {
    g.raw = graphPayload;
    g.selectedNode = null;
    g.searchQuery = "";
    g.predicateFilter = "";
    g.canvas = document.getElementById("graphCanvas");
    g.ctx = g.canvas.getContext("2d");

    resize();
    buildLayout();

    if (!g.bound) {
      bindEvents(g.canvas, onSelectNode);
      window.addEventListener("resize", () => { if (g.raw) { resize(); draw(); } });
      g.bound = true;
    }
    draw();
  }

  function resize() {
    if (!g.canvas || !g.canvas.parentElement) return;
    const rect = g.canvas.parentElement.getBoundingClientRect();
    const w = Math.max(400, rect.width);
    const h = Math.max(420, rect.height);
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    g.canvas.width = w * dpr;
    g.canvas.height = h * dpr;
    g.canvas.style.width = `${w}px`;
    g.canvas.style.height = `${h}px`;
    g.ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  }

  function buildLayout() {
    if (!g.raw) return;
    const pred = g.predicateFilter;
    const filteredEdges = pred ? g.raw.edges.filter((e) => e.predicate === pred) : g.raw.edges;
    const activeIds = new Set();
    filteredEdges.forEach((e) => { activeIds.add(e.source); activeIds.add(e.target); });
    const filteredNodes = pred ? g.raw.nodes.filter((n) => activeIds.has(n.id)) : g.raw.nodes;

    const w = g.canvas.clientWidth || 900;
    const h = g.canvas.clientHeight || 540;
    const [cx, cy, radius] = [w / 2, h / 2, Math.min(w, h) * 0.34];
    const nodes = filteredNodes.map((n, i) => {
      const angle = (i / Math.max(1, filteredNodes.length)) * Math.PI * 2;
      const r = radius * (0.45 + ((i * 37) % 100) / 160);
      return { ...n, x: cx + Math.cos(angle) * r, y: cy + Math.sin(angle) * r, vx: 0, vy: 0, radius: Math.max(8, Math.min(20, 7 + Math.sqrt(n.degree) * 2.5)) };
    });

    const nodeMap = new Map(nodes.map((n) => [n.id, n]));
    const edges = filteredEdges.map((e) => ({ ...e, src: nodeMap.get(e.source), tgt: nodeMap.get(e.target) })).filter((e) => e.src && e.tgt);

    // One-shot Fruchterman-Reingold force settling (no continuous animation loop)
    const iterations = nodes.length > 150 ? 60 : 120;
    const k = Math.sqrt((w * h) / Math.max(1, nodes.length)) * 0.72;
    for (let iter = 0; iter < iterations; iter++) {
      const temp = (1 - iter / iterations) * 18;
      for (let i = 0; i < nodes.length; i++) {
        for (let j = i + 1; j < nodes.length; j++) {
          const dx = nodes[i].x - nodes[j].x, dy = nodes[i].y - nodes[j].y;
          const dist = Math.hypot(dx, dy) || 0.01;
          if (dist > 320) continue;
          const f = ((k * k) / dist) * 0.035;
          nodes[i].vx += (dx / dist) * f; nodes[i].vy += (dy / dist) * f;
          nodes[j].vx -= (dx / dist) * f; nodes[j].vy -= (dy / dist) * f;
        }
      }
      for (const e of edges) {
        const dx = e.tgt.x - e.src.x, dy = e.tgt.y - e.src.y;
        const dist = Math.hypot(dx, dy) || 0.01;
        const f = ((dist * dist) / Math.max(20, k)) * 0.012;
        e.src.vx += (dx / dist) * f; e.src.vy += (dy / dist) * f;
        e.tgt.vx -= (dx / dist) * f; e.tgt.vy -= (dy / dist) * f;
      }
      for (const n of nodes) {
        n.vx += (cx - n.x) * 0.015; n.vy += (cy - n.y) * 0.015;
        const spd = Math.hypot(n.vx, n.vy) || 1;
        const step = Math.min(spd, temp);
        n.x += (n.vx / spd) * step; n.y += (n.vy / spd) * step;
        n.vx *= 0.4; n.vy *= 0.4;
      }
    }
    g.nodes = nodes; g.edges = edges; g.scale = 1; g.offsetX = 0; g.offsetY = 0;
  }

  function toWorld(sx, sy) { return { x: (sx - g.offsetX) / g.scale, y: (sy - g.offsetY) / g.scale }; }
  function hitNode(wx, wy) {
    for (let i = g.nodes.length - 1; i >= 0; i--) {
      if (Math.hypot(wx - g.nodes[i].x, wy - g.nodes[i].y) <= g.nodes[i].radius + 4) return g.nodes[i];
    }
    return null;
  }

  function bindEvents(canvas, onSelectNode) {
    canvas.addEventListener("mousedown", (e) => {
      const r = canvas.getBoundingClientRect(), sx = e.clientX - r.left, sy = e.clientY - r.top;
      const { x, y } = toWorld(sx, sy);
      const hit = hitNode(x, y);
      if (hit) { g.draggingNode = hit; g.selectedNode = hit; if (onSelectNode) onSelectNode(hit, g.edges); draw(); }
      else { g.isPanning = true; g.panStartX = sx - g.offsetX; g.panStartY = sy - g.offsetY; }
    });
    canvas.addEventListener("mousemove", (e) => {
      const r = canvas.getBoundingClientRect(), sx = e.clientX - r.left, sy = e.clientY - r.top;
      if (g.draggingNode) { const w = toWorld(sx, sy); g.draggingNode.x = w.x; g.draggingNode.y = w.y; draw(); }
      else if (g.isPanning) { g.offsetX = sx - g.panStartX; g.offsetY = sy - g.panStartY; draw(); }
    });
    const end = () => { g.draggingNode = null; g.isPanning = false; };
    canvas.addEventListener("mouseup", end);
    canvas.addEventListener("mouseleave", end);
    canvas.addEventListener("wheel", (e) => {
      e.preventDefault();
      const r = canvas.getBoundingClientRect(), sx = e.clientX - r.left, sy = e.clientY - r.top;
      const next = Math.max(0.25, Math.min(4.0, g.scale * (e.deltaY < 0 ? 1.12 : 0.89)));
      g.offsetX = sx - ((sx - g.offsetX) / g.scale) * next;
      g.offsetY = sy - ((sy - g.offsetY) / g.scale) * next;
      g.scale = next;
      draw();
    }, { passive: false });
  }

  function draw() {
    if (!g.ctx || !g.canvas) return;
    const ctx = g.ctx, isDark = document.documentElement.getAttribute("data-bs-theme") === "dark";
    ctx.clearRect(0, 0, g.canvas.clientWidth, g.canvas.clientHeight);
    ctx.save();
    ctx.translate(g.offsetX, g.offsetY);
    ctx.scale(g.scale, g.scale);

    const q = g.searchQuery.trim().toLowerCase();
    for (const e of g.edges) {
      const hi = g.selectedNode && (e.src.id === g.selectedNode.id || e.tgt.id === g.selectedNode.id);
      ctx.beginPath(); ctx.moveTo(e.src.x, e.src.y); ctx.lineTo(e.tgt.x, e.tgt.y);
      ctx.strokeStyle = hi ? "#f59e0b" : isDark ? "rgba(148,163,184,0.35)" : "rgba(71,85,105,0.32)";
      ctx.lineWidth = hi ? 2.2 : 1.1; ctx.stroke();

      const ang = Math.atan2(e.tgt.y - e.src.y, e.tgt.x - e.src.x);
      const ax = e.tgt.x - Math.cos(ang) * (e.tgt.radius + 3), ay = e.tgt.y - Math.sin(ang) * (e.tgt.radius + 3);
      ctx.beginPath(); ctx.moveTo(ax, ay);
      ctx.lineTo(ax - 7 * Math.cos(ang - 0.38), ay - 7 * Math.sin(ang - 0.38));
      ctx.lineTo(ax - 7 * Math.cos(ang + 0.38), ay - 7 * Math.sin(ang + 0.38));
      ctx.closePath(); ctx.fillStyle = ctx.strokeStyle; ctx.fill();

      if (hi || g.edges.length <= 60 || g.scale >= 1.35) {
        ctx.font = "10px -apple-system, Segoe UI, sans-serif";
        ctx.fillStyle = hi ? "#fbbf24" : isDark ? "rgba(203,213,225,0.72)" : "rgba(51,65,85,0.75)";
        ctx.textAlign = "center";
        ctx.fillText(e.predicate, (e.src.x + e.tgt.x) / 2, (e.src.y + e.tgt.y) / 2 - 3);
      }
    }
    for (const n of g.nodes) {
      const sel = g.selectedNode && g.selectedNode.id === n.id;
      const hit = q && n.label.toLowerCase().includes(q);
      ctx.beginPath(); ctx.arc(n.x, n.y, n.radius, 0, Math.PI * 2);
      ctx.fillStyle = n.kind === "class" ? "#f59e0b" : n.kind === "literal" ? "#10b981" : "#3b82f6";
      ctx.fill();
      ctx.lineWidth = sel || hit ? 3 : 1.2;
      ctx.strokeStyle = sel ? "#ffffff" : hit ? "#f43f5e" : isDark ? "rgba(15,23,42,0.85)" : "rgba(255,255,255,0.9)";
      ctx.stroke();

      const lbl = n.label.length > 26 ? n.label.slice(0, 24) + "…" : n.label;
      ctx.font = `${sel || hit ? "bold " : ""}11px -apple-system, Segoe UI, sans-serif`;
      ctx.textAlign = "center";
      ctx.fillStyle = isDark ? "#e2e8f0" : "#0f172a";
      ctx.fillText(lbl, n.x, n.y + n.radius + 13);
    }
    ctx.restore();
  }

  return {
    init,
    draw,
    setFilter: (p) => { g.predicateFilter = p || ""; buildLayout(); draw(); },
    setSearch: (q) => { g.searchQuery = q || ""; draw(); },
    resetView: () => { g.scale = 1; g.offsetX = 0; g.offsetY = 0; draw(); },
  };
})();
