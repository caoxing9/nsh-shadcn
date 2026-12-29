function guidePage(g) {
  return `<div class="page"><div class="content">
    <div class="crumbs"><a href="./">Docs</a>${ICON.right}<span>Guides</span></div>
    <h1>${esc(g.title)}</h1>
    <p class="lead">${esc(g.description)}</p>
    <div class="prose guide"></div>
  </div>
  <aside class="toc"><p>On this page</p></aside></div>`;
}

async function showGuide(g) {
  document.title = `${g.title} · nsh-shadcn`;
  $("#view").innerHTML = guidePage(g);
  const res = await fetch(`${g.id}/content.html`).catch(() => null);
  const text = res?.ok ? await res.text() : `<p>This guide did not load. <a href="${g.id}.md">Read it as Markdown</a>.</p>`;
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
