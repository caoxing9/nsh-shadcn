function renderSidebar() {
  const current = state.route;
  let html = `<h4>${tr("Getting started")}</h4>
    <a href="./" class="${current === "intro" ? "active" : ""}">${tr("Introduction")}</a>
    <a href="components/" class="${current === "components" ? "active" : ""}">${tr("All components")} <small style="margin-left:auto;color:var(--muted-foreground)">${DATA.length}</small></a>
    <a href="blocks/" class="${current === "blocks" ? "active" : ""}">${tr("Blocks")} <small style="margin-left:auto;color:var(--muted-foreground)">${BLOCKS.length}</small></a>
    <a href="compare/" class="${current === "compare" ? "active" : ""}">${tr("Compared with shadcn/ui")}</a>
    <a href="blog/" class="${current === "blog" ? "active" : ""}">${tr("Blog")}</a>`;
  html += `<h4>${tr("Guides")}</h4>${GUIDES.map((g) => `<a href="${link(g.id)}" class="${g.id === current ? "active" : ""}">${esc(g.title)}</a>`).join("")}`;
  if (/^blocks\b/.test(current)) {
    html += `<h4>${tr("Blocks")}</h4>${BLOCKS.map((b) => `<a href="${link(b.id)}" class="${b.id === current ? "active" : ""}">${esc(b.title)}</a>`).join("")}`;
  }
  for (const family of FAMILIES) {
    const items = DATA.filter((c) => c.family === family);
    html += `<h4>${tr(family)}</h4>`;
    for (const c of items) {
      html += `<a href="${link(c.id)}" class="${c.id === current ? "active" : ""}">${esc(c.title)}${c.partial ? `<span class="dot" title="${esc(c.partial)}"></span>` : ""}</a>`;
    }
  }
  $("#sidebar").innerHTML = html;
  const section = { intro: "docs", blocks: "blocks", compare: "docs", blog: "blog", guides: "docs" }[current.split("/")[0]] ?? "components";
  document.body.classList.toggle("reading-blog", section === "blog");
  for (const a of document.querySelectorAll(".top-nav a[data-nav]")) {
    a.classList.toggle("active", a.dataset.nav === section);
  }
}
