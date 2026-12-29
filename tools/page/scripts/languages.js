function pointLanguagesAt(route) {
  for (const a of document.querySelectorAll(".languages a")) {
    a.href = new URL(`${SHARED}${a.dataset.path}${link(route).replace(/^\.\/$/, "")}`, document.baseURI);
  }
}

const languages = $(".languages");
document.addEventListener("click", (e) => {
  if (!languages.contains(e.target)) languages.open = false;
});
document.addEventListener("keydown", (e) => {
  if (e.key !== "Escape" || !languages.open) return;
  languages.open = false;
  $("summary", languages).focus();
});
