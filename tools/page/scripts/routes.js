const ROOT_PATH = new URL(document.baseURI).pathname;
const link = (id) => !id || id === "intro" ? "./" : id === "components" || id === "blocks" || id === "compare" || /^(guides|blocks)\//.test(id) ? `${id}/` : `components/${id}/`;
function routeFromLocation() {
  const rest = location.pathname.startsWith(ROOT_PATH) ? location.pathname.slice(ROOT_PATH.length) : "";
  const listed = [...GUIDES, ...BLOCKS].find((page) => rest.replace(/(\/index\.html|\/)$/, "") === page.id);
  if (listed) return listed.id;
  const m = rest.match(/^components\/([a-z0-9-]+)\/?(?:index\.html)?$/);
  if (m && DATA.some((d) => d.id === m[1])) return m[1];
  if (/^blocks\/?(?:index\.html)?$/.test(rest)) return "blocks";
  if (/^compare\/?(?:index\.html)?$/.test(rest)) return "compare";
  return /^components\/?(?:index\.html)?$/.test(rest) ? "components" : "intro";
}
function go(id) {
  history.pushState(null, "", new URL(link(id), document.baseURI));
  render();
}
function fromHash() {
  const hash = decodeURIComponent(location.hash.slice(1));
  if (hash === "components" || DATA.some((d) => d.id === hash)) history.replaceState(null, "", new URL(link(hash), document.baseURI));
}
fromHash();
window.addEventListener("hashchange", () => { fromHash(); render(); });
document.addEventListener("click", (e) => {
  if (e.defaultPrevented || e.button !== 0 || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
  const a = e.target.closest("a[href]");
  if (!a || a.target) return;
  const url = new URL(a.href);
  if (url.origin !== location.origin || !url.pathname.startsWith(ROOT_PATH)) return;
  const rest = url.pathname.slice(ROOT_PATH.length);
  if (/\.\w+$/.test(rest) || (rest && !/^(components|blocks|compare|guides)\//.test(rest))) return;
  e.preventDefault();
  if (url.href !== location.href) history.pushState(null, "", url);
  render();
});
window.addEventListener("popstate", render);
