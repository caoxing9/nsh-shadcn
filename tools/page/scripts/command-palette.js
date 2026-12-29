const cmdk = { items: [], index: 0 };
function openSearch() {
  $("#cmdk").hidden = false;
  $("#cmdk-q").value = "";
  renderSearch();
  $("#cmdk-q").focus();
}
function closeSearch() { $("#cmdk").hidden = true; }
function renderSearch() {
  const q = $("#cmdk-q").value.trim().toLowerCase();
  const pages = [{ id: "", title: "Introduction", family: "Getting started", description: "Install and use nsh-shadcn" },
                 { id: "components", title: "All components", family: "Getting started", description: "Every component, with a preview" },
                 { id: "compare", title: "Compared with shadcn/ui", family: "Getting started", description: "Every component beside shadcn/ui in a browser" },
                 ...GUIDES.map((g) => ({ ...g, family: "Guides" })),
                 ...POSTS.map((p) => ({ ...p, family: "Blog" }))];
  cmdk.items = [...pages, ...DATA].filter((c) => !q || c.title.toLowerCase().includes(q) || c.id.includes(q)
    || c.family.toLowerCase().includes(q) || (c.description || "").toLowerCase().includes(q));
  cmdk.index = 0;
  let html = "", family = null;
  cmdk.items.forEach((c, i) => {
    if (c.family !== family) { family = c.family; html += `<h5>${esc(family)}</h5>`; }
    html += `<a class="cmdk-item${i === 0 ? " selected" : ""}" role="option" href="${link(c.id)}" data-i="${i}"><span>${esc(c.title)}</span><small>${esc(c.description || "")}</small></a>`;
  });
  $("#cmdk-list").innerHTML = html || `<div class="cmdk-empty">No component matches.</div>`;
}
function select(i) {
  const items = document.querySelectorAll(".cmdk-item");
  if (!items.length) return;
  cmdk.index = (i + items.length) % items.length;
  items.forEach((el, j) => el.classList.toggle("selected", j === cmdk.index));
  items[cmdk.index].scrollIntoView({ block: "nearest" });
}
$("#open-search").onclick = openSearch;
$("#cmdk-backdrop").onclick = closeSearch;
$("#cmdk-q").oninput = renderSearch;
$("#cmdk-list").addEventListener("click", closeSearch);
$("#cmdk-list").addEventListener("mousemove", (e) => {
  const item = e.target.closest(".cmdk-item");
  if (item && +item.dataset.i !== cmdk.index) select(+item.dataset.i);
});
$("#cmdk-q").addEventListener("keydown", (e) => {
  if (e.key === "ArrowDown") { e.preventDefault(); select(cmdk.index + 1); }
  if (e.key === "ArrowUp") { e.preventDefault(); select(cmdk.index - 1); }
  if (e.key === "Enter") {
    const item = cmdk.items[cmdk.index];
    if (item) { go(item.id); closeSearch(); }
  }
});
document.addEventListener("keydown", (e) => {
  if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") { e.preventDefault(); if ($("#cmdk").hidden) openSearch(); else closeSearch(); return; }
  if (e.key === "Escape") { closeSearch(); document.body.classList.remove("nav-open"); return; }
  if (!$("#cmdk").hidden || /INPUT|TEXTAREA/.test(e.target.tagName)) return;
  if (e.key === "/") { e.preventDefault(); openSearch(); return; }
  const i = DATA.findIndex((d) => d.id === state.route);
  if (i < 0) return;
  if (e.key === "ArrowRight" && DATA[i + 1]) go(DATA[i + 1].id);
  if (e.key === "ArrowLeft" && DATA[i - 1]) go(DATA[i - 1].id);
});
if (/Mac|iPhone|iPad/.test(navigator.platform) === false) $(".search-btn kbd").textContent = "Ctrl K";

render();
