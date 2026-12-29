function blogPage() {
  return `<div class="page"><div class="content">
    <h1>Blog</h1>
    <p class="lead">__BLOG_LEAD__</p>
    ${POSTS.map((p) => `<article class="post"><time datetime="${p.date}">${p.day}</time>
      <h2><a href="${link(p.id)}">${esc(p.title)}</a></h2><p>${esc(p.description)}</p></article>`).join("")}
  </div></div>`;
}

function articlePage(g) {
  const crumbs = g.section === "blog" ? `<a href="blog/">Blog</a>${ICON.right}<time datetime="${g.date}">${g.day}</time>`
    : `<a href="./">Docs</a>${ICON.right}<span>Guides</span>`;
  return `<div class="page"><div class="content">
    <div class="crumbs">${crumbs}</div>
    <h1>${esc(g.title)}</h1>
    <p class="lead">${esc(g.description)}</p>
    <div class="prose guide"></div>
  </div>
  <aside class="toc"><p>On this page</p></aside></div>`;
}

async function showArticle(g) {
  document.title = `${g.title} · nsh-shadcn`;
  $("#view").innerHTML = articlePage(g);
  const res = await fetch(`${g.id}/content.html`).catch(() => null);
  const text = res?.ok ? await res.text() : `<p>This page did not load. <a href="${g.id}.md">Read it as Markdown</a>.</p>`;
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
