document.addEventListener("click", (e) => {
  const copy = e.target.closest("#copy-page");
  if (copy) {
    const text = fetch(`${SHARED}components/${state.route}.md`).then((r) => r.blob());
    navigator.clipboard.write([new ClipboardItem({ "text/plain": text.then((b) => new Blob([b], { type: "text/plain" })) })])
      .then(() => {
        copy.innerHTML = `${ICON.check} ${tr("Copied")}`;
        setTimeout(() => (copy.innerHTML = `${ICON.copy} ${tr("Copy page")}`), 1400);
      });
    return;
  }
  const t = e.target.closest("[data-tab],[data-filter],[data-install],[data-to],#reload");
  if (!t) return;
  if (t.dataset.tab) {
    state.tab = t.dataset.tab;
    for (const b of document.querySelectorAll("[data-tab]")) b.setAttribute("aria-selected", b.dataset.tab === state.tab);
    $("#panel-preview").hidden = state.tab !== "preview";
    $("#panel-code").hidden = state.tab !== "code";
    $("#panel-tsx").hidden = state.tab !== "tsx";
  } else if (t.dataset.filter) {
    state.filter = t.dataset.filter;
    $("#view").innerHTML = componentsPage();
  } else if (t.dataset.install) {
    for (const b of document.querySelectorAll("[data-install]")) b.setAttribute("aria-selected", b === t);
    $("#install-code").innerHTML = codeblock(INSTALL[t.dataset.install], { lang: "sh" });
  } else if (t.dataset.to) {
    document.getElementById(t.dataset.to)?.scrollIntoView({ behavior: "smooth", block: "start" });
  } else if (t.id === "reload") {
    loadDemo(state.route);
  }
});

$("#theme").onclick = () => {
  const dark = !isDark();
  document.documentElement.classList.toggle("dark", dark);
  localStorage.setItem("docs:theme", dark ? "dark" : "light");
  if ($("#demo")) showInDemo($("#component").hidden ? localStorage.getItem(PREFIX + "page") : state.route);
};
$("#menu").onclick = () => document.body.classList.toggle("nav-open");
$("#scrim").onclick = () => document.body.classList.remove("nav-open");
