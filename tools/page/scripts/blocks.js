function blockCard(b) {
  const shot = (scheme, className) =>
    `<img class="${className}" src="thumbs/blocks/${b.id}-${scheme}.webp" alt="${esc(b.id)}" loading="lazy" decoding="async">`;
  return `<a class="card" href="${b.source}"><div class="shot">${shot("light", "light")}${shot("dark", "dark-img")}</div>
    <div class="meta"><div><b>${esc(b.id)}</b><small>Source</small></div><p>${esc(b.description)}</p></div></a>`;
}
function blocksPage() {
  return `<div class="page wide"><div class="content">
    <div class="crumbs"><a href="./">Docs</a>${ICON.right}<span>Blocks</span></div>
    <h1>Blocks</h1>
    <p class="lead">shadcn/ui's blocks, built with these components: whole windows to copy into an app. Each links to its Rust.</p>
    <div class="actions"><a class="btn sm" href="${REPO}/tree/main/examples/blocks">${ICON.github} Run them</a>
      <a class="btn sm" href="https://ui.shadcn.com/blocks">shadcn/ui's blocks ${ICON.external}</a></div>
    <div class="grid blocks">${BLOCKS.map(blockCard).join("")}</div>
  </div></div>`;
}
