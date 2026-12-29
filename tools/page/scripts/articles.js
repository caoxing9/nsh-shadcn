function blogPage() {
  return `<div class="page"><div class="content">
    <h1>${tr("Blog")}</h1>
    <p class="lead">${tr("How nsh-shadcn compares with other libraries, and when to choose which.")}</p>
    ${POSTS.map((p) => `<article class="post"><time datetime="${p.date}">${readableDate(p.date)}</time>
      <h2><a href="${link(p.id)}">${esc(p.title)}</a></h2><p>${esc(p.description)}</p></article>`).join("")}
  </div></div>`;
}

function translationNote(g) {
  if (LANG === "en" || (g.lang === LANG && !g.outdated)) return "";
  const note = g.outdated ? tr("The English page has changed since this translation.") : tr("This page is not translated yet.");
  return `<div class="callout">${ICON.info}<p>${note} <a href="${SHARED}${link(g.id)}">${tr("Read it in English")}</a></p></div>`;
}

function articlePage(g) {
  const crumbs = g.section === "blog" ? `<a href="blog/">${tr("Blog")}</a>${ICON.right}<time datetime="${g.date}">${readableDate(g.date)}</time>`
    : `<a href="./">${tr("Docs")}</a>${ICON.right}<span>${tr("Guides")}</span>`;
  return `<div class="page"><div class="content">
    <div class="crumbs">${crumbs}</div>
    <h1>${esc(g.title)}</h1>
    <p class="lead">${esc(g.description)}</p>
    ${translationNote(g)}
    <div class="prose guide"${g.lang === LANG ? "" : ` lang="${g.lang}"`}></div>
  </div>
  <aside class="toc"><p>${tr("On this page")}</p></aside></div>`;
}

async function showArticle(g) {
  document.title = `${g.title} · nsh-shadcn`;
  $("#view").innerHTML = articlePage(g);
  const res = await fetch(`${g.id}/content.html`).catch(() => null);
  const text = res?.ok ? await res.text() : `<p>${tr("This page did not load.")} <a href="${SHARED}${g.id}.md">${tr("Read it as Markdown")}</a></p>`;
  if (state.route !== g.id) return;
  const body = $("#view .guide");
  body.innerHTML = text;
  for (const pre of body.querySelectorAll("pre")) {
    pre.outerHTML = codeblock(pre.textContent, { lang: pre.dataset.lang });
  }
  $("#view .toc").innerHTML += [...body.querySelectorAll("h2")]
    .map((h) => `<a data-to="${h.id}">${esc(h.textContent)}</a>`).join("");
  $("#view .content").insertAdjacentHTML("beforeend", starAsk());
  wakeMascotsInView();
}
