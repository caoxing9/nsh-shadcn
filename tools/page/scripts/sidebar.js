function renderSidebar() {
  const current = state.route;
  let html = `<h4>Getting started</h4>
    <a href="./" class="${current === "intro" ? "active" : ""}">Introduction</a>
    <a href="components/" class="${current === "components" ? "active" : ""}">All components <small style="margin-left:auto;color:var(--muted-foreground)">${DATA.length}</small></a>
    <a href="blocks/" class="${current === "blocks" ? "active" : ""}">Blocks <small style="margin-left:auto;color:var(--muted-foreground)">${BLOCKS.length}</small></a>
    <a href="compare/" class="${current === "compare" ? "active" : ""}">Compared with shadcn/ui</a>`;
  html += `<h4>Guides</h4>${GUIDES.map((g) => `<a href="${link(g.id)}" class="${g.id === current ? "active" : ""}">${esc(g.title)}</a>`).join("")}`;
  const inBlocks = /^blocks\b/.test(current);
  if (inBlocks) {
    html += `<h4>Blocks</h4>${BLOCKS.map((b) => `<a href="${link(b.id)}" class="${b.id === current ? "active" : ""}">${esc(b.title)}</a>`).join("")}`;
  }
  for (const family of FAMILIES) {
    const items = DATA.filter((c) => c.family === family);
    html += `<h4>${family}</h4>`;
    for (const c of items) {
      html += `<a href="${link(c.id)}" class="${c.id === current ? "active" : ""}">${esc(c.title)}${c.partial ? `<span class="dot" title="${esc(c.partial)}"></span>` : ""}</a>`;
    }
  }
  $("#sidebar").innerHTML = html;
  const section = inBlocks ? "blocks" : /^(intro|compare|guides\/.*)$/.test(current) ? "docs" : "components";
  for (const a of document.querySelectorAll(".top-nav a[data-nav]")) {
    a.classList.toggle("active", a.dataset.nav === section);
  }
}
