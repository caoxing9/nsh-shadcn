function renderSidebar() {
  const current = state.route;
  let html = `<h4>Getting started</h4>
    <a href="./" class="${current === "intro" ? "active" : ""}">Introduction</a>
    <a href="components/" class="${current === "components" ? "active" : ""}">All components <small style="margin-left:auto;color:var(--muted-foreground)">${DATA.length}</small></a>`;
  html += `<h4>Guides</h4>${GUIDES.map((g) => `<a href="${link(g.id)}" class="${g.id === current ? "active" : ""}">${esc(g.title)}</a>`).join("")}`;
  for (const family of FAMILIES) {
    const items = DATA.filter((c) => c.family === family);
    html += `<h4>${family}</h4>`;
    for (const c of items) {
      html += `<a href="${link(c.id)}" class="${c.id === current ? "active" : ""}">${esc(c.title)}${c.partial ? `<span class="dot" title="${esc(c.partial)}"></span>` : ""}</a>`;
    }
  }
  $("#sidebar").innerHTML = html;
  for (const a of document.querySelectorAll(".top-nav a[data-nav]")) {
    a.classList.toggle("active", (a.dataset.nav === "components") === (current !== "intro" && !current.startsWith("guides/")));
  }
}
