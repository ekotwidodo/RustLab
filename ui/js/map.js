// Interactive GeoJSON Map powered by local Leaflet.js (works 100% offline in Vector mode,
// plus optional Esri World Street / Imagery / Topo / Gray, OpenStreetMap, and Carto basemaps).
// Supports click-to-inspect polygons/points and direct focusFeature(id) from the Data Table.

window.RLMap = (() => {
  const PALETTE = ["#2563eb", "#0d9488", "#c2410c", "#7c3aed", "#15803d", "#b45309", "#be123c", "#0284c7"];
  const RAMP = ["#fef3c7", "#fcd34d", "#f59e0b", "#ea580c", "#b91c1c"];
  const BASEMAPS = {
    esri_street: { url: "https://server.arcgisonline.com/ArcGIS/rest/services/World_Street_Map/MapServer/tile/{z}/{y}/{x}", attr: "Esri" },
    esri_imagery: { url: "https://server.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer/tile/{z}/{y}/{x}", attr: "Esri Imagery" },
    esri_topo: { url: "https://server.arcgisonline.com/ArcGIS/rest/services/World_Topo_Map/MapServer/tile/{z}/{y}/{x}", attr: "Esri Topo" },
    esri_gray: { url: "https://server.arcgisonline.com/ArcGIS/rest/services/Canvas/World_Light_Gray_Base/MapServer/tile/{z}/{y}/{x}", attr: "Esri Gray" },
    osm: { url: "https://tile.openstreetmap.org/{z}/{x}/{y}.png", attr: "&copy; OpenStreetMap" },
    carto_dark: { url: "https://basemaps.cartocdn.com/dark_all/{z}/{x}/{y}{r}.png", attr: "&copy; CARTO" },
    offline: null,
  };

  const m = {
    map: null, tileLayer: null, featGroup: null, canvasRenderer: null,
    raw: null, colorBy: "", basemap: "esri_street",
    colorMap: new Map(), numBreaks: null, layersById: new Map(), featById: new Map(),
    selectedId: null, onSelect: null,
  };

  function ensureMap() {
    if (m.map) return;
    m.canvasRenderer = L.canvas({ padding: 0.5 });
    m.map = L.map("leafletMap", { preferCanvas: true, zoomControl: true, attributionControl: true }).setView([-2.5, 118], 5);
    m.featGroup = L.featureGroup().addTo(m.map);
    setBasemap(m.basemap);
    window.addEventListener("resize", () => m.map?.invalidateSize());
  }

  function setBasemap(key) {
    m.basemap = key || "offline";
    if (!m.map) return;
    if (m.tileLayer) { m.map.removeLayer(m.tileLayer); m.tileLayer = null; }
    const cfg = BASEMAPS[m.basemap];
    if (cfg) {
      m.tileLayer = L.tileLayer(cfg.url, { attribution: cfg.attr, maxZoom: 19 }).addTo(m.map);
      m.tileLayer.bringToBack();
    }
  }

  function renderLegend() {
    const el = document.getElementById("mapLegend");
    if (!el) return;
    if (!m.colorBy) { el.classList.add("d-none"); return; }
    const { escapeHtml, fmtThousands } = window.RL;
    let body = "";
    if (m.numBreaks) {
      const b = m.numBreaks;
      body = RAMP.map((c, i) => `<div class="d-flex align-items-center gap-1"><span style="width:12px;height:12px;border-radius:2px;background:${c};display:inline-block;border:1px solid rgba(0,0,0,0.2);"></span><span>${fmtThousands(b[i].toFixed(1))} – ${fmtThousands(b[i + 1].toFixed(1))}</span></div>`).join("");
    } else {
      body = [...m.colorMap.entries()].slice(0, 8).map(([k, c]) => `<div class="d-flex align-items-center gap-1 text-truncate"><span style="width:11px;height:11px;border-radius:2px;background:${c};display:inline-block;flex-shrink:0;"></span><span class="text-truncate">${escapeHtml(k)}</span></div>`).join("");
    }
    el.innerHTML = `<div class="fw-semibold mb-1" style="font-size:0.74rem;">${escapeHtml(m.colorBy)}${m.numBreaks ? " (Choropleth)" : ""}</div><div style="font-size:0.72rem;">${body}</div>`;
    el.classList.remove("d-none");
  }

  function rebuildColors() {
    m.colorMap.clear(); m.numBreaks = null;
    if (!m.raw || !m.colorBy) { renderLegend(); return; }
    const nums = []; let nonEmpty = 0;
    for (const f of m.raw.features) {
      const raw = (f.properties[m.colorBy] || "").trim();
      if (!raw) continue;
      nonEmpty++;
      const n = Number(raw.replace(/,/g, ""));
      if (Number.isFinite(n)) nums.push(n);
    }
    if (nonEmpty >= 3 && nums.length / nonEmpty >= 0.8) {
      nums.sort((a, b) => a - b);
      const q = (p) => nums[Math.min(nums.length - 1, Math.floor(p * (nums.length - 1)))];
      m.numBreaks = [nums[0], q(0.2), q(0.4), q(0.6), q(0.8), nums[nums.length - 1]];
    } else {
      let idx = 0;
      for (const f of m.raw.features) {
        const v = f.properties[m.colorBy] || "(empty)";
        if (!m.colorMap.has(v)) m.colorMap.set(v, PALETTE[idx++ % PALETTE.length]);
      }
    }
    renderLegend();
  }

  function featureColor(f) {
    if (!m.colorBy) return "#2563eb";
    if (m.numBreaks) {
      const n = Number((f.properties[m.colorBy] || "").replace(/,/g, ""));
      if (!Number.isFinite(n)) return "#94a3b8";
      for (let i = 0; i < 4; i++) if (n <= m.numBreaks[i + 1]) return RAMP[i];
      return RAMP[4];
    }
    return m.colorMap.get(f.properties[m.colorBy] || "(empty)") || "#2563eb";
  }

  function styleFor(f, selected) {
    const col = featureColor(f);
    if (f.geom_type.includes("Point")) {
      return { radius: selected ? 8 : 6, fillColor: selected ? "#f59e0b" : col, color: selected ? "#78350f" : "#ffffff", weight: selected ? 2.5 : 1.5, fillOpacity: 0.9 };
    }
    return { color: selected ? "#f59e0b" : col, weight: selected ? 3.2 : 1.6, fillColor: selected ? "#f59e0b" : col, fillOpacity: selected ? 0.52 : 0.28 };
  }

  function applyStyle(id, selected) {
    const layer = m.layersById.get(id), feat = m.featById.get(id);
    if (!layer || !feat) return;
    const st = styleFor(feat, selected);
    if (layer.setStyle) layer.setStyle(st);
    else if (layer.eachLayer) layer.eachLayer((sub) => sub.setStyle?.(st));
    if (selected && layer.bringToFront) layer.bringToFront();
  }

  function selectFeature(id) {
    if (m.selectedId != null && m.selectedId !== id) applyStyle(m.selectedId, false);
    m.selectedId = id;
    if (id != null) applyStyle(id, true);
    if (m.onSelect) m.onSelect(id != null ? m.featById.get(id) || null : null);
  }

  function buildLayer(f) {
    const st = styleFor(f, false);
    let layer = null;
    if (f.geom_type.includes("Polygon")) {
      const latlngs = f.rings.map((ring) => ring.map(([lon, lat]) => [lat, lon]));
      layer = L.polygon(latlngs, { ...st, renderer: m.canvasRenderer });
    } else if (f.geom_type.includes("Line")) {
      const latlngs = f.rings.map((line) => line.map(([lon, lat]) => [lat, lon]));
      layer = L.polyline(latlngs, { ...st, renderer: m.canvasRenderer });
    } else if (f.geom_type.includes("Point")) {
      const pts = f.rings.flat();
      if (pts.length === 1) layer = L.circleMarker([pts[0][1], pts[0][0]], { ...st, renderer: m.canvasRenderer });
      else if (pts.length > 1) layer = L.featureGroup(pts.map(([lon, lat]) => L.circleMarker([lat, lon], { ...st, renderer: m.canvasRenderer })));
    }
    if (!layer) return null;
    const lbl = f.properties.name || f.properties.NAMOBJ || f.properties.WADMKK || f.properties.WADMPR || f.properties.title || `Feature #${f.id}`;
    layer.bindTooltip(String(lbl), { sticky: true, direction: "top" });
    layer.on("click", (e) => { L.DomEvent.stopPropagation(e); selectFeature(f.id); });
    return layer;
  }

  function init(payload, onSelect) {
    ensureMap();
    m.raw = payload;
    m.onSelect = onSelect;
    m.selectedId = null;
    m.colorBy = payload.property_keys.includes("region") ? "region" : payload.property_keys[0] || "";
    rebuildColors();

    m.featGroup.clearLayers();
    m.layersById.clear();
    m.featById.clear();

    for (const f of payload.features) {
      m.featById.set(f.id, f);
      const layer = buildLayer(f);
      if (layer) { layer.addTo(m.featGroup); m.layersById.set(f.id, layer); }
    }
    resetView();
  }

  function focusFeature(id) {
    const numId = Number(id);
    const layer = m.layersById.get(numId);
    if (!m.map || !layer) return false;
    m.map.invalidateSize();
    selectFeature(numId);
    if (layer.getBounds) {
      m.map.fitBounds(layer.getBounds(), { padding: [50, 50], maxZoom: 14, animate: true });
    } else if (layer.getLatLng) {
      m.map.setView(layer.getLatLng(), Math.max(m.map.getZoom(), 11), { animate: true });
    }
    return true;
  }

  function resetView() {
    if (!m.map || !m.raw) return;
    m.map.invalidateSize();
    const [minX, minY, maxX, maxY] = m.raw.bbox;
    if (isFinite(minX) && isFinite(minY) && isFinite(maxX) && isFinite(maxY)) {
      m.map.fitBounds([[minY, minX], [maxY, maxX]], { padding: [28, 28], maxZoom: 15 });
    }
  }

  function setColorBy(prop) {
    m.colorBy = prop || "";
    rebuildColors();
    for (const id of m.layersById.keys()) applyStyle(id, id === m.selectedId);
  }

  function draw() { m.map?.invalidateSize(); }

  return { init, draw, resetView, setColorBy, setBasemap, focusFeature };
})();
