function copyFile(button) {
  if (button.dataset.busy) return;
  button.dataset.busy = "1";
  const label = button.innerHTML;
  const text = fetch(button.dataset.copyFile).then((r) => {
    if (!r.ok) throw new Error(`${r.status} ${r.url}`);
    return r.text();
  }).then((body) => new Blob([body], { type: "text/plain" }));
  navigator.clipboard.write([new ClipboardItem({ "text/plain": text })])
    .then(() => `${ICON.check} ${tr("Copied")}`, () => tr("Copy failed"))
    .then((result) => {
      button.innerHTML = result;
      setTimeout(() => {
        button.innerHTML = label;
        delete button.dataset.busy;
      }, 1400);
    });
}

document.addEventListener("click", (e) => {
  const copy = e.target.closest("[data-copy-file]");
  if (copy) {
    copyFile(copy);
    return;
  }
  const t = e.target.closest("[data-tab],[data-filter],[data-install],[data-to],#reload");
  if (!t) return;
  if (t.dataset.tab) {
    state.tab = t.dataset.tab;
    for (const b of document.querySelectorAll("[data-tab]")) b.setAttribute("aria-selected", b.dataset.tab === state.tab);
    for (const panel of document.querySelectorAll("#live .panel")) panel.hidden = panel.id !== `panel-${state.tab}`;
  } else if (t.dataset.filter) {
    state.filter = t.dataset.filter;
    $("#view").innerHTML = componentsPage();
  } else if (t.dataset.install) {
    for (const b of document.querySelectorAll("[data-install]")) b.setAttribute("aria-selected", b === t);
    $("#install-code").innerHTML = codeblock(INSTALL[t.dataset.install], { lang: "sh" });
  } else if (t.dataset.to) {
    document.getElementById(t.dataset.to)?.scrollIntoView({ behavior: "smooth", block: "start" });
  } else if (t.id === "reload") {
    loadDemo(state.live);
  }
});

$("#theme").onclick = () => {
  const dark = !isDark();
  document.documentElement.classList.toggle("dark", dark);
  localStorage.setItem("docs:theme", dark ? "dark" : "light");
  if (state.live) showInDemo(state.live);
};
$("#menu").onclick = () => document.body.classList.toggle("nav-open");
$("#scrim").onclick = () => document.body.classList.remove("nav-open");
